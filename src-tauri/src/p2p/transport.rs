//! Connecting to the daemon's control address: a named pipe on Windows, a Unix socket
//! elsewhere.

use std::io;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite};

pub type Reader = Box<dyn AsyncRead + Send + Unpin>;
pub type Writer = Box<dyn AsyncWrite + Send + Unpin>;

/// How a busy pipe is retried. The daemon's Windows listener has one connectable instance per
/// pending accept, so a second quick connection gets `ERROR_PIPE_BUSY` (231).
#[derive(Debug, Clone, Copy)]
pub struct Backoff {
    pub first: Duration,
    pub max: Duration,
    pub budget: Duration,
}

impl Default for Backoff {
    fn default() -> Self {
        Self {
            first: Duration::from_millis(10),
            max: Duration::from_millis(100),
            budget: Duration::from_secs(5),
        }
    }
}

/// Calls `open` until it stops failing with a busy error: sleeps double from `first` up to
/// `max`, and once the sleeps would pass `budget` the last busy error is returned.
pub async fn retry_busy<T>(
    backoff: Backoff,
    mut open: impl FnMut() -> io::Result<T>,
    is_busy: impl Fn(&io::Error) -> bool,
) -> io::Result<T> {
    let mut next = backoff.first;
    let mut slept = Duration::ZERO;
    loop {
        match open() {
            Err(e) if is_busy(&e) => {
                if slept + next > backoff.budget {
                    return Err(e);
                }
                tokio::time::sleep(next).await;
                slept += next;
                next = (next * 2).min(backoff.max);
            }
            other => return other,
        }
    }
}

#[cfg(windows)]
const ERROR_PIPE_BUSY: i32 = 231;

#[cfg(windows)]
pub async fn connect(address: &str) -> io::Result<(Reader, Writer)> {
    use tokio::net::windows::named_pipe::ClientOptions;
    let pipe = retry_busy(
        Backoff::default(),
        || ClientOptions::new().open(address),
        |e| e.raw_os_error() == Some(ERROR_PIPE_BUSY),
    )
    .await?;
    let (reader, writer) = tokio::io::split(pipe);
    Ok((Box::new(reader), Box::new(writer)))
}

#[cfg(unix)]
pub async fn connect(address: &str) -> io::Result<(Reader, Writer)> {
    let stream = tokio::net::UnixStream::connect(address).await?;
    let (reader, writer) = tokio::io::split(stream);
    Ok((Box::new(reader), Box::new(writer)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn busy() -> io::Error {
        io::Error::from_raw_os_error(231)
    }

    fn is_busy(e: &io::Error) -> bool {
        e.raw_os_error() == Some(231)
    }

    const FAST: Backoff = Backoff {
        first: Duration::from_millis(1),
        max: Duration::from_millis(4),
        budget: Duration::from_millis(40),
    };

    #[tokio::test]
    async fn a_busy_pipe_is_retried_until_it_opens() -> io::Result<()> {
        let tries = Cell::new(0);
        let opened = retry_busy(
            FAST,
            || {
                tries.set(tries.get() + 1);
                if tries.get() < 4 {
                    Err(busy())
                } else {
                    Ok(7)
                }
            },
            is_busy,
        )
        .await?;
        assert_eq!((opened, tries.get()), (7, 4));
        Ok(())
    }

    #[tokio::test]
    async fn the_budget_bounds_the_retries_and_other_errors_pass_at_once() {
        let tries = Cell::new(0);
        let failed = retry_busy(
            FAST,
            || {
                tries.set(tries.get() + 1);
                Err::<(), _>(busy())
            },
            is_busy,
        )
        .await;
        assert!(failed.is_err_and(|e| is_busy(&e)));
        assert!(tries.get() > 3 && tries.get() < 40);

        let other = retry_busy(FAST, || Err::<(), _>(io::Error::other("no")), is_busy).await;
        assert!(other.is_err_and(|e| !is_busy(&e)));
    }
}
