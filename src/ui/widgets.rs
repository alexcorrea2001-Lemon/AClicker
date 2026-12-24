//! Controles propios de la ventana.

use std::ops::RangeInclusive;

use egui::{Align2, Color32, CornerRadius, RichText, Sense, Stroke, StrokeKind, WidgetInfo};

use super::theme::{self, BLUE, palette};
use crate::config::{MAX_INTERVAL_MS, MIN_INTERVAL_MS};
use crate::i18n::{Texts, parse_number, to_ms, to_seconds};

const TITLE_WIDTH: f32 = 102.0;
const SEGMENT_HEIGHT: f32 = 32.0;
const SLIDE_SECONDS: f32 = 0.14;

/// Un grupo de opciones relacionadas.
pub fn card(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(palette(ui).card)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(14, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui);
        });
}

/// Una línea con texto a la izquierda y sus controles en la columna de la derecha.
fn line(
    ui: &mut egui::Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    content: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        let size = egui::vec2(TITLE_WIDTH, SEGMENT_HEIGHT);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter()
            .text(rect.left_center(), Align2::LEFT_CENTER, text, font, color);
        ui.spacing_mut().item_spacing.x = 8.0;
        content(ui);
    });
}

/// Nombre de una opción y su control.
pub fn setting(ui: &mut egui::Ui, title: &str, content: impl FnOnce(&mut egui::Ui)) {
    let color = palette(ui).text;
    line(ui, title, theme::strong(14.0), color, content);
}

/// Los valores de la opción de encima, con un comentario bajo su nombre.
pub fn detail(ui: &mut egui::Ui, comment: &str, content: impl FnOnce(&mut egui::Ui)) {
    let color = palette(ui).muted;
    line(ui, comment, theme::regular(13.0), color, content);
}

/// Texto que ocupa la línea y un control pegado a la derecha.
pub fn spread(
    ui: &mut egui::Ui,
    text: impl Into<egui::WidgetText>,
    control: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        ui.set_min_height(ui.spacing().interact_size.y);
        ui.label(text);
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.with_layout(layout, control);
    });
}

pub fn hint(ui: &mut egui::Ui, text: impl Into<String>) {
    let color = palette(ui).muted;
    ui.label(RichText::new(text).color(color));
}

/// Pestañas de la parte superior.
pub fn tabs<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, options: &[(T, &str)]) {
    let p = palette(ui);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 22.0;
        let mut target = None;
        for (i, (option, text)) in options.iter().enumerate() {
            let selected = *value == *option;
            let color = if selected { p.text } else { p.muted };
            let galley =
                ui.painter()
                    .layout_no_wrap((*text).to_owned(), theme::strong(16.0), color);
            let size = egui::vec2(galley.size().x, 32.0);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let id = ui.id().with(("pestaña", i));
            let response = ui.interact(rect.expand2(egui::vec2(8.0, 0.0)), id, Sense::click());
            response.widget_info(|| {
                WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, *text)
            });
            if response.clicked() {
                *value = *option;
            }
            let ink = if response.hovered() { p.text } else { color };
            let at = rect.left_center() - egui::vec2(0.0, galley.size().y / 2.0 + 2.0);
            ui.painter()
                .galley_with_override_text_color(at, galley, ink);
            if response.has_focus() {
                let line = Stroke::new(2.0_f32, p.text);
                let around = rect.expand2(egui::vec2(6.0, 0.0));
                ui.painter()
                    .rect_stroke(around, CornerRadius::same(6), line, StrokeKind::Inside);
            }
            if selected {
                target = Some(rect);
            }
            response.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        if let Some(rect) = target {
            let slide = |name: &str, x: f32| {
                let id = ui.id().with(name);
                ui.ctx().animate_value_with_time(id, x, SLIDE_SECONDS)
            };
            let bar = egui::Rect::from_x_y_ranges(
                slide("izquierda", rect.left())..=slide("derecha", rect.right()),
                rect.bottom() - 3.0..=rect.bottom(),
            );
            ui.painter().rect_filled(bar, CornerRadius::same(2), BLUE);
        }
    });
}

/// Opciones excluyentes en una sola barra del ancho disponible.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut T,
    options: &[(T, &str)],
) {
    segmented_with(ui, name, value, options, 0.0, |_, _, _, _| {});
}

/// Como [`segmented`], con un dibujo de ancho `icon` delante de cada texto. `draw` recibe su centro, el
/// número de opción y el color del texto.
pub fn segmented_with<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut T,
    options: &[(T, &str)],
    icon: f32,
    draw: impl Fn(&egui::Painter, egui::Pos2, usize, Color32),
) {
    let p = palette(ui);
    let size = egui::vec2(ui.available_width(), SEGMENT_HEIGHT);
    let (bar, _) = ui.allocate_exact_size(size, Sense::hover());
    let radius = CornerRadius::same(6);
    ui.painter()
        .rect_filled(bar, CornerRadius::same(8), p.track);
    let width = bar.width() / options.len() as f32;
    let area = |i: f32| {
        let corner = bar.min + egui::vec2(width * i, 0.0);
        egui::Rect::from_min_size(corner, egui::vec2(width, bar.height()))
    };

    let id = ui.id().with(name);
    let responses: Vec<_> = (0..options.len())
        .map(|i| ui.interact(area(i as f32), id.with(i), Sense::click()))
        .collect();
    if let Some(i) = responses.iter().position(|r| r.clicked()) {
        *value = options[i].0;
    }
    let chosen = options.iter().position(|(option, _)| option == value);
    if let Some(i) = chosen {
        let at = ui
            .ctx()
            .animate_value_with_time(id, i as f32, SLIDE_SECONDS);
        ui.painter()
            .rect_filled(area(at).shrink(3.0), radius, p.chosen);
    }

    for (i, ((_, text), response)) in options.iter().zip(responses).enumerate() {
        let selected = chosen == Some(i);
        let enabled = ui.is_enabled();
        response.widget_info(|| {
            WidgetInfo::selected(egui::WidgetType::RadioButton, enabled, selected, *text)
        });
        let area = area(i as f32);
        if response.hovered() && !selected {
            ui.painter().rect_filled(area.shrink(3.0), radius, p.hover);
        }
        if response.has_focus() {
            let line = Stroke::new(2.0_f32, p.text);
            ui.painter()
                .rect_stroke(area.shrink(1.0), radius, line, StrokeKind::Inside);
        }
        let (font, color) = if selected {
            (theme::strong(14.0), p.on_chosen)
        } else {
            (theme::regular(14.0), p.text)
        };
        let galley = ui.painter().layout_no_wrap((*text).to_owned(), font, color);
        let gap = if icon > 0.0 { 6.0 } else { 0.0 };
        let left = area.center().x - (icon + gap + galley.size().x) / 2.0;
        let middle = area.center().y;
        draw(
            ui.painter(),
            egui::pos2(left + icon / 2.0, middle),
            i,
            color,
        );
        let at = egui::pos2(left + icon + gap, middle - galley.size().y / 2.0);
        ui.painter().galley(at, galley, color);
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
}

#[derive(Clone, Copy)]
pub enum Glyph {
    Close,
    Expand,
}

/// Botón pequeño con un dibujo, para el modo bolsillo.
pub fn glyph_button(ui: &mut egui::Ui, center: egui::Pos2, glyph: Glyph, name: &str) -> bool {
    let rect = egui::Rect::from_center_size(center, egui::Vec2::splat(24.0));
    let response = ui.interact(rect, ui.id().with(name), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let lit = response.hovered() || response.has_focus();
    let color = if lit {
        theme::ICE
    } else {
        theme::ON_NAVY_MUTED
    };
    if lit {
        let fill = theme::ON_NAVY_MUTED.gamma_multiply(0.25);
        ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    }
    let line = Stroke::new(1.5_f32, color);
    let at = |x: f32, y: f32| center + egui::vec2(x, y);
    let strokes: &[&[egui::Pos2]] = match glyph {
        Glyph::Close => &[
            &[at(-4.0, -4.0), at(4.0, 4.0)],
            &[at(4.0, -4.0), at(-4.0, 4.0)],
        ],
        Glyph::Expand => &[
            &[at(0.5, -5.0), at(5.0, -5.0), at(5.0, -0.5)],
            &[at(-0.5, 5.0), at(-5.0, 5.0), at(-5.0, 0.5)],
            &[at(5.0, -5.0), at(1.0, -1.0)],
            &[at(-5.0, 5.0), at(-1.0, 1.0)],
        ],
    };
    for points in strokes {
        ui.painter().add(egui::Shape::line(points.to_vec(), line));
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// Un ratón con el botón indicado relleno: 0 izquierdo, 1 derecho, 2 central.
pub fn mouse_icon(painter: &egui::Painter, center: egui::Pos2, button: usize, color: Color32) {
    let body = egui::Rect::from_center_size(center, egui::vec2(12.0, 18.0));
    let radius = CornerRadius::same(6);
    let line = Stroke::new(1.3_f32, color);
    let split = body.top() + 8.0;
    if button < 2 {
        let (from, to) = if button == 0 {
            (body.left(), center.x)
        } else {
            (center.x, body.right())
        };
        let half = egui::Rect::from_x_y_ranges(from..=to, body.top()..=split);
        painter
            .with_clip_rect(half.intersect(painter.clip_rect()))
            .rect_filled(body, radius, color);
    }
    painter.rect_stroke(body, radius, line, StrokeKind::Middle);
    if button == 2 {
        let wheel = egui::Rect::from_center_size(
            egui::pos2(center.x, body.top() + 5.5),
            egui::vec2(4.0, 7.0),
        );
        painter.rect_filled(wheel, CornerRadius::same(2), color);
    } else {
        painter.line_segment(
            [
                egui::pos2(body.left(), split),
                egui::pos2(body.right(), split),
            ],
            line,
        );
        painter.line_segment(
            [
                egui::pos2(center.x, body.top()),
                egui::pos2(center.x, split),
            ],
            line,
        );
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
