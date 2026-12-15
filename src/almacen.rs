use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use chrono::{Local, NaiveDate, NaiveTime};

use crate::diario::Entrada;

/// Devuelve el contenido del fichero, o vacío si aún no existe.
fn contenido(ruta: &Path) -> io::Result<String> {
    match fs::read_to_string(ruta) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        resultado => resultado,
    }
}

/// Guarda la entrada en el fichero; crea la carpeta si falta.
pub fn guardar(ruta: &Path, entrada: &Entrada) -> io::Result<()> {
    let previo = contenido(ruta)?;
    let cabecera = format!("## {}", entrada.fecha_hora.format("%Y-%m-%d"));
    let ultima = previo.lines().rev().find(|l| l.starts_with("## "));

    let mut bloque = String::new();
    if !previo.is_empty() && !previo.ends_with('\n') {
        bloque.push('\n');
    }
    if ultima.map(str::trim_end) != Some(cabecera.as_str()) {
        if !previo.is_empty() {
            bloque.push('\n');
        }
        bloque.push_str(&format!("{cabecera}\n\n"));
    }
    let texto = entrada.texto.replace(['\r', '\n'], " ");
    bloque.push_str(&format!("- {} {texto}\n", entrada.fecha_hora.format("%H:%M")));

    if let Some(carpeta) = ruta.parent() {
        fs::create_dir_all(carpeta)?;
    }
    let mut archivo = OpenOptions::new().create(true).append(true).open(ruta)?;
    archivo.write_all(bloque.as_bytes())
}

/// Interpreta una línea "- HH:MM texto" de un día concreto.
fn leer_linea(linea: &str, fecha: NaiveDate) -> Option<Entrada> {
    let (hora, texto) = linea.strip_prefix("- ")?.split_once(' ')?;
    let hora = NaiveTime::parse_from_str(hora, "%H:%M").ok()?;
    let fecha_hora = fecha.and_time(hora).and_local_timezone(Local).earliest()?;
    Some(Entrada {
        fecha_hora,
        texto: texto.to_string(),
    })
}

/// Lee todas las entradas del fichero; ignora líneas no válidas.
pub fn leer(ruta: &Path) -> io::Result<Vec<Entrada>> {
    let mut entradas = Vec::new();
    let mut fecha = None;

    for (n, linea) in contenido(ruta)?.lines().enumerate() {
        let linea = linea.trim_start_matches('\u{feff}').trim_end();
        if let Some(dia) = linea.strip_prefix("## ") {
            fecha = NaiveDate::parse_from_str(dia, "%Y-%m-%d").ok();
            if fecha.is_none() {
                eprintln!("Aviso: fecha no válida en la línea {}", n + 1);
            }
        } else if !linea.is_empty() {
            match fecha.and_then(|f| leer_linea(linea, f)) {
                Some(entrada) => entradas.push(entrada),
                None => eprintln!("Aviso: se ignora la línea {}", n + 1),
            }
        }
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
        let ruta = env::temp_dir().join(format!("bita_{}_{nombre}.md", process::id()));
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
    fn ignorar_linea_invalida() {
        let ruta = ruta_de_prueba("ignorar");
        fs::write(&ruta, "## 2024-01-01\n- 12:00 texto válido\n- 25:00 hora inválida\n").unwrap();
        let entradas = leer(&ruta).unwrap();
        assert_eq!(entradas.len(), 1);
        assert_eq!(entradas[0].texto, "texto válido");
        fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn comprobar_formato() {
        let ruta = ruta_de_prueba("formato");
        let entrada = Entrada::nueva("texto".to_string());
        guardar(&ruta, &entrada).unwrap();
        let texto_fichero = fs::read_to_string(&ruta).unwrap();
        assert!(texto_fichero.starts_with(&format!("## {}", entrada.fecha_hora.format("%Y-%m-%d"))));
        assert!(texto_fichero.contains(&format!("- {} texto", entrada.fecha_hora.format("%H:%M"))));
        fs::remove_file(ruta).unwrap();
    }

    fn entrada_en(anio: i32, mes: u32, dia: u32, hora: u32, min: u32, texto: &str) -> Entrada {
        use chrono::TimeZone;
        Entrada {
            fecha_hora: Local.with_ymd_and_hms(anio, mes, dia, hora, min, 0).unwrap(),
            texto: texto.to_string(),
        }
    }

    #[test]
    fn mismo_dia_solo_genera_una_cabecera() {
        let ruta = ruta_de_prueba("mismo_dia");
        guardar(&ruta, &entrada_en(2026, 12, 14, 9, 0, "primera")).unwrap();
        guardar(&ruta, &entrada_en(2026, 12, 14, 18, 30, "segunda")).unwrap();

        let texto_fichero = fs::read_to_string(&ruta).unwrap();
        assert_eq!(texto_fichero.matches("## ").count(), 1);
        assert_eq!(
            texto_fichero,
            "## 2026-12-14\n\n- 09:00 primera\n- 18:30 segunda\n"
        );
        fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn dia_distinto_genera_nueva_cabecera() {
        let ruta = ruta_de_prueba("dia_distinto");
        guardar(&ruta, &entrada_en(2026, 12, 14, 9, 0, "ayer")).unwrap();
        guardar(&ruta, &entrada_en(2026, 12, 15, 10, 15, "hoy")).unwrap();

        let texto_fichero = fs::read_to_string(&ruta).unwrap();
        assert_eq!(texto_fichero.matches("## ").count(), 2);
        assert_eq!(
            texto_fichero,
            "## 2026-12-14\n\n- 09:00 ayer\n\n## 2026-12-15\n\n- 10:15 hoy\n"
        );
        fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn fichero_sin_salto_de_linea_final() {
        let ruta = ruta_de_prueba("sin_salto");
        fs::write(&ruta, "## 2026-12-14\n\n- 09:00 primera").unwrap();
        guardar(&ruta, &entrada_en(2026, 12, 14, 18, 30, "segunda")).unwrap();

        let texto_fichero = fs::read_to_string(&ruta).unwrap();
        assert_eq!(
            texto_fichero,
            "## 2026-12-14\n\n- 09:00 primera\n- 18:30 segunda\n"
        );
        fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn texto_con_saltos_de_linea() {
        let ruta = ruta_de_prueba("saltos_linea");
        guardar(&ruta, &entrada_en(2026, 12, 14, 9, 0, "primera\nsegunda")).unwrap();

        let texto_fichero = fs::read_to_string(&ruta).unwrap();
        assert_eq!(
            texto_fichero,
            "## 2026-12-14\n\n- 09:00 primera segunda\n"
        );
        fs::remove_file(ruta).unwrap();
    }
}