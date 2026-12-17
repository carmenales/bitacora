use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
#[serde(default)]
pub struct Pasos {
    pub texto: String,
    pub nota: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(default)]
pub struct Departamento {
    pub pasos: Vec<Pasos>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(default)]
pub struct Plantilla {
    pub nombre: String,
    pub descripcion: String,
    pub pasos: Vec<Pasos>,
    pub departamentos: Vec<String>,
}

fn cargar_plantilla(texto: &str) -> Result<Plantilla, toml::de::Error> {
    toml::from_str(texto)
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn cargar_plantilla() -> Plantilla {
        let texto = r#"
            nombre = "Plantilla de prueba"
            descripcion = "Descripción de prueba"

            [[pasos]]
            texto = "Paso 1"
            nota = "Nota del paso 1"

            [[pasos]]
            texto = "Paso 2"
            nota = "Nota del paso 2"

            [[departamentos]]
            pasos = [
                { texto = "Paso A", nota = "Nota del paso A" },
                { texto = "Paso B", nota = "Nota del paso B" }
            ]
        "#;

        cargar_plantilla(texto).unwrap()
    }

    fn paso(texto: &str, nota: &str) -> Pasos {
        Pasos {
            texto: texto.to_string(),
            nota: nota.to_string(),
        }
    }

    #[test]
    fn carga_plantilla_correctamente() {
        let plantilla = cargar_plantilla();
        assert_eq!(plantilla.nombre, "Plantilla de prueba");
        assert_eq!(plantilla.descripcion, "Descripción de prueba");
        assert_eq!(plantilla.pasos.len(), 2);
        assert_eq!(plantilla.pasos[0], paso("Paso 1", "Nota del paso 1"));
        assert_eq!(plantilla.pasos[1], paso("Paso 2", "Nota del paso 2"));
        assert_eq!(plantilla.departamentos.len(), 1);
        assert_eq!(
            plantilla.departamentos[0].pasos,
            vec![paso("Paso A", "Nota del paso A"), paso("Paso B", "Nota del paso B")]
        );
    }

    #[test]
    fn carga_plantilla_vacia() {
        let texto = r#"
            nombre = "Plantilla vacía"
            descripcion = "Sin pasos ni departamentos"
        "#;

        let plantilla = cargar_plantilla(texto).unwrap();
        assert_eq!(plantilla.nombre, "Plantilla vacía");
        assert_eq!(plantilla.descripcion, "Sin pasos ni departamentos");
        assert!(plantilla.pasos.is_empty());
        assert!(plantilla.departamentos.is_empty());
    }

    #[test]
    fn plantilla_sin_nombre_devuelve_error() {
        let texto = r#"
            descripcion = "Falta el nombre"
        "#;

        let resultado = cargar_plantilla(texto);
        assert!(resultado.is_err());
    }

    #[test]
    fn plantilla_sin_departamento(){
        let texto = r#"
            nombre = "Plantilla sin departamento"
            descripcion = "Solo pasos"

            [[pasos]]
            texto = "Paso 1"
            nota = "Nota del paso 1"
        "#;

        let plantilla = cargar_plantilla(texto).unwrap();
        assert_eq!(plantilla.nombre, "Plantilla sin departamento");
        assert_eq!(plantilla.descripcion, "Solo pasos");
        assert_eq!(plantilla.pasos.len(), 1);
        assert_eq!(plantilla.departamentos.len(), 0);
    }
}