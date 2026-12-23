//! Reglas de sonido del español y búsqueda en el diccionario de cualquier idioma.
use crate::idioma::Paquete;
use std::{collections::{HashMap, HashSet}, hash::{DefaultHasher, Hash, Hasher}};

const DOBLES: [(char, &str); 7] = [('B', "PK"), ('F', "PT"), ('J', "SK"), ('C', "TS"), ('Y', "LM"), ('Ñ', "NM"), ('W', "RM")];
const FINALES: [(&str, &str); 4] = [("SIONEs", "1s"), ("SIOn", "1"), ("EnTE", "2"), ("DO", "3")];
/// La E está en los dos pulgares: X y N son la misma tecla. Por dentro siempre se guarda N.
fn una_e(s: &str) -> String { s.replace('X', "N") }
/// Teclas que conviene presionar: si el pulgar derecho ya hace I o U, la E va con el izquierdo, en X.
pub fn fisico(golpe: &str) -> String { if golpe.contains(['B', 'M']) { golpe.replace('N', "X") } else { golpe.into() } }
/// Un dedo, una tecla: cada pulgar presiona una de las suyas (A O E a la izquierda, E I U a la derecha) y cada mano hasta cuatro más.
pub fn cabe(s: &str) -> bool {
    let (mut izq, mut der, mut e, mut dedos) = (0, 0, 0, [0; 2]);
    for c in unicas(&una_e(s)).chars() {
        match c { 'C' | 'V' => izq += 1, 'B' | 'M' => der += 1, 'N' => e = 1, c if "QWERTASDFGZ12345".contains(c) => dedos[0] += 1, _ => dedos[1] += 1 }
    }
    izq <= 1 && der <= 1 && izq + der + e <= 2 && dedos.iter().all(|&n| n <= 4)
}
/// Parte un golpe que no cabe en los dedos: "iu" son dos teclas del mismo pulgar, así que va en dos.
pub fn corta(g: &str) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    for c in g.chars() { match o.last_mut() { Some(u) if !u.contains(c) && cabe(&format!("{u}{c}")) => u.push(c), _ => o.push(c.into()) } }
    o
}
/// Dedo que alcanza de forma natural cada tecla: 0 a 4 izquierda, 5 a 9 derecha. Los pulgares: X C V y B N M (la E cuenta como N).
fn dedo(c: char) -> usize {
    match c { 'Q' | 'A' | '1' => 0, 'W' | 'S' | 'Z' | '2' => 1, 'E' | 'D' | '3' => 2, 'R' | 'F' | 'T' | 'G' | '4' | '5' => 3, 'X' | 'C' | 'V' => 4,
        'B' | 'N' | 'M' => 5, 'Y' | 'H' | 'U' | 'J' | '6' | '7' => 6, 'I' | 'K' | '8' => 7, 'O' | 'L' | '9' => 8, _ => 9 }
}
/// Los dos números de una vocal: 1 2 3 4 5 = a e i o u, y en espejo 0 9 8 7 6. Primero el de la mano con menos teclas y dedo libre.
fn pares(s: &str, vocal: usize) -> [char; 2] {
    let t: Vec<usize> = s.chars().map(dedo).collect();
    let (a, b) = (b"12345"[vocal] as char, b"09876"[vocal] as char);
    let peso = |n: char| { let d = dedo(n); (t.contains(&d), t.iter().filter(|&&x| (x < 5) == (d < 5)).count()) };
    if peso(a) < peso(b) { [a, b] } else { [b, a] }
}
/// El mismo número en la otra mano.
fn espejo(n: char) -> Option<char> { "1234567890".find(n).map(|i| b"0987654321"[i] as char) }
/// Vocal fuerte de una palabra en español: 0 a 4 = a e i o u.
pub fn tonica(p: &str) -> Option<usize> {
    let p = p.to_lowercase();
    if let Some(i) = ['á', 'é', 'í', 'ó', 'ú'].iter().position(|&c| p.contains(c)) { return Some(i); }
    let mut w = p.clone();
    for (de, a, sig) in [("qu", "k", "ei"), ("gu", "g", "ei"), ("ü", "u", ""), ("h", "", "")] { w = rep(&w, de, a, sig); }
    let v: Vec<char> = w.chars().collect();
    let (abierta, vocal) = (|c: char| "aeo".contains(c), |c: char| "aeiou".contains(c));
    let v: Vec<char> = (0..v.len()).map(|i| if v[i] == 'y' && !v.get(i + 1).is_some_and(|&c| vocal(c)) { 'i' } else { v[i] }).collect();
    let mut n: Vec<(char, usize)> = vec![]; // núcleos: vocal que suena más y dónde termina
    for (i, &c) in v.iter().enumerate().filter(|x| vocal(*x.1)) {
        match n.last_mut() {
            Some(u) if u.1 + 1 == i && !(abierta(v[i - 1]) && abierta(c)) => { u.1 = i; if abierta(c) || (!abierta(u.0) && !(p.ends_with('y') && i + 1 == v.len())) { u.0 = c; } }
            _ => n.push((c, i)),
        }
    }
    let llana = n.len() > 1 && !p.ends_with('y') && v.last().is_some_and(|&c| "aeiouns".contains(c));
    n.len().checked_sub(if llana { 2 } else { 1 }).and_then(|i| "aeiou".find(n[i].0))
}
/// Con uno o dos números junto a letras, no importa dónde vayan ni en qué orden.
pub fn numero_al_final(s: &str) -> String {
    let mut n: Vec<char> = s.chars().filter(char::is_ascii_digit).collect();
    if n.is_empty() || n.len() > 2 || s.len() == n.len() { return s.into(); }
    n.sort();
    s.chars().filter(|c| !c.is_ascii_digit()).chain(n).collect()
}
/// Teclas que caben junto con `marca`, en su orden. Las consonantes se eligen primero.
fn ajusta(s: &str, marca: &str) -> String {
    let mut si = String::new();
    for vocal in [false, true] { for c in s.chars().filter(|c| "CVBNM".contains(*c) == vocal) { if cabe(&format!("{si}{c}{marca}")) { si.push(c); } } }
    s.chars().filter(|c| si.contains(*c)).collect::<String>() + marca
}

pub fn es_vocal(c: char) -> bool { "AEIOU".contains(c) }

/// Tecla física (posición en un teclado inglés) de cada sonido.
fn tecla(c: char) -> char {
    match c {
        'S' => 'A', 'T' => 'W', 'K' => 'S', 'P' => 'E', 'D' => 'D', 'R' => 'F', 'L' => 'R', 'N' => 'G', 'M' => 'Q', 'G' => 'T',
        'A' => 'C', 'O' => 'V', 'I' => 'B', 'E' => 'N', 'U' => 'M',
        'r' => 'J', 'n' => 'K', 'k' => 'L', 's' => ';', 'l' => 'O', 'p' => 'I', 'd' => 'P', '1' => 'U', '2' => 'Y', '3' => '\'',
        o => o,
    }
}
pub fn sonido_de(k: char) -> Option<char> {
    "STKPDRLNMGAOIEUrnkslpd123".chars().find(|&c| tecla(c) == k)
}

/// Reemplaza `de` por `a`; si `sig` no está vacío, solo cuando lo sigue una de esas letras.
fn rep(s: &str, de: &str, a: &str, sig: &str) -> String {
    let mut o = String::new();
    let mut r = s;
    while !r.is_empty() {
        if let Some(q) = r.strip_prefix(de) {
            if sig.is_empty() || q.chars().next().is_some_and(|c| sig.contains(c)) { o.push_str(a); r = q; continue; }
        }
        let c = r.chars().next().unwrap();
        o.push(c);
        r = &r[c.len_utf8()..];
    }
    o
}
pub fn sin_acento(c: char) -> char {
    match c { 'á' => 'a', 'é' => 'e', 'í' => 'i', 'ó' => 'o', 'ú' => 'u', 'Á' => 'A', 'É' => 'E', 'Í' => 'I', 'Ó' => 'O', 'Ú' => 'U', o => o }
}
pub fn sonidos(p: &str) -> String {
    let mut w: String = p.to_lowercase().chars().map(sin_acento).collect();
    for ini in ["mex", "oax", "tex"] {
        if w.starts_with(ini) && ["ic", "ac", "as"].iter().any(|f| w[3..].starts_with(f)) { w = w.replacen('x', "j", 1); }
    }
    if w.starts_with("xal") { w = w.replacen('x', "j", 1); }
    if w.starts_with("ps") { w = w[1..].to_string(); }
    for (de, a, sig) in [("gu", "G", "ei"), ("ü", "u", ""), ("ch", "C", ""), ("ll", "Y", ""), ("rr", "W", ""), ("qu", "K", "ei"), ("sc", "S", "ei"),
        ("c", "S", "ei"), ("c", "K", ""), ("k", "K", ""), ("q", "K", ""), ("g", "J", "ei"), ("y", "Y", "aeiou"), ("y", "i", ""), ("h", "", "")] {
        w = rep(&w, de, a, sig);
    }
    if w.starts_with('x') { w = w.replacen('x', "S", 1); }
    for (de, a) in [("x", "KS"), ("w", "u"), ("z", "S"), ("v", "B")] { w = w.replace(de, a); }
    let v: Vec<char> = w.to_uppercase().chars().collect();
    let (mut o, mut i) = (String::new(), 0);
    while i < v.len() {
        o.push(v[i]);
        i += if i + 1 < v.len() && v[i] == v[i + 1] && "SPTBDGFMNKJ".contains(v[i]) { 2 } else { 1 };
    }
    o
}
fn coda(c: char) -> char {
    match c { 'R' | 'W' => 'r', 'N' | 'M' | 'Ñ' => 'n', 'S' => 's', 'L' | 'Y' => 'l', 'D' | 'T' => 'd', 'K' | 'G' | 'J' | 'C' => 'k', 'P' | 'B' | 'F' => 'p', o => o }
}
/// Mayúscula = inicio de sílaba o vocal; minúscula = final de sílaba.
pub fn unidades(p: &str) -> Vec<char> {
    let f: Vec<char> = sonidos(p).chars().collect();
    let (mut o, mut i, mut ini) = (vec![], 0, true);
    while i < f.len() {
        let v = es_vocal(f[i]);
        let mut j = i;
        while j < f.len() && es_vocal(f[j]) == v { j += 1; }
        let g = &f[i..j];
        if v { o.extend(g); }
        else if ini { o.extend(g); }
        else if j == f.len() { o.extend(g.iter().map(|&c| coda(c))); }
        else {
            let grupo = g.len() >= 2 && matches!((g[g.len() - 2], g[g.len() - 1]), ('P' | 'B' | 'K' | 'G' | 'F', 'L' | 'R') | ('T' | 'D', 'R'));
            let n = g.len() - if grupo { 2 } else { 1 };
            o.extend(g[..n].iter().map(|&c| coda(c)));
            o.extend(&g[n..]);
        }
        ini = false;
        i = j;
    }
    o
}
pub fn con_final(u: &[char]) -> Vec<char> {
    let s: String = u.iter().collect();
    let plural = s.ends_with('s') && !s.ends_with("SIONEs");
    let x = if plural { &s[..s.len() - 1] } else { &s[..] };
    for (e, k) in FINALES {
        if x.ends_with(e) && x.len() > e.len() {
            return x[..x.len() - e.len()].chars().chain(k.chars()).chain(plural.then_some('s')).collect();
        }
    }
    u.to_vec()
}
pub fn teclas(u: &[char]) -> String {
    let mut o = String::new();
    for &c in u {
        match DOBLES.iter().find(|d| d.0 == c) { Some(d) => o.extend(d.1.chars().map(tecla)), None => o.push(tecla(c)) }
    }
    o
}
pub fn unicas(s: &str) -> String {
    let mut v = String::new();
    for c in s.chars() { if !v.contains(c) { v.push(c); } }
    v
}
fn conjunto(s: &str) -> u64 {
    s.chars().fold(0, |m, c| m | 1 << match c { 'X' => b'N' - b'A', 'A'..='Z' => c as u8 - b'A', '0'..='9' => c as u8 - b'0' + 26, ';' => 36, '\'' => 37, _ => 38 })
}
/// Cómo se presionan las teclas.
#[derive(Clone, Copy, PartialEq, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Modo { #[default] Teclas, Silabas, Junto }

/// Modo y, si es por sílabas, cuántas van como máximo en cada golpe.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Forma { pub modo: Modo, pub silabas: u8 }
impl Forma { pub const fn de(modo: Modo) -> Self { Forma { modo, silabas: 1 } } }
pub const MAX_SILABAS: u8 = 4;

/// Teclas de la palabra en curso y dónde empieza cada golpe (grupo presionado a la vez).
#[derive(Clone, Default, Debug)]
pub struct Tecleo { pub teclas: String, inicios: Vec<usize> }
impl Tecleo {
    /// `nuevo`: no había otra tecla presionada. Repetir una tecla también empieza otro golpe.
    pub fn agrega(&mut self, k: char, nuevo: bool) {
        let k = if k == 'X' && !self.teclas.starts_with('~') { 'N' } else { k };
        if nuevo || self.inicios.last().is_none_or(|&i| self.teclas[i..].contains(k)) { self.inicios.push(self.teclas.len()); }
        self.teclas.push(k);
    }
    pub fn quita(&mut self) -> bool { let r = self.teclas.pop().is_some(); let n = self.teclas.len(); self.inicios.retain(|&i| i < n); r }
    pub fn vacio(&self) -> bool { self.teclas.is_empty() }
    pub fn golpes(&self) -> Vec<&str> { self.inicios.iter().enumerate().map(|(j, &i)| &self.teclas[i..self.inicios.get(j + 1).copied().unwrap_or(self.teclas.len())]).collect() }
}
impl Tecleo {
    /// Separa los números del principio y del final: 3, SCAC, 25.
    pub fn sin_numeros(&self) -> (String, Tecleo, String) {
        let num = |c: char| c.is_ascii_digit();
        let a = self.teclas.len() - self.teclas.trim_start_matches(num).len(); let z = self.teclas.trim_end_matches(num).len().max(a);
        let mut m = Tecleo { teclas: self.teclas[a..z].into(), inicios: self.inicios.iter().filter(|&&i| i >= a && i < z).map(|i| i - a).collect() };
        if !m.teclas.is_empty() && m.inicios.first() != Some(&0) { m.inicios.insert(0, 0); }
        (self.teclas[..a].into(), m, self.teclas[z..].into())
    }
}
/// Ordena un golpe: inicio, vocales, final. Las vocales tienen varios órdenes posibles (ia, ai, iu, ui).
fn ordenes(g: &str) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    for voc in ["BMNCV", "MBNCV", "NCVBM", "NCVMB"] {
        let orden = format!("[EWASDTGFRQ{voc}JOKPLIUY';H");
        let mut v: Vec<char> = g.chars().collect();
        v.sort_by_key(|&c| orden.find(c).unwrap_or(99));
        let x: String = v.into_iter().collect();
        if !o.contains(&x) { o.push(x); }
    }
    o
}
/// Separa las unidades de una palabra en golpes de una sílaba.
pub fn golpes(u: &[char]) -> Vec<String> {
    let (mut o, mut act, mut est): (Vec<Vec<char>>, Vec<char>, u8) = (vec![], vec![], 0);
    for &c in u {
        let t = if es_vocal(c) { 1 } else if c.is_uppercase() { 0 } else { 2 };
        if !act.is_empty() && (t < est || (t == 1 && (act.contains(&c) || ("AEO".contains(c) && act.last().is_some_and(|&a| "AEO".contains(a)))))) { o.push(std::mem::take(&mut act)); }
        act.push(c);
        est = t;
    }
    if !act.is_empty() { o.push(act); }
    o.iter().map(|g| teclas(g)).collect()
}
/// Trozos que caben en un golpe, con el número de su sílaba.
fn trozos(g: &[String]) -> Vec<(String, usize)> { g.iter().enumerate().flat_map(|(i, x)| corta(x).into_iter().map(move |y| (y, i))).collect() }
fn clave(v: &[u64]) -> u64 { let mut h = DefaultHasher::new(); v.hash(&mut h); h.finish() }
/// Revisa las teclas de un atajo personal nuevo.
pub fn codigo_propio(c: &str) -> Result<String, String> {
    let c = codigo(c)?;
    if cabe(&c) { Ok(c) } else { Err("No cabe en un acorde: usa una tecla por pulgar (X C V y B N M) y hasta 4 más por mano. X y N son la misma E.".into()) }
}
fn codigo(c: &str) -> Result<String, String> {
    let c = unicas(&una_e(&c.to_uppercase()).chars().filter(|c| !c.is_whitespace()).collect::<String>());
    if c.is_empty() { return Err("Escribe las teclas del atajo.".into()); }
    if let Some(x) = c.chars().find(|x| !(x.is_ascii_alphanumeric() || ";'".contains(*x))) { return Err(format!("La tecla {x} no se puede usar en un atajo.")); }
    if c.chars().all(|x| x.is_ascii_digit()) { return Err("Agrega una letra: los números solos escriben un número.".into()); }
    let c = numero_al_final(&c);
    if c == "H" { return Err("H sola ya sirve para borrar.".into()); }
    Ok(c)
}
fn normal(s: &str) -> String { s.replace("GG", "GQ").replace("RR", "RQ").replace("FF", "FQ") }

/// Si un golpe repite una tecla, lo parte en dos.
pub fn separar_repetidas(g: &[String]) -> Vec<String> {
    let mut o = vec![];
    for x in g { let mut a = String::new(); for c in x.chars() { if a.contains(c) { o.push(std::mem::take(&mut a)); } a.push(c); } if !a.is_empty() { o.push(a); } }
    o
}
/// Marca dónde queda el cursor en un fragmento de código.
pub const CURSOR: char = '▮';
/// `cortes`: golpes por sílaba separados con /, en los idiomas de tabla.
pub struct Palabra { cortes: String, pub texto: String, pub sonido: String, pub media: String, pub atajo: String }
fn hash(s: &str) -> u64 { let mut h = DefaultHasher::new(); s.hash(&mut h); h.finish() }
#[derive(Default)]
pub struct Diccionario {
    pub paquete: Paquete,
    pub palabras: Vec<Palabra>,
    // Claves resumidas (hash) para gastar poca memoria; al buscar se comprueba el texto.
    indice: HashMap<u64, u32>,
    seq: HashMap<u64, u32>,
    set: HashMap<u64, u32>,
    /// Palabras por golpes de hasta N sílabas, para cada N mayor que 1 en uso.
    grupos: HashMap<u8, HashMap<u64, u32>>,
    /// Atajos personales (teclas, texto): ganan a todo lo demás.
    pub propios: Vec<(String, String)>,
    /// Al calcular atajos: teclas completas de todas las palabras, para no pisar las que vienen después.
    pub reserva: HashMap<u64, String>,
    /// Atajos ya publicados de otras palabras, que uno nuevo no debe quitar.
    apartados: HashMap<u64, String>,
    frases: HashMap<u64, String>,
    pub lista_frases: Vec<(String, String)>,
}
#[derive(Debug, PartialEq)]
pub enum Via { Sonido, Atajo, Deducida }

impl Diccionario {
    fn por_seq(&self, s: &str) -> Option<u32> { self.seq.get(&hash(s)).copied().filter(|&i| self.palabras.get(i as usize).is_some_and(|p| p.sonido == s || p.media == s)) }
    fn por_texto(&self, w: &str) -> Option<u32> { self.indice.get(&hash(w)).copied().filter(|&i| self.palabras[i as usize].texto == w) }
    /// Líneas "texto<TAB>atajo<TAB>golpes" en orden de uso. Sin atajo, se calcula uno libre.
    pub fn cargar(&mut self, tsv: &str) {
        for l in tsv.lines() {
            if l.trim().is_empty() || l.starts_with('#') || l.starts_with("texto\tatajo") { continue; }
            let mut c = l.split('\t');
            let w = c.next().unwrap();
            self.agregar(w, c.next().map(str::trim).filter(|x| !x.is_empty()), c.next().map(str::trim).filter(|x| !x.is_empty()));
        }
    }
    /// Una palabra por línea, o "palabra,TECLAS".
    pub fn cargar_mias(&mut self, t: &str) {
        for l in t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) { let (w, a) = l.split_once(',').unwrap_or((l, "")); self.agregar(w.trim(), Some(a.trim()).filter(|a| !a.is_empty()), None); }
    }
    /// Aparta los atajos que ya trae un palabras.tsv, para que un atajo nuevo no los quite.
    pub fn apartar(&mut self, tsv: &str) {
        for l in tsv.lines().skip(1) { let mut c = l.split('\t'); if let (Some(w), Some(a)) = (c.next(), c.next()) { if !a.is_empty() && cabe(a) { self.apartados.entry(conjunto(a)).or_insert(w.into()); } } }
    }
    /// Anota las teclas de todas las palabras de `otro` para que ningún atajo nuevo las use.
    pub fn reservar(&mut self, otro: &Diccionario) { for p in &otro.palabras { for k in [&p.sonido, &p.media] { self.reserva.entry(hash(k)).or_insert(p.texto.clone()); } } }
    /// Teclas de una palabra que aún no está: (como suena, con terminación, cortes, unidades).
    fn formas(&self, w: &str, golpes_dados: Option<&str>) -> Option<(String, String, String, Vec<(bool, String)>)> {
        let (full, media, cortes, unid): (String, String, String, Vec<(bool, String)>) = if self.paquete.espanol() && golpes_dados.is_none() {
            let u = unidades(w);
            let uf = con_final(&u);
            (teclas(&u), teclas(&uf), String::new(), uf.iter().map(|&c| (es_vocal(c), teclas(&[c]))).collect())
        } else {
            let g = golpes_dados.map(str::to_uppercase).or_else(|| self.paquete.deducir(w))?;
            let mut u: Vec<(bool, String)> = vec![];
            for x in g.split('/') { let mut antes = false; for c in x.chars() { let v = "CVBNM".contains(c); match u.last_mut() { Some(p) if v && antes => p.1.push(c), _ => u.push((v, c.to_string())) } antes = v; } }
            let f = g.replace('/', "");
            (f.clone(), f, g, u)
        };
        if full.is_empty() { return None; }
        let ocupa = |m: &str| self.por_seq(&format!("{full}{m}")).is_some_and(|i| self.palabras[i as usize].sonido.strip_suffix(m) == Some(full.as_str()));
        let marca = [String::new(), "H".into()].into_iter().chain((3..).map(|k| format!("H{k}"))).find(|m| !ocupa(m)).unwrap();
        Some((full + &marca, media + &marca, cortes, unid))
    }
    /// Ninguna otra palabra usa esas teclas, ni juntas ni en ese orden.
    fn libre(&self, c: &str, w: &str) -> bool {
        // una posición que todavía no existe es la de la palabra que se está agregando
        let suya = |i: u32| self.palabras.get(i as usize).is_none_or(|p| p.texto == w);
        self.set.get(&conjunto(c)).is_none_or(|&i| suya(i)) && self.por_seq(c).is_none_or(suya) && self.reserva.get(&hash(c)).is_none_or(|t| t == w)
    }
    fn elige(&self, w: &str, unid: &[(bool, String)]) -> String {
        [false, true].into_iter().find_map(|resto| self.candidatos(w, unid, resto).into_iter().find(|c| cabe(c) && c != "H" && self.apartados.get(&conjunto(c)).is_none_or(|t| t == w) && !(self.paquete.signos_libres && c.starts_with([';', '\''])) && self.libre(c, w))).unwrap_or_default()
    }
    /// Atajo libre para algo que no está, sin agregarlo. De un correo usa el nombre; de una mezcla, las letras.
    pub fn proponer(&self, w: &str) -> Option<String> {
        let l: String = w.split('@').find(|x| x.contains(char::is_alphabetic))?.chars().filter(|c| c.is_alphabetic()).collect();
        let (.., u) = self.formas(&l, None)?;
        [false, true].into_iter().find_map(|resto| self.candidatos(&l, &u, resto).into_iter().find(|c| codigo_propio(c).as_ref() == Ok(c) && self.ocupante(c).is_none()))
    }
    /// Qué escriben ya esas teclas.
    pub fn ocupante(&self, c: &str) -> Option<String> {
        self.propios.iter().rev().find(|p| conjunto(&p.0) == conjunto(c)).map(|p| p.1.clone()).or_else(|| self.set.get(&conjunto(c)).copied().or_else(|| self.por_seq(c)).map(|i| self.palabras[i as usize].texto.clone()))
    }
    pub fn agregar(&mut self, w: &str, atajo: Option<&str>, golpes_dados: Option<&str>) -> bool {
        // Una copia de un idioma hecha antes de la 0.11 usa X como B
        let (a, g) = (atajo.map(una_e), golpes_dados.map(|g| g.replace('X', "ES")));
        let (atajo, golpes_dados) = (a.as_deref(), g.as_deref());
        if w.is_empty() || self.por_texto(w).is_some() { return false; }
        let Some((full, media, cortes, unid)) = self.formas(w, golpes_dados) else { return false };
        let i = self.palabras.len() as u32;
        for k in [&full, &media] { self.seq.entry(hash(k)).or_insert(i); }
        // La palabra completa, toda junta: la gana la más usada
        for k in [&media, &full] { if cabe(k) { self.set.entry(conjunto(k)).or_insert(i); } }
        let atajo = match atajo.filter(|a| self.libre(a, w)) { Some(a) => a.to_string(), None => self.elige(w, &unid) };
        if !atajo.is_empty() { self.set.entry(conjunto(&atajo)).or_insert(i); }
        self.indice.insert(hash(w), i);
        let (mut sonido, mut media) = (full, media);
        sonido.shrink_to_fit(); media.shrink_to_fit();
        self.palabras.push(Palabra { cortes, texto: w.into(), sonido, media, atajo });
        true
    }
    /// Golpes de una sílaba, sin la marca de palabra repetida, y la marca.
    pub fn partes(&self, p: &Palabra) -> (Vec<String>, String) {
        let g: Vec<String> = if p.cortes.is_empty() { golpes(&con_final(&unidades(&p.texto))) } else { p.cortes.split('/').map(String::from).collect() };
        let marca = p.media.strip_prefix(&g.concat()).unwrap_or("").to_string();
        (g, marca)
    }
    /// Entradas cuyo texto contiene lo buscado, para idiomas con fragmentos.
    pub fn parecidas(&self, q: &str) -> Vec<&Palabra> { let q = q.to_lowercase(); let mut v: Vec<&Palabra> = self.palabras.iter().filter(|p| p.texto.to_lowercase().contains(&q)).take(400).collect(); v.sort_by_key(|p| !p.texto.to_lowercase().starts_with(&q)); v.truncate(6); v }
    /// Vocal que da su número a la palabra: la fuerte en español, la primera en los demás idiomas.
    fn vocal(&self, w: &str, u: &[(bool, String)]) -> Option<usize> {
        if self.paquete.espanol() { tonica(w) } else { u.iter().find(|x| x.0).and_then(|x| "CNBVM".find(x.1.chars().next()?)) }
    }
    /// Atajos posibles, del más fácil de deducir al menos. Con `resto`, los pocos que no siguen las reglas de la guía.
    fn candidatos(&self, w: &str, u: &[(bool, String)], resto: bool) -> Vec<String> {
        let voc: Vec<usize> = (0..u.len()).filter(|&i| u[i].0).collect();
        let con = |k: &[usize]| unicas(&u.iter().enumerate().filter(|(i, x)| !x.0 || k.contains(i)).map(|x| x.1 .1.as_str()).collect::<String>());
        let mut b = vec![con(&[])];
        if let (Some(&p), Some(&q)) = (voc.first(), voc.last()) { b.extend([con(&[p]), con(&[q]), con(&[p, q]), con(&voc)]); }
        b.retain(|x| !x.is_empty());
        let mut o: Vec<String> = vec![];
        for m in ["", "H"] { o.extend(b.iter().map(|x| ajusta(x, m))); }
        let v = self.vocal(w, u);
        if let (Some(v), false) = (v, resto) {
            for i in 0..2 { o.extend(b.iter().map(|x| ajusta(x, &pares(x, v)[i].to_string()))); }
            for x in &b { o.extend(pares(x, v).map(|n| ajusta(x, &format!("H{n}")))); }
            // Dos números: la vocal fuerte y otra de sus vocales
            let mut otras: Vec<usize> = vec![];
            for z in u.iter().filter(|x| x.0).filter_map(|x| "CNBVM".find(x.1.chars().next()?)) { if z != v && !otras.contains(&z) { otras.push(z); } }
            for m in ["", "H"] { for &z in &otras { for x in &b { for n in pares(x, v) { o.extend(pares(&format!("{x}{n}"), z).map(|k| ajusta(x, &numero_al_final(&format!("{m}{n}{k}")))).into_iter().filter(|y| y.len() > m.len() + 2)); } } } }
        }
        if !resto { return o; }
        o.clear();
        // Muy pocas palabras llegan aquí: sin una tecla de en medio o con otro número
        let mut q: Vec<String> = vec![];
        for x in b.iter().rev().filter(|x| x.len() > 2) { for i in (1..x.len()).rev() { q.push(format!("{}{}", &x[..i], &x[i + 1..])); } }
        if let Some(v) = v { for m in ["", "H"] { for y in &q { o.extend(pares(y, v).map(|n| ajusta(y, &format!("{m}{n}")))); } } }
        for y in &q { for m in ["", "H"] { o.push(ajusta(y, m)); } }
        for x in b.iter().chain(&q) { for n in "1234567890".chars() { for m in ["", "H"] { o.push(ajusta(x, &format!("{m}{n}"))); } } }
        for x in &b { for n in "1234567890".chars() { for k in "1234567890".chars().filter(|&k| k > n) { for m in ["", "H"] { o.push(ajusta(x, &format!("{m}{n}{k}"))); } } } }
        o
    }
    /// ¿El atajo se puede deducir con las reglas de la guía?
    pub fn sigue_reglas(&self, w: &str, atajo: &str, golpes: Option<&str>) -> bool { self.formas(w, golpes).is_some_and(|x| { self.candidatos(w, &x.3, false).iter().any(|y| y == atajo) }) }
    pub fn contiene(&self, w: &str) -> bool { self.info(w).is_some() }
    pub fn info(&self, w: &str) -> Option<&Palabra> {
        let min = w.to_lowercase();
        let may: String = min.chars().take(1).flat_map(char::to_uppercase).chain(min.chars().skip(1)).collect();
        [w, &min, &may].iter().find_map(|k| self.por_texto(k)).map(|i| &self.palabras[i as usize])
    }
    pub fn buscar(&self, crudo: &str, acorde: bool) -> Option<(String, Via)> {
        let t = |i: &u32| self.palabras[*i as usize].texto.clone();
        if acorde { return self.set.get(&conjunto(crudo)).map(|i| (t(i), Via::Atajo)); }
        let s = self.normal(&numero_al_final(&una_e(crudo)));
        if let Some(i) = self.por_seq(&s) { return Some((t(&i), Via::Sonido)); }
        if let Some(i) = self.set.get(&conjunto(&s)) { let (p, u) = (&self.palabras[*i as usize], unicas(&s)); if (p.atajo == u && (u.len() == s.len() || !p.atajo.contains(|c: char| c.is_ascii_digit()))) || unicas(&p.media) == u || unicas(&p.sonido) == u { return Some((t(i), Via::Atajo)); } }
        if self.paquete.espanol() { adivinar(&s).map(|w| (w, Via::Deducida)) } else { None }
    }
    fn normal(&self, s: &str) -> String { if self.paquete.espanol() { normal(s) } else { s.to_string() } }
    /// Teclas para escribir la palabra completa de un solo golpe, si ninguna más usada las tiene.
    pub fn junta(&self, p: &Palabra) -> Option<String> {
        [&p.media, &p.sonido].into_iter().map(|k| unicas(k)).find(|k| cabe(k) && self.set.get(&conjunto(k)).is_some_and(|&i| self.palabras[i as usize].texto == p.texto))
    }
    pub fn cargar_propios(&mut self, t: &str) {
        for (w, c) in t.lines().filter_map(|l| l.rsplit_once('|')) { if let (w, Ok(c)) = (w.trim(), codigo(c)) { if !w.is_empty() { self.propios.push((c, w.into())); } } }
    }
    pub fn propio(&self, t: &Tecleo, f: Forma) -> Option<(String, Via)> {
        let un_golpe = f.modo == Modo::Junto || (f.modo == Modo::Silabas && t.golpes().len() == 1);
        let k = numero_al_final(&t.teclas);
        self.propios.iter().rev().find(|p| p.0 == t.teclas || p.0 == k || (un_golpe && conjunto(&p.0) == conjunto(&t.teclas))).map(|p| (p.1.clone(), Via::Atajo))
    }
    /// Prepara la búsqueda con golpes de hasta `s` sílabas.
    pub fn preparar(&mut self, s: u8) {
        if (s < 2 && self.paquete.espanol()) || self.grupos.contains_key(&s) { return; }
        // g: (trozo, sílaba a la que pertenece). Un golpe lleva hasta `s` sílabas y debe caber en los dedos.
        fn partir(g: &[(String, usize)], s: usize, v: &mut Vec<u64>, o: &mut Vec<u64>) {
            if g.is_empty() { o.push(clave(v)); return; }
            let mut u = String::new();
            for n in 1..=g.len() {
                if g[n - 1].1 - g[0].1 >= s { break; }
                u += &g[n - 1].0;
                if n > 1 && !cabe(&u) { break; }
                v.push(conjunto(&u)); partir(&g[n..], s, v, o); v.pop();
            }
        }
        let mut m = HashMap::new();
        for (i, p) in self.palabras.iter().enumerate() {
            let (g, marca) = self.partes(p);
            let mut t = trozos(&g);
            let mut enteras: Vec<u64> = g.iter().map(|x| conjunto(x)).collect(); // quien sí puede con dos teclas en un pulgar
            if let Some(x) = t.last_mut() { x.0.push_str(&marca); }
            if let Some(x) = enteras.last_mut() { *x |= conjunto(&marca); }
            let mut o = vec![clave(&enteras)];
            partir(&t, s as usize, &mut vec![], &mut o);
            for h in o { m.entry(h).or_insert(i as u32); }
        }
        m.shrink_to_fit();
        self.grupos.insert(s, m);
    }
    /// Golpes para escribir una palabra con hasta `s` sílabas cada uno. Si así saldría otra más usada, los hace más cortos.
    pub fn golpes_de(&self, p: &Palabra, s: u8) -> Vec<String> {
        let (base, marca) = self.partes(p);
        let arma = |n: usize| { let mut g: Vec<String> = vec![]; let mut van = 0;
            for (x, i) in trozos(&base) { match g.last_mut() { Some(u) if i - van < n && cabe(&format!("{u}{x}")) && (n > 1 || i > van) => { *u = unicas(&format!("{u}{x}")); } _ => { g.push(x); van = i; } } } if !marca.is_empty() { g.push(marca.clone()); } g };
        // Si ni de una en una sale, queda el atajo
        (1..=s as usize).rev().map(arma).chain(std::iter::once(vec![p.atajo.clone()])).find(|g| {
            let mut t = Tecleo::default();
            for x in g { for (j, k) in x.chars().enumerate() { t.agrega(k, j == 0); } }
            self.buscar_comun(&t, Forma { modo: Modo::Silabas, silabas: s }).is_some_and(|r| r.0 == p.texto)
        }).unwrap_or_else(|| arma(1))
    }
    pub fn buscar_modo(&self, t: &Tecleo, f: Forma) -> Option<(String, Via)> { self.propio(t, f).or_else(|| self.buscar_comun(t, f)) }
    /// Busca sin los atajos personales. Por sílabas no importa el orden dentro de cada golpe.
    pub fn buscar_comun(&self, t: &Tecleo, f: Forma) -> Option<(String, Via)> {
        let r = self.buscar_exacto(t, f);
        if r.as_ref().is_some_and(|x| x.1 != Via::Deducida) { return r; }
        // El número de la otra mano dice la misma vocal
        let mut n = t.teclas.chars().filter(char::is_ascii_digit);
        let (Some(c), None) = (n.next(), n.next()) else { return r };
        let x = Tecleo { teclas: t.teclas.replace(c, &espejo(c).unwrap().to_string()), inicios: t.inicios.clone() };
        self.buscar_exacto(&x, f).filter(|y| self.info(&y.0).is_some_and(|p| p.texto == y.0 && conjunto(&p.atajo) == conjunto(&x.teclas))).or(r)
    }
    fn buscar_exacto(&self, t: &Tecleo, f: Forma) -> Option<(String, Via)> {
        if f.modo != Modo::Silabas { return self.buscar(&t.teclas, f.modo == Modo::Junto); }
        let palabra = |i: u32, v| Some((self.palabras[i as usize].texto.clone(), v));
        let g = t.golpes();
        let junto = self.set.get(&conjunto(&t.teclas)).copied();
        let varias = self.grupos.get(&f.silabas).and_then(|m| {
            let mut v: Vec<u64> = vec![];
            // El * puede ir en su propio golpe o con la última sílaba
            for x in &g { match v.last_mut() { Some(u) if x.chars().all(|c| c == 'H' || c.is_ascii_digit()) => *u |= conjunto(x), _ => v.push(conjunto(x)) } }
            m.get(&clave(&v)).copied()
        });
        let uno = if g.len() == 1 { junto } else { None }.into_iter().chain(varias).min();
        if let Some(i) = self.por_seq(&self.normal(&t.teclas)) {
            // Dentro de un golpe el orden es casualidad: "así" gana a "za" si se usa muchísimo más
            return match uno { Some(j) if (f.silabas < 2 && i > 100 * (j + 100)) || (f.silabas > 1 && i > 5 * (j + 50)) => palabra(j, Via::Atajo), _ => palabra(i, Via::Sonido) };
        }
        // Solo el español reconstruye el orden de las vocales; en los demás basta con el grupo
        let op: Vec<Vec<String>> = if self.paquete.espanol() { g.iter().map(|x| ordenes(x)).collect() } else { vec![vec!["-".into()]] };
        let n = op.iter().map(Vec::len).product::<usize>().min(256);
        let mejor = (0..n).filter_map(|mut r| {
            let s: String = op.iter().map(|o| { let x = o[r % o.len()].as_str(); r /= o.len(); x }).collect();
            self.por_seq(&normal(&s))
        }).chain(uno).min();
        if let Some(i) = mejor { return palabra(i, if Some(i) == uno { Via::Atajo } else { Via::Sonido }); }
        // Un atajo presionado en dos partes, si el teclado no detecta todas sus teclas
        if g.len() == 2 { if let Some(i) = junto.filter(|&i| conjunto(&self.palabras[i as usize].atajo) == conjunto(&t.teclas) && self.palabras[i as usize].atajo.len() == t.teclas.len()) { return palabra(i, Via::Atajo); } }
        if !self.paquete.espanol() { return None; }
        let s: String = op.iter().map(|o| o[0].as_str()).collect();
        adivinar(&normal(&s)).map(|w| (w, Via::Deducida))
    }
    /// Líneas "frase" o "frase,TECLAS". El código sale del primer sonido de cada palabra.
    pub fn cargar_frases(&mut self, csv: &str) {
        for l in csv.lines() {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') { continue; }
            let (f, c) = match l.rsplit_once('|') { Some((f, c)) => (f.trim(), Some(c.trim().to_uppercase())), None => (l, None) };
            self.agregar_frase(f, c);
        }
    }
    fn primer_sonido(&self, w: &str) -> String {
        if self.paquete.espanol() { return unidades(&w.chars().filter(|c| c.is_alphabetic()).collect::<String>()).first().map(|&c| teclas(&[c])).unwrap_or_default(); }
        let w = w.trim_matches(|c: char| !c.is_alphanumeric());
        let g = self.info(w).map(|p| p.cortes.clone()).or_else(|| self.paquete.deducir(w)).unwrap_or_default();
        self.paquete.sonidos(g.split('/').next().unwrap_or("")).first().map(|x| x.1.clone()).unwrap_or_default()
    }
    pub fn agregar_frase(&mut self, f: &str, codigo: Option<String>) -> Option<String> {
        let base = codigo.filter(|c| !c.is_empty()).unwrap_or_else(|| {
            let ini: String = f.split_whitespace().map(|w| self.primer_sonido(w)).collect();
            ajusta(&unicas(&ini), "[H").trim_end_matches("[H").to_string()
        });
        if base.is_empty() { return None; }
        let c = std::iter::once(base.clone()).chain(std::iter::once(format!("{base}H"))).chain((2..10).map(|n| format!("{base}H{n}"))).find(|c| !self.frases.contains_key(&conjunto(c)))?;
        self.frases.insert(conjunto(&c), f.to_string());
        self.lista_frases.push((f.to_string(), c.clone()));
        Some(c)
    }
    pub fn frase(&self, teclas: &str) -> Option<&String> { self.frases.get(&conjunto(&self.normal(teclas))) }
}

/// Ortografía más simple para algo que no está en el diccionario.
pub fn adivinar(s: &str) -> Option<String> {
    let s = s.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('H');
    if !s.contains(['C', 'V', 'B', 'N', 'M']) { return None; }
    let v: Vec<char> = s.chars().collect();
    let (mut o, mut i) = (String::new(), 0);
    while i < v.len() {
        let par: String = v[i..v.len().min(i + 2)].iter().collect();
        if let Some(d) = match par.as_str() { "EW" => Some("f"), "ES" => Some("b"), "AS" => Some("j"), "WA" => Some("ch"), "RQ" => Some("ll"), "GQ" => Some("ñ"), "FQ" => Some("rr"), _ => None } { o += d; i += 2; continue; }
        let c = sonido_de(v[i])?;
        let ei = matches!(v.get(i + 1).and_then(|&k| sonido_de(k)), Some('E' | 'I'));
        match c {
            'K' if ei => o += "qu", 'G' if ei => o += "gu", 'K' | 'k' => o.push('c'),
            '1' => o += "ción", '2' => o += "ente", '3' => o += "do",
            c => o.extend(c.to_lowercase()),
        }
        i += 1;
    }
    let mut o = o.replace("np", "mp").replace("nb", "mb");
    if o.starts_with("rr") { o.remove(0); }
    Some(o)
}
#[allow(dead_code)]
pub fn repetidos(d: &Diccionario) -> usize { d.palabras.len() - d.palabras.iter().map(|p| conjunto(&p.atajo)).collect::<HashSet<_>>().len() }
