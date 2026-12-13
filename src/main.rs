use clap::{Parser, Subcommand};
use std::process::ExitCode;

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

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.comando {
        Comando::Add { texto } => {
            let Some(texto) = unir_texto(&texto) else {
                eprintln!("Error: el texto de la entrada no puede estar vacío.");
                return ExitCode::FAILURE;
            };
            let entrada = diario::Entrada::nueva(texto);
            println!("{entrada}");
        }
        Comando::List => println!("Mostrando entradas del diario..."),
    }
    ExitCode::SUCCESS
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
