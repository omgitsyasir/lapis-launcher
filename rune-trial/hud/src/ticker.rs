//! Once a second: the clock, the playtime and, while they are on screen, the readings.

use std::io;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use rune::OverlayHandle;

use crate::control::Flags;
use crate::hud::Hud;
use crate::system::{self, Sampler};

const EVERY: Duration = Duration::from_secs(1);
/// The readings are taken on every second tick.
const READ_EVERY: u32 = 2;

pub fn spawn(overlay: OverlayHandle<Hud>, flags: Arc<Flags>) -> io::Result<()> {
    let run = move || {
        // Opened when first needed and dropped when not: a load over the time in between
        // would say nothing about now.
        let mut sampler: Option<Sampler> = None;
        let mut ticks = 0_u32;
        loop {
            std::thread::sleep(EVERY);
            ticks = ticks.wrapping_add(1);
            if !flags.visible.load(Ordering::Relaxed) {
                sampler = None;
                continue;
            }
            let readings = if !flags.expanded.load(Ordering::Relaxed) {
                sampler = None;
                None
            } else if let Some(sampler) = &mut sampler {
                ticks.is_multiple_of(READ_EVERY).then(|| sampler.read())
            } else {
                Some(sampler.insert(Sampler::new()).read())
            };
            let clock = system::clock();
            overlay.update_if(move |hud, _| hud.tick(Instant::now(), clock, readings));
        }
    };
    std::thread::Builder::new()
        .name("hud-ticker".into())
        .spawn(run)
        .map(drop)
}
