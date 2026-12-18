use std::collections::HashMap;

use serde::Deserialize;

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct Paso {
    pub texto: String,
    pub nota: Option<String>,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct Departamento {
    pub pasos: Vec<Paso>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Plantilla {
    pub nombre: String,
    #[serde(default)]
    pub descripcion: String,
    #[serde(default)]
    pub pasos: Vec<Paso>,
    #[serde(default)]
    pub departamentos: HashMap<String, Departamento>,
}

pub fn cargar_plantilla(texto: &str) -> Result<Plantilla, toml::de::Error> {
    toml::from_str(texto)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EJEMPLO: &str = include_str!("../plantillas/equipo-nuevo.toml");

    fn paso(texto: &str, nota: Option<&str>) -> Paso {
        Paso {
            texto: texto.to_string(),
            nota: nota.map(str::to_string),
        }
    }

    #[test]
    fn carga_el_ejemplo_del_repositorio() {
        let plantilla = cargar_plantilla(EJEMPLO).unwrap();
        assert_eq!(plantilla.nombre, "equipo-nuevo");
        assert_eq!(plantilla.pasos.len(), 5);
        assert!(plantilla.pasos[0].nota.is_none());
        assert!(plantilla.pasos[2].nota.is_some());
        assert_eq!(plantilla.departamentos["registro"].pasos.len(), 1);
    }

    #[test]
    fn carga_pasos_y_departamentos() {
        let texto = r#"
            nombre = "Prueba"
            descripcion = "Descripción de prueba"

            [[pasos]]
            texto = "Paso 1"
            nota = "Nota 1"

            [[pasos]]
            texto = "Paso 2"

            [[departamentos.registro.pasos]]
            texto = "Paso A"
            nota = "Nota A"

            [[departamentos.rrhh.pasos]]
            texto = "Paso B"
        "#;
        let plantilla = cargar_plantilla(texto).unwrap();
        assert_eq!(plantilla.descripcion, "Descripción de prueba");
        assert_eq!(
            plantilla.pasos,
            vec![paso("Paso 1", Some("Nota 1")), paso("Paso 2", None)]
        );
        assert_eq!(plantilla.departamentos.len(), 2);
        assert_eq!(
            plantilla.departamentos["registro"].pasos,
            vec![paso("Paso A", Some("Nota A"))]
        );
        assert_eq!(
            plantilla.departamentos["rrhh"].pasos,
            vec![paso("Paso B", None)]
        );
    }

    #[test]
    fn solo_el_nombre_es_obligatorio() {
        let plantilla = cargar_plantilla(r#"nombre = "Mínima""#).unwrap();
        assert_eq!(plantilla.nombre, "Mínima");
        assert_eq!(plantilla.descripcion, "");
        assert!(plantilla.pasos.is_empty());
        assert!(plantilla.departamentos.is_empty());
    }

    #[test]
    fn sin_nombre_da_error() {
        assert!(cargar_plantilla(r#"descripcion = "Falta el nombre""#).is_err());
    }

    #[test]
    fn un_paso_sin_texto_da_error() {
        let texto = r#"
            nombre = "Prueba"

            [[pasos]]
            nota = "Solo nota"
        "#;
        assert!(cargar_plantilla(texto).is_err());
    }

    #[test]
    fn toml_mal_formado_da_error() {
        assert!(cargar_plantilla("esto no es toml").is_err());
    }
}
