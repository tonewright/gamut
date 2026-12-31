# Changelog

What changed for a program that uses Gamut, newest first.

## Unreleased

- Match a whole mesh with `Character::layout` and look up its materials by zero-based section.

## 0.2.0

- **A lookup reads only the character it asks for.** The first of *Zenless Zone Zero* takes about 1 ms instead of 28, and
  about 3 ms in a table ten times as large.
- **Changed:** `table()` returns a `Shipped`, no longer a `Table`. `material` is as before. For `characters.get(name)` call
  `character(name)`, and for the characters `names()`.
  A program that needs a whole `Table` reads one with `Table::read`.
- **Look up** a part of a character you already have, with `Character::material`.

## 0.1.0

The first release.

- **Look up** a character's material by its mesh and part, in tables of *Zenless Zone Zero* 3.4 and *Wuthering Waves* 4.0.
- **Turn** a material read from either game into the same type.
- **Read and write** tables of your own, in [one form](https://github.com/tonewright/gamut/blob/v0.1.0/docs/FORMAT.md).
