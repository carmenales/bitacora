use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs, io};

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
    List,
}

/// Une las palabras; devuelve None si no queda texto.
fn unir_texto(palabras: &[String]) -> Option<String> {
    let unido = palabras.join(" ");
    let limpio = unido.trim();
    (!limpio.is_empty()).then(|| limpio.to_string())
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
        Comando::List => {
            for entrada in almacen::leer(&ruta)? {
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
    use super::*;

    #[test]
    fn une_las_palabras() {
        let palabras = ["cambiada".to_string(), "pantalla".to_string()];
        assert_eq!(unir_texto(&palabras), Some("cambiada pantalla".to_string()));
    }

    #[test]
    fn rechaza_solo_espacios() {
        assert_eq!(unir_texto(&["   ".to_string()]), None);
    }
}
