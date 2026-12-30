// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Zenless Zone Zero.

use std::ops::Deref;

use serde::{Deserialize, Serialize};

use crate::light::rounded;
use crate::{Game, Stated};

/// How many slots a material has. The red of the light map says which one a point is in.
pub const SLOTS: usize = 5;
const SUFFIXES: [&str; SLOTS] = ["", "2", "3", "4", "5"];

/// A value for each slot, used as an array. Read from fewer, the last is repeated.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Vec<T>", bound(deserialize = "T: Copy + Deserialize<'de>"))]
pub struct Each<T>([T; SLOTS]);

impl<T> Deref for Each<T> {
    type Target = [T; SLOTS];

    fn deref(&self) -> &[T; SLOTS] {
        &self.0
    }
}

impl<T: Copy> TryFrom<Vec<T>> for Each<T> {
    type Error = &'static str;

    fn try_from(given: Vec<T>) -> Result<Each<T>, Self::Error> {
        match given.last() {
            Some(last) if given.len() <= SLOTS => Ok(Each(std::array::from_fn(|at| *given.get(at).unwrap_or(last)))),
            _ => Err("a list has from one to five slots"),
        }
    }
}

/// What a material says of its slots, as Chroma's `Slots` takes it. A field that equals Chroma's default is left out. So are
/// `line` and `rim` if the game states none, and Chroma then draws a colour of its own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Material {
    /// The slot that is skin, from 0. `None` if the material names none, which JSON says as `null` and a table by leaving it
    /// out. A face names none, and its first slot is skin.
    pub skin: Option<u8>,
    /// Multiplies the base colour in deep shade.
    pub shadow: Each<[f32; 3]>,
    /// Multiplies it between shade and light.
    pub shallow: Each<[f32; 3]>,
    /// Colour of the outline. Can be brighter than white. `None` if the material states none, as an eye's does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<Each<[f32; 3]>>,
    /// Colour of the light round the silhouette. Can be brighter than white. `None` if the material states none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rim: Option<Each<[f32; 3]>>,
    /// Width of the steps between bands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub softness: Option<Each<f32>>,
    /// Colour of the highlight. Can be brighter than white.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub specular: Option<Each<[f32; 3]>>,
    /// How far a highlight spreads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<Each<f32>>,
    /// Size of a stepped highlight, in hundredths of the game's unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<Each<f32>>,
    /// The soft edge of a highlight that the light map shapes. Zero for a stepped one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shaped: Option<Each<f32>>,
    /// Light given off. Can be brighter than white.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emission: Option<Each<[f32; 3]>>,
    /// Multiplies the metal of the light map.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metallic: Option<f32>,
    /// Multiplies the smoothness of the material map.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smoothness: Option<f32>,
    /// Strength of every highlight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shine: Option<f32>,
}

impl Game for Material {
    const ID: &'static str = "zzz";
}

impl crate::table::Sealed for Material {
    fn sound(&self) -> bool {
        self.skin.is_none_or(|slot| usize::from(slot) < SLOTS)
    }
}

/// The game's characters, as Gamut has them. Read once, at the first call.
#[cfg(feature = "tables")]
pub fn table() -> &'static crate::Table<Material> {
    static TABLE: std::sync::LazyLock<crate::Table<Material>> = std::sync::LazyLock::new(|| crate::Table::read(include_str!("../tables/zzz.toml")).expect("a test reads it"));
    &TABLE
}

impl Material {
    /// Reads a character's material. `None` if it is of another kind, such as an effect.
    pub fn of(stated: &Stated) -> Option<Material> {
        let slots = SUFFIXES.iter().take_while(|s| stated.colours.contains_key(&format!("_ShadowColor{s}"))).count();
        if slots == 0 {
            return None;
        }
        let names = |name: &str| SUFFIXES[..slots].iter().map(|s| format!("{name}{s}")).collect::<Vec<_>>();
        let shades = |name: &str| each(names(name).iter().map(|n| stated.picked(n)));
        let raw = |name: &str| each(names(name).iter().map(|n| stated.light(n)));
        let numbers = |name: &str| each(names(name).iter().map(|n| stated.number(n)));

        // Chroma takes hundredths, so that the game's usual size is one.
        let size = numbers("_ToonSpecular").map(|toon| both(toon, numbers("_ModelSize").unwrap_or(Each([1.0; SLOTS])), |toon, model| rounded(toon * model * 100.0)))
            .filter(|size| size.iter().all(|v| v.is_finite()));
        let shaped = numbers("_HighlightShape").zip(numbers("_ShapeSoftness"));
        let shaped = shaped.map(|(on, soft)| both(on, soft, |on, soft| if on > 0.5 { soft } else { 0.0 }));
        // The reflections share the glow's mask, and a table has no pictures of them. Without them the glow would cover both.
        let glows = stated.on("_Emission") && !(stated.on("_MatCap") && stated.on("_UseMatCapMask"));
        Some(Material {
            skin: stated.number("_SkinMatId").filter(|id| (0.0..slots as f32).contains(id)).map(|id| id as u8),
            shadow: shades("_ShadowColor")?,
            shallow: shades("_ShallowColor")?,
            line: shades("_OutlineColor"),
            rim: shades("_RimGlowLightColor"),
            softness: unless(numbers("_AlbedoSmoothness"), 0.05),
            specular: unless(raw("_SpecularColor"), [1.0; 3]),
            range: unless(numbers("_SpecularRange"), 1.0),
            size: unless(size, 1.0),
            shaped: unless(shaped, 0.0),
            emission: if glows { unless(raw("_EmissionColor"), [0.0; 3]) } else { None },
            metallic: stated.number("_Metallic").filter(|v| *v != 1.0),
            smoothness: stated.number("_Glossiness").filter(|v| *v != 1.0),
            shine: stated.number("_SpecIntensity").filter(|v| *v != 0.1),
        })
    }
}

fn each<T: Copy>(given: impl Iterator<Item = Option<T>>) -> Option<Each<T>> {
    given.collect::<Option<Vec<T>>>()?.try_into().ok()
}

fn both<T: Copy>(Each(a): Each<T>, Each(b): Each<T>, join: impl Fn(T, T) -> T) -> Each<T> {
    Each(std::array::from_fn(|slot| join(a[slot], b[slot])))
}

// Leaves out what Chroma takes for a missing field.
fn unless<T: PartialEq + Copy>(given: Option<Each<T>>, neutral: T) -> Option<Each<T>> {
    given.filter(|each| *each != Each([neutral; SLOTS]))
}
