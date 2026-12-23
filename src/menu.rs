//! Ventana del menú (Meta+Ctrl+Shift).
use crate::{idioma::{self, Paquete}, config::{self, Config}, demonio::distribucion, ipc::pedir, distribucion::{self, Dist}, motor::{fisico, codigo_propio, Diccionario, Forma, Modo, Tecleo, MAX_SILABAS}};
use eframe::egui::{self, Color32, RichText};

pub const MODOS: [(Modo, &str); 3] = [(Modo::Teclas, "Tecla por tecla, y espacio al final"), (Modo::Silabas, "Por sílabas, y espacio al final"), (Modo::Junto, "Todo junto, sin espacio (teclado NKRO)")];

struct Menu { cfg: Config, ant: Config, dic: Diccionario, idiomas: Vec<String>, dist: Dist, estado: serde_json::Value, palabra: String, frase: String, busca: String, msg: String, prueba: String, perfil: String, perfiles: Vec<String>, acordes: std::collections::HashMap<String, String>, nuevo: String, borrar: bool, propio: String, teclas: String, mirado: std::time::Instant,
    #[cfg(not(target_os = "linux"))]
    inicio: bool }
fn estado() -> serde_json::Value { pedir("estado").and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
fn separa(s: &str) -> String { s.chars().map(|c| c.to_string()).collect::<Vec<_>>().join(" ") }

pub fn abrir() -> Result<(), String> {
    let cfg = Config::leer();
    let m = Menu { dic: config::diccionario(&cfg), idiomas: idioma::lista(), dist: distribucion(&cfg), estado: estado(), ant: cfg.clone(), cfg, palabra: String::new(), frase: String::new(), busca: String::new(), msg: String::new(), prueba: String::new(), perfil: config::perfil(), perfiles: config::perfiles(), acordes: Default::default(), nuevo: String::new(), borrar: false, propio: String::new(), teclas: String::new(), mirado: std::time::Instant::now(),
        #[cfg(not(target_os = "linux"))]
        inicio: crate::inicio::activo() };
    let op = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([540.0, 700.0]).with_min_inner_size([400.0, 420.0]).with_title("Esteno").with_app_id("esteno"), ..Default::default() };
    eframe::run_native("esteno", op, Box::new(|cc| {
        estilo(&cc.egui_ctx);
        Ok(Box::new(m))
    })).map_err(|e| e.to_string())
}
pub fn estilo(ctx: &egui::Context) {
    for t in [egui::Theme::Dark, egui::Theme::Light] {
        ctx.style_mut_of(t, |s| {
            s.visuals.widgets.noninteractive.fg_stroke.color = if t == egui::Theme::Dark { Color32::from_gray(235) } else { Color32::from_gray(25) };
            for f in s.text_styles.values_mut() { f.size *= 1.2; }
            s.spacing.item_spacing = [8.0, 8.0].into();
            s.spacing.button_padding = [12.0, 6.0].into();
        });
    }
}
/// Control para elegir cuántas sílabas van en cada golpe.
pub fn cuantas(ui: &mut egui::Ui, n: &mut u8) { ui.horizontal(|ui| { ui.label("Sílabas por golpe, máximo"); for i in 1..=MAX_SILABAS { ui.selectable_value(n, i, i.to_string()); } }); }
/// Qué se puede esperar de un teclado según las teclas que detecta.
pub fn alcance(max: Option<u8>) -> String {
    match max {
        None => "Sin probar: ábrelo en Practicar, \"Probar teclado\".".into(),
        Some(n) => format!("Detecta {n} teclas a la vez: {}.", match config::silabas_para(n) { 0 => "conviene tecla por tecla".to_string(), 1 => "1 sílaba por golpe".to_string(), s if n >= 10 => format!("hasta {s} sílabas por golpe, o todo junto"), s => format!("hasta {s} sílabas por golpe") }),
    }
}
/// Ajuste propio de un teclado, o el general.
pub fn ajuste_teclado(ui: &mut egui::Ui, cfg: &mut Config, t: &str) {
    let mut f = cfg.teclados.get(t).copied();
    let corto = |m| match m { Modo::Teclas => "Tecla por tecla", Modo::Silabas => "Por sílabas", Modo::Junto => "Todo junto" };
    egui::ComboBox::from_id_salt(("teclado", t)).width(200.0).selected_text(f.map_or("Como el general", |f| corto(f.modo))).show_ui(ui, |ui| {
        ui.selectable_value(&mut f, None, "Como el general");
        for (m, t) in MODOS { let s = f.map_or(1, |x| x.silabas); if ui.selectable_label(f.is_some_and(|x| x.modo == m), t).clicked() { f = Some(Forma { modo: m, silabas: s }); } }
    });
    if let Some(x) = &mut f { if x.modo == Modo::Silabas { cuantas(ui, &mut x.silabas); } }
    if f != cfg.teclados.get(t).copied() { match f { Some(f) => { cfg.teclados.insert(t.into(), f); } None => { cfg.teclados.remove(t); } } }
}
impl Menu {
    fn por_teclado(&mut self, ui: &mut egui::Ui) {
        let mut v: Vec<String> = self.estado["teclados"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
        v.sort(); v.dedup();
        if v.is_empty() { return; }
        let max = config::maximos();
        egui::CollapsingHeader::new("Un modo distinto para cada teclado").default_open(!self.cfg.teclados.is_empty()).show(ui, |ui| for t in v {
            ui.label(RichText::new(&t).strong());
            ui.label(RichText::new(alcance(max.get(&t).copied())).weak());
            ajuste_teclado(ui, &mut self.cfg, &t);
        });
    }
    fn cambia_perfil(&mut self) {
        self.cfg = Config::leer(); self.ant = self.cfg.clone(); self.perfil = config::perfil(); self.perfiles = config::perfiles(); self.borrar = false; self.recarga();
    }
    fn seccion_perfil(&mut self, ui: &mut egui::Ui) {
        let mut p = self.perfil.clone();
        ui.horizontal_wrapped(|ui| {
            ui.label("Perfil");
            egui::ComboBox::from_id_salt("perfil").selected_text(&p).show_ui(ui, |ui| for x in &self.perfiles { ui.selectable_value(&mut p, x.clone(), x); });
            if self.perfil != config::PRINCIPAL && ui.small_button("Borrar perfil").clicked() { self.borrar = true; }
        });
        if p != self.perfil { match config::usar_perfil(&p) { Ok(_) => { self.cambia_perfil(); self.msg = format!("Perfil: {p}"); } Err(e) => self.msg = format!("No pude cambiar de perfil: {e}") } }
        if self.borrar {
            ui.colored_label(ui.visuals().warn_fg_color, format!("¿Borrar \"{}\" con sus atajos, palabras y avance? No se puede deshacer.", self.perfil));
            ui.horizontal(|ui| {
                if ui.button("Sí, borrar").clicked() { let n = self.perfil.clone(); self.msg = config::borrar_perfil(&n).map(|_| format!("Borré el perfil \"{n}\".")).unwrap_or_else(|e| e); self.cambia_perfil(); }
                if ui.button("Cancelar").clicked() { self.borrar = false; }
            });
        }
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.nuevo).id_salt("nuevo").hint_text("nombre, por ejemplo: María").desired_width(240.0));
            if ui.button("Crear perfil").clicked() { let n = self.nuevo.trim().to_string(); match config::crear_perfil(&n) { Ok(_) => { self.nuevo.clear(); self.cambia_perfil(); self.msg = format!("Creé el perfil \"{n}\" y ya está en uso."); } Err(e) => self.msg = e } }
        });
    }
    fn atajo_personal(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(format!("Atajo personal de {}", self.perfil)).strong());
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.propio).id_salt("propio").hint_text("palabra, frase o correo").desired_width(220.0));
            ui.add(egui::TextEdit::singleline(&mut self.teclas).id_salt("teclas").hint_text("teclas: QG").desired_width(100.0));
            let c = codigo_propio(&self.teclas);
            if ui.button("Guardar atajo").clicked() {
                let w = self.propio.trim().to_string();
                match &c {
                    Err(e) => self.msg = e.clone(),
                    Ok(_) if w.is_empty() || w.contains('|') => self.msg = "Escribe qué debe salir, sin el signo |.".into(),
                    Ok(c) => {
                        // Un texto o unas teclas que ya tenían atajo personal se reemplazan
                        for (k, t) in self.dic.propios.clone() { if k == *c || t == w { let _ = config::quitar(&config::propio("mis_atajos.csv", &self.cfg.idioma), &t); } }
                        match config::anexar(&config::propio("mis_atajos.csv", &self.cfg.idioma), &format!("{w} | {c}")) { Ok(_) => { self.msg = format!("Guardado: {} escribe \"{w}\".", separa(&fisico(c))); self.propio.clear(); self.teclas.clear(); self.recarga(); } Err(e) => self.msg = format!("No pude guardar: {e}") }
                    }
                }
            }
        });
        if !self.teclas.is_empty() { match codigo_propio(&self.teclas) {
            Err(e) => { ui.colored_label(ui.visuals().warn_fg_color, e); }
            Ok(c) => { let mut t = Tecleo::default(); for (i, k) in c.chars().enumerate() { t.agrega(k, i == 0); }
                let v: std::collections::BTreeSet<String> = [Modo::Teclas, Modo::Junto].into_iter().filter_map(|m| self.dic.buscar_modo(&t, Forma::de(m))).filter(|x| x.1 != crate::motor::Via::Deducida).map(|x| x.0).collect();
                ui.label(RichText::new(if v.is_empty() { "Esas teclas están libres.".to_string() } else { format!("Ahora escriben: {}. Tu atajo las reemplaza en este perfil.", v.into_iter().collect::<Vec<_>>().join(", ")) }).weak()); }
        } }
    }
    fn recarga(&mut self) { self.acordes.clear(); self.dic = config::diccionario(&self.cfg); self.dist = distribucion(&self.cfg); pedir("recargar"); self.estado = estado(); }
    /// Palabras deletreadas con ~ que todavía no tienen teclas.
    fn sin_acorde(&mut self, ui: &mut egui::Ui) {
        let mut v: Vec<(String, u32)> = config::sugerencias(&self.cfg.idioma).into_iter().filter(|x| x.0.contains(char::is_alphabetic) && !self.dic.contiene(&x.0) && !self.dic.propios.iter().any(|p| p.1 == x.0)).collect();
        if v.is_empty() { return; }
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        egui::CollapsingHeader::new(format!("Palabras sin acorde ({})", v.len())).id_salt("sin").default_open(true).show(ui, |ui| {
            ui.label(RichText::new("Lo que escribiste entre ~. Deja las teclas propuestas o escribe otras, y guarda. No escribas contraseñas con ~: quedarían aquí sin cifrar.").weak());
            for (w, n) in v.into_iter().take(30) {
                if !self.acordes.contains_key(&w) { let a = self.dic.proponer(&w).unwrap_or_default(); self.acordes.insert(w.clone(), a); }
                let t = self.acordes.get_mut(&w).unwrap();
                let (mut si, mut no) = (false, false);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&w).strong()); ui.label(RichText::new(if n == 1 { "1 vez".into() } else { format!("{n} veces") }).weak());
                    ui.add(egui::TextEdit::singleline(t).id_salt(("acorde", &w)).hint_text("teclas").desired_width(110.0));
                    si = ui.small_button("Guardar").clicked(); no = ui.small_button("Descartar").clicked();
                });
                let r = codigo_propio(t).and_then(|c| match self.dic.ocupante(&c) { Some(x) => Err(format!("{} ya escribe \"{x}\". Elige otras.", separa(&fisico(&c)))), None => Ok(c) });
                match &r { Err(e) => { ui.colored_label(ui.visuals().warn_fg_color, e); } Ok(c) => { ui.label(RichText::new(format!("{}: libres", separa(&fisico(c)))).weak()); } }
                if si { match &r { Ok(c) => // Lo que no es una palabra (correos, mezclas con números) se guarda como atajo personal
                    match if w.chars().all(char::is_alphabetic) { config::anexar(&config::propio("mis_palabras.csv", &self.cfg.idioma), &format!("{w},{c}")) } else { config::anexar(&config::propio("mis_atajos.csv", &self.cfg.idioma), &format!("{w} | {c}")) } {
                    Ok(_) => { self.recarga(); no = true; self.msg = match self.dic.info(&w).map(|p| p.atajo.clone()).or_else(|| self.dic.propios.iter().find(|p| p.1 == w).map(|p| p.0.clone())) { Some(p) => format!("Guardada: {} escribe \"{w}\".", separa(&fisico(&p))), None => format!("No pude sacar los sonidos de \"{w}\". Guárdala como atajo personal.") }; }
                    Err(e) => self.msg = format!("No pude guardar: {e}"),
                }, Err(e) => self.msg = e.clone() } }
                if no { let mut s = config::sugerencias(&self.cfg.idioma); s.remove(&w); let _ = config::guardar_sugerencias(&self.cfg.idioma, &s); }
            }
        });
    }
    fn agrega_palabra(&mut self, w: &str) {
        let w = w.trim().to_string();
        if w.is_empty() || !w.chars().all(char::is_alphabetic) { self.msg = "Escribe una sola palabra, solo con letras.".into(); return; }
        if self.dic.contiene(&w) { self.msg = format!("\"{w}\" ya está en el diccionario."); return; }
        if let Err(e) = config::anexar(&config::propio("mis_palabras.csv", &self.cfg.idioma), &w) { self.msg = format!("No pude guardar: {e}"); return; }
        self.recarga();
        self.msg = self.dic.info(&w).map(|p| format!("Agregada \"{w}\": {}   Atajo: {}", separa(&p.sonido), separa(&fisico(&p.atajo)))).unwrap_or_default();
    }
}
impl eframe::App for Menu {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
        // La ventana de práctica también puede cambiar la configuración
        if self.mirado.elapsed().as_millis() > 900 {
            self.mirado = std::time::Instant::now();
            let c = Config::leer();
            if self.cfg == self.ant && c != self.cfg { self.cfg = c.clone(); self.ant = c; self.dic = config::diccionario(&self.cfg); }
        }
        egui::CentralPanel::default().show(ctx, |ui| { egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let vivo = self.estado.is_object();
            let bloq = self.estado["bloqueado"].as_bool().unwrap_or(false);
            let act = self.estado["activo"].as_bool().unwrap_or(false);
            ui.heading(if !vivo { "Esteno no está abierto" } else if bloq { "Steno bloqueado" } else if act { "Steno activado" } else { "Teclado normal" });
            if vivo {
                ui.horizontal_wrapped(|ui| {
                    if ui.button(if act { "Volver a teclado normal" } else { "Activar steno" }).clicked() { if bloq { pedir("desbloquear"); } pedir("alternar"); self.estado = estado(); }
                    if ui.button(if bloq { "Desbloquear" } else { "Bloquear en steno" }).on_hover_text("Bloqueado: Meta+Ctrl+Alt no te saca del steno").clicked() { pedir(if bloq { "desbloquear" } else { "bloquear" }); self.estado = estado(); }
                });
                let t: Vec<&str> = self.estado["teclados"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default();
                ui.label(RichText::new(if t.is_empty() { "No veo ningún teclado: revisa los permisos con instalar.sh.".to_string() } else { format!("Teclados: {}", t.join(", ")) }).weak());
                ui.label(RichText::new("El steno se pausa mientras esta ventana está abierta.").weak());
            }
            ui.separator();
            self.seccion_perfil(ui);
            ui.horizontal(|ui| { ui.label("Idioma"); egui::ComboBox::from_id_salt("idioma").selected_text(&self.cfg.idioma).show_ui(ui, |ui| for i in &self.idiomas { ui.selectable_value(&mut self.cfg.idioma, i.clone(), i); }); });
            if !self.dic.paquete.nota.is_empty() { ui.label(RichText::new(&self.dic.paquete.nota).weak()); }
            let mut g = self.cfg.forma(None);
            for (m, t) in MODOS { ui.radio_value(&mut g.modo, m, t); }
            if g.modo == Modo::Silabas { cuantas(ui, &mut g.silabas); }
            (self.cfg.modo, self.cfg.silabas) = (g.modo, g.silabas);
            self.por_teclado(ui);
            ui.checkbox(&mut self.cfg.espacio_auto, "Poner un espacio después de cada palabra");
            ui.checkbox(&mut self.cfg.mayus_auto, "Mayúscula automática después de un punto");
            #[cfg(not(target_os = "linux"))]
            if ui.checkbox(&mut self.inicio, "Abrir Esteno al iniciar sesión").changed() && !crate::inicio::poner(self.inicio) { self.inicio = !self.inicio; self.msg = "No pude cambiar el inicio automático.".into(); }
            ui.checkbox(&mut self.cfg.avisos, "Avisar al entrar y salir");
            ui.checkbox(&mut self.cfg.sugerir, "Anotar lo que deletreo con ~ en \"Palabras sin acorde\"").on_hover_text("Todo lo que lleve alguna letra; los números solos no. Se guardan como texto sin cifrar: escribe tus contraseñas fuera del steno.");
            ui.separator();
            ui.horizontal_wrapped(|ui| { ui.label("Distribución del teclado");
                egui::ComboBox::from_id_salt("dist").width(260.0).selected_text(if self.cfg.distribucion == "auto" { "Automática".to_string() } else { self.dist.nombre().to_string() }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.cfg.distribucion, "auto".into(), "Automática");
                    for (_, id, n) in distribucion::TODAS { ui.selectable_value(&mut self.cfg.distribucion, id.into(), n); }
                }); });
            ui.label(RichText::new(if cfg!(target_os = "linux") { format!("En uso: {}", self.dist.nombre()) } else { "Solo se usa para los signos. La ñ y los acentos salen con cualquier teclado.".into() }).weak());
            if cfg!(target_os = "linux") && self.dist == Dist::Us {
                ui.colored_label(ui.visuals().warn_fg_color, "Con esta distribución la ñ y los acentos salen como letras simples.");
                if ui.button("Activar ñ y acentos").on_hover_text("Cambia el teclado del sistema a inglés internacional con AltGr. Las teclas quedan en el mismo lugar.").clicked() {
                    self.msg = distribucion::activar_acentos().unwrap_or_else(|e| e); self.recarga();
                }
            }
            if vivo { ui.horizontal(|ui| {
                let r = ui.add(egui::TextEdit::singleline(&mut self.prueba).id_salt("prueba").desired_width(300.0));
                if ui.button("Probar ñ y acentos").clicked() { self.prueba.clear(); r.request_focus(); pedir("probar"); self.msg = "En 2 segundos debe salir: niño, acción, ¿pingüino? ¡Ñandú!".into(); }
            }); ctx.request_repaint_after(std::time::Duration::from_millis(300)); }
            ui.separator();
            ui.label(RichText::new("¿Cómo se escribe?").strong());
            ui.add(egui::TextEdit::singleline(&mut self.busca).id_salt("busca").hint_text("una palabra").desired_width(300.0));
            let q = self.busca.trim();
            if !q.is_empty() { match self.dic.info(q) {
                Some(p) => { egui::Grid::new("como").show(ui, |ui| { ui.label("Como suena"); ui.monospace(separa(&p.sonido)); ui.end_row(); if p.media != p.sonido { ui.label("Con terminación"); ui.monospace(separa(&p.media)); ui.end_row(); } ui.label("Atajo"); ui.monospace(separa(&fisico(&p.atajo))); ui.end_row(); }); }
                None => { let f: Vec<_> = self.dic.lista_frases.iter().filter(|x| x.0.starts_with(q)).take(5).collect(); if f.is_empty() { ui.label("No está. Agrégala abajo o deletréala con ~."); } for (t, c) in f { ui.monospace(format!("[ {}   {t}", separa(&fisico(c)))); } }
            } }
            ui.separator();
            ui.label(RichText::new("Agregar").strong());
            ui.horizontal(|ui| { ui.add(egui::TextEdit::singleline(&mut self.palabra).id_salt("palabra").hint_text("palabra nueva").desired_width(300.0)); if ui.button("Agregar palabra").clicked() { let w = std::mem::take(&mut self.palabra); self.agrega_palabra(&w); } });
            ui.horizontal(|ui| { ui.add(egui::TextEdit::singleline(&mut self.frase).id_salt("frase").hint_text("frase, por ejemplo: quedo atento").desired_width(300.0)); if ui.button("Agregar frase").clicked() {
                let f = self.frase.trim().replace('|', " ");
                if !f.is_empty() { match config::anexar(&config::propio("mis_frases.csv", &self.cfg.idioma), &f) { Ok(_) => { self.recarga(); self.msg = self.dic.lista_frases.iter().find(|x| x.0 == f).map(|x| format!("Agregada \"{f}\": [ {}", separa(&x.1))).unwrap_or("No pude sacar teclas de esa frase.".into()); self.frase.clear(); } Err(e) => self.msg = format!("No pude guardar: {e}") } }
            } });
            self.atajo_personal(ui);
            self.sin_acorde(ui);
            let mias = [("mis_atajos.csv", "Mis atajos"), ("mis_palabras.csv", "Mis palabras"), ("mis_frases.csv", "Mis frases")];
            for (f, t) in mias { let f = &config::propio(f, &self.cfg.idioma); let l = config::lineas(f); if l.is_empty() { continue; } egui::CollapsingHeader::new(format!("{t} ({})", l.len())).show(ui, |ui| for w in l { ui.horizontal(|ui| { ui.label(&w); if t != "Mis frases" { if let Some(p) = self.dic.propios.iter().find(|p| p.1 == w).map(|p| p.0.clone()).or_else(|| self.dic.info(&w).map(|p| p.atajo.clone())) { ui.monospace(separa(&fisico(&p))); } if ui.small_button("Cambiar teclas").clicked() { let _ = config::quitar(f, &w); let mut s = config::sugerencias(&self.cfg.idioma); s.entry(w.clone()).or_insert(1); let _ = config::guardar_sugerencias(&self.cfg.idioma, &s); self.recarga(); self.msg = format!("\"{w}\" volvió a Palabras sin acorde."); } } if ui.small_button("Quitar").clicked() { let _ = config::quitar(f, &w); self.recarga(); } }); }); }
            if !self.msg.is_empty() { ui.colored_label(Color32::from_rgb(31, 120, 255), &self.msg); }
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                let (guia, practicar) = (ui.button("Cómo funciona").clicked(), ui.button("Practicar").clicked());
                if guia || practicar {
                    match std::env::current_exe().and_then(|x| std::process::Command::new(x).arg(if guia { "guia" } else { "practicar" }).spawn()) {
                        Ok(_) => { if vivo { pedir("normal"); } ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                        Err(e) => self.msg = format!("No pude abrir la práctica: {e}"),
                    }
                }
                if ui.button("Copiar idioma para editarlo").on_hover_text("Crea una copia de este idioma con su teclado, lecciones, guía y palabras, para cambiar lo que quieras").clicked() { let n = format!("{} de {}", self.cfg.idioma, self.perfil); match Paquete::copiar(&self.cfg.idioma, &n) { Ok(d) => { self.idiomas = idioma::lista(); self.cfg.idioma = n.clone(); self.msg = format!("Creé \"{n}\" en {}. Edita sus archivos y vuelve a elegirlo.", d.display()); let _ = crate::abrir_ruta(&d); } Err(e) => self.msg = e } }
                if ui.button("Carpeta de idiomas").clicked() { let _ = crate::idioma::sincronizar(); let d = crate::idioma::carpeta(); let _ = crate::abrir_ruta(&d); }
                if vivo && ui.button("Cerrar Esteno").clicked() { pedir("cerrar"); ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
            });
        }); });
        if self.cfg != self.ant { if let Err(e) = self.cfg.guardar() { self.msg = format!("No pude guardar: {e}"); } self.ant = self.cfg.clone(); self.recarga(); }
    }
}
