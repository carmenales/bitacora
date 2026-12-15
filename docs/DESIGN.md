# Diseño de Bitácora

## 1. Ejemplos de uso

```
> bita add "Cambiada pantalla en Registro"
Anotado.

> bita list --fecha 14-12-2026
14-12-2026 09:12  Cambiada pantalla en Registro

> bita proc start equipo-nuevo --departamento registro   (previsto)
[ ] 1. Unir al dominio
[ ] 2. Instalar software base
[ ] 3. Crear accesos directos del departamento
```

Los pasos del ejemplo son inventados.

## 2. Modelo de datos

| Tipo | Campos | Estado |
|---|---|---|
| `Entrada` | fecha y hora, texto | hecho |
| `Config` | carpeta, nombre de fichero | hecho |
| `Plantilla` | nombre, pasos comunes, departamentos | previsto |
| `Departamento` | nombre, pasos extra | previsto |
| `Paso` | descripción, nota opcional | previsto |
| `Checklist` | plantilla, departamento, fecha de inicio, pasos hechos | previsto |

## 3. Componentes

```mermaid
flowchart LR
    M[main] --> C[cli]
    M --> D[diario]
    M --> A[almacen]
    M --> K[config]
    A --> F[(diario.md)]
    K --> T[(bita.toml)]
```

- `cli`: define qué acepta el programa (`clap`), incluido el parser de fechas.
- `main`: lee la configuración, ejecuta cada comando y decide el código de salida.
- `diario`: `Entrada`, unir texto y filtrar por fecha, sin saber cómo se guarda.
- `almacen`: lee y escribe el Markdown.
- `config`: carga `bita.toml`.

## 4. Formato del diario

Markdown, una cabecera `## AAAA-MM-DD` por día y una línea `- HH:MM texto` por entrada. Las líneas que no se entienden se ignoran con un aviso, y no se pierden porque añadir no reescribe el fichero.

## 5. Decisiones

- **CLI primero:** menos que aprender a la vez.
- **Configuración en `bita.toml`** junto al programa, con valores por defecto si no existe.
- **Markdown en vez de JSON:** legible y editable a mano, y un error en una línea no estropea el resto.
- **Fechas:** se aceptan `DD-MM-AAAA` y `AAAA-MM-DD`; se muestran como `DD-MM-AAAA` y se guardan como `AAAA-MM-DD`.
- **Errores:** las funciones devuelven `Result` y solo `main` decide cómo mostrarlos.
- **Plantillas en TOML:** se editan a mano (previsto).

## 6. Por decidir

- ¿Hace falta SQLite o basta buscar en el texto? Decidir al llegar a T13.
- ¿Pasos opcionales en las plantillas?
- ¿Varias checklists abiertas a la vez? Entonces `proc check` necesita saber cuál.
- ¿Se pueden editar o borrar entradas desde el programa, o solo a mano?
