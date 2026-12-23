//! Procedural placeholder artwork, so the trial needs no network or bundled game art.

use rune::Pixels;

/// A two-tone gradient with soft light discs, seeded by the title.
pub fn generate(title: &str, width: u32, height: u32) -> Pixels {
    let seed = title.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    // Scramble so that short titles still spread over the whole colour wheel.
    let seed = (seed ^ (seed >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let seed = seed ^ (seed >> 32);
    let unit = |n: u32| ((seed >> (n * 8)) & 0xff) as f32 / 255.0;
    let top = hue(unit(0), 0.55);
    let bottom = hue(unit(0) + 0.18 + unit(1) * 0.2, 0.16);
    let discs = [
        (
            unit(2),
            unit(3) * 0.6,
            0.25 + unit(4) * 0.35,
            hue(unit(0) + 0.5, 0.9),
        ),
        (
            unit(5),
            0.4 + unit(6) * 0.5,
            0.2 + unit(7) * 0.3,
            hue(unit(1), 0.75),
        ),
    ];
    let aspect = height as f32 / width as f32;
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        let fy = y as f32 / height as f32;
        for x in 0..width {
            let fx = x as f32 / width as f32;
            let mut c = mix(top, bottom, (fy * 0.8 + fx * 0.2).clamp(0.0, 1.0));
            for (cx, cy, r, tint) in discs {
                let d = ((fx - cx).powi(2) + ((fy - cy) * aspect).powi(2)).sqrt() / r;
                c = mix(c, tint, (1.0 - d).clamp(0.0, 1.0).powi(2) * 0.7);
            }
            rgba.extend(c.map(|v| (v * 255.0) as u8));
            rgba.push(255);
        }
    }
    Pixels::from_rgba(width, height, rgba)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

fn hue(h: f32, value: f32) -> [f32; 3] {
    [0.0, 2.0 / 3.0, 1.0 / 3.0].map(|offset| {
        let k = ((h + offset).fract() * 6.0 - 3.0).abs() - 1.0;
        value * (0.25 + 0.75 * k.clamp(0.0, 1.0))
    })
}
