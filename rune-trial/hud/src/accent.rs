//! The game's accent colour: given, read out of its icon, or picked from its name.

use rune::Color;

use crate::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Accent(pub [u8; 3]);

/// Lapis Blue, until the game is known.
pub const DEFAULT: Accent = Accent([0x3b, 0x82, 0xf6]);

/// The shipped launcher's accent swatches, in its order.
const SWATCHES: [[u8; 3]; 10] = [
    [0x3b, 0x82, 0xf6],
    [0x06, 0xb6, 0xd4],
    [0x8b, 0x5c, 0xf6],
    [0xc0, 0x84, 0xfc],
    [0xec, 0x48, 0x99],
    [0xef, 0x44, 0x44],
    [0xf9, 0x73, 0x16],
    [0xf5, 0x9e, 0x0b],
    [0x10, 0xb9, 0x81],
    [0x14, 0xb8, 0xa6],
];

impl Accent {
    pub fn color(self) -> Color {
        let [r, g, b] = self.0;
        theme::rgb(r, g, b)
    }

    /// `ff8800` or `#ff8800`.
    pub fn from_hex(text: &str) -> Option<Self> {
        let hex = text.strip_prefix('#').unwrap_or(text);
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let value = u32::from_str_radix(hex, 16).ok()?;
        let [_, r, g, b] = value.to_be_bytes();
        Some(Self([r, g, b]))
    }

    /// The shipped launcher's hash of the title and the low half of the game's UUID, so both
    /// show one colour. Without an id only the title counts.
    pub fn from_name(title: &str, game_id: Option<&str>) -> Self {
        let seed = game_id.and_then(low_half).unwrap_or(0);
        let mut hash = seed ^ 0x9e37_79b9_7f4a_7c15;
        for byte in title.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        let at = hash % SWATCHES.len() as u64;
        Self(SWATCHES.get(at as usize).copied().unwrap_or(DEFAULT.0))
    }

    /// The strongest hue of a picture, as the launcher trial reads it out of a cover. `None`
    /// for a grey one.
    pub fn from_rgba(rgba: &[u8]) -> Option<Self> {
        let mut bins = [(0.0_f32, [0.0_f32; 3]); 24];
        for [r, g, b, a] in rgba.as_chunks::<4>().0 {
            let c = [f32::from(*r), f32::from(*g), f32::from(*b)];
            let max = c[0].max(c[1]).max(c[2]);
            let delta = max - c[0].min(c[1]).min(c[2]);
            if delta < 24.0 || *a < 128 {
                continue;
            }
            let hue = if max == c[0] {
                ((c[1] - c[2]) / delta).rem_euclid(6.0)
            } else if max == c[1] {
                (c[2] - c[0]) / delta + 2.0
            } else {
                (c[0] - c[1]) / delta + 4.0
            };
            let weight = (delta / max).powi(2) * (max / 255.0).powi(2);
            let bin = &mut bins[(hue * 4.0) as usize % 24];
            bin.0 += weight;
            for (sum, channel) in bin.1.iter_mut().zip(c) {
                *sum += channel * weight;
            }
        }
        let (weight, sums) = bins.into_iter().max_by(|x, y| x.0.total_cmp(&y.0))?;
        if weight <= 0.0 {
            return None;
        }
        let mean = sums.map(|sum| sum / weight);
        let max = mean[0].max(mean[1]).max(mean[2]).max(1.0);
        // Lift to a readable accent without washing the hue out.
        Some(Self(mean.map(|v| (v * 235.0 / max) as u8)))
    }
}

fn low_half(id: &str) -> Option<u64> {
    let hex: String = id.chars().filter(char::is_ascii_hexdigit).collect();
    if hex.len() != 32 {
        return None;
    }
    u64::from_str_radix(hex.get(16..)?, 16).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_is_read_with_and_without_a_hash() {
        assert_eq!(Accent::from_hex("#ff8800"), Some(Accent([255, 136, 0])));
        assert_eq!(Accent::from_hex("FF8800"), Some(Accent([255, 136, 0])));
        for bad in ["", "#fff", "+f8800", "ff88001", "gg8800"] {
            assert_eq!(Accent::from_hex(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_name_always_gives_the_same_swatch() {
        let id = "6f1c2f0e-8a57-4a1c-9b55-0d8f4a2b7c11";
        let accent = Accent::from_name("Half-Life", Some(id));
        assert_eq!(accent, Accent::from_name("Half-Life", Some(id)));
        assert!(SWATCHES.contains(&accent.0));
    }

    #[test]
    fn the_strongest_hue_wins_and_grey_has_none() {
        let mut picture = [200, 30, 30, 255].repeat(20);
        picture.extend([90, 90, 90, 255].repeat(200));
        let Accent([r, g, b]) = Accent::from_rgba(&picture).unwrap();
        assert!(r > 200 && g < 60 && b < 60);
        assert_eq!(Accent::from_rgba(&[90, 90, 90, 255].repeat(50)), None);
        assert_eq!(Accent::from_rgba(&[255, 0, 0, 0].repeat(50)), None);
    }
}
