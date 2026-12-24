//! Los anillos del logotipo, convertidos en el botón de iniciar y detener.

use egui::{Align2, Color32, Pos2, Sense, Shape, Stroke};

use super::theme::{self, BLUE, CYAN, ICE, NAVY};

pub const SIZE: f32 = 192.0;
const OUTER: f32 = 92.0;
const MIDDLE: f32 = 77.0;
const BUTTON: f32 = 61.0;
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
const BLUE_HOVER: Color32 = Color32::from_rgb(0x2E, 0x7D, 0xFF);

pub struct Dial<'a> {
    pub text: &'a str,
    pub key: Option<&'a str>,
    pub enabled: bool,
    /// 0 detenido, 1 en marcha; los valores intermedios son la transición.
    pub active: f32,
    /// Giro de los anillos, en grados. El interior gira en sentido contrario.
    pub turn: f32,
    /// Parte completada, de 0 a 1. Sin ella, el anillo interior es el del logotipo.
    pub progress: Option<f32>,
    /// Avance de la onda del último clic, de 0 a 1.
    pub pulse: Option<f32>,
    /// 1 es el tamaño de la ventana completa.
    pub scale: f32,
}

impl Dial<'_> {
    /// Devuelve verdadero si se ha pulsado.
    pub fn show(&self, ui: &mut egui::Ui, center: Pos2) -> bool {
        let k = self.scale;
        let (outer, middle, disc) = (OUTER * k, MIDDLE * k, BUTTON * k);
        let area = egui::Rect::from_center_size(center, egui::Vec2::splat(disc * 2.0));
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = ui.interact(area, ui.id().with("dial"), sense);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, self.enabled, self.text)
        });
        let hover = ui.ctx().animate_bool_with_time(
            response.id.with("encima"),
            self.enabled && response.hovered(),
            0.12,
        );
        let painter = ui.painter();
        let arc = |radius, from, to, color| arc(painter, center, radius, LINE * k, from, to, color);

        for (from, to, color) in OUTER_ARCS {
            let (from, to) = (from + self.turn, to + self.turn);
            arc(outer, from, to, color);
        }
        match self.progress {
            Some(done) => {
                arc(middle, 0.0, 360.0, TRACK);
                if done > 0.0 {
                    let end = -90.0 + 360.0 * done.min(1.0);
                    arc(middle, -90.0, end, CYAN);
                }
            }
            None => {
                let back = -self.turn;
                arc(middle, 88.0 + back, 194.0 + back, BLUE);
                arc(middle, 226.0 + back, 370.0 + back, BLUE);
                arrow(painter, center, k, back);
            }
        }

        // La onda sale del botón y se desvanece antes de llegar al anillo exterior.
        let mut radius = disc;
        if let Some(p) = self.pulse {
            let ease = 1.0 - (1.0 - p).powi(3);
            let wave = Stroke::new(3.0 * (1.0 - p), CYAN.gamma_multiply(1.0 - p));
            painter.circle_stroke(center, disc + (outer - disc) * ease, wave);
            radius += 3.0 * (1.0 - ease);
        }
        let idle = if self.enabled || self.active > 0.0 {
            BLUE.lerp_to_gamma(BLUE_HOVER, hover)
        } else {
            TRACK
        };
        let running = ICE.lerp_to_gamma(Color32::WHITE, hover);
        let idle_ink = if self.enabled || self.active > 0.0 {
            Color32::WHITE
        } else {
            theme::ON_NAVY_MUTED
        };
        let ink = idle_ink.lerp_to_gamma(NAVY, self.active);
        painter.circle_filled(center, radius, idle.lerp_to_gamma(running, self.active));
        if response.has_focus() {
            painter.circle_stroke(center, disc - 4.0, Stroke::new(2.0_f32, ink));
        }
        let lift = if self.key.is_some() { 10.0 * k } else { 0.0 };
        painter.text(
            center - egui::vec2(0.0, lift),
            Align2::CENTER_CENTER,
            self.text,
            theme::strong(21.0 * k),
            ink,
        );
        if let Some(key) = self.key {
            painter.text(
                center + egui::vec2(0.0, 16.0 * k),
                Align2::CENTER_CENTER,
                key,
                theme::strong((14.0 * k).max(12.0)),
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
        response.clicked() && distance <= disc
    }
}

fn point(center: Pos2, radius: f32, degrees: f32) -> Pos2 {
    let a = degrees.to_radians();
    center + radius * egui::vec2(a.cos(), a.sin())
}

fn arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    width: f32,
    from: f32,
    to: f32,
    color: Color32,
) {
    let steps = ((to - from) / 4.0).ceil().max(2.0) as usize;
    let points: Vec<_> = (0..=steps)
        .map(|i| point(center, radius, from + (to - from) * i as f32 / steps as f32))
        .collect();
    // Extremos redondeados, como en el logotipo.
    for end in [points[0], points[steps]] {
        painter.circle_filled(end, width / 2.0, color);
    }
    painter.add(Shape::line(points, Stroke::new(width, color)));
}

fn arrow(painter: &egui::Painter, center: Pos2, k: f32, turn: f32) {
    let tip = point(center, (MIDDLE + 1.0) * k, 207.0 + turn);
    let base = [
        point(center, (MIDDLE - 8.0) * k, 226.0 + turn),
        point(center, (MIDDLE + 8.0) * k, 226.0 + turn),
    ];
    painter.add(Shape::convex_polygon(
        vec![tip, base[1], base[0]],
        BLUE,
        Stroke::NONE,
    ));
}
