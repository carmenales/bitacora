# Bitácora

Herramienta de línea de comandos para soporte informático: un **diario** de lo que se hace cada día y **procedimientos** en forma de checklist para tareas repetitivas. Es además un proyecto para aprender Rust.

> Estado: en desarrollo. El diario funciona; los procedimientos y la búsqueda están por hacer.

## Uso

```
bita add "Cambiada pantalla en Registro"
bita list
bita list --fecha 14-12-2026
bita list --fecha 2026-12-14
```

Previsto: `bita proc ...` (checklists) y `bita buscar ...`.

Las fechas se aceptan como `DD-MM-AAAA` o `AAAA-MM-DD`. `bita --help` y `bita list --help` muestran la ayuda.

## Dónde se guardan las notas

El diario es un fichero **Markdown** que se puede leer y editar a mano:

```markdown
## 2026-12-14

- 09:12 Cambiada pantalla en Registro
- 11:40 Preparado portátil
```

Si editas el fichero a mano, las líneas que no cumplan el formato `- HH:MM texto` se ignoran con un aviso.

## Configuración

Opcional: un fichero `bita.toml` junto a `bita.exe`.

```toml
# Comillas simples para no escapar las barras de Windows
path = 'C:\Users\tu_usuario\Documents\bitacora'
file = 'diario.md'
```

Sin `bita.toml`, el diario es `diario.md` en la carpeta del programa. Una ruta relativa parte de esa carpeta.

## Datos y privacidad

- El repositorio contiene solo código y plantillas de ejemplo **inventadas**.
- Las notas reales viven fuera del repositorio.
- Nunca se guardan contraseñas.

## Desarrollo

Requisitos: Rust estable (instalado con `rustup`).

```
cargo run -- add "prueba"
cargo test
cargo fmt
cargo clippy
```

Estructura:

| Fichero | Contenido |
|---|---|
| `main.rs` | punto de entrada y ejecución de comandos |
| `cli.rs` | argumentos y comandos (`clap`) |
| `diario.rs` | `Entrada` y lógica del diario |
| `almacen.rs` | lectura y escritura del Markdown |
| `config.rs` | lectura de `bita.toml` |

Flujo git-flow: ramas `feature/Txx-descripcion` desde `develop`. Las tareas están en [TASKS.md](TASKS.md) y el diseño en [DESIGN.md](DESIGN.md).
