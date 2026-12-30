# The form of a table

**Status:** built, version 1, 2026-12-30. How Gamut writes the materials of a game's characters as TOML, for a person who
reads a table and for a program in another language.

```toml
version = 1
game = "zzz"

[character.lighter.meshes]
29421 = [5]
8364-720 = [1, 2]
9084 = [1]

[[character.lighter.material]]
shadow = ["#e0cccc", "#e6e6e6", "#999999"]
shallow = ["#ebe2e2", "#f2f2f2", "#cccccc"]
line = ["#ff8080", "#ffffff", "#ff8080"]
rim = ["#ffffff"]
softness = [0.05, 0.1]
```

Here the face of Lighter is drawn with the first material, in two meshes. Its other materials are left
out, so this extract is not a whole table.

## Characters, meshes and materials

- `version` is that of this form, and `game` is `zzz` or `wuwa`.
- A character is its name in small letters and digits, without spaces. A second body has a name of its own, such as
  `rovermale`.
- `meshes` gives each mesh the numbers of its sections' materials, in order. A mesh is named by how many indices each of its
  sections draws. The numbers count the character's `material` entries from 1. A 0 is a section that no character's material
  draws.
- Each `material` is written once, however many sections wear it.

Two outfits can share a mesh and differ in its materials. A table has the usual outfit's.

## Values

| Written | Means |
| :--- | :--- |
| `"#dfcbcb"` | a colour as the web writes it (sRGB) |
| `[1.4, 1.4, 1.4]` | a colour brighter than white, in linear light |
| a field that is a list | a value for each of the five slots. A shorter list repeats its last value |

`Table::read` gives every colour in linear light and every list with five values.

## Fields

A field that is not listed here is an error, so that a slip in a table is found. So is a number below zero.

**Zenless Zone Zero.** A material divides its texture into up to five slots, such as skin, cloth and metal. The red of the
light map says which slot a point is in.

| Field | Holds | If left out |
| :--- | :--- | :--- |
| `skin` | the slot that is skin, from 0 | no slot is skin. A face is the exception: its first slot always is. Pass Chroma `null`, as it estimates the skin if the field is missing |
| `shadow`, `shallow` | by slot: colours that multiply the base colour in deep shade, and between shade and light | never |
| `line`, `rim` | by slot: colours of the outline, and of the light round the silhouette | the material states none |
| `softness` | by slot: the width of the steps between bands | 0.05 |
| `specular`, `range` | by slot: the colour of the highlight, and how far it spreads | white, and 1 |
| `size` | by slot: the size of a stepped highlight, in hundredths of the game's unit | 1 |
| `shaped` | by slot: the soft edge of a highlight that the light map shapes | 0, a stepped highlight |
| `emission` | by slot: light given off | black |
| `metallic`, `smoothness` | what multiplies the metal and the smoothness of the maps | 1 |
| `shine` | the strength of every highlight | 0.1 |

**Wuthering Waves**

```toml
[[character.carlotta.material]]
scattering = "#000000"
skin = "#e1d5cd"
outline = { colour = "#ca9186", width = 0.7 }
```

| Field | Holds | If left out |
| :--- | :--- | :--- |
| `scattering` | the colour of light that passes through cloth | never |
| `skin` | the same for skin, which lies where the light map's red says | none of the part is skin |
| `outline` | its colour, and its width in the game's units | the part has none |

## Versions

A change of the form raises the version, a new field included, as an older `Table::read` refuses a field it does not know.
It says so of any version but its own.
