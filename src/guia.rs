//! Muestra COMO-FUNCIONA.md dentro del programa. Entiende títulos, listas y tablas; las `teclas` de una tabla se dibujan.
use crate::practica::ficha;
use eframe::egui::{self, RichText, Ui};

pub const TEXTO: &str = include_str!("../COMO-FUNCIONA.md");
pub fn celdas(l: &str) -> Vec<&str> { l.trim().trim_start_matches('|').trim_end_matches('|').split('|').map(str::trim).collect() }
pub fn mostrar(ui: &mut Ui) {
    let v: Vec<&str> = TEXTO.lines().collect();
    let mut i = 0;
    while i < v.len() {
        let l = v[i];
        if let Some(t) = l.strip_prefix("# ") { ui.label(RichText::new(t).size(30.0).strong()); }
        else if let Some(t) = l.strip_prefix("## ") { ui.add_space(16.0); ui.label(RichText::new(t).size(22.0).strong()); }
        else if l.starts_with('|') {
            let n = v[i..].iter().take_while(|x| x.starts_with('|')).count();
            egui::Grid::new(("tabla", i)).spacing([28.0, 8.0]).show(ui, |ui| for (j, f) in v[i..i + n].iter().enumerate().filter(|x| x.0 != 1) {
                for c in celdas(f) {
                    if let Some(k) = c.strip_prefix('`') { ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 4.0; for x in k.trim_end_matches('`').split(' ') { ficha(ui, "", x, false); } }); }
                    else if j == 0 { ui.label(RichText::new(c).weak()); } else { ui.label(c); }
                }
                ui.end_row();
            });
            i += n; continue;
        }
        else if let Some(t) = l.strip_prefix("- ") { ui.label(format!("•  {t}")); }
        else if !l.is_empty() { ui.label(l); }
        i += 1;
    }
    ui.add_space(20.0);
}
