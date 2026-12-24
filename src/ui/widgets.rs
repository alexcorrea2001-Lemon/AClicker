//! Controles propios de la ventana.

use std::ops::RangeInclusive;

use egui::{Align2, Color32, CornerRadius, RichText, Sense, Stroke, StrokeKind, WidgetInfo};

use super::theme::{self, BLUE, palette};
use crate::config::{MAX_INTERVAL_MS, MIN_INTERVAL_MS};
use crate::i18n::{Texts, parse_number, to_ms, to_seconds};

const LABEL_WIDTH: f32 = 86.0;
const SEGMENT_HEIGHT: f32 = 32.0;

/// Una opción de la configuración, con su nombre a la izquierda.
pub fn row(ui: &mut egui::Ui, label: &str, content: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let size = egui::vec2(LABEL_WIDTH, SEGMENT_HEIGHT);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let color = palette(ui).text;
        ui.painter().text(
            rect.left_center(),
            Align2::LEFT_CENTER,
            label,
            theme::strong(14.0),
            color,
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            content(ui);
        });
    });
}

/// La línea bajo una opción: sus valores o una explicación. Siempre mide lo mismo.
pub fn detail(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(ui.spacing().interact_size.y);
        content(ui);
    });
}

pub fn hint(ui: &mut egui::Ui, text: impl Into<String>) {
    let color = palette(ui).muted;
    ui.label(RichText::new(text).color(color));
}

/// Opciones excluyentes en una sola barra del ancho disponible.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut T,
    options: &[(T, &str)],
) {
    let p = palette(ui);
    let size = egui::vec2(ui.available_width(), SEGMENT_HEIGHT);
    let (bar, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter()
        .rect_filled(bar, CornerRadius::same(9), p.track);
    let width = bar.width() / options.len() as f32;
    for (i, (option, text)) in options.iter().enumerate() {
        let left = bar.left() + width * i as f32;
        let area =
            egui::Rect::from_min_size(egui::pos2(left, bar.top()), egui::vec2(width, bar.height()));
        let response = ui.interact(area, ui.id().with((name, i)), Sense::click());
        if response.clicked() {
            *value = *option;
        }
        let selected = *value == *option;
        let enabled = ui.is_enabled();
        response.widget_info(|| {
            WidgetInfo::selected(egui::WidgetType::RadioButton, enabled, selected, *text)
        });
        let pill = area.shrink(3.0);
        let radius = CornerRadius::same(7);
        let (font, color) = if selected {
            ui.painter().rect_filled(pill, radius, BLUE);
            (theme::strong(14.0), Color32::WHITE)
        } else {
            if response.hovered() {
                ui.painter().rect_filled(pill, radius, p.hover);
            }
            (theme::regular(14.0), p.text)
        };
        if response.has_focus() {
            let line = Stroke::new(2.0_f32, p.text);
            ui.painter()
                .rect_stroke(area.shrink(1.0), radius, line, StrokeKind::Inside);
        }
        ui.painter()
            .text(area.center(), Align2::CENTER_CENTER, *text, font, color);
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
}

/// Interruptor de encendido y apagado. Devuelve verdadero si ha cambiado.
pub fn switch(ui: &mut egui::Ui, on: &mut bool, name: &str) -> bool {
    let p = palette(ui);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(40.0, 22.0), Sense::click());
    if response.clicked() {
        *on = !*on;
    }
    let (enabled, value) = (ui.is_enabled(), *on);
    response.widget_info(|| WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, value, name));
    let radius = CornerRadius::same(11);
    let (fill, x) = if *on {
        (BLUE, rect.right() - 11.0)
    } else {
        (p.border, rect.left() + 11.0)
    };
    ui.painter().rect_filled(rect, radius, fill);
    let knob = egui::pos2(x, rect.center().y);
    ui.painter().circle_filled(knob, 8.0, Color32::WHITE);
    if response.has_focus() {
        let line = Stroke::new(2.0_f32, p.text);
        ui.painter()
            .rect_stroke(rect.expand(2.0), radius, line, StrokeKind::Outside);
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn number_field(ui: &mut egui::Ui, width: f32, field: egui::DragValue<'_>) {
    let p = palette(ui);
    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        for (state, border) in [
            (&mut widgets.inactive, p.border),
            (&mut widgets.hovered, BLUE),
            (&mut widgets.active, BLUE),
        ] {
            state.weak_bg_fill = p.field;
            state.bg_fill = p.field;
            state.bg_stroke = Stroke::new(1.0_f32, border);
        }
        let height = ui.spacing().interact_size.y;
        ui.add_sized([width, height], field.speed(0).update_while_editing(false))
            .on_hover_cursor(egui::CursorIcon::Text);
    });
}

pub fn whole(ui: &mut egui::Ui, width: f32, value: &mut u64, range: RangeInclusive<u64>) {
    number_field(ui, width, egui::DragValue::new(value).range(range));
}

pub fn decimal(
    ui: &mut egui::Ui,
    t: &Texts,
    value: &mut f64,
    range: RangeInclusive<f64>,
    decimals: usize,
) {
    let field = egui::DragValue::new(value)
        .range(range)
        .max_decimals(decimals)
        .custom_parser(parse_number)
        .custom_formatter(|v, _| t.short_decimal(v));
    number_field(ui, 68.0, field);
}

/// Muestra y pide en segundos un tiempo guardado en milisegundos.
pub fn interval(ui: &mut egui::Ui, t: &Texts, ms: &mut u64) {
    let range = to_seconds(MIN_INTERVAL_MS)..=to_seconds(MAX_INTERVAL_MS);
    let mut seconds = to_seconds(*ms);
    decimal(ui, t, &mut seconds, range, 3);
    *ms = to_ms(seconds);
}

pub fn warning(ui: &mut egui::Ui, text: &str) {
    let color = palette(ui).warning;
    ui.label(RichText::new(text).color(color));
}

/// Aviso en el espacio que queda a la izquierda de los botones inferiores, a su misma altura.
pub fn note(ui: &mut egui::Ui, text: &str) {
    let color = palette(ui).warning;
    note_in(ui, text, color);
}

pub fn note_in(ui: &mut egui::Ui, text: &str, color: Color32) {
    let space = ui.available_rect_before_wrap();
    let width = space.width() - 8.0;
    let galley = ui
        .painter()
        .layout(text.to_owned(), theme::regular(13.0), color, width);
    let top = space.center().y - galley.size().y / 2.0;
    ui.painter()
        .galley(egui::pos2(space.left(), top), galley, color);
}

/// Dibuja una tecla. Devuelve lo que ocupa.
pub fn keycap(
    painter: &egui::Painter,
    left_center: egui::Pos2,
    key: &str,
    text: Color32,
    border: Color32,
) -> egui::Rect {
    let galley = painter.layout_no_wrap(key.to_owned(), theme::strong(12.0), text);
    let size = egui::vec2((galley.size().x + 14.0).max(26.0), 22.0);
    let rect = egui::Rect::from_min_size(left_center - egui::vec2(0.0, size.y / 2.0), size);
    let radius = CornerRadius::same(5);
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );
    // La base más gruesa es lo que hace que parezca una tecla.
    let base = [
        rect.left_bottom() + egui::vec2(4.0, -1.0),
        rect.right_bottom() + egui::vec2(-4.0, -1.0),
    ];
    painter.line_segment(base, Stroke::new(2.0_f32, border));
    painter.galley(rect.center() - galley.size() / 2.0, galley, text);
    rect
}
