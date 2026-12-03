# Arquitectura de Fexarium

Creada el 2026-12-02 con la arquitectura Fexarium (la de Luminifex/dockview y Purifex): núcleo puro y probable, el sistema detrás de puertos, el binario solo conecta, y el compilador y unas guardas impiden romper las reglas.

## Los crates

| Crate | Es | Contiene | No puede |
|---|---|---|---|
| `fexarium-domain` | El **qué** | Datos y reglas puras, el plan de cambios, los textos, los **puertos** (traits) y el log | Windows, disco, red, hilos, reloj |
| `fexarium-platform` | El **cómo** en Windows | Adaptadores que implementan los puertos. Lo que decodifica bytes del sistema es código portable con tests | Conocer la app |
| `fexarium-app` | El **cuándo** | Las órdenes (`Command`), sus servicios y lo que devuelven (`to_text`, `to_json`), solo contra puertos; se prueban con dobles | Windows, la plataforma |
| `fexarium` (binario) | La **raíz de composición** | Crea los adaptadores reales, se los da a `app`, imprime o dibuja | Lógica |
| `fexarium-shim` (binario) | La **orden** de cada app instalada | Arranca el programa de la app; usa `domain` y `platform` | Lógica, los servicios de `app` |

```
              fexarium (binario)
              /        |       \
   fexarium-app         |   fexarium-platform
              \        |       /
              fexarium-domain
```

Las flechas solo van hacia abajo. `app` y `platform` no se ven entre sí.

## Reglas

1. Lo que toca hardware, disco, red, reloj o ventana va detrás de un puerto de `domain`, con un nombre por lo que se necesita (`Clock`), no por cómo se hace. El adaptador real vive en `platform`.
2. Receta de una función nueva: reglas en `domain` con tests → puerto → servicio en `app` con un doble → adaptador en `platform` (medido en el PC real) → salida o vista → cableado en el binario.
3. Guardas (`crates/fexarium-domain/tests/architecture.rs`): dependencias permitidas por crate, ninguna fuente de más de 400 líneas (1000 en `tests.rs`), nada de `println!` salvo excepciones con su motivo, y `unsafe` solo en `platform`.
4. Errores: `Result<_, String>` a través de los puertos; lo que el usuario debe saber sale en la salida de la orden; lo demás, a `log_info!`/`log_warn!`/`log_error!`.
5. Portátil: el crate `windows` solo en `platform`; fuera de Windows el binario dice que aún no tiene adaptadores.

## Dónde va cada cosa

| Quiero… | Va en |
|---|---|
| Una regla de decisión | `domain`, función pura con tests |
| Un tipo que cruza capas (informe, evento, puerto) | `domain` |
| Leer la línea de órdenes | `app::command` |
| Leer un dispositivo, un archivo, el sistema | `platform`, tras un puerto |
| Coordinar varias cosas con estado | un servicio en `app` |
| Crear un objeto real y pasárselo a otro | el binario |

## Estado

- [x] Esqueleto, guardas y log.
- [x] `fexarium-shim`: lee su `.shim`, pasa la línea de órdenes tal cual y devuelve el código del programa de consola.
- [x] Contrato de instalación del propio CLI (`fexarium.json`, su guarda, el zip de una versión y su comprobación) y `--version`.
- [x] Sondas de la red y de los enlaces (`examples/probe_web.rs`, `examples/probe_links.rs`).
- [x] Reglas puras en `domain`: versiones, nombres, manifiesto, catálogo, releases, rutas, estado, `PATH`, *shim* y el plan de cambios.
- [x] Órdenes en `app` contra los puertos, probadas con falsos: instalar (con diario que deshace), actualizar, volver atrás, desinstalar, `self`, `list`, `search`, `info` y `doctor`.
- [x] Adaptadores de Windows en `platform` (red, archivos y zip, enlaces, `PATH`, programas, rutas y *sandbox*, log) y la conexión en el programa.
- [x] `install.ps1` y las pruebas de punta a punta en el *sandbox* (`tools/e2e.ps1`, `tools/e2e_self.ps1`).
- [ ] La primera versión publicada, la prueba en el PC real y las medidas.
