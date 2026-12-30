// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Wuthering Waves.

use serde::{Deserialize, Serialize};

use crate::{Game, Stated};

/// What a material says of a part.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Material {
    /// The colour of light that passes through cloth.
    pub scattering: [f32; 3],
    /// The same for skin, which lies where the light map's red says. `None` if the part has no skin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skin: Option<[f32; 3]>,
    /// How the part is outlined. `None` if it is not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outline: Option<Outline>,
}

/// A part's outline.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Outline {
    /// Its colour.
    pub colour: [f32; 3],
    /// Its width in the game's units.
    pub width: f32,
}

impl Game for Material {
    const ID: &'static str = "wuwa";
}

impl crate::table::Sealed for Material {}

/// The game's characters, as Gamut has them. Read once, at the first call.
#[cfg(feature = "tables")]
pub fn table() -> &'static crate::Table<Material> {
    static TABLE: std::sync::LazyLock<crate::Table<Material>> = std::sync::LazyLock::new(|| crate::Table::read(include_str!("../tables/wuwa.toml")).expect("a test reads it"));
    &TABLE
}

impl Material {
    /// Reads a character's material. `outline` is what the material that draws its outline states, if it has one. `None` if
    /// it is of another kind.
    pub fn of(stated: &Stated, outline: Option<&Stated>) -> Option<Material> {
        // Cloth states a skin colour too, though it draws none. An eye or an effect does not.
        let skin = stated.light("SkinSubsurfaceColor")?;
        Some(Material {
            scattering: stated.light("SubsurfaceColor")?,
            skin: stated.on("UseSkinMask_DYN").then_some(skin),
            outline: outline.and_then(|o| Some(Outline { colour: o.light("OutlineColor")?, width: o.number("OutlineClipWidth")? })),
        })
    }
}
