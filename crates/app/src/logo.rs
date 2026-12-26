//! Logo : une invite `>_` où un roselet (l'hermine en pelage d'été) debout sert de curseur ;
//! sa queue à pointe noire fait le souligné.
//!
//! Un seul dessin, en formes simples sur une grille de 512, pour l'interface (`canvas`) et
//! pour les fichiers d'icône (`examples/icon.rs`). Il se lit par ses contrastes clair/foncé,
//! pas par ses teintes : il reste reconnaissable pour une personne daltonienne.

use iced::widget::canvas::{self, Canvas, LineCap, Path, Stroke};
use iced::{Color, Element, Point, Rectangle, Renderer, Size, Theme, mouse};

use crate::theme::LOGO;

/// Côté de la grille du dessin.
pub const GRID: f32 = 512.0;
/// Sous cette taille (pixels), le dessin simplifié : les détails y seraient des taches.
pub const SMALL_BELOW: f32 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// Rectangle arrondi : gauche, haut, droite, bas, rayon.
    Box(f32, f32, f32, f32, f32),
    /// Cercle : centre, rayon.
    Circle(f32, f32, f32),
    /// Trait à bouts ronds : départ, arrivée, épaisseur.
    Line(f32, f32, f32, f32, f32),
}

use Shape::{Box as Rect, Circle, Line};

/// Formes à peindre dans l'ordre, pour un dessin de `size` pixels.
pub fn layers(size: f32) -> &'static [(Shape, Color)] {
    if size < SMALL_BELOW { SMALL } else { FULL }
}

const FULL: &[(Shape, Color)] = &[
    (Rect(20.0, 20.0, 492.0, 492.0, 112.0), LOGO.edge),
    (Rect(28.0, 28.0, 484.0, 484.0, 104.0), LOGO.tile),
    // Invite.
    (Line(92.0, 172.0, 170.0, 250.0, 42.0), LOGO.dark),
    (Line(170.0, 250.0, 92.0, 328.0, 42.0), LOGO.dark),
    // Queue : pointe noire, puis le pelage par-dessus.
    (Line(360.0, 378.0, 420.0, 378.0, 40.0), LOGO.dark),
    (Rect(300.0, 358.0, 396.0, 398.0, 0.0), LOGO.fur),
    // Oreilles, corps, ventre.
    (Circle(228.0, 142.0, 23.0), LOGO.fur),
    (Circle(340.0, 142.0, 23.0), LOGO.fur),
    (Rect(214.0, 104.0, 354.0, 340.0, 70.0), LOGO.fur),
    (Rect(214.0, 250.0, 354.0, 398.0, 24.0), LOGO.fur),
    (Rect(244.0, 204.0, 324.0, 340.0, 40.0), LOGO.belly),
    (Rect(244.0, 290.0, 324.0, 398.0, 0.0), LOGO.belly),
    // Yeux, museau.
    (Circle(256.0, 166.0, 13.0), LOGO.dark),
    (Circle(312.0, 166.0, 13.0), LOGO.dark),
    (Line(280.0, 194.0, 288.0, 194.0, 20.0), LOGO.dark),
];

/// À 16 pixels, un pixel vaut 32 unités : tout est calé dessus.
const SMALL: &[(Shape, Color)] = &[
    (Rect(0.0, 0.0, 512.0, 512.0, 112.0), LOGO.tile),
    (Line(80.0, 144.0, 176.0, 240.0, 60.0), LOGO.dark),
    (Line(176.0, 240.0, 80.0, 336.0, 60.0), LOGO.dark),
    (Line(400.0, 384.0, 432.0, 384.0, 64.0), LOGO.dark),
    (Rect(224.0, 96.0, 384.0, 416.0, 64.0), LOGO.fur),
    (Rect(224.0, 288.0, 384.0, 416.0, 0.0), LOGO.fur),
    (Rect(288.0, 256.0, 352.0, 416.0, 0.0), LOGO.belly),
    (Rect(256.0, 160.0, 288.0, 192.0, 0.0), LOGO.dark),
    (Rect(320.0, 160.0, 352.0, 192.0, 0.0), LOGO.dark),
];

#[derive(Default)]
struct Logo {
    size: f32,
}

impl<M> canvas::Program<M> for Logo {
    type State = canvas::Cache;

    fn draw(
        &self,
        cache: &canvas::Cache,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        // Couleurs fixes : le dessin gardé ne dépend que de la taille (gérée par le cache).
        vec![cache.draw(renderer, bounds.size(), |frame| {
            let k = frame.width().min(frame.height()) / GRID;
            for &(shape, color) in layers(self.size) {
                match shape {
                    Rect(left, top, right, bottom, radius) => frame.fill(
                        &Path::rounded_rectangle(
                            Point::new(left * k, top * k),
                            Size::new((right - left) * k, (bottom - top) * k),
                            (radius * k).into(),
                        ),
                        color,
                    ),
                    Circle(x, y, radius) => {
                        frame.fill(&Path::circle(Point::new(x * k, y * k), radius * k), color);
                    }
                    Line(x0, y0, x1, y1, width) => frame.stroke(
                        &Path::line(Point::new(x0 * k, y0 * k), Point::new(x1 * k, y1 * k)),
                        Stroke {
                            line_cap: LineCap::Round,
                            ..Stroke::default().with_color(color).with_width(width * k)
                        },
                    ),
                }
            }
        })]
    }
}

/// Logo carré de `size` pixels logiques.
pub fn mark<'a, M: 'a>(size: f32) -> Element<'a, M> {
    Canvas::new(Logo { size }).width(size).height(size).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Luminance relative (WCAG).
    fn luminance(c: Color) -> f32 {
        let linear = |v: f32| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
    }

    fn contrast(a: Color, b: Color) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn the_logo_reads_without_its_hues() {
        // Formes voisines : contraste de 3 au moins, sans compter sur la teinte.
        assert!(contrast(LOGO.dark, LOGO.tile) >= 3.0);
        assert!(contrast(LOGO.dark, LOGO.fur) >= 3.0);
        assert!(contrast(LOGO.fur, LOGO.tile) >= 3.0, "pelage sur fond");
        assert!(contrast(LOGO.fur, LOGO.belly) >= 3.0, "ventre sur pelage");
    }

    #[test]
    fn every_shape_stays_in_the_grid() {
        for (shape, _) in FULL.iter().chain(SMALL) {
            let (left, top, right, bottom) = match *shape {
                Rect(l, t, r, b, _) => (l, t, r, b),
                Circle(x, y, r) => (x - r, y - r, x + r, y + r),
                Line(x0, y0, x1, y1, w) => {
                    let h = w / 2.0;
                    (
                        x0.min(x1) - h,
                        y0.min(y1) - h,
                        x0.max(x1) + h,
                        y0.max(y1) + h,
                    )
                }
            };
            assert!(
                left >= 0.0 && top >= 0.0 && right <= GRID && bottom <= GRID,
                "{shape:?}"
            );
        }
    }
}
