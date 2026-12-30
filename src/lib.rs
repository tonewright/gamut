// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a game's materials say of a character: the colours of its shadows, which slot is skin, how an outline looks.
//!
//! A tool that reads the game's files turns each material into numbers with [`zzz::Material::of`] or
//! [`wuwa::Material::of`]. A tool that has only a mod looks them up in a [`Table`] made the same way. Both give the same
//! type and the same values, in linear light.
//!
//! With the `tables` feature, `zzz::table` and `wuwa::table` hold the characters of both games.

mod light;
mod short;
mod stated;
mod table;
pub mod wuwa;
pub mod zzz;

pub use stated::Stated;
pub use table::{Character, Fault, Game, Table, VERSION};

#[cfg(all(doctest, feature = "tables"))]
#[doc = include_str!("../README.md")]
struct Readme;
