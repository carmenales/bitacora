# Bitácora

Herramienta de línea de comandos para soporte informático: un **diario** de lo que se hace cada día y **procedimientos** en forma de checklist para tareas repetitivas. Es además un proyecto para aprender Rust.

> Estado: en desarrollo. El diario funciona (añadir, listar, actualizar y borrar). De los procedimientos ya se lee el formato de plantilla; los comandos `proc` y la búsqueda están por hacer.

## Uso

```
bita add "Cambiada pantalla en Registro"
bita list
bita list --fecha 14-12-2026
bita list --fecha 2026-12-14
bita update 14-12-2026 2 "Cambiada pantalla en Registro (sala 3)"
bita delete 14-12-2026 2
```

`list` agrupa las entradas por día y las numera desde 1 en cada día. Ese número es el que usan `update` y `delete`; tras borrar una entrada, vuelve a hacer `list` porque los números cambian.

```
14-12-2026
  1) 09:12  Cambiada pantalla en Registro
  2) 11:40  Preparado portátil
```

Previsto: `bita proc ...` (checklists) y `bita buscar ...`.

Las fechas se aceptan como `DD-MM-AAAA` o `AAAA-MM-DD`. `bita`, `bita --help` y `bita <comando> --help` muestran la ayuda.

## Dónde se guardan las notas

El diario es un fichero **Markdown** que se puede leer y editar a mano:

```markdown
## 2026-12-14

- 09:12 Cambiada pantalla en Registro
- 11:40 Preparado portátil
```

Si editas el fichero a mano, las líneas que no cumplan el formato `- HH:MM texto` se ignoran con un aviso. `update` y `delete` no las tocan.

Antes de cambiar o borrar, el programa guarda una copia del fichero anterior como `diario.md.bak` (solo la última).

## Configuración

Opcional: un fichero `bita.toml` junto a `bita.exe`. Todas las claves son opcionales.

```toml
# Comillas simples para no escapar las barras de Windows
path = 'C:\Users\tu_usuario\Documents\bitacora'   # carpeta de datos
file = 'diario.md'                                # nombre del diario
templates = 'plantillas'                          # carpeta de plantillas
```

- Sin `bita.toml`, el diario es `diario.md` en la carpeta del programa y las plantillas están en `plantillas/`.
- Una ruta relativa parte de la carpeta del programa (`path`) o de la carpeta de datos (`templates`). Una ruta absoluta se respeta tal cual.
- Una clave que no existe (por ejemplo, un error al escribir `template`) da error en vez de ignorarse.

## Plantillas de procedimientos

Cada plantilla es un fichero `.toml` en la carpeta de plantillas. Cada paso es **una acción**; la nota es opcional. Los departamentos añaden pasos extra a los comunes.

```toml
nombre = "equipo-nuevo"
descripcion = "Preparar un equipo para una persona nueva"

[[pasos]]
texto = "Unir el equipo al dominio"

[[pasos]]
texto = "Instalar el software base"
nota = "La lista está en la carpeta de red de instaladores"

[[departamentos.registro.pasos]]
texto = "Crear acceso directo a la aplicación de registro"
```

Solo `nombre` es obligatorio. El ejemplo completo está en [`ejemplos/plantillas/equipo-nuevo.toml`](ejemplos/plantillas/equipo-nuevo.toml).

## Para empezar

Copia el contenido de la carpeta `ejemplos/` junto a `bita.exe` y adapta `bita.toml` y las plantillas a tu caso.

## Datos y privacidad

- El repositorio contiene solo código y ejemplos **inventados**.
- Las notas y plantillas reales viven fuera del repositorio.
- Nunca se guardan contraseñas.

## Desarrollo

Requisitos: Rust estable (instalado con `rustup`).

```
cargo run -- add "prueba"
cargo test
cargo fmt
cargo clippy
```

Con `cargo run`, el ejecutable está en `target\debug`, así que el `bita.toml` de desarrollo va allí.

Estructura:

| Fichero | Contenido |
|---|---|
| `main.rs` | punto de entrada y ejecución de comandos |
| `cli.rs` | argumentos y comandos (`clap`) |
| `diario.rs` | `Entrada` y lógica del diario |
| `almacen.rs` | lectura y escritura del Markdown |
| `config.rs` | lectura de `bita.toml` |
| `procedimientos.rs` | plantillas de procedimientos |
| `ejemplos/` | `bita.toml` y plantillas de ejemplo, con datos inventados |

Flujo git-flow: ramas `feature/Txx-descripcion` desde `develop`. Las tareas están en [TASKS.md](TASKS.md) y el diseño en [DESIGN.md](DESIGN.md).
