//! Preferencias y archivos de la persona usuaria.
use crate::motor::{Diccionario, Forma, Modo, MAX_SILABAS};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};

pub const ESPANOL: &str = include_str!("../datos/espanol.csv");
pub const FRASES: &str = include_str!("../datos/frases.csv");

pub fn base(var: &str, def: &str) -> PathBuf {
    std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(def))
}
pub fn dir_config() -> PathBuf { base("XDG_CONFIG_HOME", ".config").join("esteno") }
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
pub fn silabas_para(teclas: u8) -> u8 { match teclas { 0..=2 => 0, 3 | 4 => 1, 5 | 6 => 2, 7 => 3, _ => 4 } }

pub fn dir_datos() -> PathBuf { base("XDG_DATA_HOME", ".local/share").join("esteno") }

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

/// Idiomas: el español incluido y cada .csv de la carpeta "idiomas".
pub fn idiomas() -> Vec<String> {
    let mut v = vec!["Español".to_string()];
    if let Ok(d) = fs::read_dir(dir_datos().join("idiomas")) {
        for e in d.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "csv") { if let Some(n) = p.file_stem() { let n = n.to_string_lossy().to_string(); if !v.contains(&n) { v.push(n); } } }
        }
    }
    v[1..].sort();
    v
}
pub fn diccionario(c: &Config) -> Diccionario {
    let idioma = &c.idioma;
    let mut d = Diccionario::default();
    let leido = fs::read_to_string(dir_datos().join("idiomas").join(format!("{idioma}.csv")));
    d.cargar(leido.as_deref().unwrap_or(ESPANOL));
    d.cargar(&fs::read_to_string(dir_perfil().join("mis_palabras.csv")).unwrap_or_default());
    d.cargar_propios(&fs::read_to_string(dir_perfil().join("mis_atajos.csv")).unwrap_or_default());
    d.cargar_frases(&fs::read_to_string(dir_perfil().join("mis_frases.csv")).unwrap_or_default());
    d.cargar_frases(FRASES);
    for f in c.teclados.values().copied().chain([c.forma(None)]) { if f.modo == Modo::Silabas { d.preparar(f.silabas); } }
    d
}
pub fn anexar(nombre: &str, linea: &str) -> std::io::Result<()> {
    let mut t = fs::read_to_string(dir_perfil().join(nombre)).unwrap_or_default();
    if !t.is_empty() && !t.ends_with('\n') { t.push('\n'); }
    escribir(nombre, &format!("{t}{linea}\n"))
}
pub fn quitar(nombre: &str, dato: &str) -> std::io::Result<()> {
    let t = fs::read_to_string(dir_perfil().join(nombre)).unwrap_or_default();
    let v: Vec<&str> = t.lines().filter(|l| l.split([',', '|']).next().unwrap_or("").trim() != dato).collect();
    escribir(nombre, &(v.join("\n") + "\n"))
}
pub fn lineas(nombre: &str) -> Vec<String> {
    fs::read_to_string(dir_perfil().join(nombre)).unwrap_or_default().lines().map(|l| l.split([',', '|']).next().unwrap_or("").trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect()
}
pub type Sugerencias = BTreeMap<String, u32>;
pub fn sugerencias() -> Sugerencias { fs::read_to_string(dir_perfil().join("sugerencias.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
pub fn guardar_sugerencias(s: &Sugerencias) -> std::io::Result<()> { escribir("sugerencias.json", &serde_json::to_string_pretty(s).unwrap()) }
