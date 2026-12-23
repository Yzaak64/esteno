//! Paquete de un idioma: su teclado, reglas, lecciones, guía, palabras y frases.
use crate::config;
use serde::Deserialize;
use std::{collections::BTreeMap, fs, path::PathBuf};

#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct Leccion {
    pub t: String,
    pub nuevas: String,
    pub combos: Vec<String>,
    /// silabas, palabras, lista, final, atajos, deducir, deletrear, frases u oraciones
    pub tipo: String,
    pub lista: Vec<String>,
    pub desde: usize,
    pub hasta: usize,
    pub teoria: Vec<String>,
}
#[derive(Deserialize, Clone)]
#[serde(default)]
pub struct Paquete {
    #[serde(skip)]
    pub nombre: String,
    /// "español": las reglas de motor.rs. "tabla": cada palabra trae sus teclas.
    pub reglas: String,
    /// Otro idioma cuyas palabras se agregan después de las propias.
    pub base: String,
    /// Espacio y mayúsculas automáticos.
    pub auto: bool,
    /// La tecla [ empieza una frase.
    pub frases: bool,
    /// [ ; y ' escriben su signo cuando no hay palabra a medias.
    pub signos_libres: bool,
    /// ` es un signo del lenguaje: para escribir tal cual se usa Shift.
    pub acento_grave: bool,
    pub nota: String,
    /// Tecla -> sonido que se dibuja.
    pub etiquetas: BTreeMap<String, String>,
    /// Sonidos de varias teclas: [sonido, teclas].
    pub dobles: Vec<(String, String)>,
    /// Para palabras nuevas: [letras, inicio o vocal, final].
    pub grafias: Vec<Vec<String>>,
    /// Teclas que marcan una terminación, para su lección.
    pub terminaciones: Vec<String>,
    /// Terminaciones con teclas propias, para palabras nuevas: [letras, teclas]. De la más larga a la más corta.
    pub finales: Vec<(String, String)>,
    /// Palabra o frase -> qué quiere decir. Basta la forma básica.
    pub significados: BTreeMap<String, String>,
    /// Comienzos de palabras que no salen en las lecciones.
    pub veto: Vec<String>,
    pub lecciones: Vec<Leccion>,
    #[serde(skip)]
    pub guia: String,
}
impl Default for Paquete {
    fn default() -> Self {
        Paquete { nombre: String::new(), reglas: "tabla".into(), base: String::new(), auto: true, frases: true, signos_libres: false, acento_grave: false, nota: String::new(), etiquetas: BTreeMap::new(), dobles: vec![], grafias: vec![], terminaciones: vec![], finales: vec![], significados: BTreeMap::new(), veto: vec![], lecciones: vec![], guia: String::new() }
    }
}
macro_rules! incluidos { ($($n:literal),*) => { &[$(($n, include_str!(concat!("../idiomas/", $n, "/idioma.json")), include_str!(concat!("../idiomas/", $n, "/guia.md")), include_str!(concat!("../idiomas/", $n, "/palabras.tsv")), include_str!(concat!("../idiomas/", $n, "/frases.txt")))),*] } }
/// (nombre, idioma.json, guia.md, palabras.tsv, frases.txt)
pub const INCLUIDOS: &[(&str, &str, &str, &str, &str)] = incluidos!["Español", "Inglés", "Python", "JavaScript", "Esperanto"];

pub fn carpeta() -> PathBuf { config::dir_datos().join("idiomas") }
const ARCHIVOS: [&str; 4] = ["idioma.json", "guia.md", "palabras.tsv", "frases.txt"];
fn incluido(idioma: &str, cual: &str) -> Option<&'static str> {
    let i = INCLUIDOS.iter().find(|x| x.0 == idioma)?;
    Some(match cual { "idioma.json" => i.1, "guia.md" => i.2, "palabras.tsv" => i.3, _ => i.4 })
}
/// Huella que no cambia entre versiones (FNV-1a).
fn huella(t: &str) -> String { format!("{:016x}", t.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))) }
/// Deja en la carpeta de la persona los idiomas de esta versión. Lo que ella editó no se toca; lo demás se actualiza.
pub fn sincronizar() -> std::io::Result<()> {
    let c = carpeta();
    let lista = c.join(".incluidos.json");
    let viejas: BTreeMap<String, String> = fs::read_to_string(&lista).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let mut nuevas = viejas.clone();
    let escribe = |p: &std::path::Path, t: &str| { let x = p.with_extension(format!("tmp{}", std::process::id())); fs::write(&x, t)?; fs::rename(&x, p) };
    for (n, ..) in INCLUIDOS {
        fs::create_dir_all(c.join(n))?;
        for f in ARCHIVOS {
            let (p, k, t) = (c.join(n).join(f), format!("{n}/{f}"), incluido(n, f).unwrap());
            let hay = fs::read_to_string(&p).ok();
            if hay.as_deref() != Some(t) {
                if hay.is_some_and(|h| viejas.get(&k) != Some(&huella(&h))) { continue; }
                escribe(&p, t)?;
            }
            nuevas.insert(k, huella(t));
        }
    }
    let leeme = "Idiomas de Esteno. Cada carpeta es un idioma:\n\n  idioma.json    teclado, sonidos y lecciones\n  guia.md        guía\n  palabras.tsv   palabras, de la más usada a la menos usada, con su atajo\n  frases.txt     frases de un golpe\n\nPuedes editarlos. Al actualizar Esteno, lo que hayas editado se queda como lo dejaste\ny lo demás se pone al día. Para volver al original de un archivo, bórralo y abre Esteno.\nPara hacer un idioma nuevo, usa \"Copiar idioma para editarlo\" en el menú.\n";
    if fs::read_to_string(c.join("LEEME.txt")).ok().as_deref() != Some(leeme) { escribe(&c.join("LEEME.txt"), leeme)?; }
    if nuevas != viejas { escribe(&lista, &serde_json::to_string_pretty(&nuevas).unwrap())?; }
    Ok(())
}
/// Archivo del idioma: primero la carpeta de la persona, luego el incluido.
pub fn archivo(idioma: &str, cual: &str) -> Option<String> {
    if config::nombre_valido(idioma).is_err() { return None; }
    if let Ok(t) = fs::read_to_string(carpeta().join(idioma).join(cual)) { return Some(t.replace("\r\n", "\n")); }
    Some(incluido(idioma, cual)?.replace("\r\n", "\n"))
}
pub fn lista() -> Vec<String> {
    let mut v: Vec<String> = INCLUIDOS.iter().map(|x| x.0.to_string()).collect();
    let mut o: Vec<String> = fs::read_dir(carpeta()).map(|d| d.flatten().filter(|e| e.path().join("idioma.json").is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| !v.contains(n) && config::nombre_valido(n).is_ok()).collect()).unwrap_or_default();
    o.sort();
    v.extend(o);
    v
}
impl Paquete {
    pub fn leer(idioma: &str) -> Result<Paquete, String> {
        let t = archivo(idioma, "idioma.json").ok_or(format!("No encontré el idioma \"{idioma}\"."))?;
        let mut p: Paquete = serde_json::from_str(&t).map_err(|e| format!("idioma.json de \"{idioma}\" tiene un error: {e}"))?;
        p.nombre = idioma.into();
        p.guia = archivo(idioma, "guia.md").unwrap_or_default();
        Ok(p)
    }
    pub fn espanol(&self) -> bool { self.reglas == "español" }
    pub fn etiqueta(&self, k: char) -> String { if k == '~' { return "letras".into(); } if k == '[' { return if self.frases { "frase".into() } else { "[".into() }; } self.etiquetas.get(&k.to_string()).cloned().unwrap_or_else(|| k.to_string()) }
    /// Separa teclas en sonidos: [(etiqueta, teclas)], reconociendo los de varias teclas.
    pub fn sonidos(&self, golpe: &str) -> Vec<(String, String)> {
        let mut o = vec![];
        let mut r = golpe;
        while !r.is_empty() {
            let d = self.dobles.iter().filter(|d| r.starts_with(&d.1)).max_by_key(|d| d.1.len());
            let (e, n) = match d { Some(d) => (d.0.clone(), d.1.len()), None => { let c = r.chars().next().unwrap(); (self.etiqueta(c), c.len_utf8()) } };
            o.push((e, r[..n].to_string()));
            r = &r[n..];
        }
        o
    }
    /// Teclas aproximadas de una palabra nueva, un golpe por sílaba separado con /.
    pub fn deducir(&self, palabra: &str) -> Option<String> {
        let p = palabra.to_lowercase();
        let hay = self.finales.iter().find_map(|(t, k)| Some((p.strip_suffix(t.as_str())?, k)).filter(|(r, _)| r.contains(['a', 'e', 'i', 'o', 'u'])));
        let Some((raiz, k)) = hay else { return self.deducir_sonidos(palabra) };
        let mut g: Vec<String> = self.deducir_sonidos(raiz)?.split('/').map(String::from).collect();
        let u = g.last_mut()?;
        if !k.chars().any(|c| u.contains(c)) && crate::motor::cabe(&format!("{u}{k}")) { u.push_str(k); } else { g.push(k.clone()); }
        Some(g.join("/"))
    }
    /// Qué quiere decir una palabra. En esperanto encuentra también plurales, acusativos y tiempos verbales.
    pub fn significado(&self, w: &str) -> Option<String> {
        if self.significados.is_empty() { return None; }
        let da = |x: &str| self.significados.get(x).cloned();
        if let Some(s) = da(w).or_else(|| da(&w.to_lowercase())) { return Some(s); }
        let (mut x, mut que) = (w.to_lowercase(), vec![]);
        if let Some(r) = x.strip_suffix('n') { x = r.into(); que.push("objeto"); if let Some(s) = da(&x) { return Some(format!("{s} (objeto)")); } }
        if let Some(r) = x.strip_suffix('j') { x = r.into(); que.insert(0, "plural"); }
        if let Some(s) = da(&x) { return Some(format!("{s} ({})", que.join(", "))); }
        if !que.is_empty() { return None; }
        for (t, d) in [("as", "presente"), ("is", "pasado"), ("os", "futuro"), ("us", "condicional"), ("u", "orden o deseo")] { if let Some(s) = x.strip_suffix(t).and_then(|r| da(&format!("{r}i"))) { return Some(format!("{s} ({d})")); } }
        x.strip_suffix('e').and_then(|r| da(&format!("{r}a"))).map(|s| format!("{s} (de qué modo)"))
    }
    fn deducir_sonidos(&self, palabra: &str) -> Option<String> {
        #[derive(PartialEq)]
        enum X { V(String), C(String, String) }
        let w = palabra.to_lowercase();
        let mut r = w.as_str();
        // "e" muda al final: "make"
        let sin_e = r.strip_suffix('e').filter(|x| x.chars().count() > 2 && x.chars().last().is_some_and(|c| !"aeiou".contains(c)) && x.chars().any(|c| "aeiou".contains(c)));
        if let (Some(x), true) = (sin_e, self.grafias.iter().any(|g| g[0] == "th")) { r = x; }
        let mut u = vec![];
        while !r.is_empty() {
            let g = self.grafias.iter().filter(|g| r.starts_with(&g[0])).max_by_key(|g| g[0].len())?;
            if g.len() == 2 { u.push(X::V(g[1].clone())); } else { u.push(X::C(g[1].clone(), g[2].clone())); }
            r = &r[g[0].len()..];
        }
        if !u.iter().any(|x| matches!(x, X::V(_))) { return None; }
        let (mut o, mut act, mut vocal): (Vec<String>, String, bool) = (vec![], String::new(), false);
        for i in 0..u.len() {
            match &u[i] {
                X::V(k) => { if vocal { o.push(std::mem::take(&mut act)); } act += k; vocal = true; }
                // Una consonante entre vocales empieza la sílaba siguiente
                X::C(ini, fin) => if !vocal { act += ini; } else if matches!(u.get(i + 1), Some(X::V(_))) && !ini.is_empty() { o.push(std::mem::take(&mut act)); act += ini; vocal = false; } else { act += fin; }
            }
        }
        o.push(act);
        Some(crate::motor::separar_repetidas(&o).join("/"))
    }
    /// Copia un idioma a la carpeta de la persona para editarlo con otro nombre.
    pub fn copiar(de: &str, a: &str) -> Result<PathBuf, String> {
        let a = a.trim();
        config::nombre_valido(a)?;
        if lista().iter().any(|x| x.to_lowercase() == a.to_lowercase()) { return Err(format!("Ya existe el idioma \"{a}\".")); }
        let d = carpeta().join(a);
        fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        for f in ARCHIVOS { fs::write(d.join(f), archivo(de, f).unwrap_or_default()).map_err(|e| format!("No pude copiar {f}: {e}"))?; }
        Ok(d)
    }
}
