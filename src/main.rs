use std::error::Error;
use std::process::ExitCode;

use chrono::NaiveDate;
use clap::{Parser, Subcommand};

mod almacen;
mod config;
mod diario;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    comando: Comando,
}

#[derive(Subcommand)]
enum Comando {
    /// Añade una entrada al diario
    Add {
        #[arg(required = true)]
        texto: Vec<String>,
    },
    /// Muestra las entradas
    List {
        /// Solo las de un día (AAAA-MM-DD)
        #[arg(long)]
        fecha: Option<NaiveDate>,
    },
}

/// Une las palabras; devuelve None si no queda texto.
fn unir_texto(palabras: &[String]) -> Option<String> {
    let unido = palabras.join(" ");
    let limpio = unido.trim();
    (!limpio.is_empty()).then(|| limpio.to_string())
}

/// Si hay fecha, deja solo las entradas de ese día.
fn filtrar_por_fecha(entradas: Vec<diario::Entrada>, fecha: Option<NaiveDate>) -> Vec<diario::Entrada> {
    match fecha {
        Some(dia) => entradas
            .into_iter()
            .filter(|e| e.fecha_hora.date_naive() == dia)
            .collect(),
        None => entradas,
    }
}

fn ejecutar(comando: Comando) -> Result<(), Box<dyn Error>> {
    let config = config::cargar_configuracion()?;
    let ruta = config.path.join(config.file);
    match comando {
        Comando::Add { texto } => {
            let texto = unir_texto(&texto).ok_or("el texto no puede estar vacío")?;
            almacen::guardar(&ruta, &diario::Entrada::nueva(texto))?;
            println!("Anotado.");
        }
        Comando::List { fecha } => {
            let entradas = filtrar_por_fecha(almacen::leer(&ruta)?, fecha);
            if entradas.is_empty() {
                println!("No hay entradas.");
            }
            for entrada in entradas {
                println!("{entrada}");
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match ejecutar(cli.comando) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::{Local, TimeZone};

    use super::*;

    fn entrada_en(dia: u32, texto: &str) -> diario::Entrada {
        diario::Entrada {
            fecha_hora: Local.with_ymd_and_hms(2024, 1, dia, 12, 0, 0).unwrap(),
            texto: texto.to_string(),
        }
    }

    fn dia(d: u32) -> Option<NaiveDate> {
        NaiveDate::from_ymd_opt(2024, 1, d)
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