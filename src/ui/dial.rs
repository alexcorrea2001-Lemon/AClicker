//! Los anillos del logotipo, convertidos en el botón de iniciar y detener.

use egui::{Align2, Color32, Pos2, Sense, Shape, Stroke};

use super::theme::{self, BLUE, CYAN, ICE, NAVY};

pub const SIZE: f32 = 184.0;
const OUTER: f32 = 88.0;
const MIDDLE: f32 = 73.0;
const BUTTON: f32 = 58.0;
const LINE: f32 = 5.0;

/// Tramos del anillo exterior, en grados desde la derecha y en el sentido del reloj.
const OUTER_ARCS: [(f32, f32, Color32); 5] = [
    (173.0, 270.0, CYAN),
    (291.0, 304.0, CYAN),
    (322.0, 360.0, BLUE),
    (90.0, 129.0, BLUE),
    (145.0, 157.0, CYAN),
];
const TRACK: Color32 = Color32::from_rgb(0x22, 0x33, 0x4B);

pub struct Dial<'a> {
    pub text: &'a str,
    pub key: Option<&'a str>,
    pub running: bool,
    pub enabled: bool,
    /// Giro del anillo exterior, en grados.
    pub turn: f32,
    /// Parte completada, de 0 a 1, si la repetición tiene final.
    pub progress: Option<f32>,
}

impl Dial<'_> {
    /// Devuelve verdadero si se ha pulsado.
    pub fn show(&self, ui: &mut egui::Ui, center: Pos2) -> bool {
        let area = egui::Rect::from_center_size(center, egui::Vec2::splat(BUTTON * 2.0));
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = ui.interact(area, ui.id().with("dial"), sense);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, self.enabled, self.text)
        });
        let painter = ui.painter();

        for (from, to, color) in OUTER_ARCS {
            arc(
                painter,
                center,
                OUTER,
                from + self.turn,
                to + self.turn,
                color,
            );
        }
        match self.progress {
            Some(done) => {
                arc(painter, center, MIDDLE, 0.0, 360.0, TRACK);
                if done > 0.0 {
                    let end = -90.0 + 360.0 * done.min(1.0);
                    arc(painter, center, MIDDLE, -90.0, end, CYAN);
                }
            }
            None => {
                arc(painter, center, MIDDLE, 88.0, 194.0, BLUE);
                arc(painter, center, MIDDLE, 226.0, 370.0, BLUE);
                arrow(painter, center);
            }
        }

        let hovered = self.enabled && response.hovered();
        let (fill, ink) = match (self.running, self.enabled) {
            (true, _) if hovered => (Color32::WHITE, NAVY),
            (true, _) => (ICE, NAVY),
            (false, true) if hovered => (Color32::from_rgb(0x2E, 0x7D, 0xFF), Color32::WHITE),
            (false, true) => (BLUE, Color32::WHITE),
            (false, false) => (TRACK, theme::ON_NAVY_MUTED),
        };
        painter.circle_filled(center, BUTTON, fill);
        if response.has_focus() {
            painter.circle_stroke(center, BUTTON - 4.0, Stroke::new(2.0_f32, ink));
        }
        let lift = if self.key.is_some() { 10.0 } else { 0.0 };
        painter.text(
            center - egui::vec2(0.0, lift),
            Align2::CENTER_CENTER,
            self.text,
            theme::strong(20.0),
            ink,
        );
        if let Some(key) = self.key {
            painter.text(
                center + egui::vec2(0.0, 16.0),
                Align2::CENTER_CENTER,
                key,
                theme::strong(14.0),
                ink.gamma_multiply(0.75),
            );
        }
        let distance = response
            .interact_pointer_pos()
            .map_or(0.0, |p| p.distance(center));
        if self.enabled {
            response
                .clone()
                .on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        // Fuera del círculo pero dentro del cuadrado que lo rodea no cuenta.
        response.clicked() && distance <= BUTTON
    }
}

fn point(center: Pos2, radius: f32, degrees: f32) -> Pos2 {
    let a = degrees.to_radians();
    center + radius * egui::vec2(a.cos(), a.sin())
}

fn arc(painter: &egui::Painter, center: Pos2, radius: f32, from: f32, to: f32, color: Color32) {
    let steps = ((to - from) / 4.0).ceil().max(2.0) as usize;
    let points: Vec<_> = (0..=steps)
        .map(|i| point(center, radius, from + (to - from) * i as f32 / steps as f32))
        .collect();
    // Extremos redondeados, como en el logotipo.
    for end in [points[0], points[steps]] {
        painter.circle_filled(end, LINE / 2.0, color);
    }
    painter.add(Shape::line(points, Stroke::new(LINE, color)));
}

fn arrow(painter: &egui::Painter, center: Pos2) {
    let tip = point(center, MIDDLE + 1.0, 207.0);
    let base = [
        point(center, MIDDLE - 8.0, 226.0),
        point(center, MIDDLE + 8.0, 226.0),
    ];
    painter.add(Shape::convex_polygon(
        vec![tip, base[1], base[0]],
        BLUE,
        Stroke::NONE,
    ));
}
