use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

use crate::diario::Entrada;

/// Añade la entrada como una línea JSON al final del fichero.
pub fn guardar(ruta: &Path, entrada: &Entrada) -> io::Result<()> {
    let mut archivo = OpenOptions::new().create(true).append(true).open(ruta)?;
    let json = serde_json::to_string(entrada)?;
    writeln!(archivo, "{json}")
}

/// Lee todas las entradas; si no hay fichero, el diario está vacío.
pub fn leer(ruta: &Path) -> io::Result<Vec<Entrada>> {
    let archivo = match File::open(ruta) {
        Ok(archivo) => archivo,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut entradas = Vec::new();
    for linea in BufReader::new(archivo).lines() {
        entradas.push(serde_json::from_str(&linea?)?);
    }
    Ok(entradas)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::{env, fs, process};

    use super::*;

    /// Cada test usa su propio fichero temporal.
    fn ruta_de_prueba(nombre: &str) -> PathBuf {
        let ruta = env::temp_dir().join(format!("bita_{}_{nombre}.jsonl", process::id()));
        let _ = fs::remove_file(&ruta);
        ruta
    }

    #[test]
    fn guarda_y_lee_en_orden() {
        let ruta = ruta_de_prueba("orden");
        for texto in ["primera", "segunda"] {
            guardar(&ruta, &Entrada::nueva(texto.to_string())).unwrap();
        }
        let textos: Vec<String> = leer(&ruta).unwrap().into_iter().map(|e| e.texto).collect();
        assert_eq!(textos, ["primera", "segunda"]);
        fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn sin_fichero_el_diario_esta_vacio() {
        assert!(leer(&ruta_de_prueba("vacio")).unwrap().is_empty());
    }

    #[test]
    fn falla_con_contenido_no_json() {
        let ruta = ruta_de_prueba("invalido");
        fs::write(&ruta, "contenido no JSON").unwrap();
        assert!(leer(&ruta).is_err());
        fs::remove_file(ruta).unwrap();
    }
}
