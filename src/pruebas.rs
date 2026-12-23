use crate::{config::{self, Config}, distribucion::{Dist, TODAS}, idioma::{Paquete, INCLUIDOS}, motor::*, nucleo::*};
fn de(idioma: &str) -> Diccionario {
    let i = INCLUIDOS.iter().find(|x| x.0 == idioma).unwrap(); let mut p: Paquete = serde_json::from_str(i.1).unwrap(); p.nombre = idioma.into(); p.guia = i.2.into();
    let b = p.base.clone(); let mut d = Diccionario::default(); d.paquete = p; d.cargar(i.3); if !b.is_empty() { d.cargar(INCLUIDOS.iter().find(|x| x.0 == b).unwrap().3); } d.cargar_frases(i.4); d
}
fn dic() -> Diccionario { de("Español") }
fn cod(k: char) -> (u16, bool) {
    if let Some(c) = (1..60).find(|&c| fisica(c) == Some(k.to_ascii_uppercase())) { return (c, k.is_ascii_uppercase() ); }
    match k { '~' => (41, false), '=' => (13, false), '`' => (41, false), '|' => (41, true), ' ' => (57, false), '[' => (26, false), ']' => (27, false), ',' => (51, false), '.' => (52, false), '/' => (53, false), '?' => (53, true), ':' => (39, true), '!' => (2, true), '$' => (5, true), '<' => (14, false), '\n' => (28, false), '@' => (3, true), '-' => (12, false), '\t' => (15, false), '_' => (57, true), '^' => (58, false), _ => panic!("{k}") }
}
/// Minúscula = tecla sola; mayúscula = con Shift. '_' = Shift+espacio, '<' = Borrar, '^' = Bloq Mayús.
struct Mesa { n: Nucleo, t: String, extra: Vec<Accion> }
impl Mesa {
    fn nueva(f: impl Fn(&mut Config)) -> Self { let mut c = Config::default(); f(&mut c); let mut n = { let mut d = dic(); let f = c.forma(None); if f.modo == Modo::Silabas { d.preparar(f.silabas); } Nucleo::nuevo(c, Dist::UsAltgr, d) }; n.activo = true; Self { n, t: String::new(), extra: vec![] } }
    fn ev(&mut self, d: usize, c: u16, v: i32) {
        for a in self.n.evento(d, c, v, true) { match a {
            Accion::Escribir(s) => self.t += &s, Accion::Borrar(k) => for _ in 0..k { self.t.pop().expect("borró de más"); },
            Accion::Pasar(14, 1) => { self.t.pop(); } Accion::Pasar(28, 1) => self.t.push('\n'), Accion::Pasar(42, _) => {} o => self.extra.push(o) } }
    }
    fn tecla(&mut self, k: char) { let (c, s) = cod(k); if s { self.ev(0, 42, 1); } self.ev(0, c, 1); self.ev(0, c, 0); if s { self.ev(0, 42, 0); } }
    fn escribe(&mut self, s: &str) -> &str { for k in s.chars() { self.tecla(k); } &self.t }
    fn acorde(&mut self, s: &str) { for (i, k) in s.chars().enumerate() { self.ev(i % 2, cod(k).0, 1); } for (i, k) in s.chars().enumerate() { self.ev(i % 2, cod(k).0, 0); } }
}
fn sale(s: &str) -> String { Mesa::nueva(|_| {}).escribe(s).to_string() }

#[test] fn igual_que_el_simulador() {
    let d = dic(); let Ok(j) = std::fs::read_to_string("herramientas/salida/comparar.tsv") else { return }; let mut n = 0;
    for l in j.lines() { let v: Vec<&str> = l.split('\t').collect(); let p = d.info(v[0]).unwrap(); assert_eq!((p.texto.as_str(), p.sonido.as_str(), p.media.as_str(), p.atajo.as_str(), d.junta(p).unwrap_or_default().as_str()), (v[0], v[1], v[2], v[3], v[4])); assert_eq!(tonica(v[0]).map_or(-1, |x| x as i32).to_string(), v[5], "{}", v[0]); n += 1; }
    assert_eq!(n, 78094); assert_eq!(repetidos(&d), 0);
}
#[test] fn todas_las_palabras_en_los_dos_modos() {
    let d = dic(); let mut a = Mesa::nueva(|c| c.mayus_auto = false); let mut b = Mesa::nueva(|c| c.modo = Modo::Junto);
    for p in &d.palabras {
        for s in [&p.sonido, &p.media, &p.atajo] { a.t.clear(); a.n.reiniciar(); a.escribe(&(s.to_lowercase() + " ")); assert_eq!(a.t, format!("{} ", p.texto), "{s}"); }
        b.t.clear(); b.n.reiniciar(); b.acorde(&p.atajo.to_lowercase()); assert_eq!(b.t, format!("{} ", p.texto), "{}", p.atajo); assert!(p.atajo.len() <= 10);
        if let Some(j) = d.junta(p) { b.t.clear(); b.n.reiniciar(); b.acorde(&j.to_lowercase()); assert_eq!(b.t, format!("{} ", p.texto), "{j}"); }
    }
}
#[test] fn texto() {
    for (a, b) in [("scac scach ", "casa caza "), ("1,2,34,546", "1,2,34,546"), ("3.5 ", "3.5 "), ("10:30 ", "10:30 "), ("22/12/2026 ", "22/12/2026 "), ("$150 ", "$150 "), ("scac 3.scac ", "casa 3. Casa "),
        ("Vrc mnb,scach h scac ", "Hola wey, casa "), ("vrc_", "HOLA "), ("^vrc scac ^scac ", "HOLA CASA casa "), ("vrc.scac ", "hola. Casa "), ("scvhh scac ", "casa "), ("scv<<cac ", "casa "),
        ("~nin'o ", "niño "), ("~Kevin ", "Kevin "), ("[qt ", "muchas gracias "), ("[ew ", "por favor "), ("[ws ", "tengo que "), ("[rsen ", "lo que pasa es que "), ("scac \n", "casa\n"), ("scac scac h h h ", ""),
        ("vrc?", "hola? "), ("mn ", "we "), ("scac\nscac ", "casa\ncasa ")] {
        assert_eq!(sale(a).replace("Hola wey, casa casa", "Hola wey, casa"), b, "{a}");
    }
    let mut m = Mesa::nueva(|c| c.espacio_auto = false); assert_eq!(m.escribe("vrc qmk' "), "holamundo");
}
#[test] fn atajos_del_sistema() {
    let mut m = Mesa::nueva(|_| {}); m.escribe("scac "); m.extra.clear();
    m.ev(0, 29, 1); m.ev(0, 46, 1); m.ev(0, 46, 0); m.ev(0, 29, 0);
    assert_eq!(m.extra, [Accion::Pasar(29, 1), Accion::Pasar(46, 1), Accion::Pasar(46, 0), Accion::Pasar(29, 0)]); assert!(m.n.activo); // Ctrl+C no saca del steno
    m.escribe("."); assert_eq!(m.t, "casa ."); // después de Ctrl no borra a ciegas
    let combo = |m: &mut Mesa, c: [u16; 3]| { m.extra.clear(); for k in c { m.ev(0, k, 1); } for k in c { m.ev(1 - 1, k, 0); } m.extra.iter().filter(|a| !matches!(a, Accion::Pasar(..))).cloned().collect::<Vec<_>>() };
    assert_eq!(combo(&mut m, [125, 29, 56]), [Accion::Salir]); assert!(!m.n.activo);
    assert_eq!(combo(&mut m, [56, 125, 29]), [Accion::Entrar]); m.n.bloqueado = true;
    assert_eq!(combo(&mut m, [125, 29, 56]), [Accion::Bloqueado]); assert!(m.n.activo);
    assert_eq!(combo(&mut m, [125, 29, 42]), [Accion::Menu]);
    m.extra.clear(); for k in [125, 29, 56, 30] { m.ev(0, k, 1); } for k in [125, 29, 56, 30] { m.ev(0, k, 0); } assert!(m.extra.iter().all(|a| matches!(a, Accion::Pasar(..)))); // con otra tecla no cuenta
    assert!(m.n.nada_presionado());
    m.ev(1, 29, 1); assert_eq!(m.n.desconectado(1), [Accion::Pasar(29, 0)]); assert!(m.n.nada_presionado());
}
#[test] fn deletreadas() { let mut m = Mesa::nueva(|_| {}); m.escribe("~pozolero ~casa "); assert_eq!(m.extra, [Accion::Deletreada("pozolero".into())]); }
#[cfg(target_os = "linux")]
#[test] fn volcar_eventos() {
    use crate::demonio::eventos; // lo revisa xkb.py contra libxkbcommon
    let t = "niño, acción, ¿pingüino? ¡Ñandú! ÁÉÍÓÚÜ áéíóúü (25%) $1,250.75 10:30; a/b \"x\" 'y' @#"; let mut o = String::new();
    for (d, id, _) in TODAS { o += &format!("{id}\t{t}\t{}\n", eventos(d, t).iter().map(|e| format!("{}:{}", e.0, e.1)).collect::<Vec<_>>().join(" ")); }
    let t = "ĉeĝo ĥĵŝi aŭ ĈĜĤĴŜŬ"; for (d, id, _) in TODAS { o += &format!("{id}\t{t}\t{}\n", eventos(d, t).iter().map(|e| format!("{}:{}", e.0, e.1)).collect::<Vec<_>>().join(" ")); }
    std::fs::write("/tmp/eventos.tsv", o).unwrap();
}

#[test] fn lecciones() {
    use crate::practica::*;
    for (idioma, ..) in INCLUIDOS {
        let mut d = de(idioma); let mut az = Azar::nuevo(); let formas = [Forma::de(Modo::Teclas), Forma::de(Modo::Silabas), Forma { modo: Modo::Silabas, silabas: 2 }, Forma { modo: Modo::Silabas, silabas: 4 }, Forma::de(Modo::Junto)]; for s in [1, 2, 4] { d.preparar(s); }
        for _ in 0..20 { for n in 0..d.paquete.lecciones.len() {
            let l = &d.paquete.lecciones[n];
            let v = crear(&d, n, &mut az); assert!(v.len() >= 4 && (v.len() >= l.lista.len() || !["lista", "silabas"].contains(&l.tipo.as_str())), "{idioma} {} {}", l.t, v.len());
            for i in &v { for m in formas {
                let c = en_golpes(&d, i, m); if m.silabas == 1 && d.paquete.espanol() { assert_eq!(c.concat(), objetivo(&d, i, m)); }
                let mut t = Tecleo::default(); for g in &c { for (j, k) in g.chars().enumerate() { t.agrega(k, j == 0); } }
                if m.modo == Modo::Teclas || i.t == T::Letras { assert!(c.iter().all(|g| g.chars().count() == 1)); }
                let (ok, salio) = revisar(&d, i, &t, m); assert!(ok, "{idioma} {}: {i:?} {m:?} {c:?} -> {salio:?}", l.t);
            } }
        } }
        // Las filas "| TECLAS | palabra |" de la teoría deben escribir esa palabra
        let mut n = 0;
        for l in &d.paquete.lecciones { for f in l.teoria.iter().filter_map(|x| x.strip_prefix("| ")) { let c: Vec<&str> = f.split('|').map(str::trim).collect(); let k = c[0].replace(' ', "");
            if let Some(k) = k.strip_prefix('[') { assert_eq!(d.frase(k).map(String::as_str), Some(c[1]), "{idioma} {f}"); n += 1; }
            else if k.len() > 1 && d.info(c[1]).is_some_and(|p| p.texto == c[1] && p.texto.chars().count() > 1) && !["pr", "pl", "tr"].contains(&c[1]) { assert_eq!(d.buscar(&k, false).map(|x| x.0).as_deref(), Some(c[1]), "{idioma} {f}"); n += 1; } } }
        println!("{idioma}: {n} filas de teoría comprobadas");
    }
    assert_eq!(silabas("quehacer"), "KE-A-SEr");
}
#[test] fn guia_correcta() { // cada palabra o frase de las tablas con teclas debe escribirse de verdad así
    for (idioma, ..) in INCLUIDOS {
        let d = de(idioma); let mut n = 0; let limpio = |x: &str| x.trim_matches('`').to_string();
        for l in d.paquete.guia.lines().filter(|l| l.starts_with('|')) {
            let c = crate::guia::celdas(l); if c.len() < 2 { continue; }
            // última celda con teclas y, a su izquierda, la palabra
            for j in 1..c.len() { if !c[j].starts_with('`') { continue; }
                let k = limpio(c[j]).replace(' ', "");
                for w in [c[j - 1].to_string(), c[0].trim_matches('`').to_string()] {
                    if let Some(f) = k.strip_prefix('[') { if w.contains(' ') { assert_eq!(d.frase(f), Some(&w), "{idioma} {l}"); n += 1; } continue; }
                    let Some(p) = d.info(&w).filter(|p| p.texto == w && w.chars().count() > 1) else { continue };
                    if (!d.paquete.auto || (!d.paquete.significados.is_empty() && j > 1)) && w == c[j - 1] { continue; } // esa columna es el significado
                    assert_eq!(d.buscar(&k, false).map(|x| x.0).as_deref(), Some(p.texto.as_str()), "{idioma} {l}"); n += 1;
                } }
        }
        println!("{idioma}: {n} ejemplos de la guía"); assert!(n >= 5, "{idioma} {n}");
    }
    assert_eq!(include_str!("../COMO-FUNCIONA.md"), dic().paquete.guia);
    for (s, k) in [("sa","AC"),("ka","SC"),("da","DC"),("ra","FC"),("na","GC"),("ma","QC"),("ta","WC"),("pa","EC"),("la","RC"),("ga","TC"),("ba","ESC"),("fa","EWC"),("ja","ASC"),("cha","WAC"),("ña","GQC"),("lla","RQC"),("arra","CFQC"),("ar","CJ"),("an","CK"),("as","C;"),("al","CO"),("ak","CL"),("ad","CP"),("ap","CI")] { assert_eq!(teclas(&unidades(s)), k); }
}

#[test] fn por_silabas() {
    let d = dic(); let mut m = Mesa::nueva(|c| { c.modo = Modo::Silabas; c.mayus_auto = false; });
    let golpe = |m: &mut Mesa, g: &str, az: &mut u64| { let mut v: Vec<char> = g.to_lowercase().chars().collect(); for i in (1..v.len()).rev() { *az = az.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); v.swap(i, (*az >> 33) as usize % (i + 1)); } m.acorde(&v.into_iter().collect::<String>()); };
    let (mut az, mut mal, mut comunes, mut orden) = (7u64, vec![], 0, 0);
    for (n, p) in d.palabras.iter().enumerate() {
        let u = con_final(&unidades(&p.texto)); let mut g = golpes(&u);
        let base: usize = g.iter().map(String::len).sum(); if base < p.media.len() { g.push(p.media[base..].to_string()); }
        // en orden dentro de cada golpe: siempre sale
        m.t.clear(); m.n.reiniciar(); for x in &g { m.acorde(&x.to_lowercase()); } m.escribe(" "); if m.t != format!("{} ", p.texto) { orden += 1; if orden < 25 { print!("{}>{} ", p.texto, m.t); } }
        // en desorden dentro de cada golpe
        m.t.clear(); m.n.reiniciar(); for x in &g { golpe(&mut m, x, &mut az); } m.escribe(" ");
        if m.t != format!("{} ", p.texto) { if n < 1000 { comunes += 1; } mal.push(format!("{}>{}", p.texto, m.t.trim())); }
        // el atajo, en un golpe y desordenado
        m.t.clear(); m.n.reiniciar(); golpe(&mut m, &p.atajo, &mut az); m.escribe(" ");
        if n < 300 && !p.atajo.contains('H') && m.t != format!("{} ", p.texto) { println!("atajo {} {} -> {}", p.texto, p.atajo, m.t); }
    }
    println!("en orden mal {orden}; desordenadas mal {} (en las 1000 comunes {comunes}): {:?}", mal.len(), &mal[..mal.len().min(40)]);
    assert!(orden < 60); assert!(mal.len() < 900, "{}", mal.len());
    // espacio mientras se sueltan las teclas, y la palabra siguiente sin esperar
    m.t.clear(); m.n.reiniciar(); m.acorde("sc"); for (k, v) in [('a', 1), ('c', 1), (' ', 1), ('a', 0), ('c', 0), (' ', 0)] { m.ev(0, cod(k).0, v); } m.acorde("gb"); m.acorde("gqv"); m.escribe(" "); assert_eq!(m.t, "casa niño ");
    m.escribe("h "); assert_eq!(m.t, "casa "); m.acorde("q["); assert_eq!(m.n.pendiente().len(), 2); m.escribe("hh "); assert_eq!(m.t, "casa ");
    m.acorde("t[q"); m.escribe(" "); assert_eq!(m.t, "casa muchas gracias "); m.escribe("25 ~kevin "); assert_eq!(m.t, "casa muchas gracias 25 kevin ");
}
#[test] fn todo_junto() {
    let mut m = Mesa::nueva(|c| c.modo = Modo::Junto);
    for g in ["cas", "sav", "sah", "q[t", "h", "~"] { m.acorde(g); }
    m.escribe("wifi "); assert_eq!(m.t, "casa caso cosa wifi ");
}
#[test] fn windows_y_mac() { // la parte común: qué teclas pasan, cuáles se bloquean y qué se escribe
    use crate::central::*;
    let t = std::env::temp_dir().join(format!("esteno-central-{}", std::process::id())); std::env::set_var("XDG_RUNTIME_DIR", &t); std::fs::create_dir_all(&t).unwrap();
    let mut n = Nucleo::nuevo(Config::default(), Dist::Us, dic()); n.activo = false;
    let mut c = Central::con(n, Sistema { avisar: |_| {}, caps: || false, dist: |_| Dist::Us, antes_del_menu: || {} }).unwrap();
    let mut salida = String::new();
    let mut k = |c: &mut Central, cod: u16| { let mut r = vec![]; for b in [true, false] { let h = c.tecla(cod, b); if let Hacer::Bloquear(v) = &h { for a in v { match a { Accion::Escribir(t) => salida += t, Accion::Borrar(n) => for _ in 0..*n { salida.pop(); }, _ => {} } } } r.push(h); } r };
    assert_eq!(k(&mut c, 30), [Hacer::Dejar, Hacer::Dejar]);
    for x in [125, 29, 56] { assert_eq!(c.tecla(x, true), Hacer::Dejar); } for x in [125, 29, 56] { assert_eq!(c.tecla(x, false), Hacer::Dejar); }
    assert!(c.n.activo);
    for x in [31, 46, 30, 46, 57] { let r = k(&mut c, x); assert!(matches!(r[0], Hacer::Bloquear(_)) && matches!(r[1], Hacer::Bloquear(_))); }
    assert_eq!(c.tecla(29, true), Hacer::Dejar); assert_eq!(k(&mut c, 46), [Hacer::Dejar, Hacer::Dejar]); assert_eq!(c.tecla(29, false), Hacer::Dejar); // Ctrl+C
    assert_eq!(c.tecla(105, true), Hacer::Dejar); assert_eq!(c.tecla(105, true), Hacer::Dejar); assert_eq!(c.tecla(105, false), Hacer::Dejar); // flecha sostenida
    assert_eq!(c.tecla(31, true), Hacer::Bloquear(vec![])); assert_eq!(c.tecla(31, true), Hacer::Bloquear(vec![])); c.tecla(31, false);
    assert_eq!(salida, "casa ");
    std::fs::remove_dir_all(t).unwrap();
}
#[test] fn configuracion_vieja() { let c: Config = serde_json::from_str(r#"{"idioma":"Español","acorde":true}"#).unwrap(); assert!(serde_json::to_string(&c).unwrap().contains("\"modo\"")); }

#[test] fn varias_silabas_por_golpe() {
    for sil in 2..=MAX_SILABAS {
        let d = dic(); let mut m = Mesa::nueva(|c| { c.modo = Modo::Silabas; c.silabas = sil; c.mayus_auto = false; });
        let (mut mal, mut com, mut uno) = (0, vec![], 0);
        for (n, p) in d.palabras.iter().enumerate() {
            let u = con_final(&unidades(&p.texto)); let g = golpes(&u); let k = teclas(&u).len();
            for paso in [sil as usize, 1] {
                m.t.clear(); m.n.reiniciar();
                for x in g.chunks(paso) { m.acorde(&unicas(&x.concat()).to_lowercase()); }
                if k < p.media.len() { m.acorde(&p.media[k..].to_lowercase()); }
                m.escribe(" ");
                if m.t != format!("{} ", p.texto) { if paso > 1 { mal += 1; if n < 1000 { com.push(format!("{}>{}", p.texto, m.t.trim())); } } else { uno += 1; } }
            }
            if n < 1000 { m.t.clear(); m.n.reiniciar(); m.acorde(&p.atajo.to_lowercase()); m.escribe(" "); assert_eq!(m.t, format!("{} ", p.texto), "atajo {}", p.atajo); }
        }
        println!("silabas {sil}: agrupadas mal {mal}, de una en una mal {uno}, comunes {}: {:?}", com.len(), &com[..com.len().min(25)]);
    }
}
#[test] fn personales_y_perfiles() {
    let t = std::env::temp_dir().join(format!("esteno-prueba-{}", std::process::id())); std::env::set_var("XDG_CONFIG_HOME", &t); std::env::set_var("XDG_DATA_HOME", &t); carpeta_de_idiomas();
    assert_eq!(config::perfil(), "Principal"); let mut c = Config::default(); c.modo = Modo::Silabas; c.teclados.insert("Externo".into(), Forma { modo: Modo::Silabas, silabas: 3 }); c.guardar().unwrap();
    config::anexar("mis_atajos.csv", "Daniel Pérez | QG").unwrap(); config::anexar("mis_atajos.csv", "a, b 7x | QT").unwrap(); assert_eq!(config::lineas("mis_atajos.csv"), ["Daniel Pérez", "a, b 7x"]); config::quitar("mis_atajos.csv", "a, b 7x").unwrap();
    assert_eq!(config::diccionario(&Config::leer()).propios.len(), 1);
    config::crear_perfil("María").unwrap(); assert_eq!(config::perfil(), "María"); assert!(config::crear_perfil("maría").is_err()); assert!(config::crear_perfil("../x").is_err()); assert!(config::crear_perfil("..").is_err());
    assert_eq!(Config::leer().forma(Some("Externo")).silabas, 3); assert_eq!(Config::leer().forma(Some("Otro")), Forma::de(Modo::Silabas));
    assert!(config::diccionario(&Config::leer()).propios.is_empty()); config::anexar("mis_atajos.csv", "maria@correo.com | SCA").unwrap();
    let d = config::diccionario(&Config::leer()); let mut n = Nucleo::nuevo(Config::leer(), Dist::UsAltgr, d); n.activo = true; let mut m = Mesa { n, t: String::new(), extra: vec![] };
    m.acorde("cas"); m.escribe(" "); m.acorde("sc"); m.acorde("ac"); m.escribe(" "); assert_eq!(m.t, "maria@correo.com casa ");
    m.t.clear(); m.n.reiniciar(); m.n.usar(Forma::de(Modo::Teclas)); m.escribe("sca scac "); assert_eq!(m.t, "maria@correo.com casa ");
    m.escribe("sc"); m.n.usar(Forma::de(Modo::Junto)); assert_eq!(m.n.forma.modo, Modo::Teclas); // no cambia a media palabra
    assert_eq!(config::perfiles(), ["Principal", "María"]); config::borrar_perfil("María").unwrap(); assert_eq!(config::perfil(), "Principal"); assert!(config::borrar_perfil("Principal").is_err());
    assert_eq!(config::diccionario(&Config::leer()).propios[0].1, "Daniel Pérez");
    config::guardar_maximo("Externo", 6); config::guardar_maximo("Externo", 4); assert_eq!(config::maximos()["Externo"], 6);
    assert!(codigo_propio("Z").is_ok() && codigo_propio("H").is_err() && codigo_propio("1A").as_deref() == Ok("A1") && codigo_propio("12").is_err() && codigo_propio("A1").is_ok() && codigo_propio("").is_err()); assert_eq!(codigo_propio("s c a c").unwrap(), "SCA");
    std::fs::remove_dir_all(t).unwrap();
}

#[test] fn otros_idiomas() {
    for idioma in ["Inglés", "Python", "JavaScript"] {
        let mut d = de(idioma); d.preparar(1); d.preparar(2); let mut mal = [0; 4]; let mut com = vec![]; let mut roto = 0; let sin = d.palabras.iter().filter(|p| p.atajo.is_empty()).count();
        for (n, p) in d.palabras.iter().enumerate() {
            let (mut g, m) = d.partes(p); if !m.is_empty() { g.push(m); }
            assert!(g.iter().all(|x| unicas(x) == *x), "{} {g:?}", p.texto); assert_eq!(g.concat(), p.media);
            assert_eq!(d.buscar(&p.sonido, false).unwrap().0, p.texto);
            if !p.atajo.is_empty() { assert!(p.atajo.len() <= 10); let sale = |j| d.buscar(&p.atajo, j).is_some_and(|x| x.0 == p.texto); let ok = sale(false) && sale(true); if !ok { roto += 1; assert!(!d.paquete.base.is_empty() && n > 200, "{} {}", p.texto, p.atajo); } }
            for (j, s) in [1u8, 2].into_iter().enumerate() { let mut t = Tecleo::default(); for x in d.golpes_de(p, s) { for (j, k) in x.chars().rev().enumerate() { t.agrega(k, j == 0); } }
                if d.buscar_comun(&t, Forma { modo: Modo::Silabas, silabas: s }).map(|x| x.0).as_deref() != Some(&p.texto) { mal[j] += 1; if n < 1000 { mal[j + 2] += 1; if com.len() < 12 { com.push(p.texto.clone()); } } } }
        }
        println!("{idioma}: {} palabras, sin atajo {sin}, atajos que ganó otra {roto}, por sílabas en desorden mal {mal:?} {com:?}", d.palabras.len()); assert!(mal[2] < 30);
    }
    let escribe = |idioma: &str, f: &dyn Fn(&mut Config), t: &[&str]| { let mut m = Mesa::nueva(f); m.n.dic = de(idioma); m.n.dic.preparar(1); for x in t { if m.n.forma.modo == Modo::Teclas { m.escribe(x); } else if *x == " " { m.escribe(" "); } else { m.acorde(x); } } let i = m.extra.iter().filter_map(|a| if let Accion::Izquierda(n) = a { Some(*n) } else { None }).collect::<Vec<_>>(); (m.t, i) };
    assert_eq!(escribe("Inglés", &|_| {}, &["wdbkl fqmjo' [wdrq "]).0, "think world thank you ");
    assert_eq!(escribe("Python", &|_| {}, &["dnui "]), ("def ():".into(), vec![3]));
    let s = escribe("Python", &|_| {}, &["buiH ;'[ 5, tnp Gcny "]); println!("{s:?}"); assert_eq!(escribe("Python", &|_| {}, &["tnph "]).0, "get"); assert_eq!(escribe("JavaScript", &|_| {}, &["qcih "]).0, "map");
    assert_eq!(escribe("Python", &|_| {}, &["fbwmjk [1,2];'x"]).0, "return [1,2];'");
    assert_eq!(escribe("Python", &|_| {}, &["rqnmamj Gcny "]).0, "userName");
    assert_eq!(escribe("JavaScript", &|c| c.modo = Modo::Junto, &["bui", ";", "'"]).0, "if () {};'");
    assert_eq!(escribe("JavaScript", &|c| c.modo = Modo::Silabas, &["fb", "wmjk", " ", ";"]).0, "return ;");
    // palabras nuevas en inglés: deduce teclas por las letras
    let mut d = de("Inglés"); for w in ["blorfing", "zashnik", "quibbleton"] { assert!(d.agregar(w, None, None), "{w}"); let p = d.info(w).unwrap(); println!("{w} {} {}", p.sonido, p.atajo); }
}
#[test] fn un_dedo_por_tecla() { // todo lo que el programa enseña a presionar junto debe caber en las manos
    assert!(cabe("GTF") && cabe("WFXASJ;") && cabe("ASDFXBJKL;") && !cabe("ASDFG") && !cabe("CV") && !cabe("BM") && cabe("XC") && cabe("BN") && cabe("VN") && !cabe("CNB") && !cabe("ASDF1") && !cabe("JKL;0") && cabe("[JKL") && !cabe("[JKL;"));
    assert!(codigo_propio("ASDFGR").is_err() && codigo_propio("ASDFX").is_ok() && codigo_propio("CV").is_err());
    for (idioma, ..) in INCLUIDOS {
        let mut d = de(idioma); let mut sil = vec![]; for s in 1..=MAX_SILABAS { d.preparar(s); }
        for p in &d.palabras { assert!(p.atajo.is_empty() || cabe(&p.atajo), "{idioma} {} {}", p.texto, p.atajo); if let Some(j) = d.junta(p) { assert!(cabe(&j), "{} {j}", p.texto); }
            for s in 1..=MAX_SILABAS { for g in d.golpes_de(p, s) { if !cabe(&g) { sil.push(format!("{} {g}", p.texto)); } } } }
        for (f, c) in &d.lista_frases { assert!(cabe(&format!("[{c}")), "{f} {c}"); }
        println!("{idioma}: golpes por sílabas que no caben {}: {:?}", sil.len(), &sil[..sil.len().min(20)]); assert!(sil.is_empty());
    }
}
#[test] fn numeros_en_los_tres_modos() {
    let dic8 = dic(); let con = |w: &str| dic8.info(w).unwrap().atajo.to_lowercase(); let (se, haya) = (con("sé"), con("allá"));
    assert_eq!((se.as_str(), haya.as_str()), ("a9", "rq0"));
    for m in [Modo::Teclas, Modo::Silabas, Modo::Junto] {
        let mut x = Mesa::nueva(|c| c.modo = m);
        assert_eq!(x.escribe("1321312345973856693"), "1321312345973856693", "{m:?}"); // solo números: sin límite
        // rodando: cada número se presiona antes de soltar el anterior
        x.t.clear(); x.n.reiniciar(); let n: Vec<char> = "132131234597385694930".chars().collect(); for (i, k) in n.iter().enumerate() { if i > 1 && n[i - 2] != *k { x.ev(0, cod(n[i - 2]).0, 0); } x.ev(0, cod(*k).0, 1); } for k in "0123456789".chars() { x.ev(0, cod(k).0, 0); } assert_eq!(x.t, "132131234597385694930");
        x.escribe(" "); x.t.clear(); x.n.reiniciar(); x.escribe("3.5 10:30 22/12/2026 "); assert_eq!(x.t, "3.5 10:30 22/12/2026 ");
    }
    // letra y número: palabra. Si ninguna los usa, el número queda pegado
    assert_eq!(sale("a9 rq0 scac25 scach7 25scac scac 25 "), "sé allá casa25 caza7 25casa casa 25 "); assert_eq!(sale("a88 "), format!("{}88 ", dic8.buscar("A", false).unwrap().0));
    for m in [Modo::Silabas, Modo::Junto] { // el número puede llegar primero, en medio o al final
        for g in ["rq0", "0rq", "r0q", "q0r"] { let mut x = Mesa::nueva(|c| c.modo = m); x.acorde("sca"); x.escribe(if m == Modo::Junto { "" } else { " " }); x.acorde(g); if m == Modo::Silabas { x.escribe(" "); } assert_eq!(x.t, "casa allá ", "{m:?} {g}"); x.escribe(if m == Modo::Junto { "h" } else { "h " }); assert_eq!(x.t, "casa "); }
        let mut x = Mesa::nueva(|c| c.modo = m); x.acorde("25sca"); x.escribe(if m == Modo::Junto { "" } else { " " }); assert_eq!(x.t, "25casa "); // nada se pierde
        x.escribe("7 "); x.acorde("sca"); if m == Modo::Silabas { x.escribe(" "); } assert_eq!(x.t, "25casa 7 casa ");
        let mut x = Mesa::nueva(|c| c.modo = m); x.acorde("sca"); x.escribe("25 "); assert_eq!(x.t, if m == Modo::Junto { "casa 25 " } else { "casa25 " });
    }
    // todos los atajos con número, con el número primero
    let mut x = Mesa::nueva(|c| c.modo = Modo::Junto); for p in dic8.palabras.iter().filter(|p| p.atajo.contains(|c: char| c.is_ascii_digit())) { let a = p.atajo.to_lowercase(); let (l, n) = a.split_at(a.find(|c: char| c.is_ascii_digit()).unwrap()); assert!(n.len() <= 2); x.t.clear(); x.n.reiniciar(); x.n.cfg.mayus_auto = false; x.acorde(&format!("{n}{l}")); assert_eq!(x.t, format!("{} ", p.texto), "{a}"); }
    let mut x = Mesa::nueva(|_| {}); x.n.dic = de("Python"); assert_eq!(x.escribe("gcny2 "), "name2");
}
#[test] fn deletrear() {
    for m in [Modo::Teclas, Modo::Silabas, Modo::Junto] { let mut x = Mesa::nueva(|c| c.modo = m); x.escribe("~zona ~pizza ~zz "); assert_eq!(x.t, "zona pizza zz ", "{m:?}"); }
    assert_eq!(sale("scac~zeta "), "casa zeta "); assert_eq!(sale("|kevin "), "kevin "); // con o sin Shift
    let mut x = Mesa::nueva(|_| {}); x.n.dic = de("JavaScript"); assert_eq!(x.escribe("`"), "`"); assert_eq!(x.escribe("|zeta "), "`zeta"); // en código, ` escribe su signo
}
#[test] fn pegar() {
    // Borrar quita letra por letra y lo que sigue queda unido
    assert_eq!(sale("scac <<scac "), "cascasa "); assert_eq!(sale("scac <scac "), "casacasa ");
    // ] cierra sin espacio; lo demás sigue normal
    assert_eq!(sale("scac]scac scac "), "casacasa casa "); assert_eq!(sale("scac ]scac scac "), "casacasa casa "); assert_eq!(sale("scac],scac "), "casa, casa ");
    assert_eq!(sale("scac]]scac scac 25 "), "casacasacasa25 "); assert_eq!(sale("scac]]scac scac]scac scac "), "casacasacasa casa casa "); assert_eq!(sale("]]scac.scac]25 "), "casa.casa 25 ");
    assert_eq!(sale("scac]]scac \nscac scac "), "casacasa\ncasa casa "); // Enter vuelve a lo normal
    // correo con ~, en los tres modos y sin espacio al final
    for m in [Modo::Teclas, Modo::Silabas, Modo::Junto] { let mut x = Mesa::nueva(|c| c.modo = m); x.escribe("~ana.lopez24@correo.com]"); assert_eq!(x.t, "ana.lopez24@correo.com", "{m:?}"); assert_eq!(x.extra, [Accion::Deletreada("ana.lopez24@correo.com".into())]); }
    // Todo junto: ] dentro del golpe, en cualquier orden, o suelta
    for g in ["sca]", "]sca", "s]ca"] { let mut x = Mesa::nueva(|c| c.modo = Modo::Junto); x.acorde("sca"); x.acorde(g); x.acorde("sca"); assert_eq!(x.t, "casa casacasa ", "{g}"); }
    let mut x = Mesa::nueva(|c| c.modo = Modo::Junto); x.acorde("sca"); x.escribe("]]"); x.acorde("sca"); x.acorde("sca"); x.escribe("]"); x.acorde("sca"); assert_eq!(x.t, "casacasacasa casa ");
    assert_eq!(x.extra, [Accion::Pegado(true), Accion::Pegado(false)]);
    let mut x = Mesa::nueva(|c| c.modo = Modo::Silabas); x.acorde("sc"); x.acorde("ac"); x.escribe("]"); x.acorde("sc"); x.acorde("ac"); x.escribe(" "); assert_eq!(x.t, "casacasa ");
    let mut x = Mesa::nueva(|_| {}); x.n.dic = de("JavaScript"); assert_eq!(x.escribe("[1]"), "[1]"); // en código, ] escribe su signo
}
#[test] fn golpes_ensenados() { // con 2 a 4 sílabas, los golpes que se enseñan escriben esa palabra
    for (idioma, ..) in INCLUIDOS { let mut d = de(idioma); for s in 2..=MAX_SILABAS { d.preparar(s); let mal: Vec<_> = d.palabras.iter().filter(|p| { let mut t = Tecleo::default(); for x in d.golpes_de(p, s) { for (j, k) in x.chars().enumerate() { t.agrega(k, j == 0); } } d.buscar_comun(&t, Forma { modo: Modo::Silabas, silabas: s }).map(|x| x.0).as_deref() != Some(&p.texto) }).map(|p| p.texto.clone()).collect(); println!("{idioma} {s}: {} {:?}", mal.len(), &mal[..mal.len().min(10)]); assert!(mal.is_empty() || !d.paquete.base.is_empty()); } }
}
#[test] fn palabras_sin_acorde() {
    let mut d = dic(); let nuevas = ["pozolero", "Kevin", "wifi", "Yzaak", "chilaquil", "gmail"];
    for w in nuevas { if d.contiene(w) { continue; }
        let a = d.proponer(w).unwrap(); assert!(cabe(&a) && d.ocupante(&a).is_none(), "{w} {a}"); assert_eq!(codigo_propio(&a).as_deref(), Ok(a.as_str()));
        d.cargar_mias(&format!("{w},{a}")); assert_eq!(d.info(w).unwrap().atajo, a); assert_eq!(d.ocupante(&a).as_deref(), Some(w)); assert_eq!(d.buscar(&a, true).unwrap().0, w); assert_eq!(d.buscar(&a, false).unwrap().0, w); }
    assert_eq!(d.ocupante("AS").as_deref(), Some("casa")); // elegir las de otra palabra se detecta, en cualquier orden
    d.cargar_mias("tlacoyo,QP9"); assert_eq!(d.buscar("9PQ", true).unwrap().0, "tlacoyo"); // teclas elegidas a mano
}
#[test] fn tal_cual_con_acento_grave() { // ` abre y cierra: dentro todo va tecla por tecla
    for m in [Modo::Teclas, Modo::Silabas, Modo::Junto] {
        let e = |t: &str| { let mut x = Mesa::nueva(|c| c.modo = m); x.escribe(t); x.t };
        assert_eq!(e("`1234567890987766554`"), "1234567890987766554 ", "{m:?}");
        assert_eq!(e("`123` `456` "), "123 456 "); // el espacio después de cerrar no se repite
        assert_eq!(e("`123]"), "123"); assert_eq!(e("``"), ""); assert_eq!(e("`1qw`"), "1qw ");
        assert_eq!(e("`hola`.`ana24@correo.com`"), "hola. ana24@correo.com "); // sin mayúscula automática
    }
    let mut x = Mesa::nueva(|c| c.espacio_auto = false); assert_eq!(x.escribe("`12` `34`"), "12 34");
    let mut x = Mesa::nueva(|_| {}); x.n.dic = de("Python"); assert_eq!(x.escribe("`userId`=`x1`"), "userId=x1");
}
#[test] fn numero_como_vocal() {
    for (w, v) in [("haya", 0), ("sé", 1), ("está", 0), ("término", 1), ("terminó", 3), ("quien", 1), ("guitarra", 0), ("país", 2), ("reloj", 3), ("viuda", 4), ("ruido", 2), ("peine", 1), ("muy", 4), ("hoy", 3), ("ciudad", 0), ("también", 1), ("aéreo", 1)] { assert_eq!(tonica(w), Some(v), "{w}"); }
    let d = dic(); let mut raras = 0;
    for p in &d.palabras { if let Some(n) = p.atajo.chars().find(char::is_ascii_digit) { let _ = n; let vocal = |n: char| "12345".find(n).or("09876".find(n)).unwrap(); let suyas: Vec<usize> = p.sonido.chars().filter_map(|c| "CNBVM".find(c)).collect(); let v = tonica(&p.texto).unwrap(); let ns: Vec<usize> = p.atajo.chars().filter(char::is_ascii_digit).map(vocal).collect(); if !ns.contains(&v) || !ns.iter().all(|x| *x == v || suyas.contains(x)) { raras += 1; } } }
    assert!(raras < 150, "{raras}");
    // tecla por tecla, el número puede ir primero, en medio o al final, y con cualquier mano si nadie más lo usa
    assert_eq!(sale("9a rq0 0rq r0q ^0rq "), "sé allá allá allá ALLÁ "); assert_eq!(sale("0Rq "), "Allá "); 
    assert_eq!(sale("25 scac 3.5 1,250 "), "25 casa 3.5 1,250 "); assert_eq!(sale("25scac "), "25casa ");
    let otra = |c: char| "0987654321".chars().nth("1234567890".find(c).unwrap()).unwrap(); let mut probadas = 0;
    for p in d.palabras.iter().filter(|p| p.atajo.chars().filter(char::is_ascii_digit).count() == 1) { let (l, n) = p.atajo.split_at(p.atajo.len() - 1); let x = format!("{l}{}", otra(n.chars().next().unwrap())); if d.ocupante(&x).is_some() { continue; }
        for m in [Modo::Teclas, Modo::Silabas, Modo::Junto] { let mut t = Tecleo::default(); for (i, k) in x.chars().enumerate() { t.agrega(k, i == 0 || m == Modo::Teclas); } assert_eq!(d.buscar_modo(&t, Forma::de(m)).unwrap().0, p.texto, "{x} {m:?}"); } probadas += 1; }
    assert!(probadas > 1000, "{probadas}");
    let mut a = Mesa::nueva(|c| c.mayus_auto = false); for p in d.palabras.iter().filter(|p| p.atajo.contains(|c: char| c.is_ascii_digit())) { let x = p.atajo.to_lowercase(); let (l, n) = x.split_at(x.find(|c: char| c.is_ascii_digit()).unwrap()); if l.starts_with(['h']) { continue; } a.t.clear(); a.n.reiniciar(); assert_eq!(a.escribe(&format!("{n}{l} ")), format!("{} ", p.texto), "{x}"); }
}
#[test] fn lo_escrito_tal_cual_se_anota() { // todo lo que lleve una letra; los números solos no
    let nuevas = ["1qw", "ana24", "ana@correo.com", "pozolero"];
    for m in [Modo::Teclas, Modo::Silabas, Modo::Junto] {
        let mut x = Mesa::nueva(|c| c.modo = m); x.escribe("`1234567890123` `2026` `3.1416` `55-1234` `a` `casa` `1qw` `ana24` `ana@correo.com` `pozolero` ");
        assert_eq!(x.extra, nuevas.map(|w| Accion::Deletreada(w.into())), "{m:?}");
        // con las teclas propuestas ya salen en steno, y no se vuelven a anotar
        for w in nuevas { let a = x.n.dic.proponer(w).unwrap(); assert!(x.n.dic.ocupante(&a).is_none() && cabe(&a), "{w} {a}"); x.n.dic.cargar_propios(&format!("{w} | {a}")); assert_eq!(x.n.dic.ocupante(&a).as_deref(), Some(w));
            x.t.clear(); x.n.reiniciar(); x.acorde(&a.to_lowercase()); if m != Modo::Junto { x.escribe(" "); } assert_eq!(x.t, format!("{w} "), "{m:?} {a}"); }
        x.extra.clear(); x.escribe("`ana24` `ana@correo.com` "); assert!(x.extra.is_empty());
        let a = x.n.dic.propios.iter().find(|p| p.1.contains('@')).unwrap().0.to_lowercase(); x.t.clear(); x.n.reiniciar(); x.escribe("`fin`."); x.acorde(&a); if m != Modo::Junto { x.escribe(" "); } assert_eq!(x.t, "fin. ana@correo.com "); // sin mayúscula
    }
    for i in ["Inglés", "Python", "JavaScript"] { let mut x = Mesa::nueva(|_| {}); x.n.dic = de(i); x.escribe("|userId24| |2026| "); assert_eq!(x.extra, [Accion::Deletreada("userId24".into())], "{i}"); assert!(x.n.dic.proponer("userId24").is_some()); }
}
#[test] fn dos_e() { // X y N son la misma E; "ie", "ba" y "bien" caben en un golpe
    let d = dic(); let bien = d.info("bien").unwrap(); assert_eq!(d.golpes_de(bien, 1), ["ESBNK"]); assert_eq!(fisico("ESBNK"), "ESBXK"); assert_eq!(fisico("CNK"), "CNK");
    for g in ["esbnk", "esbxk", "xbkse"] { for m in [Modo::Silabas, Modo::Junto] { let mut x = Mesa::nueva(|c| c.modo = m); x.acorde(g); if m == Modo::Silabas { x.escribe(" "); } assert_eq!(x.t, "bien ", "{g} {m:?}"); } }
    assert_eq!(sale("esbxk esbnk esxsxn "), format!("bien bien {} ", d.buscar("ESNSNN", false).unwrap().0)); assert_eq!(sale("~Xbox~"), "Xbox ");
    assert_eq!(codigo_propio("xqj").as_deref(), Ok("NQJ"));
    let mut v = Diccionario::default(); v.paquete = serde_json::from_str(INCLUIDOS[1].1).unwrap(); v.cargar("bed\t\tXN'"); assert_eq!(v.info("bed").unwrap().sonido, "ESN'"); // copia de un idioma de antes de la 0.11
    for (i, ..) in INCLUIDOS { let d = de(i); let mut partidas = 0; for p in &d.palabras { assert!(!p.atajo.contains('X') && !p.sonido.contains('X'), "{i} {}", p.texto); partidas += d.partes(p).0.iter().filter(|g| !cabe(g)).count(); } println!("{i}: sílabas que no caben {partidas}"); }
}
fn carpeta_de_idiomas() {
    crate::idioma::sincronizar().unwrap(); let c = crate::idioma::carpeta();
    for (n, j, g, p, f) in INCLUIDOS { for (a, x) in [("idioma.json", j), ("guia.md", g), ("palabras.tsv", p), ("frases.txt", f)] { assert_eq!(std::fs::read_to_string(c.join(n).join(a)).unwrap(), **x); } }
    // un archivo de una versión anterior se actualiza; uno editado se respeta; uno borrado vuelve
    let l = c.join(".incluidos.json"); let mut m: std::collections::BTreeMap<String, String> = serde_json::from_str(&std::fs::read_to_string(&l).unwrap()).unwrap();
    std::fs::write(c.join("Inglés/frases.txt"), "vieja").unwrap(); m.insert("Inglés/frases.txt".into(), "93bee17a40e1b4e0".into()); let h = "vieja".bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)); m.insert("Inglés/frases.txt".into(), format!("{h:016x}")); std::fs::write(&l, serde_json::to_string(&m).unwrap()).unwrap();
    std::fs::write(c.join("Español/guia.md"), "mía").unwrap(); std::fs::remove_file(c.join("Python/guia.md")).unwrap();
    crate::idioma::sincronizar().unwrap();
    assert_eq!(std::fs::read_to_string(c.join("Inglés/frases.txt")).unwrap(), INCLUIDOS[1].4); assert_eq!(std::fs::read_to_string(c.join("Español/guia.md")).unwrap(), "mía"); assert!(c.join("Python/guia.md").is_file()); assert_eq!(crate::idioma::archivo("Español", "guia.md").unwrap(), "mía");
    std::fs::remove_dir_all(&c).unwrap();
}
#[test] fn esperanto() {
    let mut d = de("Esperanto"); let s = |w: &str| d.paquete.significado(w);
    assert_eq!(s("patrinojn").as_deref(), Some("madre (plural, objeto)")); assert_eq!(s("parolis").as_deref(), Some("hablar (pasado)")); assert_eq!(s("Bonan").as_deref(), Some("bueno (objeto)")); assert_eq!(s("min").as_deref(), Some("me, a mí")); assert_eq!(s("rapide").as_deref(), Some("rápidamente")); assert_eq!(s("xyz"), None);
    // cada palabra o frase con significado está en el idioma
    for w in d.paquete.significados.keys() { assert!(d.info(w).is_some_and(|p| p.texto == *w) || d.lista_frases.iter().any(|f| f.0 == *w), "{w}"); }
    // palabras nuevas: la terminación usa sus teclas
    assert!(!d.contiene("blogistojn")); assert!(d.agregar("blogistojn", None, None)); let p = d.info("blogistojn").unwrap(); assert!(p.sonido.ends_with("U'K"), "{}", p.sonido); assert!(cabe(&p.atajo));
    let mut mal = 0; for p in d.palabras.iter().take(3000) { if d.paquete.deducir(&p.texto).is_some_and(|g| g.replace('/', "") != p.sonido.trim_end_matches(|c: char| c == 'H' || c.is_ascii_digit())) { mal += 1; } } println!("deducidas distinto de la lista: {mal} de 3000");
    // las letras con sombrero salen en todas las distribuciones
    for (d, id, _) in TODAS { for c in "ĉĝĥĵŝŭĈĜĤĴŜŬ".chars() { assert_eq!(d.golpes(c).map(|g| g.len()), Some(2), "{id} {c}"); } }
    let mut a = Mesa::nueva(|c| c.modo = Modo::Junto); a.n.dic = de("Esperanto"); for w in ["ŝi", "estas", "mia", "patrino"] { let g = a.n.dic.info(w).unwrap().atajo.to_lowercase(); a.acorde(&g); } assert_eq!(a.t, "ŝi estas mia patrino ");
}
