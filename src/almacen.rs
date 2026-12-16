use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate, NaiveTime};

use crate::diario::Entrada;

/// Devuelve el contenido del fichero, o vacío si aún no existe.
fn contenido(ruta: &Path) -> io::Result<String> {
    match fs::read_to_string(ruta) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        resultado => resultado,
    }
}

/// Deja el texto en una sola línea.
fn una_linea(texto: &str) -> String {
    texto.replace(['\r', '\n'], " ")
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
    let texto = una_linea(&entrada.texto);
    bloque.push_str(&format!(
        "- {} {texto}\n",
        entrada.fecha_hora.format("%H:%M")
    ));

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

// --- Eliminar y actualizar ---
// Trabajan sobre las líneas del fichero, no sobre las entradas leídas, para no
// perder lo que el programa ignora (notas a mano, líneas raras).

fn sin_entrada(fecha: NaiveDate, indice: usize) -> String {
    format!(
        "no existe la entrada {indice} del {}",
        fecha.format("%d-%m-%Y")
    )
}

/// Posición de la línea de la entrada número `indice` (desde 1) de ese día.
fn buscar_entrada(lineas: &[&str], fecha: NaiveDate, indice: usize) -> Option<usize> {
    let mut dia_actual = None;
    let mut contador = 0;
    for (i, linea) in lineas.iter().enumerate() {
        let linea = linea.trim_start_matches('\u{feff}').trim_end();
        if let Some(dia) = linea.strip_prefix("## ") {
            dia_actual = NaiveDate::parse_from_str(dia, "%Y-%m-%d").ok();
        } else if dia_actual == Some(fecha) && leer_linea(linea, fecha).is_some() {
            contador += 1;
            if contador == indice {
                return Some(i);
            }
        }
    }
    None
}

/// Si al quitar la línea `pos` el día se queda sin entradas, quita también su cabecera.
fn limpiar_dia_vacio(lineas: &mut Vec<&str>, pos: usize) {
    let es_cabecera = |l: &&str| l.trim_start_matches('\u{feff}').starts_with("## ");
    let Some(inicio) = lineas[..pos].iter().rposition(es_cabecera) else {
        return;
    };
    let fin = lineas[pos..]
        .iter()
        .position(es_cabecera)
        .map_or(lineas.len(), |p| pos + p);
    if lineas[inicio + 1..fin].iter().all(|l| l.trim().is_empty()) {
        let era_el_ultimo = fin == lineas.len();
        lineas.drain(inicio..fin);
        if era_el_ultimo {
            while lineas.last().is_some_and(|l| l.trim().is_empty()) {
                lineas.pop();
            }
        }
    }
}

fn quitar_entrada(contenido: &str, fecha: NaiveDate, indice: usize) -> Result<String, String> {
    let mut lineas: Vec<&str> = contenido.split_inclusive('\n').collect();
    let pos = buscar_entrada(&lineas, fecha, indice).ok_or_else(|| sin_entrada(fecha, indice))?;
    lineas.remove(pos);
    limpiar_dia_vacio(&mut lineas, pos);
    Ok(lineas.concat())
}

fn reemplazar_entrada(
    contenido: &str,
    fecha: NaiveDate,
    indice: usize,
    texto: &str,
) -> Result<String, String> {
    let lineas: Vec<&str> = contenido.split_inclusive('\n').collect();
    let pos = buscar_entrada(&lineas, fecha, indice).ok_or_else(|| sin_entrada(fecha, indice))?;
    let original = lineas[pos];
    let hora = original
        .trim_end()
        .strip_prefix("- ")
        .and_then(|l| l.split_once(' '))
        .map(|(hora, _)| hora)
        .ok_or_else(|| sin_entrada(fecha, indice))?;
    // Conserva el final de línea original (\n o \r\n)
    let terminador = &original[original.trim_end_matches(['\r', '\n']).len()..];
    Ok(format!(
        "{}- {hora} {}{terminador}{}",
        lineas[..pos].concat(),
        una_linea(texto),
        lineas[pos + 1..].concat()
    ))
}

fn con_sufijo(ruta: &Path, sufijo: &str) -> PathBuf {
    let mut nombre = ruta.as_os_str().to_owned();
    nombre.push(sufijo);
    PathBuf::from(nombre)
}

/// Aplica un cambio al fichero con una copia previa (.bak) y escritura segura.
fn reescribir(
    ruta: &Path,
    transformar: impl FnOnce(&str) -> Result<String, String>,
) -> io::Result<()> {
    let original = contenido(ruta)?;
    let nuevo = transformar(&original).map_err(io::Error::other)?;
    fs::copy(ruta, con_sufijo(ruta, ".bak"))?;
    let temporal = con_sufijo(ruta, ".tmp");
    fs::write(&temporal, nuevo)?;
    fs::rename(&temporal, ruta)
}

pub fn eliminar(ruta: &Path, fecha: NaiveDate, indice: usize) -> io::Result<()> {
    reescribir(ruta, |c| quitar_entrada(c, fecha, indice))
}

pub fn actualizar(ruta: &Path, fecha: NaiveDate, indice: usize, texto: &str) -> io::Result<()> {
    reescribir(ruta, |c| reemplazar_entrada(c, fecha, indice, texto))
}

#[cfg(test)]
mod tests {
    use std::{env, fs, process};

    use super::*;

    /// Cada test usa su propio fichero temporal.
    fn ruta_de_prueba(nombre: &str) -> PathBuf {
        let ruta = env::temp_dir().join(format!("bita_{}_{nombre}.md", process::id()));
        let _ = fs::remove_file(&ruta);
        let _ = fs::remove_file(con_sufijo(&ruta, ".bak"));
        ruta
    }

    fn entrada_en(año: i32, mes: u32, dia: u32, hora: u32, min: u32, texto: &str) -> Entrada {
        use chrono::TimeZone;
        Entrada {
            fecha_hora: Local.with_ymd_and_hms(año, mes, dia, hora, min, 0).unwrap(),
            texto: texto.to_string(),
        }
    }

    fn dia(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    const TEXTO: &str =
        "## 2026-12-14\n\n- 09:00 uno\n- 10:00 dos\n\n## 2026-12-15\n\n- 08:00 tres\n";

    // --- guardar y leer ---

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
        fs::write(
            &ruta,
            "## 2024-01-01\n- 12:00 texto válido\n- 25:00 hora inválida\n",
        )
        .unwrap();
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
        assert!(
            texto_fichero.starts_with(&format!("## {}", entrada.fecha_hora.format("%Y-%m-%d")))
        );
        assert!(texto_fichero.contains(&format!("- {} texto", entrada.fecha_hora.format("%H:%M"))));
        fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn mismo_dia_solo_genera_una_cabecera() {
        let ruta = ruta_de_prueba("mismo_dia");
        guardar(&ruta, &entrada_en(2026, 12, 14, 9, 0, "primera")).unwrap();
        guardar(&ruta, &entrada_en(2026, 12, 14, 18, 30, "segunda")).unwrap();
        assert_eq!(
            fs::read_to_string(&ruta).unwrap(),
            "## 2026-12-14\n\n- 09:00 primera\n- 18:30 segunda\n"
        );
        fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn dia_distinto_genera_nueva_cabecera() {
        let ruta = ruta_de_prueba("dia_distinto");
        guardar(&ruta, &entrada_en(2026, 12, 14, 9, 0, "ayer")).unwrap();
        guardar(&ruta, &entrada_en(2026, 12, 15, 10, 15, "hoy")).unwrap();
        assert_eq!(
            fs::read_to_string(&ruta).unwrap(),
            "## 2026-12-14\n\n- 09:00 ayer\n\n## 2026-12-15\n\n- 10:15 hoy\n"
        );
        fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn fichero_sin_salto_de_linea_final() {
        let ruta = ruta_de_prueba("sin_salto");
        fs::write(&ruta, "## 2026-12-14\n\n- 09:00 primera").unwrap();
        guardar(&ruta, &entrada_en(2026, 12, 14, 18, 30, "segunda")).unwrap();
        assert_eq!(
            fs::read_to_string(&ruta).unwrap(),
            "## 2026-12-14\n\n- 09:00 primera\n- 18:30 segunda\n"
        );
        fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn texto_con_saltos_de_linea() {
        let ruta = ruta_de_prueba("saltos_linea");
        guardar(&ruta, &entrada_en(2026, 12, 14, 9, 0, "primera\nsegunda")).unwrap();
        assert_eq!(
            fs::read_to_string(&ruta).unwrap(),
            "## 2026-12-14\n\n- 09:00 primera segunda\n"
        );
        fs::remove_file(ruta).unwrap();
    }

    // --- quitar_entrada ---

    #[test]
    fn quita_solo_la_entrada_indicada() {
        assert_eq!(
            quitar_entrada(TEXTO, dia(14), 2).unwrap(),
            "## 2026-12-14\n\n- 09:00 uno\n\n## 2026-12-15\n\n- 08:00 tres\n"
        );
        assert_eq!(
            quitar_entrada(TEXTO, dia(14), 1).unwrap(),
            "## 2026-12-14\n\n- 10:00 dos\n\n## 2026-12-15\n\n- 08:00 tres\n"
        );
    }

    #[test]
    fn quita_la_cabecera_si_el_dia_queda_vacio() {
        let texto = "## 2026-12-14\n\n- 09:00 uno\n\n## 2026-12-15\n\n- 08:00 tres\n";
        assert_eq!(
            quitar_entrada(texto, dia(14), 1).unwrap(),
            "## 2026-12-15\n\n- 08:00 tres\n"
        );
    }

    #[test]
    fn quita_la_cabecera_del_ultimo_dia_sin_dejar_lineas_sobrantes() {
        assert_eq!(
            quitar_entrada(TEXTO, dia(15), 1).unwrap(),
            "## 2026-12-14\n\n- 09:00 uno\n- 10:00 dos\n"
        );
    }

    #[test]
    fn quitar_la_unica_entrada_deja_el_fichero_vacio() {
        assert_eq!(
            quitar_entrada("## 2026-12-14\n\n- 09:00 uno\n", dia(14), 1).unwrap(),
            ""
        );
    }

    #[test]
    fn quitar_con_indice_o_dia_inexistente_da_error() {
        assert!(quitar_entrada(TEXTO, dia(14), 0).is_err());
        assert!(quitar_entrada(TEXTO, dia(14), 3).is_err());
        assert!(quitar_entrada(TEXTO, dia(20), 1).is_err());
        assert!(quitar_entrada("", dia(14), 1).is_err());
    }

    #[test]
    fn quitar_respeta_lineas_que_el_programa_ignora() {
        let texto = "## 2026-12-14\n\nnota a mano\n- 09:00 uno\n- 25:00 rara\n- 10:00 dos\n";
        assert_eq!(
            quitar_entrada(texto, dia(14), 2).unwrap(),
            "## 2026-12-14\n\nnota a mano\n- 09:00 uno\n- 25:00 rara\n"
        );
    }

    // --- reemplazar_entrada ---

    #[test]
    fn reemplaza_el_texto_y_conserva_la_hora() {
        assert_eq!(
            reemplazar_entrada(TEXTO, dia(14), 2, "cambiado").unwrap(),
            "## 2026-12-14\n\n- 09:00 uno\n- 10:00 cambiado\n\n## 2026-12-15\n\n- 08:00 tres\n"
        );
    }

    #[test]
    fn reemplazar_conserva_el_final_de_linea_de_windows() {
        let texto = "## 2026-12-14\r\n\r\n- 09:00 uno\r\n";
        assert_eq!(
            reemplazar_entrada(texto, dia(14), 1, "nuevo").unwrap(),
            "## 2026-12-14\r\n\r\n- 09:00 nuevo\r\n"
        );
    }

    #[test]
    fn reemplazar_deja_el_texto_en_una_linea() {
        let nuevo = reemplazar_entrada(TEXTO, dia(14), 1, "a\nb").unwrap();
        assert!(nuevo.contains("- 09:00 a b\n"));
    }

    #[test]
    fn reemplazar_con_indice_inexistente_da_error() {
        assert!(reemplazar_entrada(TEXTO, dia(14), 0, "x").is_err());
        assert!(reemplazar_entrada(TEXTO, dia(14), 3, "x").is_err());
    }

    // --- eliminar y actualizar sobre fichero ---

    #[test]
    fn eliminar_guarda_copia_y_no_deja_temporal() {
        let ruta = ruta_de_prueba("eliminar");
        fs::write(&ruta, TEXTO).unwrap();

        eliminar(&ruta, dia(15), 1).unwrap();

        assert_eq!(
            fs::read_to_string(&ruta).unwrap(),
            "## 2026-12-14\n\n- 09:00 uno\n- 10:00 dos\n"
        );
        assert_eq!(
            fs::read_to_string(con_sufijo(&ruta, ".bak")).unwrap(),
            TEXTO
        );
        assert!(!con_sufijo(&ruta, ".tmp").exists());
        fs::remove_file(con_sufijo(&ruta, ".bak")).unwrap();
        fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn actualizar_cambia_el_fichero() {
        let ruta = ruta_de_prueba("actualizar");
        fs::write(&ruta, TEXTO).unwrap();

        actualizar(&ruta, dia(15), 1, "otro").unwrap();

        assert!(
            fs::read_to_string(&ruta)
                .unwrap()
                .contains("- 08:00 otro\n")
        );
        fs::remove_file(con_sufijo(&ruta, ".bak")).unwrap();
        fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn eliminar_con_error_no_toca_nada() {
        let ruta = ruta_de_prueba("error");
        fs::write(&ruta, TEXTO).unwrap();

        assert!(eliminar(&ruta, dia(14), 9).is_err());

        assert_eq!(fs::read_to_string(&ruta).unwrap(), TEXTO);
        assert!(!con_sufijo(&ruta, ".bak").exists());
        fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn eliminar_en_fichero_inexistente_falla() {
        let ruta = ruta_de_prueba("inexistente");
        assert!(eliminar(&ruta, dia(14), 1).is_err());
        assert!(!ruta.exists());
    }
}
