//! The trailer and screenshots of the game being looked at. Network work runs on its own
//! threads and is collected by `poll`.

use std::sync::{Arc, Mutex};

use image::imageops::FilterType;
use rune::{Pixels, Player, Waker};

use super::{cache, hls};

type Inbox<T> = Arc<Mutex<Vec<T>>>;

#[derive(Default)]
pub struct Theatre {
    /// The game these belong to.
    pub game: String,
    pub shots: Vec<Pixels>,
    pub picture: Option<Player>,
    sound: Option<Player>,
    pub trailer: usize,
    pub loading: bool,
    pub playing: bool,
    pub muted: bool,
    pub failed: Option<String>,
    // Replaced, not emptied, on a change: late threads then write to a list nobody reads.
    shot_inbox: Inbox<Pixels>,
    trailer_inbox: Inbox<Result<hls::Trailer, String>>,
    waker: Option<Waker>,
}

fn shot(url: &str) -> Option<Pixels> {
    let image = image::load_from_memory(&cache::fetch(url)?).ok()?;
    let image = image.resize(640, 360, FilterType::Triangle).into_rgba8();
    let (width, height) = image.dimensions();
    Some(Pixels::from_rgba(width, height, image.into_raw()))
}

fn deliver<T>(inbox: &Inbox<T>, waker: Option<&Waker>, item: T) {
    if let Ok(mut inbox) = inbox.lock() {
        inbox.push(item);
    }
    if let Some(waker) = waker {
        waker();
    }
}

impl Theatre {
    pub fn set_waker(&mut self, waker: Waker) {
        self.waker = Some(waker);
    }

    /// Switches to `game`, stopping what played and fetching its screenshots.
    pub fn show(&mut self, game: &str, screenshots: &[String]) {
        if self.game == game {
            return;
        }
        self.clear();
        self.game = game.into();
        let urls = screenshots.to_vec();
        let (inbox, waker) = (self.shot_inbox.clone(), self.waker.clone());
        std::thread::spawn(move || {
            for pixels in urls.iter().filter_map(|url| shot(url)) {
                deliver(&inbox, waker.as_ref(), pixels);
            }
        });
    }

    pub fn clear(&mut self) {
        self.game.clear();
        self.shots.clear();
        self.shot_inbox = Inbox::default();
        self.stop();
    }

    fn stop(&mut self) {
        self.trailer_inbox = Inbox::default();
        self.picture = None;
        self.sound = None;
        self.loading = false;
        self.playing = false;
        self.failed = None;
    }

    pub fn start(&mut self, index: usize, url: &str) {
        self.stop();
        self.trailer = index;
        self.loading = true;
        let url = url.to_string();
        let (inbox, waker) = (self.trailer_inbox.clone(), self.waker.clone());
        std::thread::spawn(move || {
            let opened = hls::open(&url).map_err(|e| e.to_string());
            deliver(&inbox, waker.as_ref(), opened);
        });
    }

    fn players(&self) -> impl Iterator<Item = &Player> {
        self.picture.iter().chain(self.sound.iter())
    }

    pub fn toggle(&mut self) {
        self.playing = !self.playing;
        for player in self.players() {
            if self.playing {
                player.play();
            } else {
                player.pause();
            }
        }
    }

    pub fn toggle_sound(&mut self) {
        self.muted = !self.muted;
        for player in self.players() {
            player.set_muted(self.muted);
        }
    }

    /// Takes in whatever the threads finished. True when the page should be redrawn.
    pub fn collect(&mut self) -> bool {
        let mut changed = false;
        if let Ok(mut inbox) = self.shot_inbox.lock() {
            changed = !inbox.is_empty();
            self.shots.append(&mut inbox);
        }
        let arrived = self.trailer_inbox.lock().ok().and_then(|mut i| i.pop());
        let Some(opened) = arrived else {
            return changed;
        };
        self.loading = false;
        match opened {
            Ok(trailer) => {
                self.picture = Some(Player::stream(trailer.video));
                self.sound = trailer.audio.map(Player::audio_stream);
                for player in self.players() {
                    if let Some(waker) = &self.waker {
                        player.set_waker(waker.clone());
                    }
                    player.set_muted(self.muted);
                    player.play();
                }
                self.playing = true;
            }
            Err(error) => self.failed = Some(error),
        }
        true
    }
}
