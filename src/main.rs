use std::error::Error;
use std::process::ExitCode;

use clap::Parser;

mod almacen;
mod cli;
mod config;
mod diario;

use cli::{Cli, Comando};

fn ejecutar(comando: Comando) -> Result<(), Box<dyn Error>> {
    let config = config::cargar_configuracion()?;
    let ruta = config.path.join(config.file);
    match comando {
        Comando::Add { texto } => {
            let texto = diario::unir_texto(&texto).ok_or("el texto no puede estar vacío")?;
            almacen::guardar(&ruta, &diario::Entrada::nueva(texto))?;
            println!("Anotado.");
        }
        Comando::List { fecha } => {
            let entradas = diario::filtrar_por_fecha(almacen::leer(&ruta)?, fecha);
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