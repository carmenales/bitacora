use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    comando: Comando,
}

#[derive(Subcommand)]
enum Comando {
    /// Añade una entrada al diario
    Add { content: Vec<String> },
    /// Elimina una entrada del diario
    Delete { id: u32 },
    /// Muestra las entradas
    List,
    /// Actualiza una entrada del diario
    Update { id: u32, content: Vec<String>},
    /// Busca entradas que contengan una palabra clave
    Search { keyword: String },
    /// Exporta las entradas del diario a un archivo
    Export { filename: String },
    /// Importa entradas desde un archivo
    Import { filename: String },
}

fn main() {
    let cli = Cli::parse();
    match cli.comando {
        Comando::Add { content } => {
            let texto = content.join(" ");
            let texto = texto.trim();
            if texto.is_empty() {
                eprintln!("Error: el texto de la entrada no puede estar vacío.");
            } else {
                println!("Añadiendo entrada al diario: {}", texto);
            }
        }
        Comando::Delete { id } => {
            println!("Eliminando entrada con ID: {}", id);
            // TODO: Añadir la lógica para eliminar una entrada del diario
        }
        Comando::List => {
            println!("Mostrando entradas del diario...");
            // TODO: Añadir la lógica para mostrar las entradas del diario
        }
        Comando::Update { id, content } => {
            let texto = content.join(" ").trim();
            println!("Actualizando entrada con ID: {}", id);
            // TODO: Añadir la lógica para actualizar una entrada del diario
        }
        Comando::Search { keyword } => {
            println!("Buscando entradas que contengan: {}", keyword);
            // TODO: Añadir la lógica para buscar entradas en el diario
        }
        Comando::Export { filename } => {
            println!("Exportando entradas a: {}", filename);
            // TODO: Añadir la lógica para exportar entradas del diario
        }
        Comando::Import { filename } => {
            println!("Importando entradas desde: {}", filename);
            // TODO: Añadir la lógica para importar entradas al diario
        }
    }
}