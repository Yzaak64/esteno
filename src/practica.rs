//! Ventana de práctica: lecciones, buscador y escritura libre.
use crate::{config::{self, Config}, demonio::distribucion, ipc::pedir, idioma::Leccion, motor::*, nucleo::{fisica, Accion, Nucleo}};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Key, Rect, RichText, Rounding, Stroke, Ui};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

const INI: Color32 = Color32::from_rgb(31, 94, 255);
const PULGAR_IZQ: Color32 = Color32::from_rgb(38, 198, 190);
const PULGAR_DER: Color32 = Color32::from_rgb(255, 122, 48);
const FIN: Color32 = Color32::from_rgb(255, 194, 26);
const GRIS: Color32 = Color32::from_rgb(90, 90, 100);
const FILAS: [(&str, f32); 4] = [("~1234567890", -1.4), ("QWERTYUIOP[", 0.0), ("ASDFGHJKL;'", 0.25), ("XCVBNM", 1.75)];
/// Golpes más usados de 2, 3 y 4 teclas, para probar el teclado.
const COMBOS: [&str; 16] = ["DN", "RC", "SN", "NK", "N;", "GV", "WC", "SVK", "RV;", "EVJ", "DNO", "WFC", "WCK", "SCK;", "XBK;", "WFNK"];

#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
#[serde(default)]
struct Avance { leccion: usize, hechas: Vec<String>, pista: u8 }
#[derive(PartialEq, Clone, Copy)]
enum Vista { Guia, Lecciones, Buscar, Libre, Teclado }
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum T { Silaba, Palabra, Atajo, Letras, Frase }
#[derive(Clone, Debug)]
pub struct Item { pub w: String, pub cod: String, pub t: T, pub oracion: Option<(usize, usize)> }

/// Un color por mano y otro por pulgar: fríos a la izquierda, cálidos a la derecha.
fn color(k: char) -> (Color32, Color32) {
    if "XCV".contains(k) { (PULGAR_IZQ, Color32::BLACK) } else if "BNM".contains(k) { (PULGAR_DER, Color32::BLACK) } else if "YUIOPJKL;'67890".contains(k) { (FIN, Color32::BLACK) } else if "HZ[~]".contains(k) { (GRIS, Color32::WHITE) } else { (INI, Color32::WHITE) }
}
pub fn silabas(w: &str) -> String {
    let (mut o, mut p) = (String::new(), ' ');
    for c in unidades(w) {
        let hiato = "AEO".contains(c) && "AEO".contains(p);
        if hiato || (c.is_uppercase() && !es_vocal(c) && (es_vocal(p) || p.is_lowercase())) { o.push('-'); }
        o += match c { 'C' => "CH", 'Y' => "LL", 'W' => "RR", _ => "" };
        if !matches!(c, 'C' | 'Y' | 'W') { o.push(c); }
        p = c;
    }
    o
}
fn consejo(w: &str) -> String {
    let l: Vec<char> = w.to_lowercase().chars().map(sin_acento).collect();
    let s: String = l.iter().collect();
    let sig = |a: &str, b: &str| s.match_indices(a).any(|(i, _)| s[i + a.len()..].starts_with(|c| b.contains(c)));
    let mut c = vec![];
    if s.replace("ch", "").contains('h') { c.push("la H no suena"); }
    if s.contains('z') || sig("c", "ei") { c.push("C o Z suenan S"); }
    if s.contains('v') { c.push("V suena B"); }
    if sig("qu", "ei") || sig("c", "aou") || s.contains('k') { c.push("suena K"); }
    if sig("g", "ei") { c.push("G suena J"); }
    if sig("gu", "ei") { c.push("la U de \"gu\" no suena"); }
    if s.contains('x') { c.push(if sonidos(w).contains('J') { "X suena J" } else { "X suena KS" }); }
    if sig("m", "pb") { c.push("la M final va con la tecla de -n"); }
    if c.is_empty() { String::new() } else { format!("{}.", c.join("; ")) }
}
/// Cómo suena una palabra, separada en sílabas.
fn suena(d: &Diccionario, w: &str) -> String {
    if d.paquete.espanol() { return silabas(w); }
    d.info(w).map(|p| d.partes(p).0.iter().map(|g| d.paquete.sonidos(g).iter().map(|x| x.0.trim_start_matches('-').to_string()).collect::<Vec<_>>().join("·")).collect::<Vec<_>>().join(" / ")).unwrap_or_default()
}
fn pista(d: &Diccionario, w: &str) -> String { if d.paquete.espanol() { consejo(w) } else { String::new() } }
/// Teclas de una palabra agrupadas por sonido.
fn fichas(d: &Diccionario, w: &str, cod: &str) -> Vec<(String, String)> {
    let suelta = |s: &str| s.chars().map(|c| (d.paquete.etiqueta(c), c.to_string())).collect::<Vec<_>>();
    let p = d.info(w).filter(|p| p.texto == w);
    if !d.paquete.espanol() {
        return match p { Some(p) if p.sonido == cod => { let (g, m) = d.partes(p); let mut v: Vec<_> = g.iter().flat_map(|x| d.paquete.sonidos(x)).collect(); v.extend(suelta(&m)); v } _ => d.paquete.sonidos(cod) };
    }
    let u = unidades(w);
    let (us, marca) = match p {
        Some(p) if p.sonido == cod => (Some(u), p.sonido[teclas(&unidades(w)).len()..].to_string()),
        Some(p) if p.media == cod => { let f = con_final(&u); let n = teclas(&f).len(); (Some(f), p.media[n..].to_string()) }
        None if teclas(&u) == cod => (Some(u), String::new()),
        _ => (None, cod.to_string()),
    };
    let mut v: Vec<(String, String)> = us.unwrap_or_default().into_iter().map(|c| { let t = teclas(&[c]); let e = if t.len() > 1 { d.paquete.sonidos(&t)[0].0.clone() } else { d.paquete.etiqueta(t.chars().next().unwrap()) }; (e, t) }).collect();
    v.extend(suelta(&marca));
    v
}

pub struct Azar(u64);
impl Azar {
    pub fn nuevo() -> Self { Azar(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64) | 1) }
    fn mezcla<X>(&mut self, mut v: Vec<X>) -> Vec<X> { for i in (1..v.len()).rev() { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; v.swap(i, (self.0 % (i as u64 + 1)) as usize); } v }
}
pub fn crear(d: &Diccionario, n: usize, az: &mut Azar) -> Vec<Item> {
    let todas = &d.paquete.lecciones;
    let Some(l) = todas.get(n) else { return vec![] };
    let it = |p: &Palabra, c: &str, t| Item { w: p.texto.clone(), cod: c.to_string(), t, oracion: None };
    let minimo = if d.paquete.espanol() { 3 } else { 2 };
    let limpia = |p: &&Palabra| { let x = &p.texto; (minimo..12).contains(&x.chars().count()) && x.chars().all(char::is_lowercase) && !d.paquete.veto.iter().any(|v| x.starts_with(v.as_str())) && !p.sonido.contains('H') };
    match l.tipo.as_str() {
        "silabas" => az.mezcla(l.lista.iter().map(|s| { let (w, c) = s.split_once('=').map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((s.clone(), teclas(&unidades(s)))); Item { w, cod: c, t: T::Silaba, oracion: None } }).collect()),
        "lista" => l.lista.iter().filter_map(|w| d.info(w)).map(|p| it(p, &p.sonido, T::Palabra)).collect(),
        "atajos" => { let mut v = az.mezcla(d.palabras.iter().take(l.hasta).skip(l.desde).filter(|p| !p.atajo.is_empty() && !d.paquete.veto.contains(&p.texto)).collect()); v.truncate(15); v.iter().map(|p| it(p, &p.atajo, T::Atajo)).collect() }
        "deletrear" => l.lista.iter().map(|w| Item { w: w.clone(), cod: format!("~{}", w.chars().map(|c| if sin_acento(c) != c { format!("{}'", sin_acento(c)) } else { c.to_string() }).collect::<String>().to_uppercase()), t: T::Letras, oracion: None }).collect(),
        "numeros" => { let mut v = az.mezcla(d.palabras.iter().filter(limpia).filter(|p| p.atajo.contains(|c: char| c.is_ascii_digit())).take(60).collect()); v.truncate(14); v.iter().map(|p| it(p, &p.atajo, T::Atajo)).collect() }
        "frases" => { let mut v = az.mezcla(d.lista_frases.iter().take(40).collect()); v.truncate(12); v.iter().map(|f| Item { w: f.0.clone(), cod: format!("[{}", f.1), t: T::Frase, oracion: None }).collect() }
        "oraciones" => { let mut v = az.mezcla((0..l.lista.len()).collect()); v.truncate(3); v.iter().flat_map(|&i| l.lista[i].split(' ').enumerate().filter_map(move |(j, w)| d.info(w).map(|p| Item { w: p.texto.clone(), cod: p.atajo.clone(), t: T::Atajo, oracion: Some((i, j)) }))).collect() }
        "deducir" => { let mut v = az.mezcla(d.palabras.iter().filter(limpia).skip(2500).take(6500).filter(|p| p.texto.chars().count() > 5).collect()); v.truncate(10); v.iter().map(|p| it(p, &p.media, T::Palabra)).collect() }
        "final" => { let f = &d.paquete.terminaciones; let mut v = az.mezcla(d.palabras.iter().filter(limpia).take(2500).filter(|p| { let m = p.media.trim_end_matches(';'); p.texto.chars().count() > 3 && f.iter().any(|x| m.ends_with(x.as_str())) }).take(80).collect()); v.truncate(14); v.iter().map(|p| it(p, &p.media, T::Palabra)).collect() }
        _ => {
            let sabe: String = todas[..=n].iter().map(|l| l.nuevas.as_str()).collect();
            let combos: Vec<&str> = todas[..=n].iter().flat_map(|l| l.combos.iter().map(String::as_str)).collect();
            let pool: Vec<&Palabra> = d.palabras.iter().take(12000).filter(limpia).filter(|p| p.sonido.chars().all(|c| sabe.contains(c)) && d.paquete.dobles.iter().all(|c| combos.contains(&c.1.as_str()) || !p.sonido.contains(&c.1))).collect();
            let cub: Vec<String> = l.nuevas.chars().map(String::from).chain(l.combos.iter().cloned()).collect();
            let mut v: Vec<&Palabra> = vec![];
            for c in &cub {
                let x = az.mezcla(pool.iter().filter(|p| p.sonido.contains(c.as_str())).take(25).copied().collect());
                for p in x.into_iter().take(12usize.div_ceil(cub.len())) { if !v.iter().any(|q| q.texto == p.texto) { v.push(p); } }
            }
            az.mezcla(v).iter().map(|p| it(p, &p.sonido, T::Palabra)).collect()
        }
    }
}
fn letras(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        if c == '\'' { if let Some(x) = o.pop() { o.push(match x { 'a' => 'á', 'e' => 'é', 'i' => 'í', 'o' => 'ó', 'u' => 'ú', 'n' => 'ñ', 'A' => 'Á', 'E' => 'É', 'I' => 'Í', 'O' => 'Ó', 'U' => 'Ú', 'N' => 'Ñ', x => x }); } } else { o.push(c); }
    }
    o
}
/// Teclas que conviene mostrar. Todo junto: la palabra completa sin repetir teclas o, si otra la gana, su atajo.
pub fn objetivo(d: &Diccionario, i: &Item, f: Forma) -> String {
    if f.modo != Modo::Junto { return i.cod.clone(); }
    match i.t { T::Letras | T::Frase | T::Atajo => i.cod.clone(), T::Silaba => unicas(&i.cod), T::Palabra => d.info(&i.w).map_or(i.cod.clone(), |p| d.junta(p).unwrap_or(p.atajo.clone())) }
}
/// Una sílaba que pide dos teclas al mismo pulgar se practica en dos golpes, también en Todo junto.
pub fn forma_de(i: &Item, f: Forma) -> Forma { if f.modo == Modo::Junto && i.t == T::Silaba && !cabe(&i.cod) { Forma::de(Modo::Silabas) } else { f } }
/// Golpes de un ejercicio: qué teclas van a la vez.
pub fn en_golpes(d: &Diccionario, i: &Item, f: Forma) -> Vec<String> {
    let m = f.modo;
    let c = objetivo(d, i, f);
    if i.t == T::Letras || m == Modo::Teclas { return c.chars().map(String::from).collect(); }
    if i.t == T::Silaba { return corta(&unicas(&c)); }
    if m == Modo::Junto || matches!(i.t, T::Atajo | T::Frase) { return vec![c]; }
    if f.silabas > 1 && i.t == T::Palabra { if let Some(p) = d.info(&i.w) { return d.golpes_de(p, f.silabas); } }
    if !d.paquete.espanol() {
        let Some(p) = d.info(&i.w).filter(|_| i.t == T::Palabra) else { return vec![unicas(&c)] };
        let (g, m) = d.partes(p);
        let mut g: Vec<String> = g.iter().flat_map(|x| corta(x)).collect();
        if !m.is_empty() { g.push(m); }
        return g;
    }
    let u = unidades(&i.w);
    let mut g = if c.starts_with(&teclas(&u)) { golpes(&u) } else { golpes(&con_final(&u)) };
    let n: usize = g.iter().map(String::len).sum();
    g = g.iter().flat_map(|x| corta(x)).collect();
    if n < c.len() { g.push(c[n..].to_string()); } // el * va al final, en su propio golpe
    g
}
/// Compara lo escrito con lo pedido. Devuelve si está bien y qué palabra salió.
pub fn revisar(d: &Diccionario, i: &Item, t: &Tecleo, f: Forma) -> (bool, Option<String>) {
    let cod = &t.teclas;
    let ord = |s: &str| { let mut v: Vec<char> = unicas(s).chars().collect(); v.sort(); v };
    match i.t {
        T::Letras => (cod.strip_prefix('~').is_some_and(|l| letras(l).to_lowercase() == i.w.to_lowercase()), None),
        T::Silaba => (if f.modo == Modo::Teclas { *cod == i.cod } else { ord(cod) == ord(&i.cod) }, None),
        T::Frase => { let f = cod.contains('[').then(|| d.frase(&cod.replace('[', ""))).flatten().cloned(); (f.as_ref() == Some(&i.w), f) }
        _ => { let r = d.buscar_comun(t, f).map(|x| x.0); let p = d.buscar_modo(t, f).map(|x| x.0); (r.as_ref() == Some(&i.w) || p.as_ref() == Some(&i.w), p) }
    }
}
fn tecla_egui(k: Key) -> Option<u16> {
    Some(match k {
        Key::Space => 57, Key::Backspace => 14, Key::Enter => 28, Key::Comma => 51, Key::Period => 52, Key::Slash => 53, Key::Minus => 12, Key::Equals => 13, Key::OpenBracket => 26, Key::CloseBracket => 27, Key::Backslash => 43, Key::Backtick => 41, Key::Semicolon => 39, Key::Quote => 40,
        _ => { let n = k.name(); let c = n.chars().next()?; if n.len() != 1 || !c.is_ascii_alphanumeric() { return None; } (1..60).find(|&x| fisica(x) == Some(c))? }
    })
}

struct Practica {
    n: Nucleo, cfg: Config, av: Avance, vista: Vista, az: Azar,
    items: Vec<Item>, i: usize, buf: Tecleo, en: Vec<u16>, nivel: u8, fallo: bool, bien: u32, malas: u32, largo: usize, t0: Option<Instant>, msg: (String, bool), fin: bool,
    pru: Vec<Option<bool>>, maximo: usize,
    abajo: Vec<u16>, shift: bool, hoja: String, cursor: usize, busca: String, steno: bool, vivo: bool, ultimo: String, perfil: String, mirado: Instant,
}
fn leer_avance(idioma: &str) -> Avance { std::fs::read_to_string(config::dir_perfil().join(config::propio("practica.json", idioma))).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
pub fn abrir(guia: bool) -> Result<(), String> {
    let cfg = Config::leer();
    let av = leer_avance(&cfg.idioma);
    let mut n = Nucleo::nuevo(cfg.clone(), distribucion(&cfg), config::diccionario(&cfg));
    n.activo = true;
    let mut p = Practica { n, cfg, av, vista: if guia { Vista::Guia } else { Vista::Lecciones }, az: Azar::nuevo(), items: vec![], i: 0, buf: Tecleo::default(), en: vec![], nivel: 0, fallo: false, bien: 0, malas: 0, largo: 0, t0: None, msg: Default::default(), fin: false,
        pru: vec![None; COMBOS.len()], maximo: 0, abajo: vec![], shift: false, hoja: String::new(), cursor: 0, busca: "guitarra".into(), steno: false, vivo: false, ultimo: String::new(), perfil: config::perfil(), mirado: Instant::now() - Duration::from_secs(9) };
    p.busca = p.ejemplo();
    p.abre(p.av.leccion);
    let op = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([1040.0, 780.0]).with_min_inner_size([720.0, 600.0]).with_title("Practicar steno").with_app_id("esteno"), ..Default::default() };
    eframe::run_native("esteno-practica", op, Box::new(|cc| { crate::menu::estilo(&cc.egui_ctx); Ok(Box::new(p)) })).map_err(|e| e.to_string())
}
impl Practica {
    /// Aplica la configuración al motor y prepara lo que haga falta.
    fn adopta(&mut self) {
        self.n.cfg = self.cfg.clone(); self.n.forma = self.cfg.forma(Some(&self.ultimo));
        if self.n.forma.modo == Modo::Silabas { let s = self.n.forma.silabas; self.n.dic.preparar(s); }
        self.n.reiniciar();
    }
    fn mira(&mut self) {
        let e: serde_json::Value = pedir("estado").and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        self.vivo = e.is_object(); self.steno = e["activo"].as_bool().unwrap_or(false);
        if !self.buf.vacio() || !self.n.pendiente().is_empty() || !self.abajo.is_empty() { return; }
        let u = e["ultimo"].as_str().unwrap_or("").to_string();
        let (p, c) = (config::perfil(), Config::leer());
        let otro = p != self.perfil;
        if otro {
            self.perfil = p;
            self.av = leer_avance(&Config::leer().idioma);
            { self.hoja.clear(); self.cursor = 0; };
        }
        if !otro && c.idioma != self.cfg.idioma { self.cfg = c; self.cambia_idioma(); return; }
        if otro || c != self.cfg { self.cfg = c; self.n.dic = config::diccionario(&self.cfg); self.ultimo = u.clone(); self.adopta(); }
        if otro { self.abre(self.av.leccion); }
        if u != self.ultimo { self.ultimo = u; if self.vista == Vista::Teclado { self.pru = vec![None; COMBOS.len()]; self.maximo = 0; } if self.n.forma != self.cfg.forma(Some(&self.ultimo)) { self.adopta(); } }
    }
    fn guarda(&self) { let _ = config::escribir(&config::propio("practica.json", &self.cfg.idioma), &serde_json::to_string_pretty(&self.av).unwrap()); }
    fn lec(&self) -> &Leccion { static NADA: std::sync::LazyLock<Leccion> = std::sync::LazyLock::new(Leccion::default); self.n.dic.paquete.lecciones.get(self.av.leccion).unwrap_or(&NADA) }
    /// Posición en la hoja, `n` letras antes del cursor.
    fn pos(&self, n: usize) -> usize { let k = self.cursor + n; if k == 0 { self.hoja.len() } else { self.hoja.char_indices().rev().nth(k - 1).map_or(0, |x| x.0) } }
    fn total(&self) -> usize { self.n.dic.paquete.lecciones.len() }
    fn ejemplo(&self) -> String { match self.cfg.idioma.as_str() { "Inglés" => "think".into(), "Python" | "JavaScript" => "for".into(), _ => "guitarra".into() } }
    fn cambia_idioma(&mut self) {
        self.guarda_en(&self.n.cfg.idioma.clone());
        self.av = leer_avance(&self.cfg.idioma);
        self.n.dic = config::diccionario(&self.cfg);
        self.adopta(); { self.hoja.clear(); self.cursor = 0; }; self.busca = self.ejemplo(); self.abre(self.av.leccion);
    }
    fn guarda_en(&self, idioma: &str) { let _ = config::escribir(&config::propio("practica.json", idioma), &serde_json::to_string_pretty(&self.av).unwrap()); }
    fn abre(&mut self, k: usize) {
        let k = k.min(self.total().saturating_sub(1));
        self.av.leccion = k; self.items = crear(&self.n.dic, k, &mut self.az); self.i = 0; self.bien = 0; self.malas = 0; self.largo = 0; self.t0 = None; self.fin = false; self.msg = Default::default(); self.sigue(); self.guarda();
    }
    fn sigue(&mut self) { self.buf = Tecleo::default(); self.en.clear(); self.nivel = 0; self.fallo = false; }
    fn avanza(&mut self) {
        self.i += 1; self.sigue();
        if self.i >= self.items.len() {
            self.fin = true;
            let min = self.t0.map_or(1.0, |t| t.elapsed().as_secs_f32() / 60.0).max(0.01);
            let pr = 100 * self.bien / (self.bien + self.malas).max(1);
            self.msg = (format!("{pr}% correctas a la primera, {:.0} palabras por minuto. {}", self.largo as f32 / 5.0 / min, if pr < 85 { "Repítela hasta pasar de 85%." } else { "Buen resultado." }), true);
            let t = self.lec().t.clone(); if !self.av.hechas.contains(&t) { self.av.hechas.push(t); } self.guarda();
        }
    }
    fn revisa(&mut self, tec: Tecleo) {
        let cod = tec.teclas.clone();
        let Some(it) = self.items.get(self.i).cloned() else { return };
        if cod.is_empty() || cod == "H" { return; }
        if !cod.starts_with('~') && cod.ends_with("HH") { self.msg = ("Descartado.".into(), true); return; }
        self.t0.get_or_insert_with(Instant::now);
        let (ok, salio) = revisar(&self.n.dic, &it, &tec, forma_de(&it, self.n.forma));
        if ok {
            if !self.fallo && self.nivel == 0 { self.bien += 1; } else if !self.fallo { self.malas += 1; }
            self.largo += it.w.chars().count() + 1;
            let mas = self.n.dic.info(&it.w).filter(|p| it.t == T::Atajo && p.atajo.len() < cod.len()).map(|p| format!(" Más corto: {}", separa(&fisico(&p.atajo)))).unwrap_or_default();
            self.msg = (format!("Bien.{mas}"), true); self.avanza();
        } else {
            if !self.fallo { self.malas += 1; self.bien = self.bien.min(self.i as u32); }
            self.fallo = true;
            let a = salio.map_or("Esa combinación no da lo que se pide.".to_string(), |w| format!("Eso escribe \"{w}\"."));
            self.msg = (if matches!(it.t, T::Palabra | T::Atajo) { format!("{a} Suena {}. {}", suena(&self.n.dic, &it.w), pista(&self.n.dic, &it.w)) } else { format!("{a} Inténtalo otra vez.") }, false);
        }
    }
    fn teclea(&mut self, cod: u16, baja: bool, shift: bool) {
        if baja { if !self.abajo.contains(&cod) { self.abajo.push(cod); } } else { self.abajo.retain(|&c| c != cod); }
        if self.vista == Vista::Teclado {
            if self.abajo.len() > self.maximo { self.maximo = self.abajo.len(); if !self.ultimo.is_empty() { config::guardar_maximo(&self.ultimo, self.maximo as u8); } }
            if let Some(j) = self.pru.iter().position(Option::is_none) { if COMBOS[j].chars().all(|k| self.abajo.iter().any(|&c| fisica(c) == Some(k))) { self.pru[j] = Some(true); } }
            return;
        }
        if self.vista == Vista::Libre {
            let mut a = vec![];
            if shift != self.shift { a = self.n.evento(0, 42, shift as i32, true); self.shift = shift; }
            a.extend(self.n.evento(0, cod, baja as i32, true));
            for x in a { match x {
                Accion::Escribir(t) => { let i = self.pos(0); self.hoja.insert_str(i, &t); } Accion::Borrar(k) => for _ in 0..k { let i = self.pos(1); if i < self.pos(0) { self.hoja.remove(i); } },
                Accion::Izquierda(n) => self.cursor = n,
                Accion::Pasar(14, 1) => { self.hoja.pop(); } Accion::Pasar(28, 1) => { self.cursor = 0; self.hoja.push('\n'); } _ => {}
            } }
            return;
        }
        let k = match cod { 26 => Some('['), 41 => Some('~'), _ => fisica(cod) };
        let z = self.buf.teclas.starts_with('~');
        let junto = self.items.get(self.i).map_or(self.n.forma, |i| forma_de(i, self.n.forma)).modo == Modo::Junto;
        if !baja {
            if self.en.contains(&cod) { self.en.retain(|&c| c != cod); if self.en.is_empty() && junto && !z { let t = std::mem::take(&mut self.buf); self.revisa(t); } }
            return;
        }
        match cod {
            41 if z && self.buf.teclas.len() > 1 => { let c = std::mem::take(&mut self.buf); self.revisa(c); }
            57 | 27 => if !junto || self.en.is_empty() { let c = std::mem::take(&mut self.buf); self.revisa(c); },
            14 => { self.buf.quita(); }
            28 => if self.fin && self.av.leccion + 1 < self.total() { self.abre(self.av.leccion + 1); },
            _ => if let (Some(k), false) = (k, self.fin) {
                if z { self.buf.agrega(if shift { k } else { k.to_ascii_lowercase() }, true); }
                else if !k.is_ascii_digit() || self.n.forma.modo != Modo::Teclas || !self.buf.vacio() { let nuevo = self.en.is_empty() || self.n.forma.modo == Modo::Teclas; self.en.push(cod); self.buf.agrega(k, nuevo); }
            }
        }
    }
    fn teclas_visibles(&self) -> bool { self.nivel >= 2 || (self.lec().tipo != "deducir" && (self.av.pista == 0 || (self.av.pista == 1 && self.fallo))) }

    fn teclado(&self, ui: &mut Ui, guia: &[char], espacio: bool) {
        let an = ui.available_width().min(900.0);
        let u = an / 12.8;
        let al = (u * 0.8).min(55.0); let total = al * 4.0;
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), total + 48.0), egui::Sense::hover());
        let (x0, p) = (r.left() + (r.width() - an) / 2.0 + 1.4 * u, ui.painter());
        let ink = ui.visuals().strong_text_color();
        for (f, (fila, des)) in FILAS.iter().enumerate() {
            for (i, k) in fila.chars().enumerate() {
                let q = Rect::from_min_size(pos2(x0 + (i as f32 + des) * u, r.top() + f as f32 * al), vec2(u - 5.0, al - 5.0));
                let (mut bg, fg) = color(k);
                let es = guia.contains(&k);
                if (!guia.is_empty() || espacio) && !es { bg = bg.gamma_multiply(0.45); }
                let baja = self.abajo.iter().any(|&c| fisica(c) == Some(k) || (c == 26 && k == '[') || (c == 41 && k == '~'));
                if baja { bg = color(k).0.lerp_to_gamma(Color32::WHITE, 0.35); }
                p.rect(q, Rounding::same(7.0), bg, if es || baja { Stroke::new(3.5_f32, ink) } else { Stroke::NONE });
                let n = self.n.dic.paquete.etiqueta(k); let t = if n.chars().count() > 3 { u * 0.2 } else { u * 0.29 };
                p.text(q.center() - vec2(0.0, al * 0.14), Align2::CENTER_CENTER, n, FontId::proportional(t), fg);
                p.text(q.center() + vec2(0.0, al * 0.22), Align2::CENTER_CENTER, k, FontId::proportional(u * 0.17), fg);
            }
        }
        // Junto a la M: qué color es cada pulgar
        for (i, (t, c)) in [("pulgar izquierdo", PULGAR_IZQ), ("pulgar derecho", PULGAR_DER)].into_iter().enumerate() {
            let y = r.top() + total - al * (0.72 - 0.42 * i as f32);
            p.circle_filled(pos2(x0 + u * 8.05, y), 5.0, c);
            p.text(pos2(x0 + u * 8.05 + 12.0, y), Align2::LEFT_CENTER, t, FontId::proportional(13.0), ui.visuals().text_color());
        }
        let q = Rect::from_min_size(pos2(x0 + u * 2.6, r.top() + total), vec2(u * 5.4, 36.0));
        p.rect(q, Rounding::same(7.0), ui.visuals().widgets.inactive.bg_fill, if espacio { Stroke::new(3.5_f32, ink) } else { Stroke::NONE });
        p.text(q.center(), Align2::CENTER_CENTER, if self.n.forma.modo == Modo::Junto { "suelta las teclas para escribir" } else { "espacio: cerrar palabra" }, FontId::proportional(14.0), ui.visuals().text_color());
    }
    fn leccion(&mut self, ui: &mut Ui) {
        let l = self.lec().clone();
        ui.heading(&l.t);
        egui::ScrollArea::vertical().id_salt("teoria").max_height((ui.available_height() - if self.n.dic.paquete.significados.is_empty() { 510.0 } else { 540.0 }).clamp(130.0, 270.0)).auto_shrink([false, true]).show(ui, |ui| for x in &l.teoria {
            if let Some(f) = x.strip_prefix("| ") {
                let c: Vec<&str> = f.split('|').map(str::trim).collect();
                ui.horizontal(|ui| { ui.allocate_ui_with_layout(vec2(215.0, 30.0), egui::Layout::left_to_right(egui::Align::Center), |ui| { ui.set_min_width(215.0); ui.spacing_mut().item_spacing.x = 4.0; for k in c[0].split(' ') { ficha(ui, "", k, false); } });
                    ui.allocate_ui_with_layout(vec2(130.0, 30.0), egui::Layout::left_to_right(egui::Align::Center), |ui| { ui.set_min_width(130.0); ui.label(RichText::new(c[1]).strong()); }); ui.label(c.get(2).copied().unwrap_or("")); });
            } else { ui.label(x); }
        });
        ui.separator();
        let (mut guia, mut esp) = (vec![], false);
        if self.fin {
            ui.label(RichText::new("Lección terminada").size(34.0).strong());
            ui.label(&self.msg.0);
            ui.horizontal(|ui| { if self.av.leccion + 1 < self.total() && ui.button("Siguiente lección (Enter)").clicked() { self.abre(self.av.leccion + 1); } if ui.button("Repetir").clicked() { self.abre(self.av.leccion); } });
        } else if let Some(it) = self.items.get(self.i).cloned() {
            if let Some((o, j)) = it.oracion { ui.horizontal_wrapped(|ui| for (n, w) in l.lista[o].split(' ').enumerate() { ui.label(if n == j { RichText::new(w).strong().underline() } else { RichText::new(w).weak() }); }); }
            else { ui.label(RichText::new(format!("{} de {}", self.i + 1, self.items.len())).weak()); }
            ui.label(RichText::new(&it.w).size(40.0).strong());
            if let Some(s) = self.n.dic.paquete.significado(&it.w) { ui.label(RichText::new(s).size(17.0).italics().weak()); }
            let modo = forma_de(&it, self.n.forma).modo;
            let varias = modo == Modo::Silabas && self.n.forma.silabas > 1;
            let gs = en_golpes(&self.n.dic, &it, self.n.forma);
            let c = gs.concat();
            let escrito = self.buf.teclas.to_uppercase();
            // Golpe que sigue: el primero con teclas sin presionar. Dentro de un golpe no importa el orden.
            let (mut act, mut va, mut n) = (gs.len(), true, 0);
            for (j, g) in gs.iter().enumerate() {
                let x: String = escrito.chars().skip(n).take(g.chars().count()).collect();
                if !x.chars().all(|k| g.contains(k)) { va = false; }
                if x.chars().count() < g.chars().count() { act = j; break; }
                n += g.chars().count();
            }
            if act == gs.len() && escrito.chars().count() > n { va = false; }
            ui.allocate_ui(vec2(ui.available_width(), 54.0), |ui| { ui.set_min_height(54.0); ui.horizontal_wrapped(|ui| {
                if self.teclas_visibles() {
                    let f = if matches!(it.t, T::Letras) { c.chars().map(|k| (String::new(), k.to_string())).collect() } else if it.t == T::Frase || varias { c.chars().map(|k| (self.n.dic.paquete.etiqueta(k), k.to_string())).collect() } else { fichas(&self.n.dic, &it.w, &c) };
                    let (mut p, mut j, mut fin) = (0, 0, gs.first().map_or(0, |g| g.chars().count()));
                    for (s, k) in f {
                        if p >= fin && j + 1 < gs.len() { j += 1; fin += gs[j].chars().count(); if modo == Modo::Silabas { ui.label(RichText::new("+").size(20.0)); } }
                        let v = if it.t != T::Letras && gs.get(j).is_some_and(|g| fisico(g) != *g) { k.replace('N', "X") } else { k.clone() };
                        ficha(ui, &s, &separa(&v), va && j == act && modo != Modo::Junto); p += k.chars().count();
                    }
                    if va { match gs.get(act) { Some(g) => { guia = g.chars().filter(|&k| !escrito.chars().skip(n).any(|x| x == k)).collect(); if it.t != T::Letras && fisico(g) != *g { for k in guia.iter_mut() { if *k == 'N' { *k = 'X'; } } } } None => esp = modo != Modo::Junto || it.t == T::Letras } }
                    // La misma palabra, de un solo golpe
                    if it.t == T::Palabra && gs.len() > 1 { if let Some(p) = self.n.dic.info(&it.w) { let a = self.n.dic.junta(p).unwrap_or(p.atajo.clone()); if !a.is_empty() { ui.add_space(24.0); ui.label(RichText::new("En un solo acorde:").weak()); for k in fisico(&a).chars() { ficha(ui, &self.n.dic.paquete.etiqueta(k), &k.to_string(), false); } } } }
                } else if self.nivel == 1 { ui.label(RichText::new(format!("Suena {}. {}", suena(&self.n.dic, &it.w), pista(&self.n.dic, &it.w))).size(18.0)); }
            }); });
            ui.label(RichText::new(if self.buf.vacio() { " ".into() } else { format!("Llevas: {}{}", separa(&escrito), if self.teclas_visibles() && !va { "    Para corregir: tecla Borrar" } else { "" }) }).monospace());
            let c = if self.msg.1 { Color32::from_rgb(46, 160, 95) } else { Color32::from_rgb(232, 90, 70) };
            ui.colored_label(c, if self.msg.0.is_empty() { " " } else { &self.msg.0 });
            ui.horizontal(|ui| {
                if ui.button("Dame una pista").clicked() { self.nivel = if matches!(it.t, T::Palabra | T::Atajo) { (self.nivel + 1).min(2) } else { 2 }; }
                if ui.button("Saltar").clicked() { self.t0.get_or_insert_with(Instant::now); if !self.fallo { self.malas += 1; } self.msg = Default::default(); self.avanza(); }
                if ui.button("Reiniciar").clicked() { self.abre(self.av.leccion); }
            });
        }
        ui.add_space(8.0);
        self.teclado(ui, &guia, esp);
    }
    fn buscador(&mut self, ui: &mut Ui) {
        ui.heading("¿Cómo se escribe?");
        ui.add(egui::TextEdit::singleline(&mut self.busca).id_salt("q").hint_text("una palabra").desired_width(360.0).font(FontId::proportional(24.0)));
        let q = self.busca.trim().to_string();
        if q.is_empty() { return; }
        let d = &self.n.dic;
        let fila = |ui: &mut Ui, t: &str, w: &str, c: &str| { let acorde = t.starts_with("Atajo") && fisico(c) != c; ui.add_space(8.0); ui.label(RichText::new(t).strong()); ui.horizontal_wrapped(|ui| for (s, k) in fichas(d, w, c) { let k = if acorde { k.replace('N', "X") } else { k }; ficha(ui, &s, &separa(&k), false); }); };
        if !d.paquete.auto {
            let v = d.parecidas(&q);
            if v.is_empty() { ui.label("No está. Deletréala con ~ o agrégala como atajo personal en el menú."); }
            for p in v { ui.add_space(8.0); ui.label(RichText::new(&p.texto).monospace().size(20.0)); ui.horizontal_wrapped(|ui| { for (s, k) in fichas(d, &p.texto, &p.sonido) { ficha(ui, &s, &separa(&k), false); } if p.atajo != p.sonido { ui.label("   atajo"); for k in fisico(&p.atajo).chars() { ficha(ui, "", &k.to_string(), false); } } }); }
        } else if q.contains(' ') {
            let f: Vec<_> = d.lista_frases.iter().filter(|x| x.0.starts_with(&q)).take(8).collect();
            if f.is_empty() { ui.label("Esa frase no está. Puedes agregarla en el menú de Esteno."); }
            for (t, c) in f { ui.horizontal(|ui| { ficha(ui, "", "[", false); for k in c.chars() { ficha(ui, "", &k.to_string(), false); } ui.label(t); }); }
        } else if !q.chars().all(char::is_alphabetic) { ui.label("Escribe solo letras."); }
        else if let Some(p) = d.info(&q) {
            ui.label(RichText::new(format!("{}  suena  {}", p.texto, suena(d, &p.texto))).size(22.0));
            if let Some(x) = d.paquete.significado(&p.texto) { ui.label(RichText::new(x).size(17.0).italics()); }
            let c = pista(d, &p.texto); if !c.is_empty() { ui.label(c); }
            if p.sonido.contains('H') { ui.label("Lleva * porque otra palabra más usada suena igual."); }
            fila(ui, "Como suena", &p.texto, &p.sonido);
            let sil = self.n.forma.silabas;
            let g = d.golpes_de(p, sil);
            if g.len() > 1 || sil > 1 { ui.add_space(8.0); ui.label(RichText::new(if sil > 1 { format!("Hasta {sil} sílabas por golpe, cada grupo a la vez") } else { "Por sílabas, cada grupo a la vez".into() }).strong()); ui.horizontal_wrapped(|ui| for (i, x) in g.iter().enumerate() { if i > 0 { ui.label("+"); } for k in fisico(x).chars() { ficha(ui, &self.n.dic.paquete.etiqueta(k), &k.to_string(), false); } }); }
            match d.junta(p) { Some(j) if j != p.atajo => { ui.add_space(8.0); ui.label(RichText::new("Todo junto (NKRO)").strong()); ui.horizontal_wrapped(|ui| for k in fisico(&j).chars() { ficha(ui, &self.n.dic.paquete.etiqueta(k), &k.to_string(), false); }); } Some(_) => {} None => { ui.label("Todo junto (NKRO): usa el atajo, porque sus teclas completas dan otra palabra más usada o no caben: es una tecla por pulgar y hasta 4 más por mano."); } }
            if p.media != p.sonido { fila(ui, "Con terminación de una tecla", &p.texto, &p.media); }
            if p.atajo != p.media { fila(ui, "Atajo: sirve en los tres modos", &p.texto, &p.atajo); }
        } else if !d.paquete.espanol() { ui.label("No está en el diccionario. Deletréala con ~ o agrégala en el menú de Esteno."); }
        else { let c = teclas(&unidades(&q)); ui.label("No está en el diccionario. Por sonido sería:"); fila(ui, "", &q, &c); if let Some(x) = d.buscar(&c, false) { ui.label(format!("Eso escribe \"{}\". Si no es lo que quieres, deletréala con ~.", x.0)); } }
    }
    fn prueba(&mut self, ui: &mut Ui) {
        ui.heading("Probar teclado");
        let t = self.ultimo.clone();
        if t.is_empty() { ui.label("Abre Esteno para que pueda reconocer cuál teclado estás usando."); } else { ui.label(RichText::new(format!("Teclado: {t}")).strong()); ui.label(crate::menu::alcance(config::maximos().get(&t).copied())); crate::menu::ajuste_teclado(ui, &mut self.cfg, &t); }
        ui.separator();
        ui.label("Presiona a la vez las teclas marcadas y mantenlas un momento. Son golpes muy comunes en español.");
        ui.add_space(8.0);
        let sig = self.pru.iter().position(Option::is_none);
        let bien = self.pru.iter().filter(|x| **x == Some(true)).count();
        let mut guia = vec![];
        if let Some(j) = sig {
            ui.label(RichText::new(format!("{} de {}", j + 1, COMBOS.len())).weak());
            ui.horizontal(|ui| for k in COMBOS[j].chars() { ficha(ui, &self.n.dic.paquete.etiqueta(k), &k.to_string(), self.abajo.iter().any(|&c| fisica(c) == Some(k))); });
            guia = COMBOS[j].chars().collect();
            if ui.button("No la detecta").clicked() { self.pru[j] = Some(false); }
        } else {
            ui.label(RichText::new(format!("Tu teclado detecta {bien} de {} golpes", COMBOS.len())).size(28.0).strong());
            ui.label(if bien == COMBOS.len() && self.maximo >= 10 { "Detecta muchas teclas a la vez: puedes usar \"Todo junto\"." } else if bien * 10 >= COMBOS.len() * 8 { "Puedes usar \"Por sílabas\". Si una combinación falla, presiónala en dos partes antes del espacio." } else { "Conviene seguir \"Tecla por tecla\" con este teclado." });
            let f: Vec<String> = COMBOS.iter().zip(&self.pru).filter(|x| *x.1 == Some(false)).map(|x| separa(x.0)).collect();
            if !f.is_empty() { ui.label(format!("No detectó: {}", f.join(",  "))); }
        }
        ui.add_space(8.0);
        ui.label(format!("Teclas presionadas ahora: {}. Máximo detectado: {}.", self.abajo.len(), self.maximo));
        ui.label(RichText::new("Para buscar el máximo, apoya los diez dedos en el teclado. 3 teclas alcanzan para 1 sílaba por golpe, 5 para 2, 6 para 3 o 4, y 10 para todo junto.").weak());
        if ui.button("Empezar otra vez").clicked() { self.pru = vec![None; COMBOS.len()]; self.maximo = 0; }
        ui.add_space(8.0);
        self.teclado(ui, &guia, false);
    }
    fn libre(&mut self, ui: &mut Ui) {
        ui.heading("Escribir libre");
        ui.label("Funciona igual que Esteno en los demás programas: atajos, frases, números, H para borrar.");
        egui::Frame::none().fill(ui.visuals().extreme_bg_color).rounding(8.0).inner_margin(14.0).show(ui, |ui| egui::ScrollArea::vertical().stick_to_bottom(true).max_height((ui.available_height() - 360.0).max(80.0)).min_scrolled_height(80.0).auto_shrink([false, false]).show(ui, |ui| ui.label(RichText::new({ let i = self.pos(0); format!("{}|{}", &self.hoja[..i], &self.hoja[i..]) }).size(22.0))));
        let pend = self.n.pendiente();
        let t = if pend.is_empty() { " ".to_string() } else {
            let sale = if let Some(l) = pend.strip_prefix('~') { Some(l.to_string()) } else if pend.contains('[') { self.n.dic.frase(&pend.replace('[', "")).cloned() } else { self.n.sale() };
            format!("{}   =   {}", separa(&pend), sale.map(|x| x.replace(CURSOR, "")).unwrap_or("sin palabra todavía".into()))
        };
        ui.label(RichText::new(t).size(18.0).strong());
        ui.horizontal(|ui| { if ui.button("Copiar").clicked() { ui.ctx().copy_text(self.hoja.clone()); } if ui.button("Borrar todo").clicked() { { self.hoja.clear(); self.cursor = 0; }; self.n.reiniciar(); } });
        ui.add_space(8.0);
        self.teclado(ui, &[], false);
    }
}
fn separa(s: &str) -> String { s.chars().map(String::from).collect::<Vec<_>>().join(" ") }
pub fn ficha(ui: &mut Ui, sonido: &str, teclas: &str, sig: bool) {
    let (bg, fg) = color(teclas.chars().next().unwrap_or(' '));
    let sola = sonido.is_empty();
    let a = ui.painter().layout_no_wrap(sonido.to_string(), FontId::proportional(17.0), fg);
    let b = ui.painter().layout_no_wrap(teclas.to_string(), FontId::proportional(if sola { 16.0 } else { 13.0 }), fg);
    let (r, _) = ui.allocate_exact_size(vec2(a.size().x.max(b.size().x).max(10.0) + 16.0, if sola { 26.0 } else { 44.0 }), egui::Sense::hover());
    let p = ui.painter();
    p.rect(r, Rounding::same(6.0), bg, if sig { Stroke::new(3.0_f32, ui.visuals().strong_text_color()) } else { Stroke::NONE });
    let en = |g: &std::sync::Arc<egui::Galley>, y: f32| pos2(r.center().x - g.size().x / 2.0, y - g.size().y / 2.0);
    if sola { p.galley(en(&b, r.center().y), b, fg); } else { p.galley(en(&a, r.top() + 14.0), a, fg); p.galley(en(&b, r.top() + 32.0), b, fg); }
}
impl eframe::App for Practica {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.mirado.elapsed() > Duration::from_millis(900) {
            self.mirado = Instant::now();
            self.mira();
        }
        ctx.request_repaint_after(Duration::from_secs(1));
        if matches!(self.vista, Vista::Lecciones | Vista::Libre | Vista::Teclado) {
            ctx.memory_mut(|m| if let Some(f) = m.focused() { m.surrender_focus(f); });
            let ev = ctx.input_mut(|i| { let (t, r) = std::mem::take(&mut i.events).into_iter().partition(|e| matches!(e, egui::Event::Key { .. } | egui::Event::Text(_))); i.events = r; t as Vec<egui::Event> });
            if !ctx.input(|i| i.focused) { self.abajo.clear(); self.en.clear(); self.n.soltar_todo(); self.shift = false; }
            for e in ev { if let egui::Event::Key { key, physical_key, pressed, repeat, modifiers } = e {
                if repeat || (pressed && (modifiers.ctrl || modifiers.alt || modifiers.command)) || self.steno { continue; }
                if let Some(c) = tecla_egui(physical_key.unwrap_or(key)) { self.teclea(c, pressed, modifiers.shift); }
            } }
        }
        let antes = (self.cfg.clone(), self.av.clone());
        egui::TopBottomPanel::top("arriba").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (v, t) in [(Vista::Guia, "Cómo funciona"), (Vista::Lecciones, "Lecciones"), (Vista::Buscar, "¿Cómo se escribe?"), (Vista::Libre, "Escribir libre"), (Vista::Teclado, "Probar teclado")] { if ui.selectable_label(self.vista == v, t).clicked() { self.vista = v; self.sigue(); self.n.reiniciar(); } }
                ui.separator();
                let corto = match self.n.forma { Forma { modo: Modo::Teclas, .. } => "Tecla por tecla".to_string(), Forma { modo: Modo::Silabas, silabas: 1 } => "Por sílabas".into(), Forma { modo: Modo::Silabas, silabas } => format!("Hasta {silabas} sílabas"), _ => "Todo junto".into() };
                // Cambia el ajuste de este teclado si tiene uno propio; si no, el general
                let mut f = self.n.forma;
                egui::ComboBox::from_id_salt("modo").width(150.0).selected_text(corto).show_ui(ui, |ui| for (m, t) in crate::menu::MODOS { ui.selectable_value(&mut f.modo, m, t); });
                if f.modo == Modo::Silabas { egui::ComboBox::from_id_salt("silabas").width(50.0).selected_text(f.silabas.to_string()).show_ui(ui, |ui| for i in 1..=MAX_SILABAS { ui.selectable_value(&mut f.silabas, i, format!("{i} por golpe")); }); }
                if f != self.n.forma { match self.cfg.teclados.get_mut(&self.ultimo) { Some(x) => *x = f, None => { self.cfg.modo = f.modo; self.cfg.silabas = f.silabas; } } }
                egui::ComboBox::from_id_salt("idioma").width(110.0).selected_text(self.cfg.idioma.clone()).show_ui(ui, |ui| for i in crate::idioma::lista() { ui.selectable_value(&mut self.cfg.idioma, i.clone(), i); });
                ui.label("Iluminar"); let op = ["Siempre", "Si fallo", "Nunca"];
                egui::ComboBox::from_id_salt("pista").width(100.0).selected_text(op[self.av.pista.min(2) as usize]).show_ui(ui, |ui| for (i, t) in op.iter().enumerate() { ui.selectable_value(&mut self.av.pista, i as u8, *t); });
                ui.checkbox(&mut self.cfg.espacio_auto, "Espacio automático");
            });
            if self.perfil != config::PRINCIPAL { ui.label(RichText::new(format!("Perfil: {}", self.perfil)).weak()); }
            if self.steno { ui.horizontal(|ui| { ui.colored_label(ui.visuals().warn_fg_color, "Esteno está en modo steno. Para practicar necesitas el teclado normal."); if ui.button("Cambiar a teclado normal").clicked() { pedir("normal"); self.mirado -= Duration::from_secs(2); } }); }
            ui.add_space(4.0);
        });
        if antes.0 != self.cfg { let _ = self.cfg.guardar(); if antes.0.idioma != self.cfg.idioma { self.cambia_idioma(); } else { self.adopta(); self.sigue(); } if self.vivo { pedir("recargar"); } }
        if self.vista == Vista::Lecciones {
            egui::SidePanel::left("lista").resizable(false).exact_width(190.0).show(ctx, |ui| egui::ScrollArea::vertical().show(ui, |ui| for (i, l) in self.n.dic.paquete.lecciones.clone().iter().enumerate() {
                let t = if self.av.hechas.contains(&l.t) { format!("{}  (lista)", l.t) } else { l.t.clone() };
                if ui.selectable_label(i == self.av.leccion, t).clicked() { self.abre(i); }
            }));
        }
        egui::CentralPanel::default().show(ctx, |ui| egui::ScrollArea::vertical().id_salt(("todo", self.vista as u8)).auto_shrink([false, false]).show(ui, |ui| match self.vista { Vista::Guia => crate::guia::mostrar(ui, &self.n.dic.paquete.guia), Vista::Lecciones => self.leccion(ui), Vista::Buscar => self.buscador(ui), Vista::Libre => self.libre(ui), Vista::Teclado => self.prueba(ui) }));
        if antes.1.pista != self.av.pista { self.guarda(); }
    }
}
