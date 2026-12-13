use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs, io};

use clap::{Parser, Subcommand};

mod almacen;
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

fn comprobar_ruta(ruta: &str) -> ExitCode {
    let path = PathBuf::from(ruta);
    if !path.exists() {
        eprintln!("Error: el archivo de diario no existe: {}", path.display());
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Ruta del diario dentro de BITA_DATA; crea la carpeta si falta.
fn ruta_diario() -> io::Result<PathBuf> {
    let carpeta = env::var_os("BITA_DATA")
        .filter(|v| !v.is_empty())
        .ok_or_else(|| io::Error::other("define la variable BITA_DATA con la carpeta de datos"))?;
    fs::create_dir_all(&carpeta)?;
    Ok(PathBuf::from(carpeta).join("diario.jsonl"))
}

fn ejecutar(comando: Comando) -> Result<(), Box<dyn Error>> {
    let ruta = ruta_diario()?;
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
