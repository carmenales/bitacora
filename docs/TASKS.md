# Tareas de Bitácora

Cada tarea está pensada para una sesión de 1-2 horas y va en su propia rama.

**Siguiente paso:** T01

## Fase 0. Preparación
- [ ] **T01** Instalar Rust y crear el proyecto. *Hecho cuando:* `cargo run` funciona.
- [ ] **T02** Repo, rama `develop`, `.gitignore`, README, `cargo fmt` y `clippy`. *Hecho cuando:* no hay avisos.
- [ ] **T03** Diseño inicial en `DESIGN.md` (comandos, datos, módulos). *Hecho cuando:* está revisado.

## Fase 1. Diario
- [ ] **T04** Comandos `add` y `list` con `clap`, sin guardar. *Hecho cuando:* `--help` los muestra.
- [ ] **T05** Modelo de entrada (texto y fecha) con `chrono`. *Hecho cuando:* tiene un test.
- [ ] **T06** Guardar y leer en fichero, ruta según `BITA_DATA`. *Hecho cuando:* las notas persisten.
- [ ] **T07** Manejo de errores sin `unwrap`. *Hecho cuando:* los fallos dan un mensaje claro.
- [ ] **T08** `list --fecha`. *Hecho cuando:* filtra por día y tiene tests.

## Fase 2. Procedimientos
- [ ] **T09** Formato de plantilla (TOML) y un ejemplo inventado.
- [ ] **T10** `proc list` y lectura de plantillas.
- [ ] **T11** `proc start` con extras por departamento.
- [ ] **T12** `proc check` y estado guardado.

## Fase 3. Búsqueda
- [ ] **T13** Migrar el diario y el estado a SQLite (`rusqlite`).
- [ ] **T14** `buscar` en diario y procedimientos.
- [ ] **T15** Etiquetas de equipo y departamento.

## Fase 4. Interfaz
- [ ] **T16** Pantalla principal con `ratatui`.
- [ ] **T17** Marcar checklists desde la interfaz.

## Fase 5. Extras
- [ ] Exportar a Markdown, copias de seguridad, compartir plantillas.
