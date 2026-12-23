//! Decide qué hacer con cada tecla. No toca el sistema, así que se puede probar entero.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]
use crate::{config::Config, distribucion::Dist, motor::{Diccionario, Forma, Modo, Tecleo, Via, CURSOR}};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Accion { Pasar(u16, i32), Borrar(usize), Escribir(String), Izquierda(usize), Entrar, Salir, Bloqueado, Menu, Deletreada(String), Pegado(bool) }

const CTRL: [u16; 2] = [29, 97];
const SHIFT: [u16; 2] = [42, 54];
const ALT: [u16; 2] = [56, 100];
const META: [u16; 2] = [125, 126];
const ESC: u16 = 1; const BORRAR: u16 = 14; const TAB: u16 = 15; const ENTER: u16 = 28; const ENTER_NUM: u16 = 96; const ESPACIO: u16 = 57; const MAYUS: u16 = 58; const APOSTROFO: u16 = 40; const CORCHETE: u16 = 26; const PEGAR: u16 = 27; const DELETREAR: u16 = 41;

fn modif(c: u16) -> u8 { if CTRL.contains(&c) { 1 } else if SHIFT.contains(&c) { 2 } else if ALT.contains(&c) { 4 } else if META.contains(&c) { 8 } else { 0 } }
/// Letra de la tecla física, en posición de teclado inglés.
pub fn fisica(c: u16) -> Option<char> {
    Some(match c {
        16..=25 => b"QWERTYUIOP"[c as usize - 16] as char, 30..=38 => b"ASDFGHJKL"[c as usize - 30] as char, 44..=50 => b"ZXCVBNM"[c as usize - 44] as char,
        39 => ';', 40 => '\'', 2..=10 => (b'1' + (c - 2) as u8) as char, 11 => '0', _ => return None,
    })
}

pub struct Nucleo {
    pub activo: bool, pub bloqueado: bool, pub cfg: Config, pub forma: Forma, pub dist: Dist, pub dic: Diccionario,
    pub caps: bool,
    abajo: HashSet<(usize, u16)>, pasadas: HashSet<(usize, u16)>, mods_max: u8, solo_mods: bool,
    buf: Tecleo, letras: Option<String>, may: bool, en_acorde: HashSet<(usize, u16)>,
    texto: String, hist: Vec<String>, auto: bool,
    /// Números ya escritos cuya tecla quizá sigue abajo, y el texto que quedó.
    nums: Vec<(usize, u16, char)>, nums_texto: String,
    /// `]`: una vez une lo que sigue; dos veces deja todo pegado hasta otro `]`.
    corchete: bool, cerrada: bool, pegado: bool, pega_golpe: bool, falta: bool,
    /// Todo junto: `]` presionada sola. Actúa al soltarla, por si viene un golpe con ella.
    corchete_abajo: Option<(usize, bool)>,
}
impl Nucleo {
    pub fn nuevo(cfg: Config, dist: Dist, dic: Diccionario) -> Self {
        Self { activo: false, bloqueado: false, forma: cfg.forma(None), cfg, dist, dic, caps: false, abajo: HashSet::new(), pasadas: HashSet::new(), mods_max: 0, solo_mods: true, buf: Tecleo::default(), letras: None, may: false,
            en_acorde: HashSet::new(), texto: String::new(), hist: vec![], auto: false,
            nums: vec![], nums_texto: String::new(), corchete: false, cerrada: false, pegado: false, pega_golpe: false, falta: false, corchete_abajo: None }
    }
    fn espacio(&self) -> bool { !self.pegado && !self.pega_golpe && self.cfg.espacio_auto && self.dic.paquete.auto }
    /// La tecla se dejó pasar y sigue presionada.
    #[cfg_attr(target_os = "linux", allow(dead_code))]
    pub fn pasada(&self, cod: u16) -> bool { self.pasadas.iter().any(|x| x.1 == cod) }
    pub fn nada_presionado(&self) -> bool { self.abajo.is_empty() }
    fn mods(&self) -> u8 { self.abajo.iter().fold(0, |m, x| m | modif(x.1)) }
    /// Se perdió la posición del cursor (clic, flechas, otra ventana): no borrar nada a ciegas.
    pub fn olvidar(&mut self) { self.texto.clear(); self.hist.clear(); self.auto = false; self.corchete = false; self.falta = false; }
    fn limpiar(&mut self) { self.buf = Tecleo::default(); self.letras = None; self.may = false; self.en_acorde.clear(); self.pega_golpe = false; self.corchete_abajo = None; }
    pub fn desconectado(&mut self, dev: usize) -> Vec<Accion> {
        let v = self.pasadas.iter().filter(|x| x.0 == dev).map(|x| Accion::Pasar(x.1, 0)).collect();
        self.abajo.retain(|x| x.0 != dev); self.pasadas.retain(|x| x.0 != dev); self.en_acorde.retain(|x| x.0 != dev);
        v
    }
    /// Teclas de la palabra que se está escribiendo.
    pub fn pendiente(&self) -> String { match &self.letras { Some(l) => format!("~{l}"), None => self.buf.teclas.clone() } }
    /// Cambia de modo según el teclado, pero nunca a media palabra.
    pub fn usar(&mut self, f: Forma) { if f != self.forma && self.buf.vacio() && self.letras.is_none() && self.en_acorde.is_empty() { self.forma = f; } }
    /// Palabra que saldría si se cerrara ahora.
    pub fn sale(&self) -> Option<String> { self.resuelve(&self.buf) }
    /// Letras y números juntos son una palabra si alguna los usa. Si no, la palabra lleva los números pegados: casa25.
    fn resuelve(&self, t: &Tecleo) -> Option<String> {
        let (a, m, z) = t.sin_numeros();
        if a.is_empty() && z.is_empty() { return self.dic.buscar_modo(t, self.forma).map(|x| x.0); }
        if let Some(x) = self.dic.propio(t, self.forma) { return Some(x.0); }
        if a.len() + z.len() <= 2 || m.teclas.ends_with('H') { if let Some((w, v)) = self.dic.buscar_comun(t, self.forma) { if v != Via::Deducida { return Some(w); } } }
        self.dic.buscar_modo(&m, self.forma).map(|x| format!("{a}{}{z}", x.0))
    }
    pub fn soltar_todo(&mut self) { self.abajo.clear(); self.pasadas.clear(); self.en_acorde.clear(); if self.forma.modo == Modo::Junto { self.buf = Tecleo::default(); } }
    pub fn reiniciar(&mut self) { self.limpiar(); self.olvidar(); self.pegado = false; }

    /// `val`: 1 presiona, 0 suelta, 2 repite. `tomado`: el programa controla ese teclado.
    pub fn evento(&mut self, dev: usize, cod: u16, val: i32, tomado: bool) -> Vec<Accion> {
        let mut o = vec![];
        if val == 2 { return o; }
        let m = modif(cod);
        if val == 1 {
            if self.abajo.is_empty() { self.mods_max = 0; self.solo_mods = true; }
            self.abajo.insert((dev, cod));
            if m == 0 { self.solo_mods = false; } else { self.mods_max |= m; }
        } else { self.abajo.remove(&(dev, cod)); }
        if tomado { if val == 1 { self.presiona(dev, cod, m, &mut o); } else { self.suelta(dev, cod, &mut o); } }
        if val == 0 && self.abajo.is_empty() && self.solo_mods {
            match std::mem::take(&mut self.mods_max) {
                13 => { // Meta + Ctrl + Alt
                    self.reiniciar();
                    if !self.activo { self.activo = true; o.push(Accion::Entrar); } else if self.bloqueado { o.push(Accion::Bloqueado); } else { self.activo = false; o.push(Accion::Salir); }
                }
                11 => o.push(Accion::Menu), // Meta + Ctrl + Shift
                _ => {}
            }
        }
        o
    }
    fn pasa(&mut self, dev: usize, cod: u16, o: &mut Vec<Accion>) { self.pasadas.insert((dev, cod)); o.push(Accion::Pasar(cod, 1)); }
    fn suelta(&mut self, dev: usize, cod: u16, o: &mut Vec<Accion>) {
        if cod == PEGAR { if let Some((_, otra)) = self.corchete_abajo.take_if(|x| x.0 == dev) { return self.pega(otra, o); } }
        if self.pasadas.remove(&(dev, cod)) { o.push(Accion::Pasar(cod, 0)); }
        if !self.en_acorde.remove(&(dev, cod)) || !self.en_acorde.is_empty() { return; }
        // En código, ; y ' solos escriben su signo
        if self.dic.paquete.signos_libres && matches!(self.buf.teclas.as_str(), ";" | "'") {
            self.buf = Tecleo::default();
            if let Some(c) = self.dist.letra(cod, false) { let t = format!("{}{c}", self.texto); self.pon(t, o); self.auto = false; }
            return;
        }
        if self.forma.modo == Modo::Junto {
            if !self.buf.vacio() { self.cierra(false, o); self.corchete = self.pega_golpe; }
            self.pega_golpe = false;
        }
    }
    fn presiona(&mut self, dev: usize, cod: u16, m: u8, o: &mut Vec<Accion>) {
        if m != 0 { return self.pasa(dev, cod, o); }
        if cod == MAYUS { self.caps = !self.caps; return; }
        let mods = self.mods();
        if mods & 13 != 0 { self.olvidar(); return self.pasa(dev, cod, o); } // Ctrl, Alt o Meta: atajo normal
        let shift = mods & 2 != 0;
        let junto = self.forma.modo == Modo::Junto;
        let pend = !self.buf.vacio() || self.letras.is_some();
        let corchete = std::mem::take(&mut self.corchete); let cerrada = std::mem::take(&mut self.cerrada);
        if cod == PEGAR && !shift && self.dic.paquete.auto && self.letras.as_deref() != Some("") {
            if junto && !pend { self.corchete_abajo = Some((dev, corchete)); return; }
            if !self.en_acorde.is_empty() && junto { self.pega_golpe = true; return; } // dentro del golpe: sale al soltar
            return self.pega(corchete, o);
        }
        match cod {
            ESPACIO if cerrada && !pend && !shift => return, // ` ya puso el espacio
            ESPACIO => { if !junto || self.en_acorde.is_empty() { self.cierra(shift, o); } return; }
            BORRAR => {
                if let Some(l) = &mut self.letras { if l.pop().is_none() { self.letras = None; } return; }
                if self.buf.quita() { return; }
                let mut t = self.texto.clone(); if t.pop().is_some() { self.hist.push(std::mem::replace(&mut self.texto, t)); }
                self.auto = false;
                return self.pasa(dev, cod, o);
            }
            ESC => { self.reiniciar(); return self.pasa(dev, cod, o); }
            ENTER | ENTER_NUM | TAB => {
                if pend { self.cierra(shift, o); }
                if self.auto { let t = self.texto[..self.texto.len() - 1].to_string(); self.pon(t, o); }
                self.olvidar(); self.pegado = false;
                return self.pasa(dev, cod, o);
            }
            _ => {}
        }
        // ` abre y cierra lo que va tal cual, tecla por tecla: números largos, nombres, correos. En JavaScript lleva Shift.
        if cod == DELETREAR && (shift || !self.dic.paquete.acento_grave) {
            if self.letras.is_some() { if self.letras.as_deref() == Some("") { self.letras = None; } else { self.cierra(false, o); self.cerrada = self.auto; } return; }
            if junto && !self.en_acorde.is_empty() { return; }
            if pend { self.cierra(false, o); }
            self.letras = Some(String::new());
            return;
        }
        let letra = self.dist.letra(cod, shift);
        if self.letras.is_some() {
            let l = self.letras.as_mut().unwrap();
            if cod == APOSTROFO && !shift {
                if let Some(c) = l.chars().last().and_then(|c| Some(match c { 'a' => 'á', 'e' => 'é', 'i' => 'í', 'o' => 'ó', 'u' => 'ú', 'n' => 'ñ', 'A' => 'Á', 'E' => 'É', 'I' => 'Í', 'O' => 'Ó', 'U' => 'Ú', 'N' => 'Ñ', _ => return None })) { l.pop(); l.push(c); return; }
            }
            if let Some(c) = letra { if self.caps { l.extend(c.to_uppercase()) } else { l.push(c) } }
            return;
        }
        let f = fisica(cod);
        let dig = f.is_some_and(|c| c.is_ascii_digit());
        // Un número que se adelantó al resto del golpe todavía puede ser parte de la palabra
        if !dig && f.is_some_and(|c| (c.is_ascii_alphabetic() && c != 'H') || (!shift && !self.dic.paquete.signos_libres)) && self.buf.vacio() { self.recoge_numeros(o); }
        let vacio = self.buf.vacio();
        let suelto = self.en_acorde.is_empty(); // nada más presionado: empieza otro golpe
        let libres = self.dic.paquete.signos_libres;
        let signo = vacio && shift && matches!(f, Some(';' | '\''));
        let k = if cod == CORCHETE && !shift && self.dic.paquete.frases && (vacio || (self.forma.modo != Modo::Teclas && !suelto)) { Some('[') } else if dig && (shift || vacio) || signo || (vacio && !shift && libres && self.forma.modo == Modo::Teclas && matches!(f, Some(';' | '\''))) { None } else { f };
        if let Some(k) = k {
            if self.buf.teclas.chars().all(|c| c.is_ascii_digit()) { self.may = shift; }
            if self.corchete_abajo.take().is_some() { self.pega_golpe = true; }
            self.en_acorde.insert((dev, cod));
            self.buf.agrega(k, suelto || self.forma.modo == Modo::Teclas);
            return;
        }
        if !self.buf.vacio() { self.cierra(false, o); }
        match letra {
            Some(c) => {
                if ",.;:?!)".contains(c) {
                    let mut t = self.texto.clone();
                    if self.auto { t.pop(); }
                    let num = t.ends_with(|x: char| x.is_ascii_digit());
                    t.push(c);
                    let auto = self.espacio() && !num && !t.trim_end_matches(c).is_empty();
                    if auto { t.push(' '); }
                    self.pon(t, o); self.auto = auto;
                } else {
                    if self.falta && !self.texto.is_empty() && !self.texto.ends_with(' ') { let t = format!("{} ", self.texto); self.pon(t, o); }
                    self.falta = false;
                    let t = format!("{}{c}", self.texto); self.pon(t, o);
                    if dig && !shift { if self.nums_texto != self.texto[..self.texto.len() - 1] { self.nums.clear(); } self.nums.push((dev, cod, c)); self.nums_texto = self.texto.clone(); }
                    self.auto = false;
                }
            }
            None => { self.olvidar(); self.pasa(dev, cod, o); }
        }
    }
    /// Cierra sin espacio y une lo que sigue. Dos veces: todo pegado. Una más: vuelve a lo normal.
    fn pega(&mut self, otra: bool, o: &mut Vec<Accion>) {
        let fijo = self.pegado;
        if !self.buf.vacio() || self.letras.is_some() { self.pega_golpe = true; self.cierra(false, o); self.pega_golpe = false; }
        else if self.auto { let t = self.texto[..self.texto.len() - 1].to_string(); self.pon(t, o); self.auto = false; }
        self.corchete = !fijo && !otra;
        self.falta = fijo;
        if fijo || otra { self.pegado = !fijo; o.push(Accion::Pegado(!fijo)); }
    }
    /// Quita del texto los números cuyas teclas siguen abajo y los pasa al golpe.
    fn recoge_numeros(&mut self, o: &mut Vec<Accion>) {
        let v = std::mem::take(&mut self.nums);
        if self.nums_texto != self.texto { return; }
        // Tecla por tecla basta con que la letra venga justo después
        let n = if self.forma.modo == Modo::Teclas { v.len() } else { v.iter().rev().take_while(|x| self.abajo.contains(&(x.0, x.1))).count() };
        if n == 0 { return; }
        let t = self.texto[..self.texto.len() - n].to_string();
        self.hist.truncate(self.hist.len().saturating_sub(n));
        self.cambia(t, o);
        self.auto = self.texto.ends_with(' ');
        for (i, x) in v[v.len() - n..].iter().enumerate() { if self.abajo.contains(&(x.0, x.1)) { self.en_acorde.insert((x.0, x.1)); } self.buf.agrega(x.2, i == 0 || self.forma.modo == Modo::Teclas); }
    }
    fn cierra(&mut self, todo: bool, o: &mut Vec<Accion>) {
        let (tec, may) = (std::mem::take(&mut self.buf), std::mem::take(&mut self.may));
        let c = tec.teclas.clone();
        let literal = self.letras.is_some();
        let w = if let Some(l) = self.letras.take() {
            if l.is_empty() { return; }
            if l.chars().count() > 1 && l.contains(char::is_alphabetic) && !l.contains('|') && !self.dic.contiene(&l) && !self.dic.propios.iter().any(|p| p.1 == l) { o.push(Accion::Deletreada(l.clone())); }
            l
        } else if c.is_empty() { self.falta = false; let t = format!("{} ", self.texto); self.pon(t, o); self.auto = false; return; }
        else if c == "H" { if let Some(t) = self.hist.pop() { self.cambia(t, o); self.auto = self.texto.ends_with(' '); } return; }
        else if c.ends_with("HH") { return; }
        else if let Some(f) = c.strip_prefix('[') { match self.dic.frase(f) { Some(f) => f.clone(), None => return } }
        else if self.forma.modo != Modo::Teclas && c.contains('[') { match self.dic.frase(&c.replace('[', "")) { Some(f) => f.clone(), None => return } }
        else { match self.resuelve(&tec) { Some(x) => x, None => {
            let a = tec.sin_numeros().0; // los que ya se habían escrito vuelven
            if !a.is_empty() { let t = format!("{}{a}", self.texto); self.pon(t, o); self.auto = false; }
            return;
        } } };
        // Un correo o una página no llevan mayúscula automática
        let tal_cual = (literal && !w.chars().all(char::is_alphabetic)) || w.contains(['@', '_', '/', '.']);
        let (w, atras) = match w.split_once(CURSOR) { Some((a, b)) => (format!("{a}{b}"), b.chars().count()), None => (w, 0) };
        let mut t = self.texto.clone();
        if std::mem::take(&mut self.falta) && !t.is_empty() && !t.ends_with(' ') { t.push(' '); }
        let ult = t.chars().rev().nth(1);
        if self.espacio() && ult.is_some_and(|x| x.is_ascii_digit()) && t.ends_with([',', '.', ':', ';', '?', '!', ')']) { t.push(' '); }
        let frase_nueva = (self.cfg.mayus_auto && self.dic.paquete.auto) && t.ends_with(' ') && t.trim_end().ends_with(['.', '?', '!']);
        if todo || self.caps { t += &w.to_uppercase(); }
        else if may || (frase_nueva && !tal_cual) { let mut x = w.chars(); t.extend(x.next().into_iter().flat_map(char::to_uppercase)); t += x.as_str(); }
        else { t += &w; }
        if self.espacio() { t.push(' '); }
        self.pon(t, o);
        self.auto = self.espacio();
        if atras > 0 { o.push(Accion::Izquierda(atras)); self.olvidar(); }
    }
    fn pon(&mut self, t: String, o: &mut Vec<Accion>) {
        self.hist.push(self.texto.clone());
        self.cambia(t, o);
        if self.texto.len() > 800 { let n = self.texto.char_indices().rev().nth(100).map_or(0, |x| x.0); self.texto.drain(..n); self.hist.clear(); }
    }
    fn cambia(&mut self, t: String, o: &mut Vec<Accion>) {
        let igual: usize = self.texto.chars().zip(t.chars()).take_while(|(a, b)| a == b).map(|x| x.0.len_utf8()).sum();
        let n = self.texto[igual..].chars().count();
        if n > 0 { o.push(Accion::Borrar(n)); }
        if t.len() > igual { o.push(Accion::Escribir(t[igual..].to_string())); }
        self.texto = t;
    }
}
