// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

use crate::{Character, Game, Table, VERSION};

const HEAD: &str = "\n[character.";
const TAIL: &str = ".meshes]\n";

/// A table that Gamut ships. The first call finds where each character starts, and a character is read when it is first
/// asked for.
pub struct Shipped<M> {
    characters: BTreeMap<&'static str, Entry<M>>,
}

struct Entry<M> {
    text: &'static str,
    read: OnceLock<Character<M>>,
}

impl<M> fmt::Debug for Shipped<M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.names()).finish()
    }
}

impl<M> Shipped<M> {
    // A character's text goes from its meshes to those of the next, as `Table::text` writes it.
    pub(crate) fn of(table: &'static str) -> Shipped<M> {
        let entries = table.split(HEAD).skip(1).map(|text| (text.split_once(TAIL).expect("a test finds each").0, Entry { text, read: OnceLock::new() }));
        Shipped { characters: entries.collect() }
    }

    /// The name of each character, in order.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.characters.keys().copied()
    }
}

impl<M: Game> Shipped<M> {
    /// Returns a character, by its name in lower case without spaces.
    pub fn character(&self, name: &str) -> Option<&Character<M>> {
        let Entry { text, read } = self.characters.get(name)?;
        Some(read.get_or_init(|| {
            let alone = Table::read(&format!("version = {VERSION}\ngame = {:?}{HEAD}{text}", M::ID)).expect("a test reads each");
            alone.characters.into_values().next().expect("the text is of one")
        }))
    }

    /// Returns the material of a part, as [`Table::material`] does.
    pub fn material(&self, character: &str, mesh: &str, first: u32, count: u32) -> Option<&M> {
        self.character(character)?.material(mesh, first, count)
    }
}
