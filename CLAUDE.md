# Working in Gamut

The rules of this repository, for people and agents alike. [CONTRIBUTING](CONTRIBUTING.md) has the commands to run and the
commit format.

Before you change something:

1. Look at the working tree, and leave other people's changes alone.
2. Read [DESIGN](docs/DESIGN.md). It says whether a change belongs in Gamut at all, and why it is as it is.
3. Find the code that already does what you need, and its tests.

## Layout

| Folder | Holds |
| :--- | :--- |
| `src` | `zzz` and `wuwa`, a game's material and the rule that reads it; `table`, a table and its lookup; `shipped`, one that Gamut ships, read by character; `short`, how a value is written |
| `tables` | the tables, which a program writes |
| `tools/checks` | the rules below that a machine can check, a crate of its own |

## Rules

**Numbers**

- **A table is made, not tuned.** Correct the rule, and a maintainer makes the table again. Never change a number because a
  picture looks better: that belongs in the renderer.
- **Nothing of a game's but numbers.** No picture, mesh, shader, key, hash or name of a file, and nothing of how a game packs
  them. The rule that reads a material has the words for its numbers.
- **A field is one that a renderer uses**, under the renderer's name, in linear light.
- **No character before its release.** A game's files can have one that is not playable yet, and a table leaves it out.
- **Say what is not known.** A material that the rule cannot read gives `None`, never a guess.

**Code**

- **One implementation of each thing.** Find the existing one first. A replacement deletes the old one.
- **A game's facts are in its own module.** The table and its form name no game.
- **The library has no side effects.** It opens no file, writes nothing and logs nothing.
- **Small files.** At most 500 lines of code, tests included. No `util`, `common`, `helpers` or `misc`.
- **Few dependencies**, as every program that uses Gamut builds them. A commit that adds one says what it saves.
- **Comments document the public API**: what an item does and when it fails, never its signature again. Private code and
  tests have one only for what the code cannot show.
- **Never run `cargo fmt`.** The code is formatted by hand.

**Tests**

- **One test for each claim**, named as the claim. Extend the test that covers the subject before you add another.
- **A fixed bug leaves a test** that failed before the fix.
- **No test measures time or needs a game.**

**Docs**

- **Each fact is in one place**, and other docs link to it. A reader who has not seen the code must understand it. Use
  plain, short sentences in the present tense.
- A doc in `docs/` opens with `**Status:**` (built, partly built, design, superseded or record), a date and what it covers,
  under 300 characters. It has at most 200 lines and a row in [DECISIONS](DECISIONS.md).
- A change to the form of a table updates [FORMAT](docs/FORMAT.md) in the same commit.

`cargo test --manifest-path tools/checks/Cargo.toml` tests the layout, the sizes, the licence headers and the docs, with
[Metronome](https://github.com/tonewright/metronome). What is over a limit today is listed in `tools/checks/over.txt`, and
that list only shrinks.

## Working

- Finish one feature or one fix at a time, with its tests and docs.
- Somebody who did not write a large change reviews it. The commit names only the reviews that took place.
