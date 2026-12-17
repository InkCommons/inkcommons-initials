//! Régularisation de l’axe d’un ornement avant le passage de la plume.
//! Le geste source reste distinct des points de travail.
use crate::{Drawing, Effects, Error, Gesture, Pen, Sample, sweep};
use kurbo::{Point, Vec2};

#[derive(Clone, Copy, Debug)]
pub struct Regularization {
    /// Demi-fenêtre mesurée le long du trait, en unités du geste.
    pub radius: f64,
    /// Déplacement maximal d’un point dans les mêmes unités. Zéro désactive le filtre.
    pub tolerance: f64,
}

pub struct Regularized<'a> {
    source: Gesture<'a>,
    strokes: Vec<Vec<Sample>>,
}

impl<'a> Gesture<'a> {
    pub fn regularize(self, settings: Regularization) -> Result<Regularized<'a>, Error> {
        let mut strokes = self.strokes()?;
        settings.apply(&mut strokes)?;
        Ok(Regularized {
            source: self,
            strokes,
        })
    }
}

impl<'a> Regularized<'a> {
    pub fn source(&self) -> Gesture<'a> {
        self.source
    }

    /// Même ordre et même nombre de points que dans les traces en contact.
    pub fn centerlines(
        &self,
    ) -> impl ExactSizeIterator<Item = impl ExactSizeIterator<Item = Point> + '_> + '_ {
        self.strokes.iter().map(|s| s.iter().map(|p| p.at))
    }

    pub fn draw(&self, pen: Pen, effects: Effects) -> Result<Drawing<'a>, Error> {
        effects.validate(pen)?;
        let outline = sweep::outline(&self.strokes, pen, effects)?;
        Ok(Drawing {
            source: self.source,
            outline,
        })
    }
}

impl Regularization {
    pub(crate) fn apply(self, strokes: &mut [Vec<Sample>]) -> Result<(), Error> {
        if !self.radius.is_finite()
            || self.radius <= 0.
            || !self.tolerance.is_finite()
            || self.tolerance < 0.
        {
            return Err(Error::InvalidRegularization);
        }
        if self.tolerance > 0. {
            for s in strokes {
                self.stroke(s)?;
            }
        }
        Ok(())
    }

    fn stroke(self, samples: &mut [Sample]) -> Result<(), Error> {
        if samples.len() < 3 {
            return Ok(());
        }
        let points: Vec<_> = samples.iter().map(|s| s.at).collect();
        let mut arc = Vec::with_capacity(points.len());
        arc.push(0.);
        for (i, pair) in points.windows(2).enumerate() {
            let end = arc[i] + pair[0].distance(pair[1]);
            if !end.is_finite() {
                return Err(Error::OutOfRange);
            }
            arc.push(end);
        }
        // Lecture par longueur d’arc. Une rafale de points à faible vitesse
        // ne pèse pas plus qu’un segment parcouru rapidement.
        let at = |s: f64| {
            let j = arc.partition_point(|&d| d < s);
            if j == 0 {
                return points[0];
            }
            if j >= arc.len() {
                return points[points.len() - 1];
            }
            points[j - 1].lerp(points[j], (s - arc[j - 1]) / (arc[j] - arc[j - 1]))
        };
        let mut start = 0;
        for end in 1..points.len() {
            // Les arrêts, retours et angles francs séparent les fenêtres.
            if end + 1 < points.len() && arc[end] > arc[end - 1] && arc[end + 1] > arc[end] {
                let p = points[end];
                let r = self.radius.min(arc[end]).min(arc[arc.len() - 1] - arc[end]);
                if !corner(p - points[end - 1], points[end + 1] - p)
                    || !corner(p - at(arc[end] - r), at(arc[end] + r) - p)
                {
                    continue;
                }
            }
            for i in start + 1..end {
                let p = points[i];
                let d = arc[i];
                let r = self.radius.min(d - arc[start]).min(arc[end] - d);
                // Noyau binomial symétrique, poids 1, 4, 6, 4, 1.
                let pair = |h| (at(d - h) - p) + (at(d + h) - p);
                let delta = (pair(r) + pair(r * 0.5) * 4.) / 16.;
                let length = delta.hypot();
                if length == 0. {
                    continue;
                }
                let mut fraction = (self.tolerance / length).min(1.);
                // Chaque extrémité peut avancer de 45 % au plus sur sa
                // voisine. La projection de l’arête garde donc son sens.
                for side in [points[i - 1] - p, points[i + 1] - p] {
                    let advance = delta.dot(side);
                    if advance > 0. {
                        fraction = fraction.min(0.45 * side.hypot2() / advance);
                    }
                }
                samples[i].at = p + delta * fraction;
            }
            start = end;
        }
        Ok(())
    }
}

fn corner(a: Vec2, b: Vec2) -> bool {
    a.dot(b) <= 0.5 * a.hypot() * b.hypot()
}

/// Traces du décor dans un InkML qui contient aussi la lettre.
/// Les indices désignent les traces en contact, à partir de zéro.
#[derive(Clone, Copy, Debug)]
pub struct HandOrnament<'a> {
    pub traces: &'a [usize],
    pub pen: Pen,
    pub effects: Effects,
    pub settings: Regularization,
}

pub(crate) struct HandPaths {
    pub outline: kurbo::BezPath,
    pub svg: String,
}

impl HandPaths {
    pub fn render(
        mut strokes: Vec<Vec<Sample>>,
        indices: &[usize],
        pen: Pen,
        effects: Effects,
        settings: Regularization,
    ) -> Result<Self, Error> {
        use std::fmt::Write;
        effects.validate(pen)?;
        settings.apply(&mut strokes)?;
        let mut outline = kurbo::BezPath::new();
        let mut svg = String::new();
        let list = indices
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        writeln!(
            svg,
            r#"<g id="manuscrit" data-traces="{list}" data-radius="{}" data-tolerance="{}">"#,
            settings.radius, settings.tolerance
        )
        .unwrap();
        for (i, s) in indices.iter().zip(&strokes) {
            match sweep::outline(std::slice::from_ref(s), pen, effects) {
                Ok(path) => {
                    writeln!(
                        svg,
                        r#"<path id="trait-{i}" data-traces="{i}" d="{}"/>"#,
                        path.to_svg()
                    )
                    .unwrap();
                    outline.extend(path.iter());
                }
                // Une pointe fermée peut ne déposer aucune encre.
                Err(Error::NoArea) => continue,
                Err(e) => return Err(e),
            }
        }
        if outline.is_empty() {
            return Err(Error::NoArea);
        }
        svg.push_str("</g>\n");
        Ok(Self { outline, svg })
    }
}

/// SVG d’un ornement seul, associé au fichier XML exact qui l’a produit.
pub fn svg(
    xml: &str,
    pen: Pen,
    effects: Effects,
    settings: Regularization,
) -> Result<String, Error> {
    use kurbo::Shape;
    let strokes = crate::inkml::read(xml)?;
    let indices = (0..strokes.len()).collect::<Vec<_>>();
    let paths = HandPaths::render(strokes, &indices, pen, effects, settings)?;
    let bounds = paths.outline.bounding_box();
    let side = bounds.width().max(bounds.height()) * 1.12;
    let center = bounds.center();
    Ok(format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="{} {} {side} {side}" data-master="ornement" data-inkml-sha256="{}">
<g id="ornements" fill="#153b6a">
{}</g>
</svg>
"##,
        center.x - side * 0.5,
        center.y - side * 0.5,
        crate::initial::fingerprint(xml),
        paths.svg
    ))
}

#[test]
fn conserver_les_canaux_du_stylet() {
    let xml = r#"<ink xmlns="http://www.w3.org/2003/InkML"><traceFormat>
        <channel name="Y"/><channel name="T"/><channel name="X"/><channel name="OTx"/>
        <channel name="F" max="1024"/><channel name="OTy"/>
        </traceFormat><trace>0 0 0 35 128 25,1 70 4 25 720 34,0 92 8 30 970 30</trace></ink>"#;
    let original = crate::inkml::read(xml).unwrap();
    let result = Gesture::Inkml(xml)
        .regularize(Regularization {
            radius: 6.,
            tolerance: 1.,
        })
        .unwrap();
    assert_ne!(original[0][1].at, result.strokes[0][1].at);
    for (a, b) in original[0].iter().zip(&result.strokes[0]) {
        assert_eq!((a.ms, a.angle, a.pressure), (b.ms, b.angle, b.pressure));
    }
}
