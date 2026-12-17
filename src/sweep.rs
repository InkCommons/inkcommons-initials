//! Balayage d’une empreinte convexe, puis union de tous les dépôts d’encre.

use super::{Effects, Error, Pen, Sample, physics::State, smooth};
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
    effects: Effects,
    offsets: Vec<Vec2>,
    scale: f64,
}

impl Nib {
    fn new(pen: Pen, effects: Effects) -> Result<Self, Error> {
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
            effects,
            offsets,
            scale,
        })
    }

    fn grid(&self, at: Point) -> Result<IntPoint, Error> {
        let p = at.to_vec2() * self.scale;
        let grid = IntPoint::new(p.x.round() as i32, p.y.round() as i32);
        if !p.is_finite() || !grid.is_in_safe_range() {
            return Err(Error::OutOfRange);
        }
        Ok(grid)
    }

    fn stamp(&self, state: State, fraction: f64) -> Result<Vec<IntPoint>, Error> {
        let sample = state.sample;
        let mut tips = [Vec2::ZERO; 2];
        let radius = match self.pen {
            Pen::Broad { .. } => 1.0,
            Pen::Pointed {
                min_width,
                max_width,
            } => {
                if let Some(tines) = self.effects.tines {
                    // Les deux disques de contact bordent le pont d’encre.
                    let half = state.spread * ((max_width - min_width) / 2.);
                    tips = [half * (1. + tines.bias), half * (tines.bias - 1.)];
                    min_width / 2.
                } else {
                    (min_width + sample.pressure * (max_width - min_width)) / 2.0
                }
            }
            Pen::Brush { width, taper } => {
                let envelope = (fraction.min(1.0 - fraction) / taper).clamp(0.0, 1.0);
                width * sample.pressure * envelope / 2.0
            }
        };
        let (sin, cos) = state.rotation.to_radians().sin_cos();
        let count = if self.effects.tines.is_some() { 2 } else { 1 };
        let mut footprint = Vec::with_capacity(self.offsets.len() * count);
        for &tip in &tips[..count] {
            for &offset in &self.offsets {
                let v = if state.rotation == 0. {
                    offset
                } else {
                    Vec2::new(
                        offset.x * cos - offset.y * sin,
                        offset.x * sin + offset.y * cos,
                    )
                };
                footprint.push(self.grid(sample.at + (v * radius + tip) * state.scale)?);
            }
        }
        Ok(footprint)
    }

    fn stroke(&self, samples: &[Sample], union: &mut Overlay<i32>) -> Result<(), Error> {
        let states = self.effects.states(self.pen, samples);
        for (center, radius) in [
            (samples[0].at, self.effects.start_drop),
            (samples[samples.len() - 1].at, self.effects.end_drop),
        ] {
            if radius > 0. {
                let circle = (0..48)
                    .map(|i| self.grid(center + Vec2::from_angle(TAU * i as f64 / 48.) * radius))
                    .collect::<Result<Vec<_>, _>>()?;
                deposit(union, circle);
            }
        }
        let length: f64 = samples.windows(2).map(|w| w[0].at.distance(w[1].at)).sum();
        if !length.is_finite() {
            return Err(Error::OutOfRange);
        }
        if length == 0.0 {
            // Un point posé conserve l’empreinte de pression maximale.
            let dot = states
                .iter()
                .max_by(|a, b| a.sample.pressure.total_cmp(&b.sample.pressure))
                .unwrap();
            deposit(union, self.stamp(*dot, 0.5)?);
            return Ok(());
        }
        let mut previous = self.stamp(states[0], 0.0)?;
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
        for pair in states.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let segment = a.sample.at.distance(b.sample.at);
            let end = distance + segment;
            // Suivre le plus court arc du bec, y compris au passage de 180°.
            let turns = (a.turn(b).abs() / 5.).ceil() as usize;
            for step in 1..turns {
                let t = step as f64 / turns as f64;
                advance(a.lerp(b, t), (distance + t * segment) / length)?;
            }
            if let Pen::Brush { taper, .. } = self.pen {
                // Inclure les épaules même avec deux points. Quand la pression
                // varie aussi, leur produit est quadratique dans les effilements.
                let steps = if a.sample.pressure == b.sample.pressure {
                    1
                } else {
                    8
                };
                let ramp = (1..=steps).map(|i| taper * i as f64 / steps as f64);
                let mut last = distance;
                for fraction in ramp.clone().chain(ramp.rev().map(|t| 1.0 - t)) {
                    let at = fraction * length;
                    if last < at && at < end {
                        last = at;
                        let t = (at - distance) / segment;
                        advance(a.lerp(b, t), fraction)?;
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

pub(super) fn outline(
    strokes: &[Vec<Sample>],
    pen: Pen,
    effects: Effects,
) -> Result<BezPath, Error> {
    let nib = Nib::new(pen, effects)?;
    // L’extraction OGC sépare les boucles et simplifie les arêtes colinéaires.
    let mut union = Overlay::new_custom(0, IntOverlayOptions::ogc(), Default::default());
    for stroke in strokes {
        nib.stroke(stroke, &mut union)?;
    }
    let shapes = union.overlay(OverlayRule::Subject, FillRule::NonZero);
    let point = |p: IntPoint| Point::new(p.x as f64 / nib.scale, p.y as f64 / nib.scale);
    if shapes.is_empty() {
        return Err(Error::NoArea);
    }
    if effects.smooth > 0. {
        let rings: Vec<Vec<Point>> = shapes
            .into_iter()
            .flatten()
            .map(|r| r.into_iter().map(point).collect())
            .collect();
        return Ok(smooth::round(&rings, effects.smooth));
    }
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
