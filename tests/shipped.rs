// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tables that Gamut ships are whole, and written as it writes them.
#![cfg(feature = "tables")]

use std::collections::BTreeSet;

use gamut::{wuwa, zzz, Game, Table};

fn holds<M: Game>(table: &Table<M>, text: &str) {
    assert_eq!(table.text().unwrap(), text);
    for (name, character) in &table.characters {
        let worn: BTreeSet<usize> = character.meshes.values().flatten().copied().filter(|number| *number > 0).collect();
        assert_eq!(worn, (1..=character.materials.len()).collect(), "{name}'s meshes wear each of its materials and no other");
        for (at, material) in character.materials.iter().enumerate() {
            assert!(!character.materials[..at].contains(material), "{name} has material {} twice", at + 1);
        }
    }
}

#[test]
fn the_shipped_tables_are_whole() {
    holds(zzz::table(), include_str!("../tables/zzz.toml"));
    holds(wuwa::table(), include_str!("../tables/wuwa.toml"));
}
