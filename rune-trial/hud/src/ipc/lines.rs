//! Lines of bounded length. A read given up half way loses nothing.

use std::io;

use tokio::io::{AsyncBufRead, AsyncBufReadExt};

/// The most bytes a line may have, without its newline.
pub const MAX_LINE: usize = 64 * 1024;

pub struct Lines<R> {
    reader: R,
    line: Vec<u8>,
}

impl<R: AsyncBufRead + Unpin> Lines<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            line: Vec::new(),
        }
    }

    /// The next line without its newline; `None` at the end, also inside a line.
    pub async fn next(&mut self) -> io::Result<Option<Vec<u8>>> {
        loop {
            let available = self.reader.fill_buf().await?;
            if available.is_empty() {
                return Ok(None);
            }
            let newline = available.iter().position(|&byte| byte == b'\n');
            let take = newline.unwrap_or(available.len());
            if self.line.len() + take > MAX_LINE {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "line too long"));
            }
            self.line.extend(available.iter().take(take));
            self.reader.consume(take + usize::from(newline.is_some()));
            if newline.is_some() {
                return Ok(Some(std::mem::take(&mut self.line)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::BufReader;

    use super::*;

    #[tokio::test]
    async fn lines_come_whole_and_never_too_long() {
        let mut lines = Lines::new(BufReader::with_capacity(4, &b"first\n\nhalf"[..]));
        assert_eq!(lines.next().await.unwrap().unwrap(), b"first");
        assert_eq!(lines.next().await.unwrap().unwrap(), b"");
        assert_eq!(lines.next().await.unwrap(), None);

        let long = vec![b'a'; MAX_LINE + 1];
        assert!(Lines::new(&long[..]).next().await.is_err());
    }
}
