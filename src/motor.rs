//! Reglas de sonido del español y búsqueda en el diccionario.
use std::{collections::{HashMap, HashSet}, hash::{DefaultHasher, Hash, Hasher}};

const DOBLES: [(char, &str); 6] = [('F', "PT"), ('J', "SK"), ('C', "TS"), ('Y', "LM"), ('Ñ', "NM"), ('W', "RM")];
const FINALES: [(&str, &str); 4] = [("SIONEs", "1s"), ("SIOn", "1"), ("EnTE", "2"), ("DO", "3")];
pub const MAX_TECLAS: usize = 10;

pub fn es_vocal(c: char) -> bool { "AEIOU".contains(c) }

/// Tecla física (posición en un teclado inglés) de cada sonido.
fn tecla(c: char) -> char {
    match c {
        'S' => 'A', 'T' => 'W', 'K' => 'S', 'P' => 'E', 'D' => 'D', 'R' => 'F', 'L' => 'R', 'N' => 'G', 'M' => 'Q', 'B' => 'X', 'G' => 'T',
        'A' => 'C', 'O' => 'V', 'I' => 'B', 'E' => 'N', 'U' => 'M',
        'r' => 'J', 'n' => 'K', 'k' => 'L', 's' => ';', 'l' => 'O', 'p' => 'I', 'd' => 'P', '1' => 'U', '2' => 'Y', '3' => '\'',
        o => o,
    }
}
pub fn sonido_de(k: char) -> Option<char> {
    "STKPDRLNMBGAOIEUrnkslpd123".chars().find(|&c| tecla(c) == k)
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
    s.chars().fold(0, |m, c| m | 1 << match c { 'A'..='Z' => c as u8 - b'A', '0'..='9' => c as u8 - b'0' + 26, ';' => 36, '\'' => 37, _ => 38 })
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
        if nuevo || self.inicios.last().is_none_or(|&i| self.teclas[i..].contains(k)) { self.inicios.push(self.teclas.len()); }
        self.teclas.push(k);
    }
    pub fn quita(&mut self) -> bool { let r = self.teclas.pop().is_some(); let n = self.teclas.len(); self.inicios.retain(|&i| i < n); r }
    pub fn vacio(&self) -> bool { self.teclas.is_empty() }
    pub fn golpes(&self) -> Vec<&str> { self.inicios.iter().enumerate().map(|(j, &i)| &self.teclas[i..self.inicios.get(j + 1).copied().unwrap_or(self.teclas.len())]).collect() }
}
/// Ordena un golpe: inicio, vocales, final. Las vocales tienen varios órdenes posibles (ia, ai, iu, ui).
fn ordenes(g: &str) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    for voc in ["BMNCV", "MBNCV", "NCVBM", "NCVMB"] {
        let orden = format!("[EWASDXTGFRQ{voc}JOKPLIUY';H");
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
fn clave(v: &[u64]) -> u64 { let mut h = DefaultHasher::new(); v.hash(&mut h); h.finish() }
/// Revisa las teclas de un atajo personal.
pub fn codigo_propio(c: &str) -> Result<String, String> {
    let c = unicas(&c.to_uppercase().chars().filter(|c| !c.is_whitespace()).collect::<String>());
    if c.is_empty() { return Err("Escribe las teclas del atajo.".into()); }
    if let Some(x) = c.chars().find(|x| !(x.is_ascii_alphanumeric() || ";'".contains(*x)) || *x == 'Z') { return Err(format!("La tecla {x} no se puede usar en un atajo.")); }
    if c.starts_with(|x: char| x.is_ascii_digit()) { return Err("Un atajo no puede empezar con número.".into()); }
    if c.contains(|x: char| x.is_ascii_digit()) && !c.contains('H') { return Err("Los números solo se usan después de H.".into()); }
    if c == "H" { return Err("H sola ya sirve para borrar.".into()); }
    if c.len() > MAX_TECLAS { return Err("Usa 10 teclas o menos.".into()); }
    Ok(c)
}
fn normal(s: &str) -> String { s.replace("GG", "GQ").replace("RR", "RQ").replace("FF", "FQ") }

pub struct Palabra { pub texto: String, pub sonido: String, pub media: String, pub atajo: String }
fn hash(s: &str) -> u64 { let mut h = DefaultHasher::new(); s.hash(&mut h); h.finish() }
#[derive(Default)]
pub struct Diccionario {
    pub palabras: Vec<Palabra>,
    // Claves resumidas (hash) para gastar poca memoria; al buscar se comprueba el texto.
    indice: HashMap<u64, u32>,
    seq: HashMap<u64, u32>,
    set: HashMap<u64, u32>,
    /// Palabras por golpes de hasta N sílabas, para cada N mayor que 1 en uso.
    grupos: HashMap<u8, HashMap<u64, u32>>,
    /// Atajos personales (teclas, texto): ganan a todo lo demás.
    pub propios: Vec<(String, String)>,
    frases: HashMap<u64, String>,
    pub lista_frases: Vec<(String, String)>,
}
#[derive(Debug, PartialEq)]
pub enum Via { Sonido, Atajo, Deducida }

impl Diccionario {
    fn por_seq(&self, s: &str) -> Option<u32> { self.seq.get(&hash(s)).copied().filter(|&i| { let p = &self.palabras[i as usize]; p.sonido == s || p.media == s }) }
    fn por_texto(&self, w: &str) -> Option<u32> { self.indice.get(&hash(w)).copied().filter(|&i| self.palabras[i as usize].texto == w) }
    /// Líneas "palabra,atajo[,sonido]" en orden de uso. Sin atajo, se calcula uno libre.
    pub fn cargar(&mut self, csv: &str) {
        for l in csv.lines() {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') || l == "palabra,atajo" { continue; }
            let mut c = l.splitn(3, ',');
            let w = c.next().unwrap().trim();
            self.agregar(w, c.next().map(str::trim).filter(|x| !x.is_empty()), c.next().map(str::trim));
        }
    }
    pub fn agregar(&mut self, w: &str, atajo: Option<&str>, sonido: Option<&str>) -> bool {
        if w.is_empty() || self.por_texto(w).is_some() { return false; }
        let u = unidades(w);
        let uf = con_final(&u);
        let (full, media) = match sonido { Some(s) => (s.to_string(), s.to_string()), None => (teclas(&u), teclas(&uf)) };
        if full.is_empty() { return false; }
        let ocupa = |m: &str| self.por_seq(&format!("{full}{m}")).is_some_and(|i| self.palabras[i as usize].sonido.strip_suffix(m) == Some(full.as_str()));
        let marca = [String::new(), "H".into()].into_iter().chain((3..).map(|k| format!("H{k}"))).find(|m| !ocupa(m)).unwrap();
        let i = self.palabras.len() as u32;
        let (full, media) = (full + &marca, media + &marca);
        for k in [&full, &media] { self.seq.entry(hash(k)).or_insert(i); }
        // La palabra completa, toda junta: la gana la más usada
        for k in [&media, &full] { if unicas(k).len() <= MAX_TECLAS { self.set.entry(conjunto(k)).or_insert(i); } }
        let atajo = match atajo {
            Some(a) => a.to_string(),
            None => self.candidatos(&uf).into_iter().find(|c| c.len() <= MAX_TECLAS && c != "H" && self.set.get(&conjunto(c)).is_none_or(|&j| j == i) && self.por_seq(c).is_none()).unwrap_or_default(),
        };
        if !atajo.is_empty() { self.set.entry(conjunto(&atajo)).or_insert(i); }
        self.indice.insert(hash(w), i);
        let (mut sonido, mut media) = (full, media);
        sonido.shrink_to_fit(); media.shrink_to_fit();
        self.palabras.push(Palabra { texto: w.into(), sonido, media, atajo });
        true
    }
    fn candidatos(&self, u: &[char]) -> Vec<String> {
        let voc: Vec<usize> = (0..u.len()).filter(|&i| es_vocal(u[i])).collect();
        let con = |k: &[usize]| unicas(&teclas(&u.iter().enumerate().filter(|(i, &c)| !es_vocal(c) || k.contains(i)).map(|x| *x.1).collect::<Vec<_>>()));
        let mut b = vec![con(&[])];
        if let (Some(&p), Some(&q)) = (voc.first(), voc.last()) { b.extend([con(&[p]), con(&[q]), con(&[p, q]), con(&voc)]); }
        b.retain(|x| !x.is_empty());
        let cortas: Vec<String> = b.iter().map(|x| if x.len() > 9 { format!("{}{}", &x[..8], &x[x.len() - 1..]) } else { x.clone() }).collect();
        let mut base: Vec<String> = vec![];
        for x in b.iter().chain(&cortas) { if !base.contains(x) { base.push(x.clone()); } }
        let mut o: Vec<String> = vec![];
        for m in ["", "H", "H2", "H3", "H4", "H5", "H6", "H7", "H8", "H9"] { o.extend(base.iter().map(|x| format!("{x}{m}"))); }
        for i in 2..9 { for j in i + 1..=9 { o.extend(cortas.iter().map(|x| format!("{}H{i}{j}", &x[..x.len().min(7)]))); } }
        o
    }
    pub fn contiene(&self, w: &str) -> bool { self.info(w).is_some() }
    pub fn info(&self, w: &str) -> Option<&Palabra> {
        let min = w.to_lowercase();
        let may: String = min.chars().take(1).flat_map(char::to_uppercase).chain(min.chars().skip(1)).collect();
        [w, &min, &may].iter().find_map(|k| self.por_texto(k)).map(|i| &self.palabras[i as usize])
    }
    pub fn buscar(&self, crudo: &str, acorde: bool) -> Option<(String, Via)> {
        let t = |i: &u32| self.palabras[*i as usize].texto.clone();
        if acorde { return self.set.get(&conjunto(crudo)).map(|i| (t(i), Via::Atajo)); }
        let s = normal(crudo);
        if let Some(i) = self.por_seq(&s) { return Some((t(&i), Via::Sonido)); }
        if let Some(i) = self.set.get(&conjunto(&s)) { let (p, u) = (&self.palabras[*i as usize], unicas(&s)); if p.atajo == u || unicas(&p.media) == u || unicas(&p.sonido) == u { return Some((t(i), Via::Atajo)); } }
        adivinar(&s).map(|w| (w, Via::Deducida))
    }
    /// Teclas para escribir la palabra completa de un solo golpe, si ninguna más usada las tiene.
    pub fn junta(&self, p: &Palabra) -> Option<String> {
        [&p.media, &p.sonido].into_iter().map(|k| unicas(k)).find(|k| k.len() <= MAX_TECLAS && self.set.get(&conjunto(k)).is_some_and(|&i| self.palabras[i as usize].texto == p.texto))
    }
    pub fn cargar_propios(&mut self, t: &str) {
        for (w, c) in t.lines().filter_map(|l| l.rsplit_once('|')) { if let (w, Ok(c)) = (w.trim(), codigo_propio(c)) { if !w.is_empty() { self.propios.push((c, w.into())); } } }
    }
    fn propio(&self, t: &Tecleo, f: Forma) -> Option<(String, Via)> {
        let un_golpe = f.modo == Modo::Junto || (f.modo == Modo::Silabas && t.golpes().len() == 1);
        self.propios.iter().rev().find(|p| p.0 == t.teclas || (un_golpe && conjunto(&p.0) == conjunto(&t.teclas))).map(|p| (p.1.clone(), Via::Atajo))
    }
    /// Prepara la búsqueda con golpes de hasta `s` sílabas.
    pub fn preparar(&mut self, s: u8) {
        if s < 2 || self.grupos.contains_key(&s) { return; }
        fn partir(g: &[String], s: usize, v: &mut Vec<u64>, o: &mut Vec<u64>) {
            if g.is_empty() { o.push(clave(v)); return; }
            for n in 1..=s.min(g.len()) { v.push(conjunto(&g[..n].concat())); partir(&g[n..], s, v, o); v.pop(); }
        }
        let mut m = HashMap::new();
        for (i, p) in self.palabras.iter().enumerate() {
            let u = con_final(&unidades(&p.texto));
            let k = teclas(&u);
            let Some(marca) = p.media.strip_prefix(&k) else { continue };
            let mut g = golpes(&u);
            if let Some(x) = g.last_mut() { x.push_str(marca); }
            let mut o = vec![];
            partir(&g, s as usize, &mut vec![], &mut o);
            for h in o { m.entry(h).or_insert(i as u32); }
        }
        m.shrink_to_fit();
        self.grupos.insert(s, m);
    }
    /// Golpes para escribir una palabra con hasta `s` sílabas cada uno. Si así saldría otra más usada, los hace más cortos.
    pub fn golpes_de(&self, p: &Palabra, s: u8) -> Vec<String> {
        let u = con_final(&unidades(&p.texto));
        let (base, marca) = (golpes(&u), p.media.strip_prefix(&teclas(&u)).unwrap_or("").to_string());
        let arma = |n: usize| { let mut g: Vec<String> = base.chunks(n).map(|x| unicas(&x.concat())).collect(); if !marca.is_empty() { g.push(marca.clone()); } g };
        (1..=s as usize).rev().map(arma).find(|g| {
            let mut t = Tecleo::default();
            for x in g { for (j, k) in x.chars().enumerate() { t.agrega(k, j == 0); } }
            self.buscar_comun(&t, Forma { modo: Modo::Silabas, silabas: s }).is_some_and(|r| r.0 == p.texto)
        }).unwrap_or_else(|| arma(1))
    }
    pub fn buscar_modo(&self, t: &Tecleo, f: Forma) -> Option<(String, Via)> { self.propio(t, f).or_else(|| self.buscar_comun(t, f)) }
    /// Busca sin los atajos personales. Por sílabas no importa el orden dentro de cada golpe.
    pub fn buscar_comun(&self, t: &Tecleo, f: Forma) -> Option<(String, Via)> {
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
        if let Some(i) = self.por_seq(&normal(&t.teclas)) {
            // Dentro de un golpe el orden es casualidad: "así" gana a "za" si se usa muchísimo más
            return match uno { Some(j) if (f.silabas < 2 && i > 100 * (j + 100)) || (f.silabas > 1 && i > 5 * (j + 50)) => palabra(j, Via::Atajo), _ => palabra(i, Via::Sonido) };
        }
        let op: Vec<Vec<String>> = g.iter().map(|x| ordenes(x)).collect();
        let n = op.iter().map(Vec::len).product::<usize>().min(256);
        let mejor = (0..n).filter_map(|mut r| {
            let s: String = op.iter().map(|o| { let x = o[r % o.len()].as_str(); r /= o.len(); x }).collect();
            self.por_seq(&normal(&s))
        }).chain(uno).min();
        if let Some(i) = mejor { return palabra(i, if Some(i) == uno { Via::Atajo } else { Via::Sonido }); }
        // Un atajo presionado en dos partes, si el teclado no detecta todas sus teclas
        if g.len() == 2 { if let Some(i) = junto.filter(|&i| conjunto(&self.palabras[i as usize].atajo) == conjunto(&t.teclas) && self.palabras[i as usize].atajo.len() == t.teclas.len()) { return palabra(i, Via::Atajo); } }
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
    pub fn agregar_frase(&mut self, f: &str, codigo: Option<String>) -> Option<String> {
        let base = codigo.filter(|c| !c.is_empty()).unwrap_or_else(|| {
            let ini: Vec<char> = f.split_whitespace().filter_map(|w| unidades(&w.chars().filter(|c| c.is_alphabetic()).collect::<String>()).first().copied()).collect();
            unicas(&teclas(&ini))
        });
        if base.is_empty() { return None; }
        let c = std::iter::once(base.clone()).chain(std::iter::once(format!("{base}H"))).chain((2..10).map(|n| format!("{base}H{n}"))).find(|c| !self.frases.contains_key(&conjunto(c)))?;
        self.frases.insert(conjunto(&c), f.to_string());
        self.lista_frases.push((f.to_string(), c.clone()));
        Some(c)
    }
    pub fn frase(&self, teclas: &str) -> Option<&String> { self.frases.get(&conjunto(&normal(teclas))) }
}

/// Ortografía más simple para algo que no está en el diccionario.
pub fn adivinar(s: &str) -> Option<String> {
    let s = s.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('H');
    if !s.contains(['C', 'V', 'B', 'N', 'M']) { return None; }
    let v: Vec<char> = s.chars().collect();
    let (mut o, mut i) = (String::new(), 0);
    while i < v.len() {
        let par: String = v[i..v.len().min(i + 2)].iter().collect();
        if let Some(d) = match par.as_str() { "EW" => Some("f"), "AS" => Some("j"), "WA" => Some("ch"), "RQ" => Some("ll"), "GQ" => Some("ñ"), "FQ" => Some("rr"), _ => None } { o += d; i += 2; continue; }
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
