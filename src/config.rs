use std::error::Error;
use std::path::PathBuf;
use std::{env, fs};

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(default)]
pub struct Config {
    pub path: PathBuf,
    pub file: String,
}

// Valores por defecto si no hay fichero de configuración.
impl Default for Config {
    fn default() -> Self {
        Self {
            path: PathBuf::new(),
            file: "diario.md".to_string(),
        }
    }
}

// Carga la configuración
pub fn cargar_configuracion() -> Result<Config, Box<dyn Error>> {
    let exe = env::current_exe()?;
    let base = exe
        .parent()
        .ok_or("no se encuentra la carpeta del programa")?;
    let toml_path = base.join("bita.toml");

    let mut config: Config = if toml_path.exists() {
        toml::from_str(&fs::read_to_string(&toml_path)?)?
    } else {
        Config::default()
    };

    config.path = base.join(&config.path);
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
}
