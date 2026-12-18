//! Du geste manuscrit au contour de plume, en coordonnées SVG (y vers le bas).
//! Le dessin emprunte sa source intacte. Seule sa projection géométrique est fusionnée.

pub mod ductus;
pub mod font;
pub mod initial;
mod inkml;
pub mod ornament;
pub mod pdf;
mod physics;
pub mod regularize;
pub mod scene;
mod smooth;
mod sweep;
pub use physics::{Effects, Flow, Tines};
#[cfg(target_arch = "wasm32")]
mod wasm;

use cursive::PenPoint;
pub use inkcommons_cursive as cursive;
use kurbo::{BezPath, Point, Shape};

/// Dimensions en unités du geste. L’angle du bec se mesure depuis l’horizontale
/// vers le haut, indépendamment de la direction d’écriture.
#[derive(Clone, Copy, Debug)]
pub enum Pen {
    /// Empreinte rectangulaire constante. Une épaisseur nulle donne un segment idéal.
    Broad {
        width: f64,
        thickness: f64,
        angle_deg: f64,
    },
    /// Disque dont le diamètre varie linéairement entre les deux pressions extrêmes.
    Pointed { min_width: f64, max_width: f64 },
    /// Disque modulé par la pression. Chaque effilement occupe une fraction du trait.
    Brush { width: f64, taper: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture<'a> {
    Cursive(&'a [PenPoint]),
    Inkml(&'a str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidPen,
    InvalidSample,
    InvalidInkml,
    InvalidMaster,
    InvalidRegularization,
    InvalidSelection,
    OutOfRange,
    NoArea,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidPen => "Paramètres de plume invalides",
            Self::InvalidSample => "Échantillon non fini ou pression hors de [0, 1]",
            Self::InvalidInkml => "InkML invalide ou format de trace non pris en charge",
            Self::InvalidMaster => "Identifiant du maître invalide",
            Self::InvalidRegularization => "Rayon ou tolérance de régularisation invalide",
            Self::InvalidSelection => "Sélection des traces d’ornement invalide",
            Self::OutOfRange => "Coordonnées hors de la grille de calcul",
            Self::NoArea => "Aucune surface encrée",
        })
    }
}

impl std::error::Error for Error {}

#[derive(Clone, Copy)]
struct Sample {
    at: Point,
    pressure: f64,
    ms: Option<f64>,
    angle: Option<f64>,
}

impl Sample {
    fn new(x: f64, y: f64, pressure: f64) -> Result<Self, Error> {
        let at = Point::new(x, y);
        if !at.is_finite() || !(0.0..=1.0).contains(&pressure) {
            return Err(Error::InvalidSample);
        }
        Ok(Self {
            at,
            pressure,
            ms: None,
            angle: None,
        })
    }
}

/// Chemin composé, avec ses contreformes et le geste qui l’a produit.
#[derive(Debug)]
pub struct Drawing<'a> {
    pub source: Gesture<'a>,
    pub outline: BezPath,
}

impl<'a> Gesture<'a> {
    pub fn draw(self, pen: Pen) -> Result<Drawing<'a>, Error> {
        self.draw_with(pen, Effects::default())
    }

    /// Les paramètres physiques sont indépendants du geste conservé.
    pub fn draw_with(self, pen: Pen, effects: Effects) -> Result<Drawing<'a>, Error> {
        effects.validate(pen)?;
        let outline = sweep::outline(&self.strokes()?, pen, effects)?;
        Ok(Drawing {
            source: self,
            outline,
        })
    }

    fn strokes(self) -> Result<Vec<Vec<Sample>>, Error> {
        match self {
            Self::Cursive(points) => points
                .chunk_by(|_, next| next.pen_down != 0)
                .map(|stroke| {
                    stroke
                        .iter()
                        .map(|p| {
                            if !p.time_ms.is_finite() {
                                return Err(Error::InvalidSample);
                            }
                            let mut sample = Sample::new(p.x, p.y, p.pressure)?;
                            sample.ms = Some(p.time_ms);
                            Ok(sample)
                        })
                        .collect()
                })
                .collect(),
            Self::Inkml(xml) => inkml::read(xml),
        }
    }
}

impl Drawing<'_> {
    /// Le chemin visible seul, sans les données manuscrites de la source.
    pub fn svg_path(&self) -> String {
        format!(
            r##"<path fill="#172337" fill-rule="nonzero" d="{}"/>"##,
            self.outline.to_svg()
        )
    }

    /// Vue carrée transparente avec une marge de 8 % de la plus grande dimension.
    pub fn svg(&self, size: u32) -> String {
        let bounds = self.outline.bounding_box();
        let side = bounds.width().max(bounds.height()) * 1.16;
        let x = bounds.center().x - side / 2.0;
        let y = bounds.center().y - side / 2.0;
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="{x} {y} {side} {side}">{}</svg>"#,
            self.svg_path()
        )
    }
}
