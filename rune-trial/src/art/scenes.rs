//! Original layered landscapes, one kind per game, painted per pixel.

type Rgb = [f32; 3];

#[derive(Clone, Copy)]
enum Kind {
    Peaks,
    Caverns,
    Meadow,
    City,
    Sea,
    Space,
}

pub struct Scene {
    kind: Kind,
    sky: Rgb,
    horizon: Rgb,
    glow: Rgb,
    ground: Rgb,
    seed: f32,
}

const fn c(hex: u32) -> Rgb {
    [
        (hex >> 16 & 255) as f32,
        (hex >> 8 & 255) as f32,
        (hex & 255) as f32,
    ]
}

impl Scene {
    pub fn for_title(title: &str) -> Scene {
        use Kind::*;
        let (kind, sky, horizon, glow, ground) = match title {
            "Celeste" => (Peaks, 0x1b1150, 0xff5d8f, 0xffd9a8, 0x2a1450),
            "Hollow Knight" => (Caverns, 0x030a1f, 0x1f6fb2, 0x9be8ff, 0x02060f),
            "Terraria" => (Meadow, 0x1479d6, 0x9ef0c4, 0xfff27a, 0x0f5c3a),
            "Stardew Valley" => (Meadow, 0x6a2fb5, 0xffa24c, 0xffe08a, 0x1f4d2b),
            "Cave Story+" => (Caverns, 0x14031f, 0xc0246b, 0xff8fb0, 0x0c0212),
            "Neon Orchard" => (City, 0x12043a, 0xff2bd1, 0x2bf5ff, 0x0a0220),
            "Ember Tide" => (Sea, 0x3a0a12, 0xff6a2b, 0xffd166, 0x2a0710),
            "Glasswing" => (Peaks, 0x04332f, 0x3dd9b4, 0xe8fff6, 0x032420),
            "Orbit Keepers" => (Space, 0x05041a, 0x4b2bbd, 0x6ee7ff, 0x0a0730),
            "Saltwind" => (Sea, 0x0a2a5e, 0x35c3e8, 0xfff1c9, 0x04203f),
            "Midnight Courier" => (City, 0x05102e, 0x3a6bff, 0xffc247, 0x020716),
            _ => (Space, 0x12061f, 0xb5338a, 0xffd36e, 0x1a0a2e),
        };
        let seed = title
            .bytes()
            .fold(7_u32, |h, b| h.wrapping_mul(31) ^ u32::from(b));
        Scene {
            kind,
            sky: c(sky),
            horizon: c(horizon),
            glow: c(glow),
            ground: c(ground),
            seed: (seed % 997) as f32,
        }
    }

    pub fn paint(&self, width: u32, height: u32) -> Vec<u8> {
        let aspect = width as f32 / height as f32;
        let mut out = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            let v = y as f32 / height as f32;
            for x in 0..width {
                // `u` is in heights, so shapes keep their form on covers and heroes alike.
                let u = x as f32 / width as f32 * aspect;
                let mut px = self.sample(u, v, aspect);
                let grain = hash(x as f32, y as f32 + self.seed) * 5.0 - 2.5;
                px = px.map(|p| (p + grain).clamp(0.0, 255.0));
                out.extend(px.map(|p| p as u8));
                out.push(255);
            }
        }
        out
    }

    fn sample(&self, u: f32, v: f32, aspect: f32) -> Rgb {
        let mut px = mix(self.sky, self.horizon, smooth(0.0, 0.85, v));
        // Wide heroes are cropped top and bottom, so their sun sits lower.
        let (sx, sy) = (aspect * 0.68, if aspect > 1.0 { 0.36 } else { 0.27 });
        let d = (u - sx).hypot(v - sy);
        // Halo, then the sun, moon or planet itself.
        px = mix(px, self.glow, (1.0 - d / 0.55).max(0.0).powi(3) * 0.8);
        px = mix(px, self.glow, smooth(0.125, 0.12, d));
        if matches!(self.kind, Kind::Space | Kind::City | Kind::Caverns) {
            let (gx, gy) = (u * 46.0, v * 46.0);
            let cell = [gx.floor(), gy.floor()];
            if hash(cell[0] + self.seed, cell[1]) > 0.955 {
                let centre = (
                    0.2 + 0.6 * hash(cell[1], cell[0]),
                    0.2 + 0.6 * hash(cell[0], self.seed),
                );
                let r = (gx.fract() - centre.0).hypot(gy.fract() - centre.1);
                px = mix(px, c(0xffffff), smooth(0.13, 0.03, r) * (1.0 - v));
            }
        }
        match self.kind {
            Kind::Peaks | Kind::Meadow => {
                let sharp = matches!(self.kind, Kind::Peaks);
                for layer in 0..4 {
                    let l = layer as f32;
                    let x = u * (2.2 + l * 0.8) + self.seed + l * 13.0;
                    let n = if sharp { crags(x) } else { fbm(x * 0.7, 2) };
                    let ridge = 0.54 + l * 0.12 - n * if sharp { 0.36 - l * 0.05 } else { 0.18 };
                    let cover = smooth(-0.003, 0.003, v - ridge);
                    if cover > 0.0 {
                        let tone = mix(self.horizon, self.ground, 0.35 + l * 0.22);
                        let rim = (1.0 - (v - ridge) * 14.0).clamp(0.0, 1.0) * 0.3;
                        px = mix(px, mix(tone, self.glow, rim), cover);
                    }
                }
            }
            Kind::Caverns => {
                for layer in 0..3 {
                    let l = layer as f32;
                    let n = fbm(u * (4.0 + l) + self.seed + l * 29.0, 3);
                    let roof = 0.04 + l * 0.02 + n.powi(3) * (0.55 - l * 0.12);
                    let floor =
                        1.0 - 0.06 - fbm(u * 3.0 + l * 5.0 + self.seed, 4) * (0.34 - l * 0.08);
                    if v < roof || v > floor {
                        px = mix(self.horizon, self.ground, 0.55 + l * 0.22);
                    }
                }
            }
            Kind::City => {
                for layer in 0..3 {
                    let l = layer as f32;
                    let column = ((u + l * 0.37) * (11.0 - l * 2.0)).floor();
                    let top = 0.42 + l * 0.14 + hash(column, self.seed + l) * 0.22;
                    if v > top {
                        px = mix(self.horizon, self.ground, 0.55 + l * 0.2);
                        let (wx, wy) = ((u + l * 0.37) * 70.0, v * 55.0);
                        let lit = hash(wx.floor() + l * 7.0, wy.floor() + self.seed) > 0.8;
                        if lit && wx.fract() > 0.45 && wy.fract() > 0.55 {
                            px = mix(px, if l > 0.5 { self.glow } else { self.horizon }, 0.85);
                        }
                    }
                }
            }
            Kind::Sea => {
                for layer in 0..6 {
                    let l = layer as f32;
                    let swell = (u * (9.0 - l) + self.seed + l * 2.1).sin() * 0.012
                        + (u * 23.0 + l * 5.0).sin() * 0.004;
                    let line = 0.60 + l * 0.075 + swell;
                    if v > line {
                        px = mix(self.horizon, self.ground, 0.25 + l * 0.15);
                        let shimmer = (1.0 - (u - sx).abs() / (0.08 + l * 0.04)).max(0.0);
                        px = mix(px, self.glow, shimmer * (1.0 - (v - line) * 18.0).max(0.0));
                    }
                }
            }
            Kind::Space => {
                let tilt = (v - sy) + (u - sx) * 0.34;
                let ring = (u - sx).hypot(tilt * 3.6);
                if (0.19..0.30).contains(&ring) && (tilt > 0.0 || d > 0.125) {
                    px = mix(px, self.glow, 0.45 + 0.4 * (ring * 190.0).sin().abs());
                }
                let n = fbm(u * 2.0 + v * 3.0 + self.seed, 5);
                px = mix(px, self.horizon, smooth(0.45, 0.9, n) * 0.55);
                let ridge = 0.86 - fbm(u * 2.4 + self.seed, 4) * 0.2;
                if v > ridge {
                    px = mix(
                        self.ground,
                        self.horizon,
                        (1.0 - (v - ridge) * 9.0).max(0.0) * 0.6,
                    );
                }
            }
        }
        px
    }
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(x: f32, y: f32) -> f32 {
    let h = (x as i32 as u32)
        .wrapping_mul(0x8da6_b343)
        .wrapping_add((y as i32 as u32).wrapping_mul(0xd816_3841));
    let h = (h ^ (h >> 13)).wrapping_mul(0x5bd1_e995);
    ((h ^ (h >> 15)) % 4096) as f32 / 4096.0
}

/// Straight-sided peaks: linear noise keeps the corners that smooth noise rounds off.
fn crags(x: f32) -> f32 {
    [(1.0, 0.72), (3.1, 0.22), (8.0, 0.06)]
        .into_iter()
        .map(|(freq, amp)| {
            let p = x * freq;
            let (i, f) = (p.floor(), p - p.floor());
            let a = hash(i, freq);
            (a + (hash(i + 1.0, freq) - a) * f) * amp
        })
        .sum()
}

fn fbm(x: f32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut freq) = (0.0, 0.5, 1.0);
    for octave in 0..octaves {
        let p = x * freq;
        let (i, f) = (p.floor(), p - p.floor());
        let a = hash(i, octave as f32);
        let b = hash(i + 1.0, octave as f32);
        sum += (a + (b - a) * f * f * (3.0 - 2.0 * f)) * amp;
        amp *= 0.5;
        freq *= 2.1;
    }
    sum
}
