//! Ductus v1. Le maître ne contient que des entiers et des identifiants.
//! Seule la sortie dépend du type public PenPoint.
use crate::cursive::{PenPoint, export_inkml};
use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor, value::MapAccessDeserializer},
};
use std::{collections::BTreeSet, fmt, marker::PhantomData};

type Anchor = [i32; 3];

// Serde accepte aussi les structures sous forme de tableaux positionnels.
// En v1, les clés du document, des variantes et des traits sont obligatoires.
#[derive(Debug)]
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        struct Fields<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for Fields<T> {
            type Value = Object<T>;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("un objet JSON")
            }

            fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<Self::Value, M::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Object)
            }
        }
        input.deserialize_map(Fields(PhantomData))
    }
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Segment {
    Line(Anchor),
    Cubic([i32; 7]),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Stroke {
    lift_ms: u16,
    start: Anchor,
    segments: Vec<Segment>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Model {
    letter: char,
    variant: String,
    source: String,
    strokes: Vec<Object<Stroke>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u8,
    alphabet: String,
    variants: Vec<Object<Model>>,
}

/// Geste complet d’une seule variante. Les deux sorties ont le même ordre de traits.
#[derive(Debug)]
pub struct Replay {
    pub letter: char,
    pub variant: String,
    pub source: String,
    pub points: Vec<PenPoint>,
    pub inkml: String,
}

fn identifier(s: &str) -> bool {
    (1..=48).contains(&s.len())
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn anchor([x, y, p]: Anchor) -> bool {
    (-256..=256).contains(&x) && (-256..=256).contains(&y) && (0..=100).contains(&p)
}

fn distance(a: Anchor, b: Anchor) -> i64 {
    i64::from(a[0].abs_diff(b[0]).max(a[1].abs_diff(b[1])))
}

// Une seule division arrondie, y compris pour les coordonnées négatives.
fn rounded(value: i64, divisor: i64) -> i64 {
    (value + value.signum() * (divisor / 2)) / divisor
}

impl Segment {
    fn append(
        &self,
        a: Anchor,
        time: &mut u32,
        points: &mut Vec<PenPoint>,
    ) -> Result<Anchor, String> {
        let (b, c, d) = match *self {
            Self::Line(end) => (a, end, end),
            Self::Cubic([x1, y1, x2, y2, x, y, p]) => ([x1, y1, 0], [x2, y2, 0], [x, y, p]),
        };
        if !anchor(b) || !anchor(c) || !anchor(d) {
            return Err("Coordonnée ou pression hors limites".into());
        }
        let length = distance(a, b) + distance(b, c) + distance(c, d);
        let n = ((length + 2) / 3).max(1);
        for i in 1..=n {
            let j = n - i;
            let linear = |k: usize| j * i64::from(a[k]) + i * i64::from(d[k]);
            let coord = |k: usize| {
                let value = match self {
                    Self::Line(_) => rounded(linear(k) * 1000, n),
                    Self::Cubic(_) => {
                        let sum = j * j * j * i64::from(a[k])
                            + 3 * j * j * i * i64::from(b[k])
                            + 3 * j * i * i * i64::from(c[k])
                            + i * i * i * i64::from(d[k]);
                        rounded(sum * 1000, n * n * n)
                    }
                };
                value as f64 / 1000.
            };
            *time += 16;
            points.push(PenPoint {
                x: coord(0),
                y: coord(1),
                pressure: rounded(linear(2) * 100, n) as f64 / 10000.,
                time_ms: f64::from(*time),
                letter: 0,
                pen_down: 1,
            });
        }
        Ok(d)
    }
}

impl Model {
    fn replay(self, alphabet: &str) -> Result<Replay, String> {
        if !self.letter.is_ascii_uppercase()
            || !identifier(&self.variant)
            || !identifier(&self.source)
            || !(1..=32).contains(&self.strokes.len())
        {
            return Err("Variante ou nombre de traits invalide".into());
        }
        let mut points = Vec::new();
        let mut time = 0;
        for (index, Object(stroke)) in self.strokes.iter().enumerate() {
            if (index == 0) != (stroke.lift_ms == 0)
                || stroke.lift_ms > 2000
                || !anchor(stroke.start)
                || stroke.segments.len() > 64
            {
                return Err(format!("Trait {} invalide", index + 1));
            }
            time += u32::from(stroke.lift_ms);
            let [x, y, p] = stroke.start;
            points.push(PenPoint {
                x: x.into(),
                y: y.into(),
                pressure: f64::from(p) / 100.,
                time_ms: time.into(),
                letter: 0,
                pen_down: 0,
            });
            let mut here = stroke.start;
            for segment in &stroke.segments {
                here = segment.append(here, &mut time, &mut points)?;
            }
            if points.len() > 20_000 {
                return Err("Plus de 20 000 points pour cette variante".into());
            }
        }
        let hand = format!("{alphabet}/{}", self.variant);
        let inkml = export_inkml(&self.letter.to_string(), &points, &hand, 0, "und")
            .map_err(|e| format!("Échec de l’export InkML ({e:?})"))?;
        Ok(Replay {
            letter: self.letter,
            variant: self.variant,
            source: self.source,
            points,
            inkml,
        })
    }
}

/// Lit et échantillonne toutes les variantes dans l’ordre du document.
/// Une erreur rejette le document entier.
pub fn sample(json: &str) -> Result<Vec<Replay>, String> {
    let Object(doc): Object<Document> =
        serde_json::from_str(json).map_err(|e| format!("Ductus invalide ({e})"))?;
    if doc.version != 1 || !identifier(&doc.alphabet) || !(1..=256).contains(&doc.variants.len()) {
        return Err("Version ou en-tête d’alphabet invalide".into());
    }
    let mut keys = BTreeSet::new();
    doc.variants
        .into_iter()
        .map(|Object(model)| {
            let letter = model.letter;
            if !keys.insert((letter, model.variant.clone())) {
                return Err(format!("Variante en double pour {letter}"));
            }
            model
                .replay(&doc.alphabet)
                .map_err(|e| format!("{letter} ({e})"))
        })
        .collect()
}
