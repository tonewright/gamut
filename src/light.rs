// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

/// Turns a colour's channel from sRGB, as a picture stores it, to linear light.
pub(crate) fn linear(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

/// Rounds a colour in linear light as a table does: to eight bits of sRGB, or to four decimals if it is brighter than white.
pub(crate) fn stored(colour: [f32; 3]) -> [f32; 3] {
    let bright = colour.map(rounded);
    // White to four decimals is white. The bytes are of the colour as it was, as rounding twice moves some by a step.
    match web(bright).and_then(|_| web(colour.map(|v| v.min(1.0)))) {
        Some(bytes) => bytes.map(decoded),
        None => bright,
    }
}

/// The eight bits of a colour in linear light, or `None` if it is brighter than white.
pub(crate) fn web(colour: [f32; 3]) -> Option<[u8; 3]> {
    colour.iter().all(|v| (0.0..=1.0).contains(v)).then(|| colour.map(encoded))
}

pub(crate) fn decoded(v: u8) -> f32 {
    rounded(linear(f32::from(v) / 255.0))
}

fn encoded(v: f32) -> u8 {
    let v = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (v * 255.0).round() as u8
}

/// Four decimals: finer than an eight-bit screen shows, and short enough to read.
pub(crate) fn rounded(v: f32) -> f32 {
    ((f64::from(v) * 1e4).round() / 1e4) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stored_colour_is_stored_as_it_is() {
        for v in 0..=u8::MAX {
            assert_eq!(web([decoded(v); 3]), Some([v; 3]));
        }
    }
}
