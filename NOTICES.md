# Credits and notices

Gamut is [GPL-3.0-or-later](LICENSE), Copyright 2026 stringwright, and is built on the work of others:

| Crate | What it does here | Licence |
| :--- | :--- | :--- |
| [`serde`](https://crates.io/crates/serde), [`toml`](https://crates.io/crates/toml) | read and write the tables | MIT or Apache-2.0 |

If you distribute a program with Gamut in it, include the notices of the crates it links. List them with
`cargo tree -e normal --format "{p} {l}"`. CI checks that every licence is compatible.

## The games

*Wuthering Waves* and its characters belong to Kuro Games. *Zenless Zone Zero* and its characters belong to HoYoverse.
Characters from other works belong to the owners of those works. None of them has any part in Gamut or endorses it, and
the licence above grants no right to their games.

The tables hold numbers that were read from the games' materials, such as the colour of a shadow. They hold no picture,
model, sound, shader or code of either game.
