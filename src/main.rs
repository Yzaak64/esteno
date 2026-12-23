#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod config; mod guia; mod idioma; mod ipc; mod practica; mod distribucion; mod menu; mod motor; mod nucleo;
#[cfg(target_os = "linux")]
mod demonio;
#[cfg(windows)]
#[path = "windows.rs"]
mod demonio;
#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod demonio;
#[cfg(any(not(target_os = "linux"), test, feature = "revisar_mac"))]
#[cfg_attr(target_os = "linux", allow(dead_code))]
mod central;
#[cfg(not(target_os = "linux"))]
mod inicio;
#[cfg(all(target_os = "linux", feature = "revisar_mac"))]
mod mac;
#[cfg(test)] mod pruebas;

const AYUDA: &str = "Esteno: escribe en steno en cualquier programa.

  esteno               empezar (queda esperando en segundo plano)
  esteno menu          abrir el menú
  esteno guia          explicación de cómo funciona el sistema
  esteno practicar     abrir las lecciones
  esteno estado        ver si está activo y qué teclados usa
  esteno alternar      entrar o salir del steno
  esteno bloquear      bloquear el steno; desbloquear: quitar el bloqueo
  esteno buscar PALABRA  ver cómo se escribe
  esteno diagnostico   revisar permisos y teclados
  esteno cerrar        terminar el programa

Atajos: Meta+Ctrl+Alt entra y sale. Meta+Ctrl+Shift abre el menú.\nMeta es la tecla de Windows, o Cmd en Mac.";

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(windows)]
    if !a.is_empty() { unsafe { windows_sys::Win32::System::Console::AttachConsole(windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS); } }
    // Los idiomas de esta versión, a la vista y editables en la carpeta de la persona
    if matches!(a.first().map(String::as_str), None | Some("menu" | "practicar" | "guia" | "buscar")) { if let Err(e) = idioma::sincronizar() { eprintln!("No pude guardar los idiomas en su carpeta: {e}"); } }
    let r = match a.first().map(String::as_str) {
        // En Windows y Mac, abrirlo otra vez muestra el menú
        None if !cfg!(target_os = "linux") && ipc::pedir("estado").is_some() => menu::abrir(),
        None => demonio::correr(),
        Some("menu") => menu::abrir(),
        Some("practicar") => practica::abrir(false),
        Some("guia") => practica::abrir(true),
        Some(o @ ("estado" | "alternar" | "normal" | "bloquear" | "desbloquear" | "recargar" | "cerrar" | "probar")) => ipc::pedir(o).map(|t| println!("{t}")).ok_or("Esteno no está abierto.".into()),
        Some("buscar") => { let d = config::diccionario(&config::Config::leer()); match a.get(1).and_then(|w| d.info(w)) { Some(p) => { println!("{}\n  como suena: {}\n  con terminación: {}\n  atajo: {}", p.texto, p.sonido, p.media, motor::fisico(&p.atajo)); Ok(()) } None => Err("No está en el diccionario.".into()) } }
        // Para quien prepara un idioma: escribe su palabras.tsv con los atajos calculados
        Some("atajos") => match a.get(1).map(|i| (i, idioma::Paquete::leer(i))) {
            Some((i, Ok(p))) => {
                let mut d = motor::Diccionario::default();
                d.paquete = p.clone();
                let mut todo = motor::Diccionario::default();
                todo.paquete = p.clone();
                // Se conservan los atajos que siguen las reglas; los demás y los que llevan número se vuelven a calcular
                let t: String = idioma::archivo(i, "palabras.tsv").unwrap_or_default().lines().map(|l| { let c: Vec<&str> = l.split('\t').collect(); if c.len() < 3 || c[0] == "texto" || !c[1].contains(|c: char| c.is_ascii_digit()) && d.sigue_reglas(c[0], c[1], Some(c[2])) { format!("{l}\n") } else { format!("{}\t\t{}\n", c[0], c[2]) } }).collect();
                let base = if p.base.is_empty() { String::new() } else { idioma::archivo(&p.base, "palabras.tsv").unwrap_or_default() };
                for x in [&t, &base] { todo.apartar(x); d.apartar(x); }
                todo.cargar(&t);
                todo.cargar(&base);
                d.reservar(&todo);
                d.cargar(&t);
                let g: std::collections::HashMap<&str, &str> = t.lines().filter_map(|l| { let mut c = l.split('\t'); Some((c.next()?, c.nth(1)?)) }).collect();
                println!("texto\tatajo\tgolpes");
                for p in &d.palabras { println!("{}\t{}\t{}", p.texto, p.atajo, g.get(p.texto.as_str()).unwrap_or(&"")); }
                Ok(())
            }
            Some((_, Err(e))) => Err(e),
            None => Err("Escribe el nombre del idioma.".into()),
        },
        Some("diagnostico") => { diagnostico(); Ok(()) }
        _ => { println!("{AYUDA}"); Ok(()) }
    };
    if let Err(e) = r { eprintln!("{e}"); std::process::exit(1); }
}
/// Abre una carpeta o archivo con el programa del sistema.
pub fn abrir_ruta(p: &std::path::Path) -> std::io::Result<()> {
    let c = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    std::process::Command::new(c).arg(p).spawn().map(|mut h| { std::thread::spawn(move || h.wait()); })
}
#[cfg(target_os = "linux")]
fn diagnostico() {
    println!("Escritorio: {} ({})", distribucion::escritorio(), std::env::var("XDG_SESSION_TYPE").unwrap_or("?".into()));
    println!("Distribución: {}", distribucion::detectar().nombre());
    println!("Teclado virtual: {}", demonio::permisos().map(|_| "bien".to_string()).unwrap_or_else(|e| e));
    let v: Vec<_> = evdev::enumerate().filter(|x| demonio::es_teclado(&x.1)).collect();
    println!("Teclados que puedo leer: {}", v.len());
    for (p, d) in v { println!("  {} ({})", d.name().unwrap_or("sin nombre"), p.display()); }
    println!("Programa abierto: {}", if ipc::pedir("estado").is_some() { "sí" } else { "no" });
}
#[cfg(not(target_os = "linux"))]
fn diagnostico() {
    println!("Sistema: {} {}", std::env::consts::OS, std::env::consts::ARCH);
    println!("Distribución: {}", demonio::detectar().nombre());
    #[cfg(target_os = "macos")]
    println!("Permisos: {}", if demonio::permisos() { "bien" } else { "faltan en Ajustes, Privacidad y seguridad" });
    println!("Carpeta: {}", config::dir_config().display());
    println!("Programa abierto: {}", if ipc::pedir("estado").is_some() { "sí" } else { "no" });
}
