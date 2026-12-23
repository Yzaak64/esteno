//! Preferencias y archivos de la persona usuaria.
use crate::idioma::{self, Paquete};
use crate::motor::{Diccionario, Forma, Modo, MAX_SILABAS};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};


pub fn base(var: &str, def: &str) -> PathBuf {
    std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).unwrap_or_default()).join(def))
}
/// Carpeta de la persona. Con XDG_CONFIG_HOME definida se usa esa en cualquier sistema.
pub fn dir_config() -> PathBuf {
    if cfg!(windows) { if std::env::var_os("XDG_CONFIG_HOME").is_some() { base("XDG_CONFIG_HOME", "").join("esteno") } else { base("APPDATA", "AppData/Roaming").join("Esteno") } }
    else if cfg!(target_os = "macos") { base("XDG_CONFIG_HOME", "Library/Application Support").join("Esteno") }
    else { base("XDG_CONFIG_HOME", ".config").join("esteno") }
}
/// Cada perfil tiene su configuración, atajos, palabras y avance. "Principal" usa la carpeta de siempre.
pub const PRINCIPAL: &str = "Principal";
pub fn perfil() -> String { fs::read_to_string(dir_config().join("perfil")).map(|t| t.trim().to_string()).ok().filter(|p| p != PRINCIPAL && dir_config().join("perfiles").join(p).is_dir() && nombre_valido(p).is_ok()).unwrap_or(PRINCIPAL.into()) }
fn dir_de(p: &str) -> PathBuf { if p == PRINCIPAL { dir_config() } else { dir_config().join("perfiles").join(p) } }
pub fn dir_perfil() -> PathBuf { dir_de(&perfil()) }
pub fn perfiles() -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir_config().join("perfiles")).map(|d| d.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into()).filter(|n: &String| nombre_valido(n).is_ok()).collect()).unwrap_or_default();
    v.sort_by_key(|x| x.to_lowercase());
    v.insert(0, PRINCIPAL.into());
    v
}
pub fn nombre_valido(n: &str) -> Result<(), String> {
    if n.trim().is_empty() || n != n.trim() { return Err("Escribe un nombre.".into()); }
    if n.chars().count() > 30 || !n.chars().all(|c| c.is_alphanumeric() || " -_".contains(c)) { return Err("Usa solo letras, números y espacios, hasta 30.".into()); }
    Ok(())
}
pub fn usar_perfil(n: &str) -> std::io::Result<()> { fs::create_dir_all(dir_config())?; fs::write(dir_config().join("perfil"), n) }
/// Crea un perfil con las preferencias actuales, sin palabras ni atajos de otra persona.
pub fn crear_perfil(n: &str) -> Result<(), String> {
    let n = n.trim();
    nombre_valido(n)?;
    if perfiles().iter().any(|p| p.to_lowercase() == n.to_lowercase()) { return Err(format!("Ya existe el perfil \"{n}\".")); }
    let c = Config::leer();
    fs::create_dir_all(dir_de(n)).and_then(|_| usar_perfil(n)).and_then(|_| c.guardar()).map_err(|e| format!("No pude crear el perfil: {e}"))
}
pub fn borrar_perfil(n: &str) -> Result<(), String> {
    nombre_valido(n)?;
    if n == PRINCIPAL { return Err("El perfil Principal no se puede borrar.".into()); }
    if perfil() == n { usar_perfil(PRINCIPAL).map_err(|e| e.to_string())?; }
    fs::remove_dir_all(dir_de(n)).map_err(|e| format!("No pude borrar el perfil: {e}"))
}
/// Máximo de teclas a la vez que se ha visto en cada teclado. Vale para todos los perfiles.
pub fn maximos() -> BTreeMap<String, u8> { fs::read_to_string(dir_config().join("teclados.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
pub fn guardar_maximo(teclado: &str, n: u8) {
    let mut m = maximos();
    if m.get(teclado).copied().unwrap_or(0) < n { m.insert(teclado.into(), n); let _ = fs::create_dir_all(dir_config()).and_then(|_| fs::write(dir_config().join("teclados.json"), serde_json::to_string_pretty(&m).unwrap())); }
}
/// Sílabas por golpe que caben casi siempre (al menos 9 de cada 10 golpes) con ese número de teclas.
pub fn silabas_para(teclas: u8) -> u8 { match teclas { 0..=2 => 0, 3 | 4 => 1, 5 => 2, 6 => 3, _ => 4 } }

pub fn dir_datos() -> PathBuf { if cfg!(any(windows, target_os = "macos")) { dir_config() } else { base("XDG_DATA_HOME", ".local/share").join("esteno") } }

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Config {
    pub idioma: String,
    pub modo: Modo,
    pub silabas: u8,
    /// Teclados con su propio ajuste; los demás usan el general.
    pub teclados: BTreeMap<String, Forma>,
    /// Hasta la 0.3 solo había dos modos.
    #[serde(skip_serializing)]
    acorde: bool,
    pub espacio_auto: bool,
    pub mayus_auto: bool,
    pub avisos: bool,
    /// "auto" o una de distribucion::TODAS
    pub distribucion: String,
    pub sugerir: bool,
    /// Pausa entre letras, en microsegundos.
    pub pausa_us: u64,
}
impl Default for Config {
    fn default() -> Self { Self { idioma: "Español".into(), modo: Default::default(), silabas: 1, teclados: BTreeMap::new(), acorde: false, espacio_auto: true, mayus_auto: true, avisos: true, distribucion: "auto".into(), sugerir: true, pausa_us: 1000 } }
}
pub fn escribir(nombre: &str, t: &str) -> std::io::Result<()> {
    let d = dir_perfil();
    fs::create_dir_all(&d)?;
    let tmp = d.join(format!(".{nombre}.tmp"));
    fs::write(&tmp, t)?;
    fs::rename(tmp, d.join(nombre))
}
impl Config {
    pub fn leer() -> Self { fs::read_to_string(dir_perfil().join("config.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).map(|mut c: Self| { if std::mem::take(&mut c.acorde) { c.modo = Modo::Junto; } c.silabas = c.silabas.clamp(1, MAX_SILABAS); for f in c.teclados.values_mut() { f.silabas = f.silabas.clamp(1, MAX_SILABAS); } c }).unwrap_or_default() }
    pub fn forma(&self, teclado: Option<&str>) -> Forma { teclado.and_then(|t| self.teclados.get(t)).copied().unwrap_or(Forma { modo: self.modo, silabas: self.silabas }) }
    pub fn guardar(&self) -> std::io::Result<()> { escribir("config.json", &serde_json::to_string_pretty(self).unwrap()) }
}

/// Archivo personal de un idioma: "mis_palabras.csv" en español, "mis_palabras-Inglés.csv" en los demás.
pub fn propio(nombre: &str, idioma: &str) -> String { if idioma == "Español" { nombre.into() } else { match nombre.rsplit_once('.') { Some((a, b)) => format!("{a}-{idioma}.{b}"), None => format!("{nombre}-{idioma}") } } }
/// Diccionario del idioma elegido, con las palabras, frases y atajos de la persona.
pub fn diccionario(c: &Config) -> Diccionario {
    let (idioma, paquete) = match Paquete::leer(&c.idioma) { Ok(p) => (c.idioma.as_str(), p), Err(e) => { eprintln!("esteno: {e} Uso el español."); ("Español", Paquete::leer("Español").expect("español incluido")) } };
    let base = paquete.base.clone();
    let mut d = Diccionario::default();
    d.paquete = paquete;
    let lee = |n: &str| fs::read_to_string(dir_perfil().join(propio(n, idioma))).unwrap_or_default();
    d.cargar(&idioma::archivo(idioma, "palabras.tsv").unwrap_or_default());
    if !base.is_empty() && base != idioma { d.cargar(&idioma::archivo(&base, "palabras.tsv").unwrap_or_default()); }
    d.cargar_mias(&lee("mis_palabras.csv"));
    d.cargar_propios(&lee("mis_atajos.csv"));
    d.cargar_frases(&lee("mis_frases.csv"));
    d.cargar_frases(&idioma::archivo(idioma, "frases.txt").unwrap_or_default());
    for f in c.teclados.values().copied().chain([c.forma(None)]) { if f.modo == Modo::Silabas { d.preparar(f.silabas); } }
    d
}
pub fn anexar(nombre: &str, linea: &str) -> std::io::Result<()> {
    let mut t = fs::read_to_string(dir_perfil().join(nombre)).unwrap_or_default();
    if !t.is_empty() && !t.ends_with('\n') { t.push('\n'); }
    escribir(nombre, &format!("{t}{linea}\n"))
}
/// Texto de una línea personal. En los atajos el texto puede llevar comas.
fn texto_de<'a>(nombre: &str, l: &'a str) -> &'a str { if nombre.starts_with("mis_atajos") { l.rsplit_once('|').map_or(l, |x| x.0).trim() } else { l.split([',', '|']).next().unwrap_or("").trim() } }
pub fn quitar(nombre: &str, dato: &str) -> std::io::Result<()> {
    let t = fs::read_to_string(dir_perfil().join(nombre)).unwrap_or_default();
    let v: Vec<&str> = t.lines().filter(|l| texto_de(nombre, l) != dato).collect();
    escribir(nombre, &(v.join("\n") + "\n"))
}
pub fn lineas(nombre: &str) -> Vec<String> {
    fs::read_to_string(dir_perfil().join(nombre)).unwrap_or_default().lines().map(|l| texto_de(nombre, l).to_string()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect()
}
pub type Sugerencias = BTreeMap<String, u32>;
/// Lo escrito con ~ que todavía no tiene teclas, por idioma.
pub fn sugerencias(idioma: &str) -> Sugerencias { fs::read_to_string(dir_perfil().join(propio("sugerencias.json", idioma))).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
pub fn guardar_sugerencias(idioma: &str, s: &Sugerencias) -> std::io::Result<()> { escribir(&propio("sugerencias.json", idioma), &serde_json::to_string_pretty(s).unwrap()) }
