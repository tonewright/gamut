// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a game's materials say of a character: the colours of its shadows, which slot is skin, how an outline looks.
//!
//! A tool that reads the game's files turns each material into numbers with [`zzz::Material::of`] or
//! [`wuwa::Material::of`]. A tool that has only a mod looks them up in a table made the same way. Both give the same
//! type and the same values, in linear light.
//!
//! With the `tables` feature, `zzz::table` and `wuwa::table` give the tables of both games. A [`Table`] is one
//! of your own.

mod light;
#[cfg(feature = "tables")]
mod shipped;
mod short;
mod stated;
mod table;
pub mod wuwa;
pub mod zzz;

#[cfg(feature = "tables")]
pub use shipped::Shipped;
pub use stated::Stated;
pub use table::{Character, Fault, Game, Layout, Table, VERSION};

#[cfg(all(doctest, feature = "tables"))]
#[doc = include_str!("../README.md")]
struct Readme;
