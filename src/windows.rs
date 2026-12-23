//! Windows: intercepta el teclado con un gancho de bajo nivel y escribe con SendInput en Unicode.
use crate::{central::{Central, Hacer, Sistema}, config::Config, distribucion::{Dist, TODAS}, nucleo::Accion};
use std::{cell::RefCell, mem::{size_of, zeroed}, ptr::{null, null_mut}};
use windows_sys::Win32::{Foundation::*, System::LibraryLoader::GetModuleHandleW, UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*}};

const MARCA: usize = 0x4553_5445; // reconoce lo que escribe Esteno
const ICONO: u32 = WM_APP + 1;
/// Teclas "extendidas": (código de escaneo, código de Linux).
const EXT: [(u16, u16); 17] = [(0x1C, 96), (0x1D, 97), (0x35, 98), (0x38, 100), (0x47, 102), (0x48, 103), (0x49, 104), (0x4B, 105), (0x4D, 106), (0x4F, 107), (0x50, 108), (0x51, 109), (0x52, 110), (0x53, 111), (0x5B, 125), (0x5C, 126), (0x5D, 127)];
thread_local! {
    static C: RefCell<Option<Central>> = const { RefCell::new(None) };
    static VENTANA: RefCell<HWND> = const { RefCell::new(null_mut()) };
}
fn ancho(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn copia(d: &mut [u16], s: &str) { let v = ancho(s); let n = v.len().min(d.len()); d[..n].copy_from_slice(&v[..n]); d[n - 1] = 0; }

fn tecla(vk: u16, scan: u16, flags: u32) -> INPUT { INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: MARCA } } } }
fn hacer(l: &[Accion]) {
    let mut v: Vec<INPUT> = vec![];
    for a in l {
        match a {
            Accion::Borrar(n) => for _ in 0..*n { v.push(tecla(VK_BACK, 0x0E, 0)); v.push(tecla(VK_BACK, 0x0E, KEYEVENTF_KEYUP)); },
            Accion::Izquierda(n) => for _ in 0..*n { v.push(tecla(VK_LEFT, 0x4B, KEYEVENTF_EXTENDEDKEY)); v.push(tecla(VK_LEFT, 0x4B, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP)); },
            Accion::Escribir(t) => for u in t.encode_utf16() { v.push(tecla(0, u, KEYEVENTF_UNICODE)); v.push(tecla(0, u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)); },
            Accion::Pasar(c, val) => {
                let (scan, ext) = match EXT.iter().find(|x| x.1 == *c) { Some(x) => (x.0, KEYEVENTF_EXTENDEDKEY), None if *c >= 500 => (*c - 500, KEYEVENTF_EXTENDEDKEY), None => (*c, 0) };
                v.push(tecla(0, scan, KEYEVENTF_SCANCODE | ext | if *val == 0 { KEYEVENTF_KEYUP } else { 0 }));
            }
            _ => {}
        }
    }
    if !v.is_empty() { unsafe { SendInput(v.len() as u32, v.as_ptr(), size_of::<INPUT>() as i32); } }
}
unsafe extern "system" fn gancho(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if n == HC_ACTION as i32 {
        let k = unsafe { &*(l as *const KBDLLHOOKSTRUCT) };
        // 0x21D es el Ctrl falso que Windows agrega con AltGr
        if k.dwExtraInfo != MARCA && k.scanCode != 0x21D && k.scanCode != 0 {
            let s = (k.scanCode & 0xFF) as u16;
            let cod = if k.flags & LLKHF_EXTENDED != 0 { EXT.iter().find(|x| x.0 == s).map_or(500 + s, |x| x.1) } else { s };
            let baja = w as u32 == WM_KEYDOWN || w as u32 == WM_SYSKEYDOWN;
            let r = C.with(|c| c.try_borrow_mut().ok().and_then(|mut c| c.as_mut().map(|c| c.tecla(cod, baja))));
            if let Some(Hacer::Bloquear(v)) = r { hacer(&v); return 1; }
        }
    }
    unsafe { CallNextHookEx(null_mut(), n, w, l) }
}
unsafe extern "system" fn raton(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if n == HC_ACTION as i32 && matches!(w as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) { C.with(|c| if let Ok(mut c) = c.try_borrow_mut() { if let Some(c) = c.as_mut() { c.clic(); } }); }
    unsafe { CallNextHookEx(null_mut(), n, w, l) }
}
fn icono(v: HWND, orden: u32, aviso: Option<&str>) {
    unsafe {
        let mut d: NOTIFYICONDATAW = zeroed();
        d.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        d.hWnd = v;
        d.uID = 1;
        d.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        d.uCallbackMessage = ICONO;
        d.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
        copia(&mut d.szTip, &aviso.map_or("Esteno: clic para abrir el menú".to_string(), |a| format!("Esteno: {a}")));
        if let Some(a) = aviso { d.uFlags |= NIF_INFO | NIF_REALTIME; copia(&mut d.szInfoTitle, "Esteno"); copia(&mut d.szInfo, a); d.dwInfoFlags = NIIF_NOSOUND; }
        Shell_NotifyIconW(orden, &d);
    }
}
fn avisar(t: &str) { VENTANA.with(|v| icono(*v.borrow(), NIM_MODIFY, Some(t))); }
fn caps() -> bool { unsafe { GetKeyState(VK_CAPITAL as i32) & 1 != 0 } }
/// Distribución de la ventana que se está usando.
pub fn detectar() -> Dist {
    let id = unsafe { GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow(), null_mut())) } as usize as u32;
    let (lengua, variante) = (id & 0xFFFF, id >> 16);
    match (lengua & 0x3FF, lengua) { (0x0A, 0x040A | 0x0C0A) => Dist::Es, (0x0A, _) => Dist::Latam, (0x09, _) if variante & 0xF000 == 0xF000 => Dist::UsIntl, _ => Dist::Us }
}
pub fn distribucion(c: &Config) -> Dist { TODAS.iter().find(|t| t.1 == c.distribucion).map_or_else(detectar, |t| t.0) }
fn antes_del_menu() { unsafe { AllowSetForegroundWindow(ASFW_ANY); } }
unsafe extern "system" fn ventana(v: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == ICONO && matches!(l as u32, WM_LBUTTONUP | WM_RBUTTONUP) { C.with(|c| if let Ok(mut c) = c.try_borrow_mut() { if let Some(c) = c.as_mut() { c.alternar_menu(); } }); return 0; }
    unsafe { DefWindowProcW(v, m, w, l) }
}
pub fn correr() -> Result<(), String> {
    unsafe {
        let inst = GetModuleHandleW(null());
        let clase = ancho("Esteno");
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(ventana);
        wc.hInstance = inst;
        wc.lpszClassName = clase.as_ptr();
        RegisterClassW(&wc);
        let v = CreateWindowExW(0, clase.as_ptr(), clase.as_ptr(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), inst, null());
        VENTANA.with(|x| *x.borrow_mut() = v);
        icono(v, NIM_ADD, None);
        let c = Central::nueva(Sistema { avisar, caps, dist: distribucion, antes_del_menu })?;
        C.with(|x| *x.borrow_mut() = Some(c));
        let g = SetWindowsHookExW(WH_KEYBOARD_LL, Some(gancho), inst, 0);
        if g.is_null() { icono(v, NIM_DELETE, None); return Err(format!("Windows no permitió leer el teclado (error {}).", GetLastError())); }
        let r = SetWindowsHookExW(WH_MOUSE_LL, Some(raton), inst, 0);
        avisar("Listo. Win+Ctrl+Alt para escribir en steno. Win+Ctrl+Shift abre el menú.");
        let mut m: MSG = zeroed();
        loop {
            MsgWaitForMultipleObjects(0, null(), 0, 60, QS_ALLINPUT);
            while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 { TranslateMessage(&m); DispatchMessageW(&m); }
            let (o, salir) = C.with(|x| { let mut x = x.borrow_mut(); let c = x.as_mut().unwrap(); (c.tick(), c.salir) });
            hacer(&o);
            if salir { break; }
        }
        UnhookWindowsHookEx(g);
        UnhookWindowsHookEx(r);
        icono(v, NIM_DELETE, None);
    }
    Ok(())
}
