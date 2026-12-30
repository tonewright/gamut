<h1 align="center">Gamut</h1>

<p align="center">The material numbers of game characters, for a renderer that has only their textures.</p>

<p align="center">
  <a href="https://github.com/tonewright/gamut/actions/workflows/check.yml"><img src="https://github.com/tonewright/gamut/actions/workflows/check.yml/badge.svg?branch=main&amp;event=push" alt="Check Gamut"></a>
  <img src="https://img.shields.io/badge/Rust-1.89%2B-d9c08a?labelColor=161920" alt="Rust 1.89 or later">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0--or--later-d9c08a?labelColor=161920" alt="Licence: GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#look-a-material-up">Look up</a> ·
  <a href="#read-a-material-from-the-game">Read</a> ·
  <a href="#what-the-tables-hold">Tables</a> ·
  <a href="docs/FORMAT.md">Format</a> ·
  <a href="docs/DESIGN.md">Design</a>
</p>

A game's material says more than its textures do: the colour of a shadow on skin, how wide a highlight is, what colour an
outline takes. A mod or an exported model leaves those numbers behind, so a viewer has to guess them. Gamut has them for
the characters of *Wuthering Waves* and *Zenless Zone Zero*.

- **No game needed.** The tables of both games are 199 kB of text, built into the crate if you ask for them.
- **Ready to draw.** Colours are linear RGB, and the rest are plain numbers. They suit
  [Chroma](https://github.com/tonewright/chroma), which draws both games, or a renderer of your own.
- **One rule for each game.** A program that can read the game's files turns a live material into the same type.
- **Numbers only.** The tables hold no texture, mesh, shader or file name of a game.

## Install

```toml
[dependencies]
gamut = { git = "https://github.com/tonewright/gamut", tag = "v0.1.0", features = ["tables"] }
```

Leave out `tables` if you read materials from the game yourself. Before 1.0 the interface may change in any minor version,
and the [changelog](CHANGELOG.md) says how. Gamut is not on crates.io. It needs Rust 1.89 or later.

## Look a material up

You need the character, the mesh and the part of it that you draw:

```rust
let table = gamut::zzz::table();
let material = table.material("lighter", "8364-720", 0, 8364).expect("the face of Lighter");
assert_eq!(material.shadow[0], [0.7454, 0.6038, 0.6038]);
```

A character is its name in lower case without spaces, such as `astrayao`. A second body has a name of its own, such as
`rovermale`. Sunna goes by the Japanese name, `chinatsu`. `table.names()` gives them all. A mesh is named by how many
indices each of its sections draws, so `8364-720` has two sections. The last two arguments are the part's first index
and its number of indices. A mod usually states both for the part it replaces.

If you know the part but not the mesh, ask `table.character("lighter")` and try each name in its `meshes`. In *Wuthering
Waves* a few meshes share a part's numbers, so check there that only one material fits.

A character is read when you first ask for it, in about a millisecond in a release build. The first call also finds where
each character starts, which stays quick in a much larger table. A lookup gives `None` for what the table does not have,
and Chroma then uses its own defaults.

### Hand it to Chroma

With Chroma 0.2.0 or later, serialize a material as JSON and pass it on in the page:

```ts
import { WUWA, ZZZ } from "@tonewright/chroma";

// Zenless Zone Zero: a material is Chroma's `Slots`.
const jacket = ZZZ.wornBy({ kind: "Body", slots: material }, sheets);

// Wuthering Waves, for a body without a region map. Without `skin`, all of the part is cloth.
// With it, the light map says where the skin is.
const { scattering, skin } = material;
const response = { scattering, skinScattering: skin ?? scattering, least: 0, source: skin ? "mask" : 0 } as const;
const dress = WUWA.wornBy({ kind: "Body", response }, sheets);
```

An outline of *Wuthering Waves* has its width in the game's units, so scale it to your own.

## Read a material from the game

If your program opens the game's files, for example with [Urtext](https://github.com/tonewright/urtext), you need no table.
Collect a material's numbers and colours by the game's own names, and let Gamut turn them:

```rust
use gamut::{zzz, Stated};

let mut stated = Stated::default();
stated.numbers.insert("_SkinMatId".into(), 0.0);
stated.colours.insert("_ShadowColor".into(), [0.88, 0.8, 0.8, 1.0]);
stated.colours.insert("_ShallowColor".into(), [0.92, 0.88, 0.88, 1.0]);

let material = zzz::Material::of(&stated).expect("a character's material");
assert_eq!(material.skin, Some(0));
```

Fill in what a material inherits from its parents first. `of` gives `None` for a material of another kind, such as an
effect.

## What the tables hold

| Game | Version | Characters | Materials | A material says |
| :--- | :--- | ---: | ---: | :--- |
| Zenless Zone Zero | 3.4 | 66 | 546 | for each of its five slots (areas of the texture, such as skin or metal): shadow, highlight, rim and outline colours, their widths, glow, and which slot is skin |
| Wuthering Waves | 4.0 | 60 | 382 | the colours of light inside cloth and skin, where the skin is, and the outline |

**What is missing**

- Zenless Zone Zero's painted reflections (matcaps). They are pictures of the game, and a glow that shares their mask is
  left out with them.
- Hair shadows, and Wuthering Waves' eyes, which no field here describes.
- Wuthering Waves' region maps. Its newer bodies need them, so these numbers alone do not describe such a body.
- A character that is in the game's files but cannot be played yet.
- A mesh that neither version has any more. A mod made for an older version can replace one.

For Zenless Zone Zero, materials worn only in menus are left out. [Checked](docs/DESIGN.md#checked) says what they were
compared with.

## Project

[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Credits](NOTICES.md)

Licensed under [GPL-3.0-or-later](LICENSE). A program you distribute with Gamut in it must be under the GPL too. The games
belong to their owners, who have no part in Gamut.
