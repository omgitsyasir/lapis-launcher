//! Reading one capped line at a time.

use std::io;

use tokio::io::{AsyncBufRead, AsyncBufReadExt};

/// One line of input.
pub enum Line {
    Complete(Vec<u8>),
    Eof,
    /// The line is longer than the cap; nothing past the cap was read.
    TooLong,
}

/// Reads up to `cap` bytes of one line through the reader's own buffer, never more.
pub async fn read_line<R: AsyncBufRead + Unpin>(reader: &mut R, cap: usize) -> io::Result<Line> {
    let mut line = Vec::new();
    loop {
        let chunk = reader.fill_buf().await?;
        if chunk.is_empty() {
            return Ok(if line.is_empty() {
                Line::Eof
            } else {
                Line::Complete(line)
            });
        }
        let end = chunk.iter().position(|b| *b == b'\n');
        let take = end.unwrap_or(chunk.len());
        if line.len() + take > cap {
            return Ok(Line::TooLong);
        }
        line.extend_from_slice(&chunk[..take]);
        reader.consume(end.map_or(take, |i| i + 1));
        if end.is_some() {
            return Ok(Line::Complete(line));
        }
    }
}

/// Skips the rest of the current line.
pub async fn discard_line<R: AsyncBufRead + Unpin>(reader: &mut R) -> io::Result<()> {
    loop {
        let chunk = reader.fill_buf().await?;
        if chunk.is_empty() {
            return Ok(());
        }
        match chunk.iter().position(|b| *b == b'\n') {
            Some(i) => {
                reader.consume(i + 1);
                return Ok(());
            }
            None => {
                let n = chunk.len();
                reader.consume(n);
            }
        }
    }
}
