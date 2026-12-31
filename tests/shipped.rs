// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tables that Gamut ships are whole, and written as it writes them.
#![cfg(feature = "tables")]

use std::collections::BTreeSet;

use gamut::{wuwa, zzz, Game, Shipped, Table};

fn holds<M: Game + std::fmt::Debug>(shipped: &Shipped<M>, text: &str) {
    let table = Table::<M>::read(text).unwrap();
    assert_eq!(table.text().unwrap(), text);
    assert!(shipped.names().eq(table.characters.keys()), "{shipped:?}");
    for (name, character) in &table.characters {
        assert_eq!(shipped.character(name), Some(character), "{name} read alone is as the whole table has it");
        for mesh in character.meshes.keys() {
            let mut first = 0;
            let mut ranges = Vec::new();
            for count in mesh.split('-').map(|s| s.parse::<u32>().unwrap()) {
                ranges.push([first, count]);
                first += count;
            }
            let layout = character.layout(&ranges).unwrap_or_else(|| panic!("{name} {mesh}"));
            for (slot, &[first, count]) in ranges.iter().enumerate() {
                assert_eq!(layout.material(slot), character.material(mesh, first, count));
            }
            assert!(layout.material(ranges.len()).is_none());
        }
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
