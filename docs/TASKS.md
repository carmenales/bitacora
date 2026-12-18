# Tareas de Bitácora

Cada tarea está pensada para una sesión de 1-2 horas y va en su propia rama.

**Siguiente paso:** T04

## Fase 0. Preparación
- [x] **T01** Instalar Rust y crear el proyecto. *Hecho cuando:* `cargo run` funciona.
- [x] **T02** Repo, rama `develop`, `.gitignore`, README, `cargo fmt` y `clippy`. *Hecho cuando:* no hay avisos.
- [x] **T03** Diseño inicial en `DESIGN.md` (comandos, datos, módulos). *Hecho cuando:* está revisado.

## Fase 1. Diario
- [x] **T04** Comandos `add` y `list` con `clap`, sin guardar. *Hecho cuando:* `--help` los muestra.
- [x] **T05** Modelo de entrada (texto y fecha) con `chrono`. *Hecho cuando:* tiene un test.
- [x] **T06** Guardar y leer en fichero, ruta según `BITA_DATA`. *Hecho cuando:* las notas persisten.
- [x] **T07** Manejo de errores sin `unwrap`. *Hecho cuando:* los fallos dan un mensaje claro.
- [x] **T08** `list --fecha`. *Hecho cuando:* filtra por día y tiene tests.
- [x] **T09** Comandos `delete` y `update`.

## Fase 2. Procedimientos
- [x] **T10** Estructuras `Plantilla`, `Paso` y `Departamento` y carga desde TOML. *Hecho cuando:* `plantillas/equipo-nuevo.toml` se lee y hay tests.
- [ ] **T11** Leer todas las plantillas de `plantillas/` en la carpeta de datos. *Hecho cuando:* un fichero mal formado da un error que dice cuál es.
- [ ] **T12** `bita proc list`. *Hecho cuando:* muestra nombre y descripción de cada plantilla.
- [ ] **T13** `bita proc start <plantilla> [--departamento X]`. *Hecho cuando:* crea y guarda una checklist con los pasos comunes y los del departamento.
- [ ] **T14** `bita proc show` y `bita proc check <n>`. *Hecho cuando:* se ve el estado y se marca o desmarca un paso.

## Fase 3. Búsqueda
- [ ] **T15** Migrar el diario y el estado a SQLite (`rusqlite`).
- [ ] **T16** `buscar` en diario y procedimientos.
- [ ] **T17** Etiquetas de equipo y departamento.

## Fase 4. Interfaz
- [ ] **T18** Pantalla principal con `ratatui`.
- [ ] **T19** Marcar checklists desde la interfaz.

## Fase 5. Extras
- [ ] Exportar a Markdown, copias de seguridad, compartir plantillas.
