//! Qué teclas físicas producen cada letra según la distribución del sistema.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]
use std::process::Command;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dist { Us, UsAltgr, UsIntl, Latam, Es }
pub const TODAS: [(Dist, &str, &str); 5] = [
    (Dist::UsAltgr, "us-altgr", "Inglés internacional con AltGr (ñ y acentos)"), (Dist::UsIntl, "us-intl", "Inglés internacional con teclas muertas"),
    (Dist::Us, "us", "Inglés simple (sin ñ ni acentos)"), (Dist::Latam, "latam", "Español latinoamericano"), (Dist::Es, "es", "Español de España"),
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Golpe { pub tecla: u16, pub shift: bool, pub altgr: bool }
const fn g(tecla: u16, shift: bool, altgr: bool) -> Golpe { Golpe { tecla, shift, altgr } }

const LETRAS: &str = "qwertyuiopasdfghjklzxcvbnm";
const CODIGOS: [u16; 26] = [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 30, 31, 32, 33, 34, 35, 36, 37, 38, 44, 45, 46, 47, 48, 49, 50];
fn letra(c: char) -> Option<u16> { LETRAS.find(c).map(|i| CODIGOS[i]) }

const SIMB_US: &[(char, u16, bool)] = &[('1', 2, false), ('!', 2, true), ('2', 3, false), ('@', 3, true), ('3', 4, false), ('#', 4, true), ('4', 5, false), ('$', 5, true),
    ('5', 6, false), ('%', 6, true), ('6', 7, false), ('^', 7, true), ('7', 8, false), ('&', 8, true), ('8', 9, false), ('*', 9, true), ('9', 10, false), ('(', 10, true),
    ('0', 11, false), (')', 11, true), ('-', 12, false), ('_', 12, true), ('=', 13, false), ('+', 13, true), ('[', 26, false), ('{', 26, true), (']', 27, false), ('}', 27, true),
    (';', 39, false), (':', 39, true), ('\'', 40, false), ('"', 40, true), ('`', 41, false), ('~', 41, true), ('\\', 43, false), ('|', 43, true), (',', 51, false), ('<', 51, true),
    ('.', 52, false), ('>', 52, true), ('/', 53, false), ('?', 53, true), (' ', 57, false)];
/// latin(type4): común a español y latinoamericano.
const SIMB_ESP: &[(char, u16, bool)] = &[('1', 2, false), ('!', 2, true), ('2', 3, false), ('"', 3, true), ('3', 4, false), ('4', 5, false), ('$', 5, true), ('5', 6, false), ('%', 6, true),
    ('6', 7, false), ('&', 7, true), ('7', 8, false), ('/', 8, true), ('8', 9, false), ('(', 9, true), ('9', 10, false), (')', 10, true), ('0', 11, false), ('=', 11, true),
    ('\'', 12, false), ('?', 12, true), ('+', 27, false), ('*', 27, true), ('ñ', 39, false), ('Ñ', 39, true), (',', 51, false), (';', 51, true), ('.', 52, false), (':', 52, true),
    ('-', 53, false), ('_', 53, true), ('<', 86, false), ('>', 86, true), (' ', 57, false)];

impl Dist {
    fn simbolos(self) -> Vec<(char, u16, bool)> {
        let mut v = match self { Dist::Latam | Dist::Es => SIMB_ESP.to_vec(), _ => SIMB_US.to_vec() };
        match self {
            Dist::UsIntl => v.retain(|x| !['`', '~', '^', '\'', '"'].contains(&x.0)),
            Dist::Latam => v.extend([('#', 4, true), ('¿', 13, false), ('¡', 13, true), ('{', 40, false), ('[', 40, true), ('}', 43, false), (']', 43, true), ('|', 41, false), ('°', 41, true)]),
            Dist::Es => v.extend([('·', 4, true), ('¡', 13, false), ('¿', 13, true), ('º', 41, false), ('ª', 41, true), ('ç', 43, false), ('Ç', 43, true)]),
            _ => {}
        }
        v
    }
    /// Letra que escribe una tecla física, o None si es tecla muerta o de control.
    pub fn letra(self, cod: u16, shift: bool) -> Option<char> {
        if let Some(i) = CODIGOS.iter().position(|&c| c == cod) {
            let c = LETRAS.as_bytes()[i] as char;
            return Some(if shift { c.to_ascii_uppercase() } else { c });
        }
        self.simbolos().iter().find(|x| x.1 == cod && x.2 == shift).map(|x| x.0)
    }
    pub fn golpes(self, c: char) -> Option<Vec<Golpe>> {
        let may = c.is_uppercase();
        let min = c.to_lowercase().next().unwrap_or(c);
        if let Some(t) = letra(min) { return Some(vec![g(t, may, false)]); }
        if let Some(x) = self.simbolos().iter().find(|x| x.0 == c) { return Some(vec![g(x.1, x.2, false)]); }
        // Esperanto: acento muerto y letra. Si la distribución no lo tiene, la x de siempre: cx, sx, ux
        if let Some(i) = "ĉĝĥĵŝŭ".chars().position(|x| x == min) {
            let l = g(letra("cghjsu".chars().nth(i)?)?, may, false);
            let muerta = match (self, i == 5) {
                (Dist::UsAltgr, false) => g(7, false, true), (Dist::UsIntl, false) => g(7, true, false), (Dist::UsAltgr | Dist::UsIntl, true) => g(10, true, true),
                (Dist::Latam, false) => g(40, false, true), (Dist::Es, false) => g(26, true, false), (Dist::Es, true) => g(43, true, true),
                _ => return Some(vec![l, g(45, false, false)]),
            };
            return Some(vec![muerta, l]);
        }
        let base = match min { 'á' => 'a', 'é' => 'e', 'í' => 'i', 'ó' => 'o', 'ú' => 'u', 'ü' => 'ü', 'ñ' => 'n', _ => '\0' };
        match self {
            Dist::UsAltgr | Dist::UsIntl => Some(vec![match (min, self) {
                ('ü', _) => g(21, may, true),
                _ if base != '\0' => g(letra(base)?, may, true),
                ('¿', _) => g(53, false, true),
                ('¡', Dist::UsAltgr) => g(2, true, true), ('¡', _) => g(2, false, true),
                ('\'', Dist::UsIntl) => g(40, false, true), ('"', Dist::UsIntl) => g(40, true, true),
                ('`', Dist::UsIntl) => g(41, false, true), ('~', Dist::UsIntl) => g(41, true, true), ('^', Dist::UsIntl) => g(7, true, true),
                ('ç', _) => g(51, may, true),
                _ => return None,
            }]),
            Dist::Latam | Dist::Es => {
                let muerta = if self == Dist::Latam { 26 } else { 40 };
                if min == 'ü' { return Some(vec![g(muerta, true, false), g(22, may, false)]); }
                if base != '\0' { return Some(vec![g(muerta, false, false), g(letra(base)?, may, false)]); }
                match (c, self) {
                    ('@', _) => Some(vec![g(if self == Dist::Latam { 16 } else { 3 }, false, true)]),
                    ('#', Dist::Es) => Some(vec![g(4, false, true)]),
                    ('\\', Dist::Latam) => Some(vec![g(12, false, true)]), ('\\', _) => Some(vec![g(41, false, true)]),
                    ('|', Dist::Es) => Some(vec![g(2, false, true)]),
                    ('[', Dist::Es) => Some(vec![g(26, false, true)]), (']', Dist::Es) => Some(vec![g(27, false, true)]),
                    ('{', Dist::Es) => Some(vec![g(40, false, true)]), ('}', Dist::Es) => Some(vec![g(43, false, true)]),
                    _ => None,
                }
            }
            Dist::Us => None,
        }
    }
    pub fn nombre(self) -> &'static str { TODAS.iter().find(|t| t.0 == self).unwrap().2 }
}

fn de_nombre(dist: &str, var: &str) -> Dist {
    match (dist.trim(), var.trim()) {
        ("latam", _) => Dist::Latam, ("es", _) => Dist::Es,
        ("us", "altgr-intl") => Dist::UsAltgr, ("us", "intl") | ("us", "alt-intl") => Dist::UsIntl, _ => Dist::Us,
    }
}
fn salida(c: &str, a: &[&str]) -> Option<String> { Command::new(c).args(a).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).into()) }
pub fn escritorio() -> String { std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_uppercase() }
fn ruta_kde() -> std::path::PathBuf { crate::config::base("XDG_CONFIG_HOME", ".config").join("kxkbrc") }

/// Lee la distribución que usa el sistema ahora mismo.
pub fn detectar() -> Dist {
    let e = escritorio();
    if e.contains("KDE") {
        if let Ok(t) = std::fs::read_to_string(ruta_kde()) { if let Some(d) = leer_kde(&t) { return d; } }
    }
    if e.contains("GNOME") || e.contains("UNITY") {
        for k in ["mru-sources", "sources"] {
            if let Some(t) = salida("gsettings", &["get", "org.gnome.desktop.input-sources", k]) {
                if let Some(x) = t.split('\'').nth(3) { let (d, v) = x.split_once('+').unwrap_or((x, "")); return de_nombre(d, v); }
            }
        }
    }
    if e.contains("HYPRLAND") {
        let op = |k: &str| salida("hyprctl", &["getoption", k]).and_then(|t| t.lines().find_map(|l| l.trim().strip_prefix("str:").map(|x| x.trim().to_string()))).unwrap_or_default();
        return de_nombre(op("input:kb_layout").split(',').next().unwrap_or(""), op("input:kb_variant").split(',').next().unwrap_or(""));
    }
    if std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("x11") {
        if let Some(t) = salida("setxkbmap", &["-query"]) { return leer_lista(&t, "layout:", "variant:"); }
    }
    salida("localectl", &["status"]).map(|t| leer_lista(&t, "X11 Layout:", "X11 Variant:")).unwrap_or(Dist::Us)
}
fn leer_lista(t: &str, l: &str, v: &str) -> Dist {
    let b = |k: &str| t.lines().find_map(|x| x.trim().strip_prefix(k)).unwrap_or("").split(',').next().unwrap_or("").trim().to_string();
    de_nombre(&b(l), &b(v))
}
fn leer_kde(t: &str) -> Option<Dist> {
    let b = |k: &str| t.lines().find_map(|x| x.strip_prefix(k)?.strip_prefix('=')).map(|x| x.split(',').next().unwrap_or("").to_string());
    b("LayoutList").filter(|x| !x.is_empty()).map(|l| de_nombre(&l, &b("VariantList").unwrap_or_default()))
}

/// Cambia "inglés simple" por "inglés internacional con AltGr". Las letras quedan en el mismo lugar.
pub fn activar_acentos() -> Result<String, String> {
    let e = escritorio();
    let corre = |c: &str, a: &[&str]| Command::new(c).args(a).status().map(|s| s.success()).unwrap_or(false);
    if e.contains("KDE") {
        let r = ruta_kde();
        let t = std::fs::read_to_string(&r).unwrap_or_default();
        if !t.is_empty() { std::fs::copy(&r, r.with_extension("antes-de-esteno")).map_err(|e| e.to_string())?; }
        let val = |k: &str| t.lines().find_map(|x| x.strip_prefix(k)?.strip_prefix('=')).unwrap_or("").to_string();
        let mut l: Vec<String> = val("LayoutList").split(',').filter(|x| !x.is_empty()).map(String::from).collect();
        let mut v: Vec<String> = val("VariantList").split(',').map(String::from).collect();
        if l.is_empty() { l.push("us".into()); }
        v.resize(l.len(), String::new());
        match l.iter().position(|x| x == "us") { Some(i) => v[i] = "altgr-intl".into(), None => return Err("Tu teclado de KDE no es inglés; no hace falta cambiarlo.".into()) }
        let kw = ["kwriteconfig6", "kwriteconfig5"].into_iter().find(|c| corre(c, &["--file", "kxkbrc", "--group", "Layout", "--key", "LayoutList", &l.join(",")])).ok_or("No encontré kwriteconfig6.")?;
        let ok = corre(kw, &["--file", "kxkbrc", "--group", "Layout", "--key", "VariantList", &v.join(",")]) && corre(kw, &["--file", "kxkbrc", "--group", "Layout", "--key", "Use", "true"]);
        if !ok { return Err("KDE no guardó el cambio.".into()); }
        corre("dbus-send", &["--session", "--type=signal", "/Layouts", "org.kde.keyboard.reloadConfig"]);
        std::thread::sleep(std::time::Duration::from_millis(700));
        // KDE a veces guarda el cambio sin aplicarlo: preguntar cuál tiene cargada
        let ya = salida("busctl", &["--user", "call", "org.kde.keyboard", "/Layouts", "org.kde.KeyboardLayouts", "getLayoutsList"]).is_some_and(|t| t.contains("AltGr"));
        return Ok(if ya { "Listo. Ya puedes probar la ñ." } else { "Guardado, pero KDE todavía no lo aplica. Reinicia la computadora y prueba la ñ." }.into());
    }
    if e.contains("GNOME") || e.contains("UNITY") {
        let t = salida("gsettings", &["get", "org.gnome.desktop.input-sources", "sources"]).ok_or("No encontré gsettings.")?;
        if !t.contains("'us'") { return Err("Tu teclado de GNOME no es inglés simple; no hace falta cambiarlo.".into()); }
        let n = t.trim().replace("'us'", "'us+altgr-intl'");
        return if corre("gsettings", &["set", "org.gnome.desktop.input-sources", "sources", &n]) { Ok("Listo. Ya puedes probar la ñ.".into()) } else { Err("GNOME no guardó el cambio.".into()) };
    }
    if e.contains("HYPRLAND") {
        corre("hyprctl", &["keyword", "input:kb_variant", "altgr-intl"]);
        return Ok("Activado solo por esta sesión. Para dejarlo fijo, pon kb_variant = altgr-intl en tu configuración de Hyprland.".into());
    }
    if std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("x11") && corre("setxkbmap", &["us", "altgr-intl"]) {
        return Ok("Activado por esta sesión. Para dejarlo fijo, elige \"Inglés (intl., con AltGr)\" en los ajustes de teclado.".into());
    }
    Err("En este escritorio cámbialo a mano: ajustes de teclado, distribución \"Inglés (EE. UU., intl., con AltGr)\".".into())
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test] fn kde() {
        assert_eq!(leer_kde("[Layout]\nLayoutList=us,latam\nVariantList=altgr-intl,\n"), Some(Dist::UsAltgr));
        assert_eq!(leer_kde("[Layout]\nLayoutList=latam\n"), Some(Dist::Latam));
        assert_eq!(leer_kde("[Layout]\nUse=true\n"), None);
        assert_eq!(leer_lista("rules: evdev\nlayout:     us,es\nvariant:    altgr-intl,\n", "layout:", "variant:"), Dist::UsAltgr);
    }
}
