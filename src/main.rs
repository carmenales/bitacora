use std::error::Error;
use std::process::ExitCode;

use clap::Parser;

mod almacen;
mod cli;
mod config;
mod diario;
mod procedimientos;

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
        Comando::Delete { fecha, indice } => {
            almacen::eliminar(&ruta, fecha, indice)?;
            println!("Entrada eliminada.");
        }
        Comando::List { fecha } => {
            let entradas = diario::filtrar_por_fecha(almacen::leer(&ruta)?, fecha);
            if entradas.is_empty() {
                println!("No hay entradas.");
            } else {
                print!("{}", diario::lista_por_dias(&entradas));
            }
        }
        Comando::Update {
            fecha,
            indice,
            texto,
        } => {
            let texto = diario::unir_texto(&texto).ok_or("el texto no puede estar vacío")?;
            almacen::actualizar(&ruta, fecha, indice, &texto)?;
            println!("Entrada actualizada.");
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
