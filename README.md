# Fexarium

Instala, actualiza, devuelve a la versión anterior y quita las apps de la familia Fexarium en Windows, desde las Releases de GitHub. Sin administrador: todo va en tu perfil.

## Instalar

> Todavía no hay ninguna versión publicada: la línea de abajo funcionará con la primera Release. Mientras tanto, compílalo (ver «Compilar»).

En PowerShell:

```powershell
irm https://raw.githubusercontent.com/israelazt/fexarium/main/install.ps1 | iex
```

Descarga la última versión publicada, comprueba su `sha256` y la instala. Después abre una terminal nueva. Necesita Windows 10 2004 (compilación 19041) o posterior.

## Órdenes

| Orden | Ejemplo | Qué hace |
|---|---|---|
| `search` | `fexarium search video` | Busca en el catálogo |
| `info` | `fexarium info spectrifex` | Qué es una app, sin instalarla |
| `install` | `fexarium install spectrifex` | Instala la última versión (`spectrifex@0.0.1` para una concreta; `--dry-run` solo cuenta qué haría) |
| `list` | `fexarium list --json` | Lo instalado, sin usar la red |
| `update` | `fexarium update --check` | Pone al día una app o todas (`--check` solo mira; `--close` pide cerrar la que esté abierta) |
| `rollback` | `fexarium rollback spectrifex` | Vuelve a la versión anterior |
| `uninstall` | `fexarium uninstall spectrifex --purge` | La quita; `--purge` manda además sus datos a la Papelera |
| `doctor` | `fexarium doctor --fix` | Compara lo instalado con lo que hay y rehace lo que falte |
| `self uninstall` | `fexarium self uninstall --all` | Quita las apps y el propio fexarium |
| `--version`, `help` | `fexarium help` | La versión y la ayuda |

Una app que no está en el catálogo se instala con `fexarium install owner/repo --yes`, si su repo cumple [el contrato](MANIFEST.md). `--yes` significa que confías en ese repo.

Nada se activa sin comprobarlo antes: el `sha256` de la descarga, el contrato que trae dentro y que el programa responda. Si un paso falla, se deshace lo hecho.

## Qué cambia en tu sistema

| Dónde | Qué |
|---|---|
| `%LOCALAPPDATA%\Fexarium\apps\<app>\<versión>\` | Los programas. Se guarda la versión activa y la anterior; `current` es un enlace a la activa |
| `%LOCALAPPDATA%\Fexarium\bin\` | Una orden por programa |
| `%LOCALAPPDATA%\Fexarium\cli\` | Lo instalado, la copia del catálogo, el registro y las descargas |
| `%LOCALAPPDATA%\Fexarium\<Nombre>\` | Los datos que escribe cada app |
| Menú Inicio › `Fexarium` | Los accesos |
| La variable `Path` de tu usuario | Una sola entrada: `%LOCALAPPDATA%\Fexarium\bin` |

## Cómo se deshace

```
fexarium self uninstall --all
```

Quita las apps, las órdenes, los accesos, la entrada del `Path` (solo la suya) y las carpetas de programas. Los datos de las apps se quedan; con `--purge` van a la Papelera. El programa que está corriendo no se puede borrar: queda en una carpeta de `%TEMP%` que la orden te dice.

## Compilar

Con Rust estable en Windows:

```
cargo build --release
target\release\fexarium.exe help
```

Antes de cada commit: `powershell -File tools/check.ps1` (formato, clippy sin avisos y pruebas, guardas incluidas). `tools/e2e.ps1` y `tools/e2e_self.ps1` prueban contra GitHub dentro de una carpeta aparte, sin tocar tu sistema (`FEXARIUM_SANDBOX`).

Cómo está hecho: [`ARCHITECTURE.md`](ARCHITECTURE.md). Para contribuir: [`CONTRIBUTING.md`](CONTRIBUTING.md). Licencia MIT; las bibliotecas que enlaza, en [`THIRD_PARTY.md`](THIRD_PARTY.md).
