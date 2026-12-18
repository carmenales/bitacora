# Diseño de Bitácora

## 1. Ejemplos de uso

```
> bita add "Cambiada pantalla en Registro"
Anotado.

> bita list --fecha 14-12-2026
14-12-2026
  1) 09:12  Cambiada pantalla en Registro

> bita update 14-12-2026 1 "Cambiada pantalla en Registro (sala 3)"
Entrada actualizada.

> bita proc start equipo-nuevo --departamento registro   (previsto)
[ ] 1. Unir el equipo al dominio
[ ] 2. Instalar el software base
[ ] 3. Crear accesos directos del departamento
```

Los pasos del ejemplo son inventados.

## 2. Modelo de datos

| Tipo | Campos | Estado |
|---|---|---|
| `Entrada` | fecha y hora, texto | hecho |
| `Config` | carpeta de datos, nombre del diario, carpeta de plantillas | hecho |
| `Plantilla` | nombre, descripción, pasos comunes, departamentos | hecho |
| `Paso` | texto, nota opcional | hecho |
| `Departamento` | pasos extra | hecho |
| `Checklist` | plantilla, departamento, fecha de inicio, pasos hechos | previsto |

## 3. Componentes

```mermaid
flowchart LR
    M[main] --> C[cli]
    M --> D[diario]
    M --> A[almacen]
    M --> K[config]
    M --> P[procedimientos]
    A --> F[(diario.md)]
    K --> T[(bita.toml)]
    P --> L[(plantillas/*.toml)]
```

- `cli`: define qué acepta el programa (`clap`), incluido el parser de fechas.
- `main`: lee la configuración, ejecuta cada comando y decide el código de salida.
- `diario`: `Entrada`, unir texto, filtrar por fecha y dar formato a la lista, sin saber cómo se guarda.
- `almacen`: lee y escribe el Markdown. Añadir va al final del fichero; actualizar y borrar trabajan sobre las líneas del fichero.
- `config`: carga `bita.toml` y calcula las rutas del diario y de las plantillas.
- `procedimientos`: estructuras de las plantillas y su lectura desde TOML.

## 4. Formato del diario

Markdown, una cabecera `## AAAA-MM-DD` por día y una línea `- HH:MM texto` por entrada. Las líneas que no se entienden se ignoran con un aviso y no se pierden: añadir no reescribe el fichero, y actualizar y borrar solo cambian la línea indicada.

El índice de una entrada es su posición **dentro de su día, desde 1**, contando solo las líneas válidas. Si un día se queda sin entradas, se quita su cabecera.

## 5. Formato de las plantillas

Un fichero TOML por plantilla, en la carpeta de plantillas.

- Solo `nombre` es obligatorio; `descripcion`, `pasos` y `departamentos` pueden faltar.
- Un **paso** tiene `texto` (obligatorio) y `nota` (opcional). Un paso es una sola acción, para poder marcarla.
- Los **departamentos** son un mapa: el nombre del departamento es la clave y su valor es una lista de pasos extra, con el mismo formato que los comunes.
- Un fichero mal formado se señalará con su nombre; los demás se siguen leyendo (previsto).

## 6. Configuración

`bita.toml` junto al ejecutable, todo opcional, con estos valores por defecto: `path` = carpeta del programa, `file` = `diario.md`, `templates` = `plantillas`. Las rutas se resuelven con `join`, así que una ruta absoluta sustituye a la base. Una clave desconocida es un error.

## 7. Decisiones

- **CLI primero:** menos que aprender a la vez.
- **Configuración en `bita.toml`** junto al programa, con valores por defecto si no existe y sin rutas fijas en el código.
- **Markdown en vez de JSON** para el diario: legible y editable a mano, y un error en una línea no estropea el resto. Es además una buena base para sacar informes.
- **Fechas:** se aceptan `DD-MM-AAAA` y `AAAA-MM-DD`; se muestran como `DD-MM-AAAA` y se guardan como `AAAA-MM-DD`.
- **Cambios seguros:** actualizar y borrar guardan una copia `.bak`, escriben en un fichero temporal y lo renombran, de modo que un fallo no deja el diario a medias.
- **Errores:** las funciones devuelven `Result` y solo `main` decide cómo mostrarlos. Un comando mal escrito termina con código distinto de 0, y los que tienen argumentos obligatorios muestran la ayuda.
- **Plantillas en TOML:** se editan a mano.
- **Datos reales fuera del repo:** el repositorio solo lleva la carpeta `ejemplos/`, con datos inventados.

## 8. Por decidir

- ¿Hace falta SQLite o basta buscar en el texto? Decidir al llegar a la búsqueda.
- ¿Pasos opcionales en las plantillas?
- ¿Varias checklists abiertas a la vez? Entonces `proc check` necesita saber cuál.
- ¿Qué hacer si dos plantillas tienen el mismo nombre?
