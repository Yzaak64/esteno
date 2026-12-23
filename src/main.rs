mod config; mod demonio; mod guia; mod lecciones; mod practica; mod distribucion; mod menu; mod motor; mod nucleo;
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

Atajos: Meta+Ctrl+Alt entra y sale. Meta+Ctrl+Shift abre el menú.";

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let r = match a.first().map(String::as_str) {
        None => demonio::correr(),
        Some("menu") => menu::abrir(),
        Some("practicar") => practica::abrir(false),
        Some("guia") => practica::abrir(true),
        Some(o @ ("estado" | "alternar" | "normal" | "bloquear" | "desbloquear" | "recargar" | "cerrar" | "probar")) => demonio::pedir(o).map(|t| println!("{t}")).ok_or("Esteno no está abierto.".into()),
        Some("buscar") => { let d = config::diccionario(&config::Config::leer()); match a.get(1).and_then(|w| d.info(w)) { Some(p) => { println!("{}\n  como suena: {}\n  con terminación: {}\n  atajo: {}", p.texto, p.sonido, p.media, p.atajo); Ok(()) } None => Err("No está en el diccionario.".into()) } }
        Some("diagnostico") => { diagnostico(); Ok(()) }
        _ => { println!("{AYUDA}"); Ok(()) }
    };
    if let Err(e) = r { eprintln!("{e}"); std::process::exit(1); }
}
fn diagnostico() {
    println!("Escritorio: {} ({})", distribucion::escritorio(), std::env::var("XDG_SESSION_TYPE").unwrap_or("?".into()));
    println!("Distribución: {}", distribucion::detectar().nombre());
    println!("Teclado virtual: {}", demonio::permisos().map(|_| "bien".to_string()).unwrap_or_else(|e| e));
    let v: Vec<_> = evdev::enumerate().filter(|x| demonio::es_teclado(&x.1)).collect();
    println!("Teclados que puedo leer: {}", v.len());
    for (p, d) in v { println!("  {} ({})", d.name().unwrap_or("sin nombre"), p.display()); }
    println!("Programa abierto: {}", if demonio::pedir("estado").is_some() { "sí" } else { "no" });
}
