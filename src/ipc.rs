//! Comunicación entre el programa, el menú y la terminal, dentro de la misma computadora.
use crate::config;
use std::{io::{Read, Write}, time::Duration};
#[cfg(unix)]
mod canal {
    use super::config;
    pub use std::os::unix::net::{UnixListener as Escucha, UnixStream as Conexion};
    use std::path::PathBuf;
    fn ruta() -> PathBuf { std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(config::dir_config).join("esteno.sock") }
    pub fn conectar() -> Option<(Conexion, String)> { Conexion::connect(ruta()).ok().map(|c| (c, String::new())) }
    pub fn escuchar() -> Result<(Escucha, String), String> {
        let r = ruta();
        let _ = std::fs::remove_file(&r);
        let _ = std::fs::create_dir_all(r.parent().unwrap());
        Escucha::bind(&r).map(|e| (e, String::new())).map_err(|e| format!("no pude abrir {}: {e}", r.display()))
    }
    pub fn borrar() { let _ = std::fs::remove_file(ruta()); }
}
#[cfg(windows)]
mod canal {
    use super::config;
    pub use std::net::{TcpListener as Escucha, TcpStream as Conexion};
    use std::{hash::{BuildHasher, RandomState}, path::PathBuf};
    // Solo acepta conexiones de esta computadora que conozcan la clave guardada en la carpeta del usuario
    fn ruta() -> PathBuf { config::dir_config().join("canal") }
    pub fn conectar() -> Option<(Conexion, String)> {
        let t = std::fs::read_to_string(ruta()).ok()?;
        let (p, k) = t.trim().split_once(' ')?;
        Conexion::connect(("127.0.0.1", p.parse::<u16>().ok()?)).ok().map(|c| (c, format!("{k} ")))
    }
    pub fn escuchar() -> Result<(Escucha, String), String> {
        let e = Escucha::bind(("127.0.0.1", 0)).map_err(|e| format!("no pude abrir el canal: {e}"))?;
        let k = format!("{:016x}{:016x}", RandomState::new().hash_one(1), RandomState::new().hash_one(2));
        let p = e.local_addr().map_err(|e| e.to_string())?.port();
        std::fs::create_dir_all(config::dir_config()).and_then(|_| std::fs::write(ruta(), format!("{p} {k}"))).map_err(|e| e.to_string())?;
        Ok((e, format!("{k} ")))
    }
    pub fn borrar() { let _ = std::fs::remove_file(ruta()); }
}
pub use canal::borrar;
/// Manda una orden al programa abierto y devuelve su respuesta.
pub fn pedir(orden: &str) -> Option<String> {
    let (mut s, k) = canal::conectar()?;
    s.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    s.write_all(format!("{k}{orden}\n").as_bytes()).ok()?;
    let mut r = String::new();
    s.read_to_string(&mut r).ok()?;
    Some(r)
}
pub struct Oido { pub e: canal::Escucha, clave: String }
impl Oido {
    pub fn nuevo() -> Result<Self, String> { let (e, clave) = canal::escuchar()?; e.set_nonblocking(true).map_err(|e| e.to_string())?; Ok(Oido { e, clave }) }
    /// Siguiente orden pendiente, con la conexión para responder.
    pub fn orden(&self) -> Option<(String, canal::Conexion)> {
        while let Ok((mut s, _)) = self.e.accept() {
            let _ = s.set_nonblocking(false);
            let _ = s.set_read_timeout(Some(Duration::from_millis(200)));
            let mut b = [0u8; 160];
            let n = s.read(&mut b).unwrap_or(0);
            let t = String::from_utf8_lossy(&b[..n]).trim_end().to_string();
            if let Some(o) = t.strip_prefix(&self.clave) { return Some((o.to_string(), s)); }
        }
        None
    }
}
