// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::fmt::{self, Write};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use toml::Value;

use crate::short;

/// The version of the tables' form that this reads and writes.
pub const VERSION: u32 = 1;

/// A game's own kind of material: [`zzz::Material`](crate::zzz::Material) or [`wuwa::Material`](crate::wuwa::Material).
pub trait Game: Serialize + DeserializeOwned + PartialEq + Sealed {
    /// The game's id, which its table states.
    const ID: &'static str;
}

pub trait Sealed {
    fn sound(&self) -> bool {
        true
    }
}

/// The materials of a game's characters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Table<M> {
    /// Each character, by its name in lower case without spaces.
    pub characters: BTreeMap<String, Character<M>>,
}

/// A character's materials, each once, and which sections of its meshes wear them.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Character<M> {
    /// For each mesh, the number of each section's material, counted from 1. It is 0 for a section that no character's
    /// material draws. A mesh is named by the index counts of its sections, such as `8364-720`.
    pub meshes: BTreeMap<String, Vec<usize>>,
    /// The materials that those numbers count.
    pub materials: Vec<M>,
}

// As the file has it, where colours are not yet in linear light.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, bound = "M: DeserializeOwned")]
struct Written<M> {
    meshes: BTreeMap<String, Vec<usize>>,
    #[serde(default = "Vec::new")]
    material: Vec<M>,
}

/// What is wrong with a table.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Fault {
    /// It is not in the form that this version has, and why.
    Malformed(String),
    /// It is of another version.
    Version(i64),
    /// It is another game's.
    Game(String),
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Malformed(why) => write!(f, "the table is malformed: {why}"),
            Fault::Version(found) => write!(f, "the table is of version {found}, and this reads version {VERSION}"),
            Fault::Game(found) => write!(f, "the table is of another game: {found}"),
        }
    }
}

impl std::error::Error for Fault {}

impl<M> Default for Table<M> {
    fn default() -> Table<M> {
        Table { characters: BTreeMap::new() }
    }
}

impl<M> Default for Character<M> {
    fn default() -> Character<M> {
        Character { meshes: BTreeMap::new(), materials: Vec::new() }
    }
}

impl<M: PartialEq> Character<M> {
    /// Adds a mesh by the material of each of its sections, if the character has none of that name. A material that the
    /// character has already is not added again.
    pub fn wear(&mut self, mesh: &str, sections: impl IntoIterator<Item = Option<M>>) {
        if self.meshes.contains_key(mesh) {
            return;
        }
        let materials = &mut self.materials;
        let mut number = |one: M| {
            materials.iter().position(|held| *held == one).unwrap_or_else(|| {
                materials.push(one);
                materials.len() - 1
            }) + 1
        };
        self.meshes.insert(mesh.to_string(), sections.into_iter().map(|one| one.map_or(0, &mut number)).collect());
    }
}

impl<M> Table<M> {
    /// Returns the material of a part: the section of a character's `mesh` that draws `count` indices from `first` on.
    pub fn material(&self, character: &str, mesh: &str, first: u32, count: u32) -> Option<&M> {
        self.characters.get(character)?.material(mesh, first, count)
    }
}

/// All the sections of a mesh whose index ranges match a character's table.
#[derive(Debug)]
pub struct Layout<'a, M> {
    character: &'a Character<M>,
    slots: &'a [usize],
}

impl<'a, M> Layout<'a, M> {
    /// Returns the material of a zero-based section, or none for an absent section or one without a material.
    pub fn material(&self, slot: usize) -> Option<&'a M> {
        self.character.number(*self.slots.get(slot)?)
    }
}

impl<M> Character<M> {
    /// Matches a whole mesh by its ordered `[first, count]` index ranges. They must be nonempty and contiguous
    /// from zero, fit in a `u32` index count and match a complete row of the table.
    pub fn layout(&self, ranges: &[[u32; 2]]) -> Option<Layout<'_, M>> {
        let mut mesh = String::new();
        let mut next = 0_u32;
        for &[first, count] in ranges {
            if first != next || count == 0 {
                return None;
            }
            next = first.checked_add(count)?;
            if first != 0 {
                mesh.push('-');
            }
            write!(mesh, "{count}").ok()?;
        }
        let slots = self.meshes.get(&mesh)?;
        if slots.is_empty() || slots.len() != ranges.len() || slots.iter().any(|&n| n > self.materials.len()) {
            return None;
        }
        Some(Layout { character: self, slots })
    }

    fn number(&self, number: usize) -> Option<&M> {
        self.materials.get(number.checked_sub(1)?)
    }

    /// Returns the material of a part: the section of `mesh` that draws `count` indices from `first` on.
    pub fn material(&self, mesh: &str, first: u32, count: u32) -> Option<&M> {
        let mut at = 0_u32;
        for (len, number) in counts(mesh).zip(self.meshes.get(mesh)?) {
            if (at, len?) == (first, count) {
                return self.number(*number);
            }
            at = at.checked_add(len?)?;
        }
        None
    }
}

fn counts(mesh: &str) -> impl Iterator<Item = Option<u32>> + '_ {
    mesh.split('-').map(|count| count.parse().ok().filter(|_| count.bytes().all(|b| b.is_ascii_digit())))
}

impl<M: Game> Table<M> {
    /// Reads a table.
    pub fn read(text: &str) -> Result<Table<M>, Fault> {
        let malformed = |why: toml::de::Error| Fault::Malformed(why.to_string());
        let mut whole: toml::Table = toml::from_str(text).map_err(malformed)?;
        match whole.remove("version") {
            Some(Value::Integer(version)) if version == i64::from(VERSION) => {}
            Some(Value::Integer(version)) => return Err(Fault::Version(version)),
            _ => return Err(Fault::Malformed("it states no version".into())),
        }
        match whole.remove("game") {
            Some(Value::String(game)) if game == M::ID => {}
            Some(Value::String(game)) => return Err(Fault::Game(game)),
            _ => return Err(Fault::Malformed("it states no game".into())),
        }
        let mut characters = whole.remove("character").unwrap_or_else(|| toml::Table::new().into());
        if let Some(other) = whole.keys().next() {
            return Err(Fault::Malformed(format!("`{other}` is unknown")));
        }
        short::lengthen(&mut characters);
        let written: BTreeMap<String, Written<M>> = characters.try_into().map_err(malformed)?;
        let characters = written.into_iter().map(|(name, one)| (name, Character { meshes: one.meshes, materials: one.material }));
        let table = Table { characters: characters.collect() };
        table.rows()?;
        Ok(table)
    }

    /// Writes the table in the form that [FORMAT] describes. The same table gives the same text. Fails if [`Table::read`]
    /// would refuse it: a character's name, for one, has only small letters and digits.
    ///
    /// [FORMAT]: https://github.com/tonewright/gamut/blob/main/docs/FORMAT.md
    pub fn text(&self) -> Result<String, Fault> {
        let mut out = format!("version = {VERSION}\ngame = {:?}\n", M::ID);
        for ((name, character), rows) in self.characters.iter().zip(self.rows()?) {
            out += &format!("\n[character.{name}.meshes]\n");
            for (mesh, sections) in &character.meshes {
                out += &format!("{mesh} = {sections:?}\n");
            }
            for row in rows {
                out += &format!("\n[[character.{name}.material]]\n");
                for (field, value) in row {
                    out += &format!("{field} = {}\n", short::field(value));
                }
            }
        }
        Ok(out)
    }

    // The fields of each character's materials, once all of the table is found sound.
    fn rows(&self) -> Result<Vec<Vec<toml::Table>>, Fault> {
        self.characters.iter().map(|(name, character)| {
            let wrong = |what: &str| Fault::Malformed(format!("{name}: {what}"));
            if name.is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) {
                return Err(wrong("a name has only small letters and digits"));
            }
            for (mesh, sections) in &character.meshes {
                let whole = counts(mesh).try_fold(0_u32, |sum, count| sum.checked_add(count?));
                if whole.is_none() || counts(mesh).count() != sections.len() {
                    return Err(wrong(&format!("the mesh {mesh} is not named by the counts of its sections")));
                }
                if sections.iter().any(|number| *number > character.materials.len()) {
                    return Err(wrong(&format!("the mesh {mesh} wears a material that is not there")));
                }
            }
            character.materials.iter().enumerate().map(|(at, material)| {
                let row = toml::Table::try_from(material).map_err(|why| wrong(&why.to_string()))?;
                let sound = material.sound() && row.values().all(short::sound);
                sound.then_some(row).ok_or_else(|| wrong(&format!("material {} has a number out of range", at + 1)))
            }).collect()
        }).collect()
    }
}
