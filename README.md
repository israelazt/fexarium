# Fexarium

[![Rust](https://github.com/israelazt/fexarium/actions/workflows/rust.yml/badge.svg)](https://github.com/israelazt/fexarium/actions/workflows/rust.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

One command to install, update, roll back and remove the Fexarium family of apps on Windows, straight from GitHub Releases.

- **No installers, no administrator.** Everything lives inside your user profile.
- **Checked before it is switched on.** The download's SHA-256, the contract inside the package and the program's own answer are all verified first. If a step fails, what was done is undone.
- **Updates you can take back.** The previous version stays on disk; `rollback` switches to it.
- **Speaks your language.** Latin American Spanish or English.
- **Leaves no surprises.** One entry in your `Path`, one Start menu folder, one folder of programs, and a command that removes them.

## Install

In PowerShell:

```powershell
irm https://raw.githubusercontent.com/israelazt/fexarium/main/install.ps1 | iex
```

This downloads the latest release, checks its SHA-256 and installs it for your user. Then open a new terminal. You need Windows 10 version 2004 (build 19041) or later. You can [read the script](install.ps1) before running it.

## Quick start

```powershell
fexarium search                 # what is in the catalog
fexarium install spectrifex     # install the latest version
spectrifex --version            # apps get their own command, and a Start menu shortcut
fexarium update                 # bring every app, and fexarium itself, up to date
```

## Language

Fexarium speaks Latin American Spanish and English. By default it follows the regional setting of Windows: Spanish for any `es-*`, English for the rest. To set it yourself:

```powershell
fexarium language es      # Latin American Spanish
fexarium language en      # English
fexarium language auto    # follow Windows again
```

The descriptions of the apps come from the apps themselves and are not translated.

## Commands

| Command | What it does |
|---|---|
| `fexarium search [text]` | Searches the catalog |
| `fexarium info <app>` | Describes an app without installing it |
| `fexarium install <app>[@<version>]` | Installs the latest version, or the one you name (`spectrifex@0.0.1`) |
| `fexarium list` | Shows what is installed, without using the network |
| `fexarium update [app]` | Updates one app, or all of them |
| `fexarium rollback <app>` | Goes back to the previous version |
| `fexarium uninstall <app>` | Removes an app and keeps its data |
| `fexarium doctor` | Compares what should be installed with what is there |
| `fexarium language [es\|en\|auto]` | Shows the language of the messages, or sets it |
| `fexarium self uninstall` | Removes fexarium itself |
| `fexarium help`, `fexarium --version` | Help and version |

| Option | Where | Meaning |
|---|---|---|
| `--dry-run` | `install`, `uninstall`, `update` | Says what would happen and changes nothing |
| `--check` | `update` | Only looks for newer versions |
| `--close` | `uninstall`, `update`, `rollback`, `self uninstall` | Asks a running app to close first; without it, an open app is left alone |
| `--purge` | `uninstall`, `self uninstall --all` | Also sends the data of the apps being removed to the Recycle Bin |
| `--all` | `self uninstall` | Removes the installed apps too; without it, the command refuses while any remain |
| `--fix` | `doctor` | Rebuilds what is missing |
| `--yes` | `install` | Accepts a repository that is not in the catalog |
| `--json` | `list`, `search`, `info`, `doctor` | Machine-readable output |

Exit codes: `0` success, `1` the command failed, `2` wrong arguments.

### Apps outside the catalog

Any GitHub repository that follows [the install contract](MANIFEST.md) can be installed:

```powershell
fexarium install owner/repo --yes
```

`--yes` means you trust that repository: its programs will run with your user's permissions.

## What changes on your system

| Where | What |
|---|---|
| `%LOCALAPPDATA%\Fexarium\apps\<app>\<version>\` | The programs. The active version and the previous one are kept; `current` is a link to the active one |
| `%LOCALAPPDATA%\Fexarium\bin\` | One small launcher per command |
| `%LOCALAPPDATA%\Fexarium\cli\` | What is installed, your settings, the cached catalog, the log and the downloads |
| `%LOCALAPPDATA%\Fexarium\<Name>\` | The data each app writes |
| Start menu › `Fexarium` | The shortcuts |
| Your user's `Path` variable | A single entry: `%LOCALAPPDATA%\Fexarium\bin` |

Fexarium refuses to change anything when run as administrator. It talks only to GitHub, only when a command needs it, and it never checks for updates in the background.

## Uninstall

```powershell
fexarium self uninstall --all
```

This removes the apps, their commands and shortcuts, fexarium's entry in your `Path` (only its own) and the program folders. App data stays; add `--purge` to send it to the Recycle Bin (if Windows cannot put it there, it asks before deleting it for good). A running program cannot delete itself, so it is moved to a folder in `%TEMP%` that the command names.

## Build from source

With stable Rust on Windows:

```powershell
cargo build --release
target\release\fexarium.exe help
```

`powershell -File tools/check.ps1` runs formatting, Clippy with no warnings and the tests, architecture guards included. `tools/e2e.ps1` and `tools/e2e_self.ps1` run end to end against real GitHub inside a separate folder (`FEXARIUM_SANDBOX`), without touching your system.

## Project

- [`MANIFEST.md`](MANIFEST.md): how to make your app installable
- [`ARCHITECTURE.md`](ARCHITECTURE.md): how the code is laid out
- [`CONTRIBUTING.md`](CONTRIBUTING.md): how to contribute
- [`THIRD_PARTY.md`](THIRD_PARTY.md): the libraries linked into the programs

Released under the [MIT License](LICENSE).
