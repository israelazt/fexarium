# El contrato de instalación (`fexarium.json`, *schema* 1)

Para que `fexarium` instale una app, su repo en GitHub tiene que publicar esto. La verdad está en `crates/fexarium-domain/src/manifest.rs` y sus pruebas.

## El archivo

En la raíz del repo (y dentro del zip). Ejemplo, el de Spectrifex:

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

| Campo | Regla |
|---|---|
| `schema` | `1`. Uno mayor pide un `fexarium` más nuevo |
| `id` | De 2 a 32: minúsculas, números y `-`, empezando por letra. No `apps`, `bin` ni `cli` |
| `name`, `description` | No vacíos, hasta 64 y 200 caracteres, sin caracteres de control |
| `version` | `x.y.z`: tres números, sin `-beta` ni `+build` |
| `repository` | `owner/repo`; cada parte, hasta 100 de letras, números, `.`, `_` y `-`, sin `..` |
| `license` | No vacío |
| `targets` | Tiene `windows-x86_64`; los demás se ignoran |
| `asset` | Contiene `{version}`, termina en `.zip` y es un nombre de archivo, sin carpetas |
| `entry`, `commands[].path`, `shortcuts[].target` | Ruta relativa a un `.exe` dentro del zip, sin `.`, `..`, `:` ni raíz |
| `min_os_build` | La compilación mínima de Windows; opcional |
| `commands[].name` | De 1 a 32: minúsculas, números y `-`; sin repetir. `fexarium` y `fexarium-shim` están reservados |
| `shortcuts[].name` | De 1 a 64, sin `\ / : * ? " < > \|`, sin terminar en `.` ni en espacio; sin repetir |
| `data_dirs[]` | Cada una, exactamente `%LOCALAPPDATA%\Fexarium\<Nombre>`: lo único que `--purge` manda a la Papelera |
| `check` | `args`, una lista (puede ir vacía); `expect_prefix`, no vacío |

Los campos que no se conocen se ignoran.

## La Release

1. La etiqueta es `v` + la versión (`v0.0.1`), y el `fexarium.json` de esa etiqueta dice esa versión.
2. La Release trae el `asset` y `<asset>.sha256`: una línea con los 64 hexadecimales, dos espacios (o un espacio y `*`) y el nombre del zip.
3. El zip no tiene carpeta raíz y lleva `fexarium.json` en su raíz, con los mismos datos que el de la etiqueta.

## Lo que la app promete

1. **`check`:** se ejecuta `entry` con `args`, desde la carpeta de la versión, sin ventana de consola y con 10 s como máximo. Sale con 0 y la primera línea de su salida es exactamente `expect_prefix` seguido de la versión (`spectrifex 0.0.1`).
2. Funciona desde cualquier carpeta, también a través del enlace `current`.
3. Solo escribe en sus `data_dirs`.
4. Se cierra limpia al pedírselo (`WM_CLOSE`) en menos de 10 s.

## Entrar en el catálogo

Con el catálogo, `fexarium install <id>` basta; sin él hace falta `owner/repo --yes`.

1. Publica una Release que cumpla lo anterior y pruébala: `fexarium install owner/repo --yes`.
2. Abre un *pull request* que añada a `catalog.json` tu `id` (el mismo del `fexarium.json`), tu `repository` y una `description`.

Una app nueva tarda hasta una hora en aparecer en los equipos que ya tienen el catálogo guardado.
