# Bitácora

Herramienta de línea de comandos para soporte informático: un **diario** de lo que se hace cada día y **procedimientos** en forma de checklist para tareas repetitivas desarrollado en Rust.

> Estado: en desarrollo (fase 0). Los comandos de abajo son el objetivo, todavía no existen.

## Uso previsto

```
bita add "Cambiada pantalla en Registro"
bita list
bita list --fecha 2026-12-14
bita proc list
bita proc start equipo-nuevo --departamento registro
bita proc check 3
bita buscar "impresora"
```

## Alcance

| Incluye | No incluye (por ahora) |
|---|---|
| Diario con fecha automática | Sincronización entre equipos |
| Plantillas de checklist con extras por departamento | Varios usuarios a la vez |
| Búsqueda | Interfaz web |

## Datos y privacidad

- El repositorio contiene solo código y plantillas de ejemplo **inventadas**.
- Las notas reales viven en una carpeta fuera del repositorio, indicada con la variable `BITA_DATA`.
- Nunca se guardan contraseñas.

## Desarrollo

Requisitos: Rust estable (instalado con `rustup`).

```
cargo run -- add "prueba"
cargo test
cargo fmt
cargo clippy
```

Flujo git-flow: ramas `feature/Txx-descripcion` desde `develop`. Las tareas están en [TASKS.md](TASKS.md).
