// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use crate::light::{linear, rounded, stored};

/// The numbers and colours of a material by the game's own names, with those it inherits filled in.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Stated {
    /// Single numbers. A switch is 0 or 1.
    pub numbers: BTreeMap<String, f32>,
    /// Colours as the game stores them, with alpha last.
    pub colours: BTreeMap<String, [f32; 4]>,
}

impl Stated {
    pub(crate) fn number(&self, name: &str) -> Option<f32> {
        self.numbers.get(name).copied().filter(|v| v.is_finite() && *v >= 0.0).map(rounded)
    }

    pub(crate) fn on(&self, name: &str) -> bool {
        self.number(name).is_some_and(|v| v > 0.5)
    }

    /// A colour that the game stores in linear light.
    pub(crate) fn light(&self, name: &str) -> Option<[f32; 3]> {
        self.colour(name, |v| v)
    }

    /// A colour that the game stores as sRGB.
    pub(crate) fn picked(&self, name: &str) -> Option<[f32; 3]> {
        self.colour(name, linear)
    }

    fn colour(&self, name: &str, turn: fn(f32) -> f32) -> Option<[f32; 3]> {
        let [r, g, b, _] = *self.colours.get(name)?;
        let colour = [r, g, b].iter().all(|v| v.is_finite()).then(|| [r, g, b].map(|v| turn(v.max(0.0))))?;
        colour.iter().all(|v| v.is_finite()).then(|| stored(colour))
    }
}
