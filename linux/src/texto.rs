//! Números, tiempos y fechas como se escriben en español.
use crate::sesion::ahora;

pub fn tiempo(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

pub fn largo(ms: u64) -> String {
    let min = (ms + 30_000) / 60_000;
    if ms < 3_600_000 {
        format!("{} min {} s", ms / 60_000, ms % 60_000 / 1000)
    } else {
        format!("{} h {} min", min / 60, min % 60)
    }
}

pub fn numero(n: u64) -> String {
    let t = n.to_string();
    let mut s = String::with_capacity(t.len() + t.len() / 3);
    for (i, c) in t.chars().enumerate() {
        if i > 0 && (t.len() - i) % 3 == 0 {
            s.push('.');
        }
        s.push(c);
    }
    s
}

pub fn canciones(n: u64) -> String {
    if n == 1 { "1 canción".into() } else { format!("{} canciones", numero(n)) }
}

const MESES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];

/// Días desde 1970 de una fecha (el algoritmo de Howard Hinnant).
fn dias(a: i64, m: i64, d: i64) -> i64 {
    let a = if m <= 2 { a - 1 } else { a };
    let era = a.div_euclid(400);
    let ya = a - era * 400;
    let md = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146_097 + ya * 365 + ya / 4 - ya / 100 + md - 719_468
}

/// Segundos desde 1970 de «2026-11-24T20:38:03Z».
fn momento(iso: &str) -> Option<i64> {
    let n = |r: std::ops::Range<usize>| iso.get(r).and_then(|s| s.parse::<i64>().ok());
    let d = dias(n(0..4)?, n(5..7)?, n(8..10)?);
    Some(d * 86_400 + n(11..13).unwrap_or(0) * 3600 + n(14..16).unwrap_or(0) * 60 + n(17..19).unwrap_or(0))
}

pub fn hace(iso: &str) -> String {
    let Some(m) = momento(iso) else { return String::new() };
    let s = ahora() as i64 - m;
    match s / 86_400 {
        d if d < 0 || s < 3600 => "ahora mismo".into(),
        0 if s < 7200 => "hace 1 hora".into(),
        0 => format!("hace {} horas", s / 3600),
        1 => "ayer".into(),
        d if d < 7 => format!("hace {d} días"),
        d if d < 14 => "hace 1 semana".into(),
        d if d < 28 => format!("hace {} semanas", d / 7),
        _ => {
            let mes = iso.get(5..7).and_then(|x| x.parse::<usize>().ok()).unwrap_or(1).clamp(1, 12);
            format!("{} {} {}", iso.get(8..10).unwrap_or("").trim_start_matches('0'), &MESES[mes - 1][..3], iso.get(0..4).unwrap_or(""))
        }
    }
}

pub fn fecha(iso: &str) -> String {
    let mes = iso.get(5..7).and_then(|x| x.parse::<usize>().ok()).filter(|m| (1..=12).contains(m));
    match (iso.get(8..10), mes, iso.get(0..4)) {
        (Some(d), Some(m), Some(a)) => format!("{} de {} de {a}", d.trim_start_matches('0'), MESES[m - 1]),
        _ => iso.get(0..4).unwrap_or("").into(),
    }
}

/// La hora del día en este ordenador, de 0 a 23.
pub fn hora() -> u32 {
    #[cfg(unix)]
    unsafe {
        let t = ahora() as libc::time_t;
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        tm.tm_hour as u32
    }
    #[cfg(not(unix))]
    {
        ((ahora() + 3600) % 86_400 / 3600) as u32
    }
}

pub fn saludo() -> &'static str {
    match hora() {
        6..=12 => "Buenos días",
        13..=20 => "Buenas tardes",
        _ => "Buenas noches",
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn tiempos_y_numeros() {
        assert_eq!(tiempo(210_000), "3:30");
        assert_eq!(tiempo(3_725_000), "1:02:05");
        assert_eq!(largo(9_720_000), "2 h 42 min");
        assert_eq!(largo(65_000), "1 min 5 s");
        assert_eq!(numero(25838491), "25.838.491");
        assert_eq!(numero(999), "999");
    }

    #[test]
    fn fechas() {
        assert_eq!(momento("1970-01-02T00:00:01Z"), Some(86_401));
        assert_eq!(momento("2026-11-24T00:00:00Z"), Some(1_795_478_400));
        assert_eq!(fecha("2018-11-02T00:00:00Z"), "2 de noviembre de 2018");
        assert_eq!(hace("2018-11-02T00:00:00Z"), "2 nov 2018");
    }
}
