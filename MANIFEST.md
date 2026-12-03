# The install contract (`fexarium.json`, schema 1)

For `fexarium` to install an app, its GitHub repository has to publish what is described here. The source of truth is `crates/fexarium-domain/src/manifest.rs` and its tests.

## The file

It goes at the root of the repository, and inside the zip. This is Spectrifex's:

```json
{
  "schema": 1,
  "id": "spectrifex",
  "name": "Spectrifex",
  "description": "El reproductor de vídeo de la familia Fexarium",
  "version": "0.0.1",
  "repository": "israelazt/spectrifex",
  "license": "MIT",
  "targets": {
    "windows-x86_64": {
      "asset": "spectrifex-{version}-windows-x86_64.zip",
      "entry": "spectrifex.exe",
      "min_os_build": 19041
    }
  },
  "commands": [ { "name": "spectrifex", "path": "spectrifex.exe" } ],
  "shortcuts": [ { "name": "Spectrifex", "target": "spectrifex.exe" } ],
  "data_dirs": [ "%LOCALAPPDATA%\\Fexarium\\Spectrifex" ],
  "check": { "args": ["--version"], "expect_prefix": "spectrifex " }
}
```

| Field | Rule |
|---|---|
| `schema` | `1`. A higher one asks for a newer `fexarium` |
| `id` | 2 to 32 characters: lowercase letters, digits and `-`, starting with a letter. Not `apps`, `bin` or `cli` |
| `name`, `description` | Not empty, up to 64 and 200 characters, no control characters |
| `descriptions` | Optional: the description in other languages, by code (`es`, `en`), each with the rules of `description`. The program shows the one of its language, or `description` |
| `version` | `x.y.z`: three numbers, no `-beta` or `+build` |
| `repository` | `owner/repo`; each part up to 100 letters, digits, `.`, `_` and `-`, without `..` |
| `license` | Not empty |
| `targets` | Has `windows-x86_64`; any other is ignored |
| `asset` | Contains `{version}`, ends in `.zip` and is a file name, without folders |
| `entry`, `commands[].path`, `shortcuts[].target` | A relative path to an `.exe` inside the zip, without `.`, `..`, `:` or a root. No part may be empty, end in a dot or a space, or hold control characters or `\ / : * ? " < > \|`. The same goes for every name in the zip |
| `min_os_build` | The minimum Windows build; optional |
| `commands[].name` | 1 to 32 characters: lowercase letters, digits and `-`; no repeats. `fexarium` and `fexarium-shim` are reserved |
| `shortcuts[].name` | 1 to 64 characters, without `\ / : * ? " < > \|`, not ending in `.` or a space; no repeats |
| `data_dirs[]` | Each one exactly `%LOCALAPPDATA%\Fexarium\<Name>`: the only thing `--purge` sends to the Recycle Bin. A folder that another installed app also names is kept |
| `check` | `args`, a list (it may be empty); `expect_prefix`, not empty |

Unknown fields are ignored.

## The release

1. The tag is `v` + the version (`v0.0.1`), and the `fexarium.json` at that tag states that version.
2. The release carries the `asset` and `<asset>.sha256`: one line with the 64 hexadecimal digits, two spaces (or a space and `*`) and the name of the zip.
3. The zip has no top-level folder and holds `fexarium.json` at its root, with the same data as the one at the tag.

## What the app promises

1. **`check`:** `entry` is run with `args`, from the version's folder, without a console window and for 10 s at most. It exits with 0 and the first line of its output is exactly `expect_prefix` followed by the version (`spectrifex 0.0.1`).
2. It works from any folder, including through the `current` link.
3. It writes only inside its `data_dirs`.
4. When asked to close (`WM_CLOSE`), it exits cleanly in under 10 s.

## Getting into the catalog

With a catalog entry, `fexarium install <id>` is enough; without one it takes `owner/repo --yes`. A repository outside the catalog cannot use an `id` that the catalog already has, and an update never changes the `id` or the `repository` of an installed app.

1. Publish a release that meets all of the above and try it: `fexarium install owner/repo --yes`.
2. Open a pull request that adds to `catalog.json` your `id` (the same as in `fexarium.json`), your `repository`, a `description` and, optionally, `descriptions`.

A new app takes up to an hour to show up on machines that already have the catalog cached.
