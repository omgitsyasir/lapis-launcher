//! What the machine is doing, read without administrator rights.

#[cfg(windows)]
mod gpu;
#[cfg(not(windows))]
mod other;
#[cfg(windows)]
mod win;

#[cfg(not(windows))]
pub use other::{clock, game_display};
#[cfg(windows)]
pub use win::{clock, game_display};

#[cfg(not(windows))]
use other::{GpuQuery, cpu_times, memory};
#[cfg(windows)]
use {gpu::GpuQuery, win::cpu_times, win::memory};

/// Whole percents, so that a change too small to see doesn't redraw anything. `None` is a
/// reading this machine doesn't give, or not yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Readings {
    pub cpu: Option<u8>,
    pub ram: Option<Memory>,
    pub gpu: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Memory {
    /// Tenths of a GiB.
    pub used: u32,
    pub total: u32,
}

impl Memory {
    pub fn percent(self) -> u8 {
        percent(f64::from(self.used), f64::from(self.total))
    }
}

/// Processor time since the start of the machine, over all cores.
#[derive(Clone, Copy, Debug)]
pub struct CpuTimes {
    pub idle: u64,
    pub all: u64,
}

/// Reads the machine; CPU and GPU load are over the time since the read before.
pub struct Sampler {
    before: Option<CpuTimes>,
    gpu: Option<GpuQuery>,
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            before: None,
            gpu: GpuQuery::open(),
        }
    }

    pub fn read(&mut self) -> Readings {
        let now = cpu_times();
        let cpu = self.before.zip(now).and_then(|(a, b)| load(a, b));
        self.before = now;
        Readings {
            cpu,
            ram: memory(),
            gpu: self.gpu.as_mut().and_then(GpuQuery::read),
        }
    }
}

fn load(before: CpuTimes, now: CpuTimes) -> Option<u8> {
    let all = now.all.checked_sub(before.all).filter(|&all| all > 0)?;
    let idle = now.idle.saturating_sub(before.idle).min(all);
    Some(percent((all - idle) as f64, all as f64))
}

fn percent(part: f64, whole: f64) -> u8 {
    if whole <= 0.0 {
        return 0;
    }
    (part / whole * 100.0).round().clamp(0.0, 100.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_is_the_busy_share_of_the_time_between() {
        let before = CpuTimes {
            idle: 100,
            all: 200,
        };
        let now = CpuTimes {
            idle: 175,
            all: 300,
        };
        assert_eq!(load(before, now), Some(25));
        assert_eq!(load(now, now), None);
        assert_eq!(load(now, before), None);
    }

    #[test]
    fn memory_is_a_share_of_the_total() {
        let memory = Memory {
            used: 80,
            total: 320,
        };
        assert_eq!(memory.percent(), 25);
        assert_eq!(Memory { used: 0, total: 0 }.percent(), 0);
    }

    #[cfg(windows)]
    #[test]
    fn this_machine_can_be_read() {
        let mut sampler = Sampler::new();
        assert_eq!(sampler.read().cpu, None);
        std::thread::sleep(std::time::Duration::from_millis(300));
        let readings = sampler.read();
        println!("{readings:?} at {}", clock());
        assert!(readings.cpu.is_some());
        assert!(
            readings
                .ram
                .is_some_and(|ram| ram.used > 0 && ram.used < ram.total)
        );
        assert!(clock().contains(|c: char| c.is_ascii_digit()));
    }
}
