# Fexarium architecture

Created on 2026-12-02 with the Fexarium architecture (the one of Luminifex/dockview and Purifex): a pure, testable core, the system behind ports, a binary that only wires things together, and a compiler plus a few guards that keep the rules from being broken.

## The crates

| Crate | It is | It holds | It cannot |
|---|---|---|---|
| `fexarium-domain` | The **what** | Pure data and rules, the change plan, the texts, the **ports** (traits) and the log | Use Windows, disk, network, threads or the clock |
| `fexarium-platform` | The **how** on Windows | Adapters that implement the ports. Whatever decodes bytes from the system is portable code with tests | Know about the app layer |
| `fexarium-app` | The **when** | The commands (`Command`), their services and what they return (`to_text`, `to_json`), written only against ports and tested with fakes | Use Windows or the platform crate |
| `fexarium` (binary) | The **composition root** | Creates the real adapters, hands them to `app`, prints or draws | Hold logic |
| `fexarium-shim` (binary) | The **command** of each installed app | Starts the app's program; uses `domain` and `platform` | Hold logic or use the services of `app` |

```
              fexarium (binary)
              /        |       \
   fexarium-app         |   fexarium-platform
              \        |       /
              fexarium-domain
```

Arrows only point down. `app` and `platform` do not see each other.

## Rules

1. Anything that touches hardware, disk, network, clock or a window goes behind a port in `domain`, named after what is needed (`Clock`), not after how it is done. The real adapter lives in `platform`.
2. Recipe for a new feature: rules in `domain` with tests → port → service in `app` with a fake → adapter in `platform` (measured on a real PC) → output or view → wiring in the binary.
3. Guards (`crates/fexarium-domain/tests/architecture.rs`): the dependencies each crate may have, no source file over 400 lines (1000 for `tests.rs`), no `println!` except for listed exceptions with their reason, and `unsafe` only in `platform`.
4. Errors: `Result<_, String>` across ports; what the user must know goes into the command's output; the rest goes to `log_info!`/`log_warn!`/`log_error!`.
5. Portability: the `windows` crate only in `platform`; outside Windows the binary says it has no adapters yet.

## Where things go

| I want to… | It goes in |
|---|---|
| Write a decision rule | `domain`, a pure function with tests |
| Add a type that crosses layers (report, event, port) | `domain` |
| Read the command line | `app::command` |
| Read a device, a file, the system | `platform`, behind a port |
| Coordinate several things that hold state | a service in `app` |
| Create a real object and hand it to another | the binary |

## Status

- [x] Skeleton, guards and log.
- [x] `fexarium-shim`: reads its `.shim`, passes the command line through untouched and returns the exit code of a console program.
- [x] The CLI's own install contract (`fexarium.json`, its guard, the zip of a version and its check) and `--version`.
- [x] Probes for the network and for links (`examples/probe_web.rs`, `examples/probe_links.rs`).
- [x] Pure rules in `domain`: versions, names, manifest, catalog, releases, paths, state, `Path`, shim and the change plan.
- [x] Commands in `app` against the ports, tested with fakes: install (with a journal that undoes), update, rollback, uninstall, `self`, `list`, `search`, `info` and `doctor`.
- [x] Windows adapters in `platform` (network, files and zip, links, `Path`, programs, paths and sandbox, log) and their wiring in the program.
- [x] Two languages, Latin American Spanish and English, with `fexarium language` and, without a choice, the one of Windows.
- [x] `install.ps1` and the end-to-end tests in the sandbox (`tools/e2e.ps1`, `tools/e2e_self.ps1`).
- [x] The first published release.
- [ ] The trial on a real PC and the final measurements.
