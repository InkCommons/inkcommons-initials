//! Ornements en coordonnées du cadre. La graine détermine quatre flux indépendants.
//! Port du générateur de util.js et de la croissance d’Initialis, Azlen Elza.
//! La notice MIT complète figure dans LICENSES/Initialis-MIT.txt.
mod field;
mod growth;
mod patterns;

use field::{Map, Zone};
use kurbo::{BezPath, Point};
use std::fmt::Write;

#[derive(Clone, Copy, Debug)]
pub struct Ornaments {
    pub seed: u32,
    pub vines: bool,
    pub filigree: bool,
    pub poisson: bool,
    pub braid: bool,
}

impl Ornaments {
    pub fn all(seed: u32) -> Self {
        Self {
            seed,
            vines: true,
            filigree: true,
            poisson: true,
            braid: true,
        }
    }

    pub(crate) fn draw(
        self,
        letter: &BezPath,
        tips: &[Point],
        colors: [&str; 6],
        reserved: Option<&BezPath>,
    ) -> (String, String) {
        let [field, frame, _, _, leaf, gold] = colors;
        let mut decor = String::new();
        let mut gilding = String::new();
        let mut map = Map::new(letter);
        if let Some(hand) = reserved {
            map.reserve(hand);
        }
        writeln!(decor, r#"<g id="decor" data-seed="{}">"#, self.seed).unwrap();
        if self.vines {
            let paths = growth::grow(
                &mut map.field(Zone::Ground),
                tips,
                &mut Rng(self.seed),
                false,
                leaf,
            );
            // Une dernière découpe vectorielle protège le bord exact des déliés.
            writeln!(decor, r##"<defs><clipPath id="hors-lettre"><path clip-rule="evenodd" d="M21 21H235V235H21Z {}"/></clipPath></defs>
<g id="rinceaux" clip-path="url(#hors-lettre)" fill="#fff2cf">{paths}</g>"##,letter.to_svg()).unwrap();
        }
        if self.filigree {
            let paths = growth::grow(
                &mut map.field(Zone::Ink),
                &[],
                &mut Rng(self.seed ^ 0x72a916ca),
                true,
                leaf,
            );
            writeln!(
                decor,
                r#"<defs><clipPath id="dans-lettre"><path d="{}"/></clipPath></defs>
<g id="filigrane" clip-path="url(#dans-lettre)" fill="{field}">{paths}</g>"#,
                letter.to_svg()
            )
            .unwrap();
        }
        decor.push_str("</g>\n");
        if self.poisson {
            let paths =
                patterns::stars(&map.field(Zone::Counter), &mut Rng(self.seed ^ 0x738a81d9));
            writeln!(gilding, r#"<g id="semis">{paths}</g>"#).unwrap();
        }
        if self.braid {
            let braid = patterns::braid(&mut Rng(self.seed ^ 0x345ebf99), gold, frame);
            writeln!(gilding, r#"<g id="entrelacs">{braid}</g>"#).unwrap();
        }
        (decor, gilding)
    }
}

struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let a = self.0;
        let t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        let t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.
    }
}

#[test]
fn suite_initialis() {
    let mut r = Rng(42);
    for expected in [
        2581720956_u32,
        1925393290,
        3661312704,
        2876485805,
        750819978,
    ] {
        assert_eq!((r.next() * 4294967296.) as u32, expected);
    }
}
