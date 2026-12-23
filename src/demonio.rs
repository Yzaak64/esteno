//! Lee todos los teclados, los toma mientras el steno está activo y escribe con un teclado virtual.
use crate::{config::{self, Config}, distribucion::{self, Dist}, motor, nucleo::{Accion, Nucleo}};
use evdev::{uinput::{VirtualDevice, VirtualDeviceBuilder}, AttributeSet, Device, EventType, InputEvent, Key, LedType};
use std::{collections::{HashMap, HashSet}, fs, io::{Read, Write}, os::{fd::AsRawFd, unix::net::{UnixListener, UnixStream}}, path::PathBuf, process::{Child, Command}, time::{Duration, Instant}};

const NOMBRE: &str = "Esteno teclado virtual";
const LBORRAR: u16 = 14; const LSHIFT: u16 = 42; const ALTGR: u16 = 100; const CAPS: u16 = 58;

pub fn ruta_socket() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(config::dir_config).join("esteno.sock")
}
pub fn pedir(orden: &str) -> Option<String> {
    let mut s = UnixStream::connect(ruta_socket()).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    s.write_all(format!("{orden}\n").as_bytes()).ok()?;
    let mut r = String::new();
    s.read_to_string(&mut r).ok()?;
    Some(r)
}
fn avisar(si: bool, t: &str) {
    if !si { return; }
    if let Ok(mut c) = Command::new("notify-send").args(["-a", "Esteno", "-i", "input-keyboard", "-t", "1500", "-h", "string:x-canonical-private-synchronous:esteno", "Esteno", t]).spawn() { std::thread::spawn(move || c.wait()); }
}
pub fn es_teclado(d: &Device) -> bool {
    d.name() != Some(NOMBRE) && d.supported_keys().is_some_and(|k| [Key::KEY_A, Key::KEY_Z, Key::KEY_SPACE, Key::KEY_LEFTSHIFT].iter().all(|&x| k.contains(x)))
}
fn es_raton(d: &Device) -> bool { d.supported_keys().is_some_and(|k| k.contains(Key::BTN_LEFT) || k.contains(Key::BTN_TOUCH)) }
pub fn distribucion(c: &Config) -> Dist { distribucion::TODAS.iter().find(|t| t.1 == c.distribucion).map(|t| t.0).unwrap_or_else(distribucion::detectar) }

struct Teclado { nombre: String, dev: Device, ruta: PathBuf, tomado: bool, raton: bool }

/// Eventos de tecla (código, valor) para escribir un texto.
pub fn eventos(dist: Dist, texto: &str) -> Vec<(u16, i32)> {
    let mut v = vec![];
    for c in texto.chars() {
        let gs = dist.golpes(c).or_else(|| dist.golpes(match c { 'ñ' => 'n', 'Ñ' => 'N', 'ü' => 'u', 'Ü' => 'U', c => motor::sin_acento(c) })).unwrap_or_default();
        for g in gs {
            if g.altgr { v.push((ALTGR, 1)); }
            if g.shift { v.push((LSHIFT, 1)); }
            v.extend([(g.tecla, 1), (g.tecla, 0)]);
            if g.shift { v.push((LSHIFT, 0)); }
            if g.altgr { v.push((ALTGR, 0)); }
        }
    }
    v
}

struct Salida { v: VirtualDevice, pausa: Duration, shift: HashSet<u16> }
impl Salida {
    fn tecla(&mut self, c: u16, v: i32) { if let Err(e) = self.v.emit(&[InputEvent::new(EventType::KEY, c, v)]) { eprintln!("esteno: no pude escribir: {e}"); } }
    fn pasar(&mut self, c: u16, v: i32) { if c == 42 || c == 54 { if v == 1 { self.shift.insert(c); } else { self.shift.remove(&c); } } self.tecla(c, v); }
    fn lista(&mut self, l: &[(u16, i32)]) {
        let s: Vec<u16> = self.shift.iter().copied().collect();
        for &c in &s { self.tecla(c, 0); }
        for &(c, v) in l { self.tecla(c, v); if v == 0 { std::thread::sleep(self.pausa); } }
        for &c in &s { self.tecla(c, 1); }
    }
}

pub fn permisos() -> Result<(), String> {
    if !std::path::Path::new("/dev/uinput").exists() { return Err("falta el módulo uinput. Ejecuta: sudo modprobe uinput".into()); }
    fs::OpenOptions::new().write(true).open("/dev/uinput").map(|_| ()).map_err(|e| format!("no puedo usar /dev/uinput ({e}). Ejecuta instalar.sh y, si ya lo hiciste, cierra tu sesión y vuelve a entrar"))
}

pub fn correr() -> Result<(), String> {
    if pedir("estado").is_some() { return Err("Esteno ya está abierto. Usa Meta+Ctrl+Shift para ver el menú.".into()); }
    if let Err(e) = permisos() { avisar(true, &format!("No puedo empezar: {e}")); return Err(e); }
    let ruta = ruta_socket();
    let _ = fs::remove_file(&ruta);
    let _ = fs::create_dir_all(ruta.parent().unwrap());
    let sock = UnixListener::bind(&ruta).map_err(|e| format!("no pude abrir {}: {e}", ruta.display()))?;
    sock.set_nonblocking(true).map_err(|e| e.to_string())?;
    let mut teclas = AttributeSet::<Key>::new();
    for k in 1..=248 { teclas.insert(Key::new(k)); }
    let v = VirtualDeviceBuilder::new().and_then(|b| b.name(NOMBRE).with_keys(&teclas)).and_then(|b| b.build()).map_err(|e| format!("no pude crear el teclado virtual: {e}"))?;
    let cfg = Config::leer();
    let mut sal = Salida { v, pausa: Duration::from_micros(cfg.pausa_us), shift: HashSet::new() };
    let mut n = Nucleo::nuevo(cfg.clone(), distribucion(&cfg), config::diccionario(&cfg));
    let mut devs: HashMap<usize, Teclado> = HashMap::new();
    let mut fallos: HashMap<PathBuf, u32> = HashMap::new();
    let (mut sig, mut menu, mut revisado, mut probar) = (0usize, None::<Child>, None::<Instant>, None::<Instant>);
    let mut caps_sistema = false;
    let mut ultimo = String::new(); // teclado que se usó al final
    avisar(n.cfg.avisos, "Listo. Meta+Ctrl+Alt para escribir en steno.");
    loop {
        // Teclados que se conectan o desconectan
        if revisado.is_none_or(|t| t.elapsed() > Duration::from_millis(800)) {
            revisado = Some(Instant::now());
            let rutas: Vec<PathBuf> = fs::read_dir("/dev/input").map(|d| d.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|f| f.to_string_lossy().starts_with("event"))).collect()).unwrap_or_default();
            fallos.retain(|p, _| rutas.contains(p));
            for r in rutas {
                if devs.values().any(|d| d.ruta == r) || fallos.get(&r).is_some_and(|&x| x >= 10) { continue; }
                match Device::open(&r) {
                    Ok(d) if es_teclado(&d) || es_raton(&d) => {
                        unsafe { let fl = libc::fcntl(d.as_raw_fd(), libc::F_GETFL); libc::fcntl(d.as_raw_fd(), libc::F_SETFL, fl | libc::O_NONBLOCK); }
                        let raton = !es_teclado(&d);
                        if !raton { println!("esteno: teclado conectado: {}", d.name().unwrap_or("sin nombre")); }
                        devs.insert(sig, Teclado { nombre: d.name().unwrap_or("sin nombre").to_string(), dev: d, ruta: r, tomado: false, raton }); sig += 1;
                    }
                    Ok(_) => { fallos.insert(r, 99); }
                    Err(_) => { *fallos.entry(r).or_insert(0) += 1; }
                }
            }
        }
        if let Some(c) = &mut menu {
            if let Ok(Some(st)) = c.try_wait() {
                menu = None;
                if !st.success() { avisar(true, "No se pudo abrir la ventana del menú. Desde la terminal: esteno ayuda"); }
                n.reiniciar();
            }
        }
        if probar.is_some_and(|t| t <= Instant::now()) { probar = None; let e = eventos(n.dist, "niño, acción, ¿pingüino? ¡Ñandú!"); sal.lista(&e); }
        // Tomar o soltar teclados, solo cuando no hay nada presionado
        let quiero = n.activo && menu.is_none();
        if n.nada_presionado() {
            for d in devs.values_mut().filter(|d| !d.raton && d.tomado != quiero) {
                if d.dev.get_key_state().is_ok_and(|k| k.iter().next().is_some()) { continue; }
                if quiero {
                    let luz = d.dev.get_led_state().is_ok_and(|l| l.contains(LedType::LED_CAPSL));
                    match d.dev.grab() { Ok(_) => { d.tomado = true; if luz && !caps_sistema { caps_sistema = true; n.caps = true; sal.lista(&[(CAPS, 1), (CAPS, 0)]); } } Err(e) => eprintln!("esteno: no pude tomar {}: {e}", d.ruta.display()) }
                } else { let _ = d.dev.ungrab(); d.tomado = false; }
            }
            if !quiero && devs.values().all(|d| !d.tomado) {
                if n.caps { sal.lista(&[(CAPS, 1), (CAPS, 0)]); }
                n.caps = false; caps_sistema = false;
            }
        }
        // Esperar
        let ids: Vec<usize> = devs.keys().copied().collect();
        let mut p: Vec<libc::pollfd> = std::iter::once(sock.as_raw_fd()).chain(ids.iter().map(|i| devs[i].dev.as_raw_fd())).map(|fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 }).collect();
        unsafe { libc::poll(p.as_mut_ptr(), p.len() as libc::nfds_t, 200) };
        for (i, q) in ids.iter().zip(&p[1..]) {
            if q.revents == 0 { continue; }
            let d = devs.get_mut(i).unwrap();
            let leido: std::io::Result<Vec<InputEvent>> = d.dev.fetch_events().map(|e| e.filter(|e| e.event_type() == EventType::KEY).collect());
            let (raton, tomado, nombre) = (d.raton, d.tomado, d.nombre.clone());
            let ev = match leido {
                Ok(e) => e,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
                Err(_) => { for a in n.desconectado(*i) { if let Accion::Pasar(c, v) = a { sal.pasar(c, v); } } devs.remove(i); continue; }
            };
            for e in ev {
                if raton { if e.value() == 1 { n.olvidar(); } continue; }
                if e.value() == 1 { if ultimo != nombre { ultimo = nombre.clone(); } n.usar(n.cfg.forma(Some(&nombre))); }
                for a in n.evento(*i, e.code(), e.value(), tomado) {
                    match a {
                        Accion::Pasar(c, v) => sal.pasar(c, v),
                        Accion::Borrar(k) => { let l: Vec<_> = (0..k).flat_map(|_| [(LBORRAR, 1), (LBORRAR, 0)]).collect(); sal.lista(&l); }
                        Accion::Escribir(t) => { let l = eventos(n.dist, &t); sal.lista(&l); }
                        Accion::Entrar => { if n.cfg.distribucion == "auto" { n.dist = distribucion(&n.cfg); } avisar(n.cfg.avisos, &{ let p = config::perfil(); if p == config::PRINCIPAL { format!("Steno activado: {}", n.cfg.idioma) } else { format!("Steno activado: {}, perfil {p}", n.cfg.idioma) } }); }
                        Accion::Salir => avisar(n.cfg.avisos, "Teclado normal"),
                        Accion::Bloqueado => avisar(true, "Steno bloqueado. Desbloquéalo con Meta+Ctrl+Shift."),
                        Accion::Menu => match menu.take() {
                            Some(mut c) => { let _ = c.kill(); let _ = c.wait(); n.reiniciar(); }
                            None => menu = std::env::current_exe().ok().and_then(|x| Command::new(x).arg("menu").spawn().ok()),
                        },
                        Accion::Deletreada(w) => if n.cfg.sugerir { let mut s = config::sugerencias(); *s.entry(w).or_insert(0) += 1; let _ = config::guardar_sugerencias(&s); }
                    }
                }
            }
        }
        // Órdenes del menú o de la terminal
        while let Ok((mut s, _)) = sock.accept() {
            let _ = s.set_nonblocking(false); let _ = s.set_read_timeout(Some(Duration::from_millis(300)));
            let mut b = [0u8; 128];
            let k = s.read(&mut b).unwrap_or(0);
            let r = match String::from_utf8_lossy(&b[..k]).trim() {
                "estado" => serde_json::json!({"activo": n.activo, "bloqueado": n.bloqueado, "idioma": n.cfg.idioma, "perfil": config::perfil(), "ultimo": ultimo, "distribucion": n.dist.nombre(), "teclados": devs.values().filter(|d| !d.raton).map(|d| d.dev.name().unwrap_or("sin nombre")).collect::<Vec<_>>()}).to_string(),
                "recargar" => { let c = Config::leer(); n.dic = config::diccionario(&c); n.dist = distribucion(&c); sal.pausa = Duration::from_micros(c.pausa_us); n.cfg = c; n.forma = n.cfg.forma(Some(&ultimo)); n.reiniciar(); "ok".into() }
                "alternar" => { n.activo = !n.activo; n.reiniciar(); "ok".into() }
                "activar" => { n.activo = true; n.reiniciar(); "ok".into() }
                "normal" => { n.activo = false; n.bloqueado = false; n.reiniciar(); "ok".into() }
                "bloquear" => { n.bloqueado = true; n.activo = true; "ok".into() }
                "desbloquear" => { n.bloqueado = false; "ok".into() }
                "probar" => { probar = Some(Instant::now() + Duration::from_secs(2)); "ok".into() }
                "cerrar" => { let _ = s.write_all(b"ok"); let _ = fs::remove_file(&ruta); if n.caps { sal.lista(&[(CAPS, 1), (CAPS, 0)]); } return Ok(()); }
                _ => "orden desconocida".into(),
            };
            let _ = s.write_all(r.as_bytes());
        }
    }
}
