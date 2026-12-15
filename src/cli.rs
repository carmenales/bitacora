use chrono::NaiveDate;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub comando: Comando,
}

#[derive(Subcommand)]
pub enum Comando {
    /// Añade una entrada al diario
    Add {
        #[arg(required = true)]
        texto: Vec<String>,
    },
    /// Muestra las entradas
    List {
        /// Solo las de un día (DD-MM-AAAA o AAAA-MM-DD)
        #[arg(long, value_name = "FECHA", value_parser = parsear_fecha)]
        fecha: Option<NaiveDate>,
    },
}

const FORMATOS: [&str; 2] = ["%d-%m-%Y", "%Y-%m-%d"];

fn parsear_fecha(texto: &str) -> Result<NaiveDate, String> {
    FORMATOS
        .iter()
        .find_map(|f| NaiveDate::parse_from_str(texto.trim(), f).ok())
        .ok_or_else(|| format!("'{texto}' no es una fecha válida; usa DD-MM-AAAA o AAAA-MM-DD"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acepta_los_dos_formatos() {
        let esperado = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        assert_eq!(parsear_fecha("14-12-2026"), Ok(esperado));
        assert_eq!(parsear_fecha("2026-12-14"), Ok(esperado));
    }

    #[test]
    fn rechaza_fechas_invalidas() {
        assert!(parsear_fecha("hola").is_err());
        assert!(parsear_fecha("31-02-2026").is_err());
        assert!(parsear_fecha("14/12/2026").is_err());
    }
}