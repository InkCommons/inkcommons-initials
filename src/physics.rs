//! Réglages facultatifs et état local à un seul trait.
use crate::{Error, Pen, Sample, cursive::Writer};
use kurbo::Vec2;

#[derive(Clone, Copy, Debug)]
pub struct Tines {
    /// Part de l’ouverture conservée hors descente, entre 0 et 1.
    pub up_ratio: f64,
    /// Répartition de l’ouverture, de -1 à 1. Zéro donne deux becs symétriques.
    pub bias: f64,
    /// Constante de temps de la fermeture. Zéro supprime le retard.
    pub release_ms: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Flow {
    /// Vitesse en unités du geste par seconde à mi-réduction.
    pub reference_speed: f64,
    /// Réduction asymptotique de la largeur, entre 0 inclus et 1 exclu.
    pub reduction: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Effects {
    /// Pour la plume large, lire l’orientation InkML puis celle du scripteur.
    pub variable_angle: bool,
    pub writer: Option<Writer>,
    pub tines: Option<Tines>,
    pub flow: Option<Flow>,
    /// Rayon visé à l’attaque, en unités du geste. Effilement sur cinq rayons.
    /// Zéro désactive la goutte. Un contact plus large garde sa taille.
    pub start_drop: f64,
    /// Rayon visé à l’arrêt. Effilement sur deux rayons et demi. Zéro le désactive.
    pub end_drop: f64,
    /// Écart maximal au polygone, en unités du geste. Zéro garde les arêtes.
    pub smooth: f64,
}

impl Effects {
    pub(super) fn validate(self, pen: Pen) -> Result<(), Error> {
        let positive = |x: f64| x.is_finite() && x >= 0.;
        if ![self.start_drop, self.end_drop, self.smooth]
            .into_iter()
            .all(positive)
            || self.tines.is_some_and(|t| {
                !matches!(pen, Pen::Pointed { .. })
                    || !(0.0..=1.0).contains(&t.up_ratio)
                    || !(-1.0..=1.0).contains(&t.bias)
                    || !positive(t.release_ms)
            })
            || self.flow.is_some_and(|f| {
                !positive(f.reference_speed)
                    || f.reference_speed == 0.
                    || !(0.0..1.0).contains(&f.reduction)
            })
            || self.writer.is_some_and(|w| {
                !(-180.0..=180.0).contains(&w.pen_angle)
                    || !(-90.0..=90.0).contains(&w.paper_rotation)
            })
        {
            return Err(Error::InvalidPen);
        }
        Ok(())
    }

    pub(super) fn states(self, pen: Pen, samples: &[Sample]) -> Vec<State> {
        let mut opening = 0_f64;
        let mut direction = Vec2::new(0., 1.);
        let mut states = Vec::with_capacity(samples.len());
        for (i, &sample) in samples.iter().enumerate() {
            let a = samples[i.saturating_sub(1)];
            let b = samples[if i == 0 && samples.len() > 1 { 1 } else { i }];
            let delta = b.at - a.at;
            let length = delta.hypot();
            if length > 0. {
                direction = delta / length;
            }
            let dt =
                b.ms.zip(a.ms)
                    .map(|(b, a)| b - a)
                    .filter(|dt| dt.is_finite() && *dt > 0.);
            let mut state = State::default_at(sample);
            if let (Some(flow), Some(ms)) = (self.flow, dt) {
                let speed = length * 1000. / ms;
                state.scale -= flow.reduction * (speed / (flow.reference_speed + speed));
            }
            if self.variable_angle
                && let Pen::Broad { angle_deg, .. } = pen
            {
                let angle = sample
                    .angle
                    .or_else(|| self.writer.map(|w| 90. - w.grip_angle()));
                if let Some(angle) = angle {
                    state.rotation = (angle_deg.rem_euclid(180.) - angle.rem_euclid(180.) + 90.)
                        .rem_euclid(180.)
                        - 90.;
                }
            }
            if let Some(t) = self.tines {
                let target =
                    sample.pressure * (t.up_ratio + (1. - t.up_ratio) * direction.y.max(0.));
                opening = if opening > target && t.release_ms > 0. {
                    target + (opening - target) * (-dt.unwrap_or(16.) / t.release_ms).exp()
                } else {
                    target
                };
                state.spread = Vec2::new(-direction.y, direction.x) * opening;
            }
            states.push(state);
        }
        states
    }
}

#[derive(Clone, Copy)]
pub(super) struct State {
    pub sample: Sample,
    pub rotation: f64,
    pub scale: f64,
    pub spread: Vec2,
}

impl State {
    fn default_at(sample: Sample) -> Self {
        Self {
            sample,
            rotation: 0.,
            scale: 1.,
            spread: Vec2::ZERO,
        }
    }

    pub fn turn(self, other: Self) -> f64 {
        (other.rotation - self.rotation + 90.).rem_euclid(180.) - 90.
    }

    pub fn lerp(self, other: Self, t: f64) -> Self {
        let a = self.sample;
        let b = other.sample;
        Self {
            sample: Sample {
                at: a.at.lerp(b.at, t),
                pressure: a.pressure + t * (b.pressure - a.pressure),
                angle: None,
                ms: None,
            },
            rotation: self.rotation + t * self.turn(other),
            scale: self.scale + t * (other.scale - self.scale),
            spread: self.spread + (other.spread - self.spread) * t,
        }
    }
}
