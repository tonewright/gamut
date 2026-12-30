# Contributing to Gamut

Bug reports, questions and fixes are welcome. Before a larger change, read [what belongs here](docs/DESIGN.md#scope) and
open an issue. You need Rust, installed with rustup.

For a number that looks wrong, give the game and its version, the character, the mesh and the part, what the table says and
what you expect. Say how you know: a value read from the game settles more than a screenshot. Do not attach files of a game.

## Checks

Before you open a pull request, run these:

```sh
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo test --locked
cargo test --locked --manifest-path tools/checks/Cargo.toml
cargo doc --locked --all-features --no-deps
```

The fourth tests [the rules](CLAUDE.md) that a machine can check. Do not run `cargo fmt`: the code is formatted by hand.

| If you change | Also |
| :--- | :--- |
| The rule of a game | say so in the pull request: a maintainer [makes its table again](docs/DESIGN.md#how-the-tables-are-made) before it is merged |
| The form of a table | update [FORMAT](docs/FORMAT.md), and raise its version |
| Something a program would notice | add a line to the [changelog](CHANGELOG.md) |
| A dependency | `cargo install cargo-deny`, then `cargo deny --locked check licenses advisories sources bans` |

[CI](.github/workflows/check.yml) runs the checks on Windows and Linux, and builds with Rust 1.89. No check needs a game.

## Commits

One commit holds one whole change, with its tests, tables and docs. The subject is a [Conventional
Commit](https://www.conventionalcommits.org) of at most 72 characters: `type(scope): what is now true`. The type is `feat`,
`fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore` or `revert`. The scope is `zzz`, `wuwa`, `tables`
or a doc, in lower case; it can be left out. Do not use `!`.

The body gives the cause and what was left out. The trailers follow:

| Trailer | When |
| :--- | :--- |
| `Release-note` | on a `feat`, `fix` or `perf` that a program would notice: one sentence of at most 140 characters |
| `Issue`, `Regressed-by` | when the commit answers one |
| `Reviewed` | on every commit on `main`, last: the reviews that took place. The maintainer who merges it adds this |

Do not add lines that credit a tool.

A contribution is under [GPL-3.0-or-later](LICENSE). If you bring in code from elsewhere, keep its notices and name it in
[NOTICES](NOTICES.md).

## Make a release

For a maintainer. A patch version breaks no caller; before 1.0, a minor version may.

1. Set `version` in `Cargo.toml` and run `cargo check`, so that the lock file has it. Put the new tag in the
   [README](README.md), and give the version a heading in the [changelog](CHANGELOG.md).
2. Merge that to `main`, and wait until its checks are green.
3. Tag the commit that is now on `main` as `v<version>`, push the tag and publish a GitHub release with the changelog's
   section. A tag never moves: fix a mistake with a new version.
