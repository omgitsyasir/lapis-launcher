//! Stand-ins off Windows, which this trial doesn't read yet.

use rune::{DisplayTarget, LocalTime};

use super::{CpuTimes, Memory};

pub struct GpuQuery;

impl GpuQuery {
    pub fn open() -> Option<Self> {
        None
    }

    pub fn read(&mut self) -> Option<u8> {
        None
    }
}

pub fn cpu_times() -> Option<CpuTimes> {
    None
}

pub fn memory() -> Option<Memory> {
    None
}

pub fn clock() -> String {
    let epoch = std::time::SystemTime::UNIX_EPOCH.elapsed();
    let now = LocalTime::at(epoch.map_or(0, |time| time.as_millis() as i64));
    format!("{:02}:{:02}", now.hour, now.minute)
}

pub fn game_display() -> DisplayTarget {
    DisplayTarget::UnderPointer
}
