# Contributing to Fexarium

Thanks for wanting to help. Before opening a change:

1. `powershell -File tools/check.ps1` must pass (formatting, Clippy with no warnings, tests
   and the architecture tests).
2. One change per commit, with the application working after each one. The message says
   what changes, the way a person would read it.
3. Read `ARCHITECTURE.md`: it says where things go. Logic goes in `fexarium-domain` (with
   tests), whatever touches the system goes behind a port, and the binary only wires.

Documentation, code comments and commit messages are written in English. Everything the
program shows its user lives in `fexarium-domain::texts` (`texts.rs` and the `texts/`
folder), in Latin American Spanish and in English side by side: a new sentence needs both.

## Design rules

- **KISS**: functions under 50 lines, with early returns; no generality nobody asked for.
- **DRY**: a fact, a rule or a format is written once. A type built in more than three
  places has a `Default`.
- **SOLID**: modules with a single reason to change, small ports, implementations that
  honour the whole contract, and dependencies (paths, time, registry) passed as parameters.
- No `unwrap()` outside tests; errors say what to do.
- `unsafe` only in `fexarium-platform`, each block with its `// SAFETY:` line.

## Refactoring

A refactor does not change behaviour: the existing tests pass untouched, and if it concerns
rendering or output format, compare before and after.

## Anything that touches the user's system

It proposes with evidence, explains, shows a preview, keeps a copy and allows undoing.
Tests that write (registry, files) use a test branch or folder and leave it empty.
