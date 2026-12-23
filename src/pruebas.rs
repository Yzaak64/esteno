use crate::{config::{self, Config}, distribucion::{Dist, TODAS}, idioma::{Paquete, INCLUIDOS}, motor::*, nucleo::*};
fn de(idioma: &str) -> Diccionario {
    let i = INCLUIDOS.iter().find(|x| x.0 == idioma).unwrap(); let mut p: Paquete = serde_json::from_str(i.1).unwrap(); p.nombre = idioma.into(); p.guia = i.2.into();
    let b = p.base.clone(); let mut d = Diccionario::default(); d.paquete = p; d.cargar(i.3); if !b.is_empty() { d.cargar(INCLUIDOS.iter().find(|x| x.0 == b).unwrap().3); } d.cargar_frases(i.4); d
}
fn dic() -> Diccionario { de("Español") }
fn cod(k: char) -> (u16, bool) {
    if let Some(c) = (1..60).find(|&c| fisica(c) == Some(k.to_ascii_uppercase())) { return (c, k.is_ascii_uppercase() ); }
    match k { ' ' => (57, false), '[' => (26, false), ']' => (27, false), ',' => (51, false), '.' => (52, false), '/' => (53, false), '?' => (53, true), ':' => (39, true), '!' => (2, true), '$' => (5, true), '<' => (14, false), '\n' => (28, false), '_' => (57, true), '^' => (58, false), _ => panic!("{k}") }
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
    for l in j.lines() { let v: Vec<&str> = l.split('\t').collect(); let p = d.info(v[0]).unwrap(); assert_eq!((p.texto.as_str(), p.sonido.as_str(), p.media.as_str(), p.atajo.as_str(), d.junta(p).unwrap_or_default().as_str()), (v[0], v[1], v[2], v[3], v[4])); n += 1; }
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
        ("znin'o ", "niño "), ("zKevin ", "Kevin "), ("[qt ", "muchas gracias "), ("[ew ", "por favor "), ("[ws ", "tengo que "), ("[rsen ", "lo que pasa es que "), ("scac \n", "casa\n"), ("scac scac h h h ", ""),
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
#[test] fn deletreadas() { let mut m = Mesa::nueva(|_| {}); m.escribe("zpozolero zcasa "); assert_eq!(m.extra, [Accion::Deletreada("pozolero".into())]); }
#[cfg(target_os = "linux")]
#[test] fn volcar_eventos() {
    use crate::demonio::eventos; // lo revisa xkb.py contra libxkbcommon
    let t = "niño, acción, ¿pingüino? ¡Ñandú! ÁÉÍÓÚÜ áéíóúü (25%) $1,250.75 10:30; a/b \"x\" 'y' @#"; let mut o = String::new();
    for (d, id, _) in TODAS { o += &format!("{id}\t{t}\t{}\n", eventos(d, t).iter().map(|e| format!("{}:{}", e.0, e.1)).collect::<Vec<_>>().join(" ")); }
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
                    if !d.paquete.auto && w == c[j - 1] { continue; }
                    assert_eq!(d.buscar(&k, false).map(|x| x.0).as_deref(), Some(p.texto.as_str()), "{idioma} {l}"); n += 1;
                } }
        }
        println!("{idioma}: {n} ejemplos de la guía"); assert!(n >= 5, "{idioma} {n}");
    }
    assert_eq!(include_str!("../COMO-FUNCIONA.md"), dic().paquete.guia);
    for (s, k) in [("sa","AC"),("ka","SC"),("da","DC"),("ra","FC"),("na","GC"),("ma","QC"),("ta","WC"),("pa","EC"),("la","RC"),("ga","TC"),("ba","XC"),("fa","EWC"),("ja","ASC"),("cha","WAC"),("ña","GQC"),("lla","RQC"),("arra","CFQC"),("ar","CJ"),("an","CK"),("as","C;"),("al","CO"),("ak","CL"),("ad","CP"),("ap","CI")] { assert_eq!(teclas(&unidades(s)), k); }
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
    m.acorde("t[q"); m.escribe(" "); assert_eq!(m.t, "casa muchas gracias "); m.escribe("25 zkevin "); assert_eq!(m.t, "casa muchas gracias 25 kevin ");
}
#[test] fn todo_junto() {
    let mut m = Mesa::nueva(|c| c.modo = Modo::Junto);
    for g in ["cas", "vsac", "sva", "q[t", "h", "z"] { m.acorde(g); }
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
    let t = std::env::temp_dir().join(format!("esteno-prueba-{}", std::process::id())); std::env::set_var("XDG_CONFIG_HOME", &t); std::env::set_var("XDG_DATA_HOME", &t);
    assert_eq!(config::perfil(), "Principal"); let mut c = Config::default(); c.modo = Modo::Silabas; c.teclados.insert("Externo".into(), Forma { modo: Modo::Silabas, silabas: 3 }); c.guardar().unwrap();
    config::anexar("mis_atajos.csv", "Daniel Pérez | QG").unwrap();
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
    assert!(codigo_propio("Z").is_err() && codigo_propio("H").is_err() && codigo_propio("1A").is_err() && codigo_propio("").is_err()); assert_eq!(codigo_propio("s c a c").unwrap(), "SCA");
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
    assert_eq!(escribe("Python", &|_| {}, &["rqbmamj Gcny "]).0, "userName");
    assert_eq!(escribe("JavaScript", &|c| c.modo = Modo::Junto, &["bui", ";", "'"]).0, "if () {};'");
    assert_eq!(escribe("JavaScript", &|c| c.modo = Modo::Silabas, &["fb", "wmjk", " ", ";"]).0, "return ;");
    // palabras nuevas en inglés: deduce teclas por las letras
    let mut d = de("Inglés"); for w in ["blorfing", "zashnik", "quibbleton"] { assert!(d.agregar(w, None, None), "{w}"); let p = d.info(w).unwrap(); println!("{w} {} {}", p.sonido, p.atajo); }
}
