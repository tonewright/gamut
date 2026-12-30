# Security

Gamut reads tables, which are text. It is a security bug if one makes it panic, hang, or take much more memory than its own
size. The tables in the crate are checked by its tests.

Use **Security → Report a vulnerability** on GitHub to report problems privately.
If the button is unavailable, follow
[Tonewright’s reporting instructions](https://github.com/tonewright/.github/blob/main/SECURITY.md) to request a private contact.

Say what happened and attach the table that caused it. Never attach files of a game. Fixes are made on the latest
commit of `main`.
