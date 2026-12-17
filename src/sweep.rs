//! Balayage d’une empreinte convexe, puis union de tous les dépôts d’encre.

use super::{Error, Pen, Sample};
use i_overlay::{
    core::{
        fill_rule::FillRule,
        overlay::{IntOverlayOptions, Overlay, ShapeType},
        overlay_rule::OverlayRule,
    },
    i_float::int::point::IntPoint,
};
use kurbo::{BezPath, Point, Vec2};
use std::f64::consts::TAU;

struct Nib {
    pen: Pen,
    offsets: Vec<Vec2>,
    scale: f64,
}

impl Nib {
    fn new(pen: Pen) -> Result<Self, Error> {
        let width = match pen {
            Pen::Broad {
                width,
                thickness,
                angle_deg,
            } if angle_deg.is_finite() && (0.0..=width).contains(&thickness) => width,
            Pen::Pointed {
                min_width,
                max_width,
            } if (0.0..=max_width).contains(&min_width) => max_width,
            Pen::Brush { width, taper } if taper > 0.0 && taper <= 0.5 => width,
            _ => return Err(Error::InvalidPen),
        };
        if !width.is_finite() || width <= 0.0 {
            return Err(Error::InvalidPen);
        }
        // Un pas décimal au plus égal au dix-millième de la largeur maximale.
        let scale = 10_f64.powi(4 - width.log10().floor() as i32);
        if !scale.is_finite() || scale == 0.0 {
            return Err(Error::OutOfRange);
        }
        let offsets = if let Pen::Broad {
            thickness,
            angle_deg,
            ..
        } = pen
        {
            let axis = Vec2::from_angle(-angle_deg.to_radians());
            let a = axis * (width / 2.0);
            let b = Vec2::new(-axis.y, axis.x) * (thickness / 2.0);
            vec![a + b, a - b, -a - b, -a + b]
        } else {
            // Le défaut radial du polygone inscrit reste inférieur à 0,22 %.
            (0..48)
                .map(|i| Vec2::from_angle(TAU * i as f64 / 48.0))
                .collect()
        };
        Ok(Self {
            pen,
            offsets,
            scale,
        })
    }

    fn stamp(&self, sample: Sample, fraction: f64) -> Result<Vec<IntPoint>, Error> {
        let radius = match self.pen {
            Pen::Broad { .. } => 1.0,
            Pen::Pointed {
                min_width,
                max_width,
            } => (min_width + sample.pressure * (max_width - min_width)) / 2.0,
            Pen::Brush { width, taper } => {
                let envelope = (fraction.min(1.0 - fraction) / taper).clamp(0.0, 1.0);
                width * sample.pressure * envelope / 2.0
            }
        };
        self.offsets
            .iter()
            .map(|offset| {
                let p = (sample.at + *offset * radius).to_vec2() * self.scale;
                let grid = IntPoint::new(p.x.round() as i32, p.y.round() as i32);
                if !p.is_finite() || !grid.is_in_safe_range() {
                    return Err(Error::OutOfRange);
                }
                Ok(grid)
            })
            .collect()
    }

    fn stroke(&self, samples: &[Sample], union: &mut Overlay<i32>) -> Result<(), Error> {
        let length: f64 = samples.windows(2).map(|w| w[0].at.distance(w[1].at)).sum();
        if !length.is_finite() {
            return Err(Error::OutOfRange);
        }
        if length == 0.0 {
            // Un point posé conserve l’empreinte de pression maximale.
            let dot = samples
                .iter()
                .max_by(|a, b| a.pressure.total_cmp(&b.pressure))
                .unwrap();
            deposit(union, self.stamp(*dot, 0.5)?);
            return Ok(());
        }
        let mut previous = self.stamp(samples[0], 0.0)?;
        let mut advance = |sample, fraction| -> Result<(), Error> {
            let current = self.stamp(sample, fraction)?;
            // La somme de Minkowski segment + bec est l’enveloppe des deux empreintes.
            // Avec des rayons différents, le rayon varie linéairement sur ce segment.
            let mut pair = std::mem::replace(&mut previous, current);
            pair.extend_from_slice(&previous);
            deposit(union, pair);
            Ok(())
        };
        let mut distance = 0.0;
        for pair in samples.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let segment = a.at.distance(b.at);
            let end = distance + segment;
            if let Pen::Brush { taper, .. } = self.pen {
                // Inclure les épaules même avec deux points. Quand la pression
                // varie aussi, leur produit est quadratique dans les effilements.
                let steps = if a.pressure == b.pressure { 1 } else { 8 };
                let ramp = (1..=steps).map(|i| taper * i as f64 / steps as f64);
                let mut last = distance;
                for fraction in ramp.clone().chain(ramp.rev().map(|t| 1.0 - t)) {
                    let at = fraction * length;
                    if last < at && at < end {
                        last = at;
                        let t = (at - distance) / segment;
                        advance(
                            Sample {
                                at: a.at.lerp(b.at, t),
                                pressure: a.pressure + t * (b.pressure - a.pressure),
                            },
                            fraction,
                        )?;
                    }
                }
            }
            advance(b, end / length)?;
            distance = end;
        }
        Ok(())
    }
}

// Chaînes monotones orientées de façon identique, y compris lors des retours
// de la plume. Les recouvrements s’additionnent avec la règle non nulle.
fn deposit(union: &mut Overlay<i32>, mut points: Vec<IntPoint>) {
    points.sort_unstable_by_key(|p| (p.x, p.y));
    points.dedup();
    if points.len() < 3 {
        return;
    }
    let mut hull: Vec<IntPoint> = Vec::with_capacity(points.len() + 1);
    for _ in 0..2 {
        let base = hull.len();
        for &p in &points {
            while hull.len() >= base + 2 {
                let b = hull[hull.len() - 1];
                let a = hull[hull.len() - 2];
                if (b - a).cross_product(p - a) > 0 {
                    break;
                }
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
        points.reverse();
    }
    if hull.len() >= 3 {
        union.add_contour(&hull, ShapeType::Subject);
    }
}

pub(super) fn outline(strokes: &[Vec<Sample>], pen: Pen) -> Result<BezPath, Error> {
    let nib = Nib::new(pen)?;
    // L’extraction OGC sépare les boucles et simplifie les arêtes colinéaires.
    let mut union = Overlay::new_custom(0, IntOverlayOptions::ogc(), Default::default());
    for stroke in strokes {
        nib.stroke(stroke, &mut union)?;
    }
    let shapes = union.overlay(OverlayRule::Subject, FillRule::NonZero);
    let point = |p: IntPoint| Point::new(p.x as f64 / nib.scale, p.y as f64 / nib.scale);
    let mut path = BezPath::new();
    for ring in shapes.into_iter().flatten() {
        path.move_to(point(ring[0]));
        for &p in &ring[1..] {
            path.line_to(point(p));
        }
        path.close_path();
    }
    if path.is_empty() {
        return Err(Error::NoArea);
    }
    Ok(path)
}
