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