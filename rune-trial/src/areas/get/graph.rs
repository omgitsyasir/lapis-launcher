//! The speed of a download over the last minutes, as a filled line.

use std::collections::VecDeque;

use rune::{Color, El, LineCap, Shape, el};

fn draw(speeds: &[f32], [width, height]: [f32; 2], tint: Color) -> Shape {
    let top = speeds.iter().copied().fold(1.0_f32, f32::max) * 1.1;
    let step = width / (speeds.len().max(2) - 1) as f32;
    let line: Vec<[f32; 2]> = speeds
        .iter()
        .enumerate()
        .map(|(i, speed)| [i as f32 * step, height - speed / top * (height - 2.0)])
        .collect();
    let mut shape = Shape::new();
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        shape = shape.fill_crisp(vec![a, b, [b[0], height], [a[0], height]], tint.alpha(0.13));
    }
    for pair in line.windows(2) {
        shape = shape.line(pair[0], pair[1], 1.6, LineCap::Round, tint);
    }
    shape
}

/// Nothing until there are two points to join.
pub fn view(speeds: Option<&VecDeque<f32>>, height: f32, tint: Color) -> Option<El> {
    let speeds: Vec<f32> = speeds?.iter().copied().collect();
    (speeds.len() > 1).then(|| {
        el().w_full()
            .h(height)
            .label("Download speed over time")
            .shape_with(move |size, _| draw(&speeds, size, tint))
    })
}
