# Diseño de Bitácora 

Estado: `borrador` 

## 1. Ejemplos de uso

```
> bita add "Cambiada pantalla en Registro"
Anotado.

> bita list
2026-12-14 09:12  Cambiada pantalla en Registro

> bita proc start equipo-nuevo --departamento registro
[ ] 1. Unir al dominio
[ ] 2. Instalar software base
[ ] 3. Crear accesos directos del departamento
```

Los pasos del ejemplo son inventados.

## 2. Modelo de datos

| Tipo | Campos |
|---|---|
| `Entrada` | fecha y hora, texto |
| `Plantilla` | nombre, pasos comunes, departamentos |
| `Departamento` | nombre, pasos extra |
| `Paso` | descripción, nota opcional |
| `Checklist` | plantilla, departamento, fecha de inicio, pasos hechos |

## 3. Componentes

```mermaid
flowchart LR
    CLI[cli] --> D[diario]
    CLI --> P[procedimientos]
    D --> A[almacen: trait]
    P --> A
    A --> F[(fichero, luego SQLite)]
```

- `cli`: interpreta los comandos y muestra resultados.
- `diario` y `procedimientos`: lógica, sin saber cómo se guarda.
- `almacen`: lectura y escritura.

## 4. Decisiones

- **CLI primero:** menos que aprender a la vez.
- **Datos fuera del repo** (`BITA_DATA`): privacidad.
- **Plantillas en TOML:** se editan a mano.
- **Diario en JSON Lines:** una entrada por línea, fácil de añadir.
- **SQLite en la fase 3:** cuando haga falta buscar.

## 5. Por decidir

- ¿Puede haber pasos opcionales?
- ¿Varias checklists abiertas a la vez? Si es así, `proc check` necesita saber cuál.
- ¿Se pueden editar o borrar entradas del diario?
