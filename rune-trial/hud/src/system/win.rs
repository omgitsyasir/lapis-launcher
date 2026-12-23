//! The Win32 calls behind the clock, CPU, memory and the game's monitor.

use std::ptr::null;

use rune::{DisplayTarget, NativeDisplayId};
use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::Globalization::{GetTimeFormatEx, TIME_NOSECONDS};
use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTOPRIMARY, MonitorFromWindow};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::GetSystemTimes;
use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

use super::{CpuTimes, Memory};

pub fn cpu_times() -> Option<CpuTimes> {
    let [mut idle, mut kernel, mut user] = [FILETIME::default(); 3];
    // SAFETY: the three pointers are to live, writable FILETIMEs.
    let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
    let ticks = |t: FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
    // Kernel time includes the idle time.
    (ok != 0).then(|| CpuTimes {
        idle: ticks(idle),
        all: ticks(kernel) + ticks(user),
    })
}

pub fn memory() -> Option<Memory> {
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: `status` is live and writable, and `dwLength` says its size.
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    let tenths = |bytes: u64| (bytes * 10 / (1 << 30)) as u32;
    (ok != 0).then(|| Memory {
        used: tenths(status.ullTotalPhys.saturating_sub(status.ullAvailPhys)),
        total: tenths(status.ullTotalPhys),
    })
}

/// The time of day in the user's own format, 12 or 24 hours, without seconds.
pub fn clock() -> String {
    let mut text = [0_u16; 64];
    // SAFETY: a null locale, time and format mean the user's locale, now and its format; the
    // buffer is live and its length is given.
    let written = unsafe {
        GetTimeFormatEx(
            null(),
            TIME_NOSECONDS,
            null(),
            null(),
            text.as_mut_ptr(),
            text.len() as i32,
        )
    };
    // The count includes the closing zero.
    let length = usize::try_from(written).unwrap_or(0).saturating_sub(1);
    String::from_utf16_lossy(text.get(..length).unwrap_or_default())
}

/// The monitor of the window in front, which is the game's while it is played.
pub fn game_display() -> DisplayTarget {
    // SAFETY: neither call takes a pointer to our memory, and a null window is allowed: it
    // gives the primary monitor.
    let monitor = unsafe { MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY) };
    DisplayTarget::Native(NativeDisplayId::Windows(monitor as isize))
}
