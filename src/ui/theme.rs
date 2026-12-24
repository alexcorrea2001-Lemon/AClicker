//! Colores y letra. Los colores salen del logotipo: azul marino, cian, azul y blanco hielo.

use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke};

pub const NAVY: Color32 = Color32::from_rgb(0x11, 0x18, 0x21);
pub const CYAN: Color32 = Color32::from_rgb(0x00, 0xE5, 0xFF);
pub const BLUE: Color32 = Color32::from_rgb(0x0A, 0x66, 0xFF);
pub const ICE: Color32 = Color32::from_rgb(0xE9, 0xFB, 0xFF);
/// Texto secundario sobre el azul marino del panel izquierdo.
pub const ON_NAVY_MUTED: Color32 = Color32::from_rgb(0x93, 0xA7, 0xBD);

/// Colores del panel derecho, que sí cambian con el tema.
#[derive(Clone, Copy)]
pub struct Palette {
    pub background: Color32,
    /// Fondo de cada grupo de opciones.
    pub card: Color32,
    /// Opción elegida dentro de una barra.
    pub chosen: Color32,
    pub on_chosen: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub track: Color32,
    pub button: Color32,
    pub hover: Color32,
    pub field: Color32,
    pub border: Color32,
    pub warning: Color32,
}

const LIGHT: Palette = Palette {
    background: Color32::from_rgb(0xEA, 0xF0, 0xF6),
    card: Color32::WHITE,
    chosen: Color32::WHITE,
    on_chosen: Color32::from_rgb(0x00, 0x52, 0xDB),
    text: NAVY,
    muted: Color32::from_rgb(0x56, 0x66, 0x78),
    track: Color32::from_rgb(0xE4, 0xEB, 0xF3),
    button: Color32::from_rgb(0xD5, 0xE0, 0xEB),
    hover: Color32::from_rgb(0xC6, 0xD4, 0xE2),
    field: Color32::from_rgb(0xF6, 0xF9, 0xFC),
    border: Color32::from_rgb(0xB4, 0xC2, 0xD1),
    warning: Color32::from_rgb(0xA3, 0x3A, 0x00),
};

const DARK: Palette = Palette {
    background: Color32::from_rgb(0x19, 0x22, 0x2E),
    card: Color32::from_rgb(0x22, 0x2D, 0x3C),
    chosen: Color32::from_rgb(0x2C, 0x4F, 0x86),
    on_chosen: Color32::WHITE,
    text: Color32::from_rgb(0xEE, 0xF4, 0xFA),
    muted: Color32::from_rgb(0x9D, 0xAF, 0xC3),
    track: Color32::from_rgb(0x17, 0x20, 0x2B),
    button: Color32::from_rgb(0x33, 0x43, 0x58),
    hover: Color32::from_rgb(0x3D, 0x50, 0x68),
    field: Color32::from_rgb(0x17, 0x20, 0x2B),
    border: Color32::from_rgb(0x46, 0x59, 0x70),
    warning: Color32::from_rgb(0xFF, 0xB8, 0x70),
};

pub fn palette(ui: &egui::Ui) -> Palette {
    if ui.visuals().dark_mode { DARK } else { LIGHT }
}

pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("strong".into()))
}

pub fn apply(ctx: &egui::Context) {
    use_windows_fonts(ctx);
    for (theme, p) in [(egui::Theme::Light, LIGHT), (egui::Theme::Dark, DARK)] {
        ctx.style_mut_of(theme, |style| {
            for (kind, font) in style.text_styles.iter_mut() {
                font.size = match kind {
                    egui::TextStyle::Small => 12.0,
                    _ => 14.0,
                };
            }
            style.spacing.item_spacing = egui::vec2(8.0, 6.0);
            style.spacing.button_padding = egui::vec2(12.0, 5.0);
            style.spacing.interact_size.y = 28.0;
            style.spacing.icon_width = 18.0;
            style.interaction.selectable_labels = false;

            let v = &mut style.visuals;
            // Los controles bloqueados siguen siendo legibles durante la ejecución.
            v.disabled_alpha = 0.7;
            v.panel_fill = p.background;
            v.window_fill = p.background;
            v.extreme_bg_color = p.field;
            v.text_edit_bg_color = Some(p.field);
            v.selection.bg_fill = BLUE.gamma_multiply(0.35);
            v.selection.stroke = Stroke::new(1.0_f32, p.text);
            v.interact_cursor = Some(egui::CursorIcon::PointingHand);
            let w = &mut v.widgets;
            w.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
            for (state, fill, border) in [
                (&mut w.inactive, p.button, p.button),
                (&mut w.hovered, p.hover, p.hover),
                (&mut w.active, p.hover, BLUE),
                (&mut w.open, p.hover, p.hover),
            ] {
                state.bg_fill = fill;
                state.weak_bg_fill = fill;
                state.bg_stroke = Stroke::new(1.0_f32, border);
                state.fg_stroke = Stroke::new(1.5_f32, p.text);
                state.corner_radius = CornerRadius::same(7);
                state.expansion = 0.0;
            }
        });
    }
}

/// Usa la letra de Windows si está instalada. No se incluye en el .exe ni se distribuye.
fn use_windows_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    let folder = std::env::var_os("SystemRoot").map(|w| std::path::Path::new(&w).join("Fonts"));
    let mut load = |file: &str| -> Vec<String> {
        let bytes = folder
            .as_ref()
            .and_then(|f| std::fs::read(f.join(file)).ok());
        let mut family = fallback.clone();
        if let Some(bytes) = bytes {
            let data = egui::FontData::from_owned(bytes);
            fonts.font_data.insert(file.to_owned(), data.into());
            family.insert(0, file.to_owned());
        }
        family
    };
    let (regular, strong) = (load("segoeui.ttf"), load("seguisb.ttf"));
    fonts.families.insert(FontFamily::Proportional, regular);
    fonts
        .families
        .insert(FontFamily::Name("strong".into()), strong);
    ctx.set_fonts(fonts);
}
