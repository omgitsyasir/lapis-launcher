//! CPU, GPU and memory as bars. They jump to their value: springs would keep the overlay
//! drawing over the game all the time.

use rune::{Color, El, col, el, row, text};

use crate::system::Readings;
use crate::theme::*;

const TRACK: f32 = 130.0;

pub fn meters(readings: &Readings, accent: Color) -> El {
    let percent = |value: Option<u8>| value.map(|value| format!("{value}%"));
    let ram = readings.ram.map(|ram| {
        let gib = |tenths: u32| f64::from(tenths) / 10.0;
        format!("{:.1} / {:.0} GB", gib(ram.used), gib(ram.total))
    });
    let mut list =
        col()
            .w_full()
            .gap(8.0)
            .child(meter("CPU", readings.cpu, percent(readings.cpu), accent));
    // Without the counters there is nothing to say about the GPU.
    if readings.gpu.is_some() {
        list = list.child(meter("GPU", readings.gpu, percent(readings.gpu), accent));
    }
    let share = readings.ram.map(|ram| ram.percent());
    list.child(meter("RAM", share, ram, accent))
}

fn meter(name: &'static str, share: Option<u8>, value: Option<String>, accent: Color) -> El {
    let width = TRACK * f32::from(share.unwrap_or(0)) / 100.0;
    row()
        .key(name)
        .w_full()
        .center_y()
        .child(text(name).font(LABEL).color(MUTED).w(34.0))
        .child(
            el().size(TRACK, 5.0)
                .radius(2.5)
                .fill(Color::WHITE.alpha(0.10))
                .child(el().size(width, 5.0).radius(2.5).fill(accent)),
        )
        .child(el().grow(1.0))
        .child(
            text(value.unwrap_or_else(|| "–".into()))
                .font(VALUE)
                .color(TEXT),
        )
}
