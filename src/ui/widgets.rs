//! Aspecto común y pequeños controles.

use std::ops::RangeInclusive;

use egui::{Color32, RichText};

use crate::config::{MAX_INTERVAL_MS, MIN_INTERVAL_MS};
use crate::i18n::{Texts, parse_number, to_ms, to_seconds};

const LABEL_WIDTH: f32 = 78.0;

pub const GREEN: Color32 = Color32::from_rgb(0x1f, 0x8a, 0x4c);
pub const RED: Color32 = Color32::from_rgb(0xc4, 0x38, 0x38);

pub fn style(ctx: &egui::Context) {
    use_windows_font(ctx);
    ctx.all_styles_mut(|style| {
        for (kind, font) in style.text_styles.iter_mut() {
            font.size = match kind {
                egui::TextStyle::Heading => 19.0,
                egui::TextStyle::Small => 12.0,
                _ => 14.0,
            };
        }
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.interact_size.y = 26.0;
        // Los números se escriben; arrastrarlos sin querer cambiaría la velocidad.
        style.interaction.selectable_labels = false;
        let strong = if style.visuals.dark_mode {
            Color32::from_gray(225)
        } else {
            Color32::from_gray(35)
        };
        let widgets = &mut style.visuals.widgets;
        for w in [&mut widgets.noninteractive, &mut widgets.inactive] {
            w.fg_stroke.color = strong;
        }
    });
}

/// Usa la letra de Windows si está instalada. No se incluye en el .exe ni se distribuye.
fn use_windows_font(ctx: &egui::Context) {
    let Some(windows) = std::env::var_os("SystemRoot") else {
        return;
    };
    let path = std::path::Path::new(&windows).join("Fonts\\segoeui.ttf");
    let Ok(bytes) = std::fs::read(path) else {
        return;
    };
    ctx.add_font(egui::epaint::text::FontInsert::new(
        "segoe",
        egui::FontData::from_owned(bytes),
        vec![egui::epaint::text::InsertFontFamily {
            family: egui::FontFamily::Proportional,
            priority: egui::epaint::text::FontPriority::Highest,
        }],
    ));
}

/// Una fila con su nombre a la izquierda.
pub fn row(ui: &mut egui::Ui, label: &str, content: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        let size = egui::vec2(LABEL_WIDTH, ui.spacing().interact_size.y);
        let left = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(size, left, |ui| {
            ui.set_min_width(LABEL_WIDTH);
            ui.label(RichText::new(label).strong());
        });
        ui.horizontal_wrapped(content);
    });
}

pub fn choices<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, options: &[(T, &str)]) {
    for (option, text) in options {
        ui.radio_value(value, *option, *text);
    }
}

pub fn whole(ui: &mut egui::Ui, value: &mut u64, range: RangeInclusive<u64>) {
    ui.add(
        egui::DragValue::new(value)
            .range(range)
            .speed(0)
            .update_while_editing(false),
    );
}

pub fn decimal(
    ui: &mut egui::Ui,
    t: &Texts,
    value: &mut f64,
    range: RangeInclusive<f64>,
    decimals: usize,
) {
    ui.add(
        egui::DragValue::new(value)
            .range(range)
            .speed(0)
            .max_decimals(decimals)
            .update_while_editing(false)
            .custom_parser(parse_number)
            .custom_formatter(|v, _| t.short_decimal(v)),
    );
}

/// Muestra y pide en segundos un tiempo guardado en milisegundos.
pub fn interval(ui: &mut egui::Ui, t: &Texts, ms: &mut u64) {
    let range = to_seconds(MIN_INTERVAL_MS)..=to_seconds(MAX_INTERVAL_MS);
    let mut seconds = to_seconds(*ms);
    decimal(ui, t, &mut seconds, range, 3);
    *ms = to_ms(seconds);
}

pub fn warning(ui: &mut egui::Ui, text: &str) {
    let color = if ui.visuals().dark_mode {
        Color32::from_rgb(0xff, 0xb4, 0x6b)
    } else {
        Color32::from_rgb(0x9a, 0x4a, 0x00)
    };
    ui.label(RichText::new(text).color(color));
}
