//! Lo que suena y lo que va después.
use crate::spotify::Pista;
use serde_json::{json, Value};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Repetir {
    #[default]
    No,
    Todo,
    Una,
}

impl Repetir {
    pub fn texto(self) -> &'static str {
        match self {
            Repetir::No => "no",
            Repetir::Todo => "todo",
            Repetir::Una => "una",
        }
    }
    pub fn de(t: &str) -> Repetir {
        match t {
            "todo" => Repetir::Todo,
            "una" => Repetir::Una,
            _ => Repetir::No,
        }
    }
    pub fn otro(self) -> Repetir {
        match self {
            Repetir::No => Repetir::Todo,
            Repetir::Todo => Repetir::Una,
            Repetir::Una => Repetir::No,
        }
    }
}

/// De dónde sale la música: la lista, el álbum, la búsqueda…
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contexto {
    pub uri: String,
    pub nombre: String,
}

#[derive(Default)]
pub struct Cola {
    pub lista: Vec<Arc<Pista>>,
    /// Por dónde se va: posiciones de `lista`, en el orden en que suenan.
    pub orden: Vec<u32>,
    pub sitio: usize,
    /// Lo que se ha puesto en la cola a mano; suena antes que lo demás.
    pub manual: Vec<Arc<Pista>>,
    pub actual: Option<Arc<Pista>>,
    pub de_manual: bool,
    pub contexto: Contexto,
    pub aleatorio: bool,
    pub repetir: Repetir,
    pub oidas: Vec<Arc<Pista>>,
    semilla: u64,
}

pub enum Sigue {
    Esta(Arc<Pista>),
    /// No queda nada: se puede seguir con parecidas.
    Nada,
}

impl Cola {
    pub fn nueva(semilla: u64) -> Cola {
        Cola { semilla: semilla | 1, ..Default::default() }
    }

    fn azar(&mut self, n: usize) -> usize {
        // xorshift: para barajar canciones sobra
        self.semilla ^= self.semilla << 13;
        self.semilla ^= self.semilla >> 7;
        self.semilla ^= self.semilla << 17;
        (self.semilla % n.max(1) as u64) as usize
    }

    fn barajar(&mut self, primero: Option<usize>) -> Vec<u32> {
        let mut o: Vec<u32> = (0..self.lista.len() as u32).filter(|i| Some(*i as usize) != primero).collect();
        for i in (1..o.len()).rev() {
            let j = self.azar(i + 1);
            o.swap(i, j);
        }
        if let Some(p) = primero {
            o.insert(0, p as u32);
        }
        o
    }

    /// Empieza una lista por [indice], o por cualquiera si no se dice y está en aleatorio.
    pub fn poner(&mut self, lista: Vec<Arc<Pista>>, indice: Option<usize>, contexto: Contexto) -> Option<Arc<Pista>> {
        if lista.is_empty() {
            return None;
        }
        self.lista = lista;
        let i = match indice {
            Some(i) => i.min(self.lista.len() - 1),
            None if self.aleatorio => {
                let n = self.lista.len();
                self.azar(n)
            }
            None => 0,
        };
        self.contexto = contexto;
        if self.aleatorio {
            self.orden = self.barajar(Some(i));
            self.sitio = 0;
        } else {
            self.orden = (0..self.lista.len() as u32).collect();
            self.sitio = i;
        }
        self.de_manual = false;
        let p = self.lista[i].clone();
        self.suena(p.clone());
        Some(p)
    }

    /// Más canciones de la misma lista, que han llegado después.
    pub fn anadir(&mut self, mas: Vec<Arc<Pista>>) {
        let desde = self.lista.len();
        self.lista.extend(mas);
        for n in desde..self.lista.len() {
            if self.aleatorio {
                let queda = self.orden.len().saturating_sub(self.sitio + 1);
                let a = self.sitio + 1 + self.azar(queda + 1);
                self.orden.insert(a.min(self.orden.len()), n as u32);
            } else {
                self.orden.push(n as u32);
            }
        }
    }

    fn suena(&mut self, p: Arc<Pista>) {
        if let Some(a) = self.actual.replace(p) {
            self.oidas.retain(|x| x.id != a.id);
            self.oidas.insert(0, a);
            self.oidas.truncate(40);
        }
    }

    fn en(&self, s: usize) -> Option<Arc<Pista>> {
        self.orden.get(s).and_then(|i| self.lista.get(*i as usize)).cloned()
    }

    /// La que viene; con [sin_una], sin hacer caso de «repetir esta».
    pub fn proxima(&self, sin_una: bool) -> Option<Arc<Pista>> {
        if !sin_una && self.repetir == Repetir::Una {
            return self.actual.clone();
        }
        if let Some(p) = self.manual.first() {
            return Some(p.clone());
        }
        self.en(self.sitio + 1).or_else(|| if self.repetir == Repetir::Todo { self.en(0) } else { None })
    }

    pub fn por_venir(&self, cuantas: usize) -> Vec<Arc<Pista>> {
        (self.sitio + 1..self.orden.len()).take(cuantas).filter_map(|s| self.en(s)).collect()
    }

    pub fn siguiente(&mut self) -> Sigue {
        if !self.manual.is_empty() {
            let p = self.manual.remove(0);
            self.de_manual = true;
            self.suena(p.clone());
            return Sigue::Esta(p);
        }
        if self.sitio + 1 < self.orden.len() {
            self.sitio += 1;
        } else if self.repetir == Repetir::Todo && !self.orden.is_empty() {
            if self.aleatorio {
                self.orden = self.barajar(None);
            }
            self.sitio = 0;
        } else {
            return Sigue::Nada;
        }
        self.de_manual = false;
        match self.en(self.sitio) {
            Some(p) => {
                self.suena(p.clone());
                Sigue::Esta(p)
            }
            None => Sigue::Nada,
        }
    }

    pub fn anterior(&mut self) -> Option<Arc<Pista>> {
        if self.de_manual {
            self.de_manual = false;
        } else if self.sitio > 0 {
            self.sitio -= 1;
        } else if self.repetir == Repetir::Todo {
            self.sitio = self.orden.len().saturating_sub(1);
        } else {
            return None;
        }
        let p = self.en(self.sitio)?;
        self.suena(p.clone());
        Some(p)
    }

    /// Salta a una de las que vienen después.
    pub fn ir(&mut self, cuanto: usize) -> Option<Arc<Pista>> {
        let p = self.en(self.sitio + cuanto)?;
        self.sitio += cuanto;
        self.de_manual = false;
        self.suena(p.clone());
        Some(p)
    }
    pub fn ir_manual(&mut self, i: usize) -> Option<Arc<Pista>> {
        if i >= self.manual.len() {
            return None;
        }
        let p = self.manual.remove(i);
        self.de_manual = true;
        self.suena(p.clone());
        Some(p)
    }

    pub fn poner_aleatorio(&mut self, si: bool) {
        self.aleatorio = si;
        let Some(ahora) = self.orden.get(self.sitio).map(|i| *i as usize) else { return };
        if si {
            self.orden = self.barajar(Some(ahora));
            self.sitio = 0;
        } else {
            self.orden = (0..self.lista.len() as u32).collect();
            self.sitio = ahora;
        }
    }

    // ── Seguir donde se dejó ──

    pub fn a_json(&self, segundos: f32) -> Value {
        let Some(a) = &self.actual else { return Value::Null };
        let desde = self.sitio.saturating_sub(10);
        let tramo: Vec<Value> = self.orden.iter().skip(desde).take(150).filter_map(|i| self.lista.get(*i as usize)).map(|p| p.a_json()).collect();
        json!({ "actual": a.a_json(), "segundos": segundos as u32, "lista": tramo, "sitio": self.sitio - desde, "de_manual": self.de_manual,
            "manual": self.manual.iter().take(60).map(|p| p.a_json()).collect::<Vec<_>>(), "uri": self.contexto.uri, "nombre": self.contexto.nombre })
    }

    pub fn recuperar(&mut self, v: &Value) -> Option<f32> {
        let leer = |v: &Value| -> Vec<Arc<Pista>> { v.as_array().map(|a| a.iter().filter_map(Pista::de_json).map(Arc::new).collect()).unwrap_or_default() };
        let a = Arc::new(Pista::de_json(&v["actual"])?);
        self.lista = leer(&v["lista"]);
        if self.lista.is_empty() {
            self.lista = vec![a.clone()];
        }
        self.orden = (0..self.lista.len() as u32).collect();
        self.sitio = (v["sitio"].as_u64().unwrap_or(0) as usize).min(self.lista.len() - 1);
        self.manual = leer(&v["manual"]);
        self.de_manual = v["de_manual"].as_bool().unwrap_or(false);
        self.contexto = Contexto { uri: v["uri"].as_str().unwrap_or("").into(), nombre: v["nombre"].as_str().unwrap_or("").into() };
        self.actual = Some(a);
        Some(v["segundos"].as_f64().unwrap_or(0.0) as f32)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn lista(n: usize) -> Vec<Arc<Pista>> {
        (0..n).map(|i| Arc::new(Pista { id: format!("{i}"), nombre: format!("c{i}"), ..Default::default() })).collect()
    }
    fn id(s: Sigue) -> String {
        match s {
            Sigue::Esta(p) => p.id.clone(),
            Sigue::Nada => "nada".into(),
        }
    }

    #[test]
    fn en_orden_hasta_el_final() {
        let mut c = Cola::nueva(7);
        c.poner(lista(3), Some(1), Contexto::default());
        assert_eq!(c.actual.as_ref().unwrap().id, "1");
        assert_eq!(id(c.siguiente()), "2");
        assert_eq!(id(c.siguiente()), "nada");
        assert_eq!(c.anterior().unwrap().id, "1");
    }

    #[test]
    fn repetir_todo_vuelve_al_principio() {
        let mut c = Cola::nueva(7);
        c.repetir = Repetir::Todo;
        c.poner(lista(2), Some(1), Contexto::default());
        assert_eq!(c.proxima(false).unwrap().id, "0");
        assert_eq!(id(c.siguiente()), "0");
    }

    #[test]
    fn repetir_una_se_anuncia_a_si_misma() {
        let mut c = Cola::nueva(7);
        c.poner(lista(3), Some(0), Contexto::default());
        c.repetir = Repetir::Una;
        assert_eq!(c.proxima(false).unwrap().id, "0");
        assert_eq!(c.proxima(true).unwrap().id, "1");
    }

    #[test]
    fn la_cola_a_mano_va_delante_y_luego_sigue() {
        let mut c = Cola::nueva(7);
        c.poner(lista(3), Some(0), Contexto::default());
        c.manual.push(Arc::new(Pista { id: "x".into(), ..Default::default() }));
        assert_eq!(id(c.siguiente()), "x");
        assert_eq!(id(c.siguiente()), "1");
        assert_eq!(c.oidas.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["x", "0"]);
    }

    #[test]
    fn el_aleatorio_toca_todas_una_vez() {
        let mut c = Cola::nueva(99);
        c.aleatorio = true;
        c.poner(lista(40), Some(5), Contexto::default());
        let mut v = vec![c.actual.clone().unwrap().id.clone()];
        while let Sigue::Esta(p) = c.siguiente() {
            v.push(p.id.clone());
        }
        assert_eq!(v[0], "5");
        let mut u = v.clone();
        u.sort();
        u.dedup();
        assert_eq!(u.len(), 40);
        assert_eq!(v.len(), 40);
    }

    #[test]
    fn quitar_el_aleatorio_sigue_desde_la_que_suena() {
        let mut c = Cola::nueva(3);
        c.aleatorio = true;
        c.poner(lista(10), Some(4), Contexto::default());
        c.poner_aleatorio(false);
        assert_eq!(id(c.siguiente()), "5");
    }

    #[test]
    fn lo_que_llega_tarde_entra_en_la_cola() {
        let mut c = Cola::nueva(3);
        c.poner(lista(2), Some(0), Contexto::default());
        c.anadir(lista(5)[2..].to_vec());
        assert_eq!(c.orden, [0, 1, 2, 3, 4]);
        c.aleatorio = true;
        c.poner(lista(2), Some(0), Contexto::default());
        c.anadir(lista(6)[2..].to_vec());
        let mut o = c.orden.clone();
        assert_eq!(o[0], 0);
        o.sort();
        assert_eq!(o, [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn se_guarda_y_se_recupera() {
        let mut c = Cola::nueva(3);
        c.poner(lista(60), Some(30), Contexto { uri: "u".into(), nombre: "n".into() });
        let v = c.a_json(42.7);
        let mut d = Cola::nueva(1);
        assert_eq!(d.recuperar(&v), Some(42.0));
        assert_eq!(d.actual.as_ref().unwrap().id, "30");
        assert_eq!(id(d.siguiente()), "31");
        assert_eq!(d.contexto, c.contexto);
    }
}
