# Design

**Status:** built, 2026-12-30. What belongs in Gamut, why its tables and types are as they are, and what the numbers were
compared with.

## Scope

Gamut turns what a game's material states into what a renderer needs, and keeps the results for programs that have no game
files. It draws nothing, opens no file of a game and holds no picture.

A number belongs here if it differs between characters, comes from the material and is of use to a renderer. What is the
same for every character belongs in the renderer.

## Choices

1. **One type for a live material and a table's.** A program that reads the game and one that looks a table up use the same
   renderer, so the rule that turns the game's words into fields is written once, in `Material::of`.
2. **The renderer's names and units.** The fields follow [Chroma](https://github.com/tonewright/chroma), so little is left
   to convert between the table and the screen. A table in the game's own words would be several times as
   large, and every program would need the rule.
3. **One form for every game.** Characters, meshes and the sharing of materials are the same in both. Only the fields of a
   material differ, so a new game is a new type.
4. **A mesh is named by its index counts.** A mod states which indices of a mesh it replaces, and the counts tell the meshes
   of a character apart. They also hold no name out of the game's files.
5. **Text, not a binary form.** A person can read a table, correct it and see in a diff what a game's update changed.
6. **One character is read at a time.** A program shows one or two, and a table gains characters with every version of its
   game. The first call finds where each starts, and a character is read when it is first asked for. The first
   lookup of *Zenless Zone Zero* takes about 1 ms, where the whole table took 28, and about 3 ms in a table ten times as
   large. A file for each character would save the search, a fraction of a millisecond, and scatter what an update changed.
7. **Colours of eight bits.** Most were picked as such. The rounding moves none by more than 0.005 in linear light. A colour
   past white keeps its numbers.
8. **Repeats are left out.** A material is written once, a list ends where the rest repeats, and a field that changes nothing
   is not written.

## How the tables are made

A maintainer reads each installed game and turns its materials with `Material::of`. The program that does so is not here, as
it follows how each game packs its files and not what a material says. Three things decide what a table has:

- **The usual outfit, in play.** An object can wear several sets of materials. The table has the one that most copies of it
  wear. An effect wears its own for a moment, and a menu has another light, so neither counts.
- **Older meshes.** *Zenless Zone Zero* keeps some meshes in an older cut that nothing wears. Each of their sections takes
  the material of the section nearest to it in size in the present mesh.
- **What a material inherits.** One of *Wuthering Waves* states only what differs from its parent, so the rest is filled in
  first.

## Checked

| Numbers | Compared with | Result |
| :--- | :--- | :--- |
| Six materials of two characters of Zenless Zone Zero | a second, separate reading of the game | equal |
| 1,215 values of Wuthering Waves | values observed apart from the game's files | 1,185 equal (98%) |

Values count as equal if they differ by less than 0.005. Most of the 30 others are of a few parts whose observed colour
was not that of the material, or not that of this version. Nobody has compared a picture drawn with the tables with one of
either game.
