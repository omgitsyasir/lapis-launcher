//! Plays Steam's HLS trailers, which Rune cannot open on Windows, by presenting each
//! track's fragmented-MP4 segments as one byte stream. Segments are fetched as they are
//! read and never written to disk.

use std::io;
use std::sync::{Arc, LazyLock, Mutex};

use rune::{ByteStream, MediaStream};

/// The largest picture worth streaming into a game page.
const MAX_HEIGHT: u32 = 720;
const LIMIT: u64 = 32 << 20;

/// One agent for every request, so segments reuse the connection.
static HTTP: LazyLock<ureq::Agent> = LazyLock::new(ureq::Agent::new_with_defaults);

pub struct Trailer {
    pub video: MediaStream,
    pub audio: Option<MediaStream>,
}

struct Track {
    mime: &'static str,
    urls: Vec<String>,
    /// Where each segment starts, plus the total length at the end.
    starts: Vec<u64>,
    cache: Vec<Mutex<Option<Arc<Vec<u8>>>>>,
}

fn get(url: &str) -> io::Result<Vec<u8>> {
    let mut response = HTTP.get(url).call().map_err(io::Error::other)?;
    let body = response.body_mut().with_config().limit(LIMIT);
    body.read_to_vec().map_err(io::Error::other)
}

fn length(url: &str) -> io::Result<u64> {
    let response = HTTP.head(url).call().map_err(io::Error::other)?;
    let header = response.headers().get("content-length");
    header
        .and_then(|v| v.to_str().ok()?.parse().ok())
        .ok_or_else(|| io::Error::other("segment without a length"))
}

/// `name` relative to the playlist at `base`.
fn join(base: &str, name: &str) -> String {
    let path = base.split('?').next().unwrap_or(base);
    let folder = path.rsplit_once('/').map_or(path, |(folder, _)| folder);
    format!("{folder}/{name}")
}

fn attribute<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let rest = line.split_once(&format!("{name}="))?.1;
    match rest.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next(),
        None => rest.split(',').next(),
    }
}

/// The video and audio playlists a master playlist points at.
fn choose(master: &str) -> (Option<&str>, Option<&str>) {
    let lines: Vec<&str> = master.lines().collect();
    let audio = lines
        .iter()
        .find(|l| l.starts_with("#EXT-X-MEDIA:TYPE=AUDIO"))
        .and_then(|l| attribute(l, "URI"));
    let video = lines
        .windows(2)
        .filter(|pair| pair[0].starts_with("#EXT-X-STREAM-INF"))
        .filter_map(|pair| {
            let height = attribute(pair[0], "RESOLUTION")?.split_once('x')?.1;
            Some((height.parse::<u32>().ok()?, pair[1]))
        })
        .filter(|&(height, _)| height <= MAX_HEIGHT)
        .max_by_key(|&(height, _)| height)
        .map(|(_, url)| url);
    (video, audio)
}

/// The initialisation segment followed by the media segments.
fn segments(playlist: &str) -> Vec<&str> {
    let init = playlist
        .lines()
        .find(|l| l.starts_with("#EXT-X-MAP"))
        .and_then(|l| attribute(l, "URI"));
    let media = playlist
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    init.into_iter().chain(media).collect()
}

fn track(url: &str, mime: &'static str) -> io::Result<MediaStream> {
    let playlist = String::from_utf8(get(url)?).map_err(io::Error::other)?;
    let urls: Vec<String> = segments(&playlist).iter().map(|s| join(url, s)).collect();
    let lengths: Vec<io::Result<u64>> = std::thread::scope(|scope| {
        let jobs: Vec<_> = urls.iter().map(|u| scope.spawn(|| length(u))).collect();
        let gone = || Err(io::Error::other("length request failed"));
        jobs.into_iter()
            .map(|j| j.join().unwrap_or_else(|_| gone()))
            .collect()
    });
    let mut starts = vec![0_u64];
    for size in lengths {
        starts.push(starts.last().copied().unwrap_or(0) + size?);
    }
    let cache = urls.iter().map(|_| Mutex::new(None)).collect();
    Ok(MediaStream::new(Arc::new(Track {
        mime,
        urls,
        starts,
        cache,
    })))
}

impl Track {
    fn segment(&self, index: usize) -> io::Result<Arc<Vec<u8>>> {
        let mut slot = self.cache[index]
            .lock()
            .map_err(|_| io::Error::other("poisoned"))?;
        if let Some(bytes) = slot.as_ref() {
            return Ok(bytes.clone());
        }
        let bytes = Arc::new(get(&self.urls[index])?);
        *slot = Some(bytes.clone());
        Ok(bytes)
    }
}

impl ByteStream for Track {
    fn len(&self) -> u64 {
        self.starts.last().copied().unwrap_or(0)
    }

    fn mime(&self) -> &str {
        self.mime
    }

    fn ext(&self) -> &str {
        if self.mime == "audio/mp4" {
            "m4a"
        } else {
            "mp4"
        }
    }

    fn read_at(&self, offset: u64, dst: &mut [u8]) -> io::Result<usize> {
        // Fill the whole request across segments: Windows takes a short read for the end.
        let mut done = 0;
        while done < dst.len() {
            let at = offset + done as u64;
            if at >= self.len() {
                break;
            }
            let index = self.starts.partition_point(|&s| s <= at) - 1;
            let bytes = self.segment(index)?;
            let from = (at - self.starts[index]) as usize;
            let count = (dst.len() - done).min(bytes.len().saturating_sub(from));
            if count == 0 {
                return Err(io::Error::other("segment shorter than announced"));
            }
            dst[done..done + count].copy_from_slice(&bytes[from..from + count]);
            done += count;
        }
        Ok(done)
    }
}

/// Reads the playlists. Blocks on the network, so call it off the UI thread.
pub fn open(master_url: &str) -> io::Result<Trailer> {
    let master = String::from_utf8(get(master_url)?).map_err(io::Error::other)?;
    let (video, audio) = choose(&master);
    let video = video.ok_or_else(|| io::Error::other("no playable picture"))?;
    Ok(Trailer {
        video: track(&join(master_url, video), "video/mp4")?,
        audio: audio.and_then(|a| track(&join(master_url, a), "audio/mp4").ok()),
    })
}

#[cfg(test)]
mod tests {
    use rune::Player;

    /// `LAPIS_TRAILER=<master url> cargo test -- --ignored --nocapture`
    #[test]
    #[ignore = "needs the network"]
    fn plays_a_trailer() -> std::io::Result<()> {
        let url = std::env::var("LAPIS_TRAILER").map_err(std::io::Error::other)?;
        let start = std::time::Instant::now();
        let trailer = super::open(&url)?;
        println!(
            "opened in {:?}, video {} bytes",
            start.elapsed(),
            trailer.video.len()
        );
        let player = Player::stream(trailer.video);
        player.play();
        for _ in 0..30 {
            std::thread::sleep(std::time::Duration::from_secs(1));
            println!(
                "{:?} playing={} duration={:?}",
                player.state(),
                player.is_playing(),
                player.duration()
            );
        }
        Ok(())
    }
}
