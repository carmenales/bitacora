use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Entrada {
    pub fecha_hora: DateTime<Local>,
    pub texto: String,
}

impl Entrada {
    pub fn nueva(texto: String) -> Self {
        Self {
            fecha_hora: Local::now(),
            texto,
        }
    }
}

impl fmt::Display for Entrada {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}  {}",
            self.fecha_hora.format("%d-%m-%Y %H:%M"),
            self.texto
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muestra_fecha_y_texto() {
        let texto = "Texto de prueba".to_string();
        let entrada = Entrada::nueva(texto.clone());
        let salida = format!("{}", entrada);
        assert!(salida.contains(&texto));
        assert!(salida.contains(&entrada.fecha_hora.format("%d-%m-%Y %H:%M").to_string()));
    }

    #[test]
    fn formato_exacto() {
        use chrono::TimeZone;
        let entrada = Entrada {
            fecha_hora: Local.with_ymd_and_hms(2026, 12, 14, 9, 12, 0).unwrap(),
            texto: "Prueba".to_string(),
        };
        assert_eq!(entrada.to_string(), "14-12-2026 09:12  Prueba");
    }
}
