//! Mac: intercepta el teclado con un "event tap" y escribe texto Unicode.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]
use crate::{central::{Central, Hacer, Sistema}, config::Config, distribucion::{Dist, TODAS}, nucleo::Accion};
use std::{cell::RefCell, ffi::c_void, process::Command, ptr::{null, null_mut}};

type Ref = *mut c_void;
type Aviso = extern "C" fn(Ref, u32, Ref, Ref) -> Ref;
#[cfg_attr(target_os = "macos", link(name = "ApplicationServices", kind = "framework"))]
extern "C" {
    fn CGEventTapCreate(lugar: u32, donde: u32, opciones: u32, mascara: u64, f: Aviso, dato: Ref) -> Ref;
    fn CGEventTapEnable(tap: Ref, si: bool);
    fn CGEventGetIntegerValueField(e: Ref, campo: u32) -> i64;
    fn CGEventSetIntegerValueField(e: Ref, campo: u32, v: i64);
    fn CGEventGetFlags(e: Ref) -> u64;
    fn CGEventSetFlags(e: Ref, f: u64);
    fn CGEventCreateKeyboardEvent(fuente: Ref, tecla: u16, baja: bool) -> Ref;
    fn CGEventKeyboardSetUnicodeString(e: Ref, n: usize, t: *const u16);
    fn CGEventPost(lugar: u32, e: Ref);
    fn CGEventSourceFlagsState(estado: i32) -> u64;
    fn CGRequestListenEventAccess() -> bool;
    fn CGRequestPostEventAccess() -> bool;
    fn AXIsProcessTrusted() -> bool;
}
#[cfg_attr(target_os = "macos", link(name = "CoreFoundation", kind = "framework"))]
extern "C" {
    static kCFRunLoopCommonModes: Ref;
    static kCFRunLoopDefaultMode: Ref;
    fn CFMachPortCreateRunLoopSource(a: *const c_void, puerto: Ref, orden: isize) -> Ref;
    fn CFRunLoopGetCurrent() -> Ref;
    fn CFRunLoopAddSource(r: Ref, s: Ref, modo: Ref);
    fn CFRunLoopRunInMode(modo: Ref, segundos: f64, uno: bool) -> i32;
    fn CFRelease(x: Ref);
}
const MARCA: i64 = 0x4553_5445;
const CAMPO_TECLA: u32 = 9; // kCGKeyboardEventKeycode
const CAMPO_DATO: u32 = 42; // kCGEventSourceUserData
/// Tecla de Mac -> código de Linux.
const TECLAS: [(u16, u16); 67] = [(0, 30), (1, 31), (2, 32), (3, 33), (4, 35), (5, 34), (6, 44), (7, 45), (8, 46), (9, 47), (10, 86), (11, 48), (12, 16), (13, 17), (14, 18), (15, 19), (16, 21), (17, 20), (18, 2), (19, 3), (20, 4), (21, 5), (22, 7),
    (23, 6), (24, 13), (25, 10), (26, 8), (27, 12), (28, 9), (29, 11), (30, 27), (31, 24), (32, 22), (33, 26), (34, 23), (35, 25), (36, 28), (37, 38), (38, 36), (39, 40), (40, 37), (41, 39), (42, 43), (43, 51), (44, 53), (45, 49), (46, 50), (47, 52),
    (48, 15), (49, 57), (50, 41), (51, 14), (53, 1), (54, 126), (55, 125), (56, 42), (57, 58), (58, 56), (59, 29), (60, 54), (61, 100), (62, 97), (76, 96), (123, 105), (124, 106), (125, 108), (126, 103)];
/// Bit que indica si cada modificador está presionado: (código de Linux, bit).
const BITS: [(u16, u64); 8] = [(29, 0x1), (42, 0x2), (54, 0x4), (125, 0x8), (126, 0x10), (56, 0x20), (100, 0x40), (97, 0x2000)];
const CAPS: u64 = 0x1_0000;
thread_local! {
    static C: RefCell<Option<Central>> = const { RefCell::new(None) };
    static TAP: RefCell<Ref> = const { RefCell::new(null_mut()) };
}
fn enviar(tecla: u16, baja: bool, texto: Option<&[u16]>, limpio: bool) {
    unsafe {
        let e = CGEventCreateKeyboardEvent(null_mut(), tecla, baja);
        if e.is_null() { return; }
        CGEventSetIntegerValueField(e, CAMPO_DATO, MARCA);
        if limpio { CGEventSetFlags(e, 0); }
        if let Some(t) = texto { CGEventKeyboardSetUnicodeString(e, t.len(), t.as_ptr()); }
        CGEventPost(0, e);
        CFRelease(e);
    }
}
fn hacer(l: &[Accion]) {
    let toque = |t: u16, n: usize| for _ in 0..n { enviar(t, true, None, true); enviar(t, false, None, true); };
    for a in l {
        match a {
            Accion::Borrar(n) => toque(51, *n),
            Accion::Izquierda(n) => toque(123, *n),
            // Letra por letra: algunas aplicaciones solo leen la primera de cada evento
            Accion::Escribir(t) => for c in t.chars() { let mut b = [0u16; 2]; let u = c.encode_utf16(&mut b); enviar(0, true, Some(u), true); enviar(0, false, Some(u), true); std::thread::sleep(std::time::Duration::from_micros(800)); },
            Accion::Pasar(c, v) => { let t = if *c >= 600 { *c - 600 } else { TECLAS.iter().find(|x| x.1 == *c).map_or(0, |x| x.0) }; enviar(t, *v != 0, None, false); }
            _ => {}
        }
    }
}
extern "C" fn gancho(_: Ref, tipo: u32, e: Ref, _: Ref) -> Ref {
    // El sistema puede desactivar el gancho si tardó; se vuelve a activar
    if tipo >= 0xFFFF_FFFE { TAP.with(|t| unsafe { CGEventTapEnable(*t.borrow(), true) }); return e; }
    if unsafe { CGEventGetIntegerValueField(e, CAMPO_DATO) } == MARCA { return e; }
    if tipo == 1 || tipo == 3 { C.with(|c| if let Ok(mut c) = c.try_borrow_mut() { if let Some(c) = c.as_mut() { c.clic(); } }); return e; }
    let k = unsafe { CGEventGetIntegerValueField(e, CAMPO_TECLA) } as u16;
    let cod = TECLAS.iter().find(|x| x.0 == k).map_or(600 + k, |x| x.1);
    let baja = match tipo {
        10 => true,
        11 => false,
        12 => { let f = unsafe { CGEventGetFlags(e) }; if cod == 58 { return e; } match BITS.iter().find(|b| b.0 == cod) { Some(b) => f & b.1 != 0, None => return e } }
        _ => return e,
    };
    let r = C.with(|c| c.try_borrow_mut().ok().and_then(|mut c| c.as_mut().map(|c| c.tecla(cod, baja))));
    if let Some(Hacer::Bloquear(v)) = r { hacer(&v); return null_mut(); }
    e
}
fn avisar(t: &str) {
    let s = format!("display notification \"{}\" with title \"Esteno\"", t.replace(['"', '\\'], ""));
    if let Ok(mut c) = Command::new("osascript").args(["-e", &s]).spawn() { std::thread::spawn(move || c.wait()); }
}
fn caps() -> bool { unsafe { CGEventSourceFlagsState(1) & CAPS != 0 } }
/// Distribución elegida en los ajustes del sistema.
pub fn detectar() -> Dist {
    let t = Command::new("defaults").args(["read", "com.apple.HIToolbox", "AppleSelectedInputSources"]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    if t.contains("Latin American") || t.contains("Mexic") { Dist::Latam } else if t.contains("Spanish") { Dist::Es } else { Dist::Us }
}
pub fn distribucion(c: &Config) -> Dist { TODAS.iter().find(|t| t.1 == c.distribucion).map_or_else(detectar, |t| t.0) }
fn nada() {}
/// Permisos de Privacidad y seguridad que pide macOS.
pub fn permisos() -> bool { unsafe { let (a, b) = (CGRequestListenEventAccess(), CGRequestPostEventAccess()); a && b && AXIsProcessTrusted() } }
pub fn correr() -> Result<(), String> {
    if !permisos() { avisar("Permite Esteno en Ajustes, Privacidad y seguridad: Accesibilidad y Monitoreo de entrada."); }
    let c = Central::nueva(Sistema { avisar, caps, dist: distribucion, antes_del_menu: nada })?;
    C.with(|x| *x.borrow_mut() = Some(c));
    let mascara = (1u64 << 1) | (1 << 3) | (1 << 10) | (1 << 11) | (1 << 12);
    unsafe {
        // Hasta que haya permiso, el sistema no entrega el gancho: se intenta cada 2 segundos
        let tap = loop {
            let t = CGEventTapCreate(0, 0, 0, mascara, gancho, null_mut());
            if !t.is_null() { break t; }
            for _ in 0..20 {
                std::thread::sleep(std::time::Duration::from_millis(100));
                if C.with(|x| { let mut x = x.borrow_mut(); let c = x.as_mut().unwrap(); c.tick(); c.salir }) { return Ok(()); }
            }
        };
        TAP.with(|x| *x.borrow_mut() = tap);
        let s = CFMachPortCreateRunLoopSource(null(), tap, 0);
        CFRunLoopAddSource(CFRunLoopGetCurrent(), s, kCFRunLoopCommonModes);
        CGEventTapEnable(tap, true);
        avisar("Listo. Cmd+Ctrl+Option para escribir en steno. Cmd+Ctrl+Shift abre el menú.");
        loop {
            CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.06, false);
            let (o, salir) = C.with(|x| { let mut x = x.borrow_mut(); let c = x.as_mut().unwrap(); (c.tick(), c.salir) });
            hacer(&o);
            if salir { return Ok(()); }
        }
    }
}
