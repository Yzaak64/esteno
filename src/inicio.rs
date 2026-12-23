//! Abrir Esteno al iniciar sesión, en Windows y Mac. En Linux lo prepara instalar.sh.
#[cfg(windows)]
mod sis {
    use std::{os::windows::process::CommandExt, process::Command};
    const CLAVE: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    fn reg(a: &[&str]) -> bool { Command::new("reg").args(a).creation_flags(0x0800_0000).output().is_ok_and(|o| o.status.success()) }
    pub fn activo() -> bool { reg(&["query", CLAVE, "/v", "Esteno"]) }
    pub fn poner(si: bool) -> bool {
        if !si { return reg(&["delete", CLAVE, "/v", "Esteno", "/f"]); }
        std::env::current_exe().is_ok_and(|x| reg(&["add", CLAVE, "/v", "Esteno", "/t", "REG_SZ", "/d", &format!("\"{}\"", x.display()), "/f"]))
    }
}
#[cfg(target_os = "macos")]
mod sis {
    use std::{fs, path::PathBuf};
    fn ruta() -> PathBuf { PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Library/LaunchAgents/org.esteno.plist") }
    pub fn activo() -> bool { ruta().exists() }
    pub fn poner(si: bool) -> bool {
        if !si { return fs::remove_file(ruta()).is_ok(); }
        let Ok(x) = std::env::current_exe() else { return false };
        let x = x.display().to_string().replace('&', "&amp;").replace('<', "&lt;");
        let t = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>Label</key><string>org.esteno</string><key>ProgramArguments</key><array><string>{x}</string></array><key>RunAtLoad</key><true/></dict></plist>\n");
        fs::create_dir_all(ruta().parent().unwrap()).and_then(|_| fs::write(ruta(), t)).is_ok()
    }
}
pub use sis::{activo, poner};
