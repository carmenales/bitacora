use chrono::NaiveDate;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, arg_required_else_help = true)]
pub struct Cli {
    #[command(subcommand)]
    pub comando: Comando,
}

#[derive(Subcommand)]
pub enum Comando {
    /// Añade una entrada al diario
    #[command(
        arg_required_else_help = true,
        after_help = "Ejemplo: bita add \"texto de la entrada\""
    )]
    Add {
        #[arg(required = true)]
        texto: Vec<String>,
    },
    /// Elimina una entrada del diario
    #[command(
        arg_required_else_help = true,
        after_help = "Ejemplo: bita delete 16-12-2026 3"
    )]
    Delete {
        /// Día de la entrada (DD-MM-AAAA o AAAA-MM-DD)
        #[arg(value_name = "FECHA", value_parser = parsear_fecha)]
        fecha: NaiveDate,
        /// Número de la entrada ese día, como sale en `list` (empieza en 1)
        indice: usize,
    },
    /// Muestra las entradas
    #[command(
        arg_required_else_help = true,
        after_help = "Ejemplo: bita list --fecha 16-12-2026"
    )]
    List {
        /// Solo las de un día (DD-MM-AAAA o AAAA-MM-DD)
        #[arg(long, value_name = "FECHA", value_parser = parsear_fecha)]
        fecha: Option<NaiveDate>,
    },
    /// Cambia el texto de una entrada del diario
    #[command(
        arg_required_else_help = true,
        after_help = "Ejemplo: bita update 16-12-2026 3 \"texto nuevo\""
    )]
    Update {
        /// Día de la entrada (DD-MM-AAAA o AAAA-MM-DD)
        #[arg(value_name = "FECHA", value_parser = parsear_fecha)]
        fecha: NaiveDate,
        /// Número de la entrada ese día, como sale en `list` (empieza en 1)
        indice: usize,
        /// Nuevo texto
        #[arg(required = true)]
        texto: Vec<String>,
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

    fn analizar(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(args.iter().copied())
    }

    #[test]
    fn acepta_los_dos_formatos_de_fecha() {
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

    #[test]
    fn delete_acepta_fecha_en_ambos_formatos() {
        let esperado = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        for fecha in ["14-12-2026", "2026-12-14"] {
            let cli = analizar(&["bita", "delete", fecha, "1"]).unwrap();
            match cli.comando {
                Comando::Delete { fecha, indice } => {
                    assert_eq!(fecha, esperado);
                    assert_eq!(indice, 1);
                }
                _ => panic!("se esperaba Delete"),
            }
        }
    }

    #[test]
    fn delete_exige_fecha_e_indice() {
        assert!(analizar(&["bita", "delete"]).is_err());
        assert!(analizar(&["bita", "delete", "14-12-2026"]).is_err());
    }

    #[test]
    fn delete_rechaza_indice_o_fecha_invalidos() {
        assert!(analizar(&["bita", "delete", "14-12-2026", "abc"]).is_err());
        assert!(analizar(&["bita", "delete", "14-12-2026", "-1"]).is_err());
        assert!(analizar(&["bita", "delete", "hola", "1"]).is_err());
    }

    #[test]
    fn update_une_las_palabras_del_texto() {
        let cli = analizar(&["bita", "update", "14-12-2026", "2", "nuevo", "texto"]).unwrap();
        match cli.comando {
            Comando::Update { indice, texto, .. } => {
                assert_eq!(indice, 2);
                assert_eq!(texto, ["nuevo", "texto"]);
            }
            _ => panic!("se esperaba Update"),
        }
    }

    #[test]
    fn update_exige_texto() {
        assert!(analizar(&["bita", "update", "14-12-2026", "2"]).is_err());
    }

    #[test]
    fn list_acepta_fecha_opcional() {
        assert!(analizar(&["bita", "list"]).is_ok());
        assert!(analizar(&["bita", "list", "--fecha", "14-12-2026"]).is_ok());
        assert!(analizar(&["bita", "list", "--fecha", "hola"]).is_err());
    }
}
