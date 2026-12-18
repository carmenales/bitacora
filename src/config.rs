use std::error::Error;
use std::path::{Path, PathBuf};
use std::{env, fs};

use serde::Deserialize;

#[derive(Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub path: PathBuf,
    pub file: String,
    pub templates: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            path: PathBuf::new(),
            file: "diario.md".to_string(),
            templates: PathBuf::from("plantillas"),
        }
    }
}

impl Config {
    pub fn ruta_diario(&self) -> PathBuf {
        self.path.join(&self.file)
    }

    pub fn ruta_plantillas(&self) -> PathBuf {
        self.path.join(&self.templates)
    }
}

/// Interpreta el contenido de bita.toml; las rutas relativas parten de `base`.
fn desde_texto(texto: &str, base: &Path) -> Result<Config, toml::de::Error> {
    let mut config: Config = toml::from_str(texto)?;
    config.path = base.join(&config.path);
    Ok(config)
}

pub fn cargar_configuracion() -> Result<Config, Box<dyn Error>> {
    let exe = env::current_exe()?;
    let base = exe
        .parent()
        .ok_or("no se encuentra la carpeta del programa")?;
    let fichero = base.join("bita.toml");

    // Sin fichero, un texto vacío da todos los valores por defecto
    let texto = if fichero.exists() {
        fs::read_to_string(&fichero)?
    } else {
        String::new()
    };
    let config = desde_texto(&texto, base).map_err(|e| format!("{}: {e}", fichero.display()))?;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carga_configuracion_por_defecto() {
        let config = cargar_configuracion().unwrap();
        assert_eq!(config.file, "diario.md");
    }

    #[test]
    fn texto_vacio_da_los_valores_por_defecto() {
        let base = Path::new("base");
        let config = desde_texto("", base).unwrap();
        assert_eq!(config.ruta_diario(), base.join("diario.md"));
        assert_eq!(config.ruta_plantillas(), base.join("plantillas"));
    }

    #[test]
    fn las_rutas_relativas_parten_de_la_carpeta_de_datos() {
        let config = desde_texto("path = 'datos'\ntemplates = 'procs'", Path::new("base")).unwrap();
        assert_eq!(
            config.ruta_plantillas(),
            Path::new("base").join("datos").join("procs")
        );
    }

    #[test]
    fn las_rutas_absolutas_se_respetan() {
        let absoluta = env::temp_dir().join("otras_plantillas");
        let texto = format!("templates = '{}'", absoluta.display());
        let config = desde_texto(&texto, Path::new("base")).unwrap();
        assert_eq!(config.ruta_plantillas(), absoluta);
    }

    #[test]
    fn una_clave_desconocida_da_error() {
        assert!(desde_texto("template = 'x'", Path::new("base")).is_err());
    }
}
