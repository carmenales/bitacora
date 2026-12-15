use std::fmt;

use chrono::{DateTime, Local, NaiveDate};

#[derive(Debug, Clone)]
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

/// Une las palabras; devuelve None si no queda texto.
pub fn unir_texto(palabras: &[String]) -> Option<String> {
    let unido = palabras.join(" ");
    let limpio = unido.trim();
    (!limpio.is_empty()).then(|| limpio.to_string())
}

/// Si hay fecha, deja solo las entradas de ese día.
pub fn filtrar_por_fecha(entradas: Vec<Entrada>, fecha: Option<NaiveDate>) -> Vec<Entrada> {
    match fecha {
        Some(dia) => entradas
            .into_iter()
            .filter(|e| e.fecha_hora.date_naive() == dia)
            .collect(),
        None => entradas,
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn entrada_en(dia: u32, texto: &str) -> Entrada {
        Entrada {
            fecha_hora: Local.with_ymd_and_hms(2024, 1, dia, 12, 0, 0).unwrap(),
            texto: texto.to_string(),
        }
    }

    fn dia(d: u32) -> Option<NaiveDate> {
        NaiveDate::from_ymd_opt(2024, 1, d)
    }

    #[test]
    fn muestra_fecha_y_texto() {
        let texto = "Texto de prueba".to_string();
        let entrada = Entrada::nueva(texto.clone());
        let salida = entrada.to_string();
        assert!(salida.contains(&texto));
        assert!(salida.contains(&entrada.fecha_hora.format("%d-%m-%Y %H:%M").to_string()));
    }

    #[test]
    fn formato_exacto() {
        let entrada = Entrada {
            fecha_hora: Local.with_ymd_and_hms(2026, 12, 14, 9, 12, 0).unwrap(),
            texto: "Prueba".to_string(),
        };
        assert_eq!(entrada.to_string(), "14-12-2026 09:12  Prueba");
    }

    #[test]
    fn une_las_palabras() {
        let palabras = ["cambiada".to_string(), "pantalla".to_string()];
        assert_eq!(unir_texto(&palabras), Some("cambiada pantalla".to_string()));
    }

    #[test]
    fn rechaza_solo_espacios() {
        assert_eq!(unir_texto(&["   ".to_string()]), None);
    }

    #[test]
    fn sin_fecha_devuelve_todo() {
        let entradas = vec![entrada_en(1, "uno"), entrada_en(2, "dos")];
        assert_eq!(filtrar_por_fecha(entradas, None).len(), 2);
    }

    #[test]
    fn con_fecha_deja_solo_ese_dia() {
        let entradas = vec![entrada_en(1, "uno"), entrada_en(2, "dos")];
        let filtradas = filtrar_por_fecha(entradas, dia(1));
        assert_eq!(filtradas.len(), 1);
        assert_eq!(filtradas[0].texto, "uno");
    }

    #[test]
    fn fecha_sin_entradas_devuelve_vacio() {
        let entradas = vec![entrada_en(1, "uno")];
        assert!(filtrar_por_fecha(entradas, dia(3)).is_empty());
    }
}