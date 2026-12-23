//! Parte común de Windows y Mac: recibe cada tecla y decide si pasa, se bloquea o se cambia por texto.
use crate::{config::{self, Config}, distribucion::Dist, ipc, motor::Diccionario, nucleo::{Accion, Nucleo}};
use std::{collections::HashSet, io::Write, process::Child, sync::mpsc::Receiver, time::{Duration, Instant}};

/// Lo que cada sistema debe saber hacer.
pub struct Sistema { pub avisar: fn(&str), pub caps: fn() -> bool, pub dist: fn(&Config) -> Dist, pub antes_del_menu: fn() }
#[derive(Debug, PartialEq)]
pub enum Hacer { Dejar, Bloquear(Vec<Accion>) }
pub struct Central { pub n: Nucleo, s: Sistema, oido: ipc::Oido, menu: Option<Child>, tomado: bool, abajo: HashSet<u16>, nuevo: Option<Receiver<(Config, Diccionario)>>, probar: Option<Instant>, pub salir: bool }

fn abrir_menu() -> Option<Child> { std::env::current_exe().ok().and_then(|x| std::process::Command::new(x).arg("menu").spawn().ok()) }
impl Central {
    pub fn con(mut n: Nucleo, s: Sistema) -> Result<Self, String> {
        n.forma = n.cfg.forma(Some("Teclado"));
        Ok(Central { n, s, oido: ipc::Oido::nuevo()?, menu: None, tomado: false, abajo: HashSet::new(), nuevo: None, probar: None, salir: false })
    }
    pub fn nueva(s: Sistema) -> Result<Self, String> {
        let primera = !config::dir_config().join("config.json").exists();
        let cfg = Config::leer();
        let n = Nucleo::nuevo(cfg.clone(), (s.dist)(&cfg), config::diccionario(&cfg));
        let mut c = Self::con(n, s)?;
        if primera { let _ = cfg.guardar(); c.alternar_menu(); }
        Ok(c)
    }
    fn avisar(&self, siempre: bool, t: &str) { if siempre || self.n.cfg.avisos { (self.s.avisar)(t); } }
    pub fn alternar_menu(&mut self) {
        match self.menu.take() { Some(mut c) => { let _ = c.kill(); let _ = c.wait(); self.n.reiniciar(); } None => { (self.s.antes_del_menu)(); self.menu = abrir_menu(); } }
    }
    pub fn clic(&mut self) { self.n.olvidar(); }
    fn revisar_toma(&mut self) { if self.abajo.is_empty() { self.tomado = self.n.activo && self.menu.is_none(); } }
    pub fn tecla(&mut self, cod: u16, baja: bool) -> Hacer {
        let val = if baja { if self.abajo.insert(cod) { 1 } else { 2 } } else { self.abajo.remove(&cod); 0 };
        self.n.caps = (self.s.caps)();
        if cod == 58 { return Hacer::Dejar; }
        let tomado = self.tomado;
        if val == 2 { return if !tomado || self.n.pasada(cod) { Hacer::Dejar } else { Hacer::Bloquear(vec![]) }; }
        let mut o = vec![];
        for a in self.n.evento(0, cod, val, tomado) {
            match a {
                Accion::Entrar => { if self.n.cfg.distribucion == "auto" { self.n.dist = (self.s.dist)(&self.n.cfg); } let p = config::perfil(); self.avisar(false, &if p == config::PRINCIPAL { format!("Steno activado: {}", self.n.cfg.idioma) } else { format!("Steno activado: {}, perfil {p}", self.n.cfg.idioma) }); }
                Accion::Pegado(si) => self.avisar(false, if si { "Todo pegado, sin espacios. Presiona ] para volver." } else { "Espacios normales" }),
                Accion::Salir => self.avisar(false, "Teclado normal"),
                Accion::Bloqueado => self.avisar(true, "Steno bloqueado. Desbloquéalo en el menú."),
                Accion::Menu => self.alternar_menu(),
                Accion::Deletreada(w) => if self.n.cfg.sugerir { let mut s = config::sugerencias(&self.n.cfg.idioma); *s.entry(w).or_insert(0) += 1; let _ = config::guardar_sugerencias(&self.n.cfg.idioma, &s); },
                a => o.push(a),
            }
        }
        self.revisar_toma();
        if !tomado || o == [Accion::Pasar(cod, val)] { Hacer::Dejar } else { Hacer::Bloquear(o) }
    }
    /// Se llama varias veces por segundo. Devuelve texto para escribir, si hay.
    pub fn tick(&mut self) -> Vec<Accion> {
        let mut o = vec![];
        if let Some(c) = &mut self.menu { if let Ok(Some(st)) = c.try_wait() { self.menu = None; if !st.success() { self.avisar(true, "No se pudo abrir la ventana del menú."); } self.n.reiniciar(); } }
        if let Some((c, d)) = self.nuevo.as_ref().and_then(|r| r.try_recv().ok()) { self.nuevo = None; self.n.dist = (self.s.dist)(&c); self.n.dic = d; self.n.forma = c.forma(Some("Teclado")); self.n.cfg = c; self.n.reiniciar(); }
        if self.probar.is_some_and(|t| t <= Instant::now()) { self.probar = None; o.push(Accion::Escribir("niño, acción, ¿pingüino? ¡Ñandú!".into())); }
        while let Some((orden, mut s)) = self.oido.orden() {
            let n = &mut self.n;
            let r: String = match orden.as_str() {
                "estado" => serde_json::json!({"activo": n.activo, "bloqueado": n.bloqueado, "idioma": n.cfg.idioma, "perfil": config::perfil(), "ultimo": "Teclado", "distribucion": n.dist.nombre(), "teclados": ["Teclado"]}).to_string(),
                // El diccionario se carga aparte para no frenar el teclado
                "recargar" => { let (tx, rx) = std::sync::mpsc::channel(); std::thread::spawn(move || { let c = Config::leer(); let d = config::diccionario(&c); let _ = tx.send((c, d)); }); self.nuevo = Some(rx); "ok".into() }
                "alternar" => { n.activo = !n.activo; n.reiniciar(); "ok".into() }
                "normal" => { n.activo = false; n.bloqueado = false; n.reiniciar(); "ok".into() }
                "bloquear" => { n.bloqueado = true; n.activo = true; "ok".into() }
                "desbloquear" => { n.bloqueado = false; "ok".into() }
                "probar" => { self.probar = Some(Instant::now() + Duration::from_secs(2)); "ok".into() }
                "cerrar" => { self.salir = true; ipc::borrar(); "ok".into() }
                _ => "orden desconocida".into(),
            };
            let _ = s.write_all(r.as_bytes());
        }
        self.revisar_toma();
        o
    }
}
