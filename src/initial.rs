//! Lettrine SVG autonome. Le compagnon InkML est emprunté, jamais réécrit.
use crate::regularize::{HandOrnament, HandPaths};
use crate::{Effects, Error, Pen, inkml, ornament::Ornaments, sweep};
use kurbo::{Affine, BezPath, PathEl, Point, Shape};
use sha2::{Digest, Sha256};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, Default)]
pub enum Palette {
    Vermillon,
    #[default]
    Azur,
    VertDeGris,
    Or,
}

impl Palette {
    // Champ, cadre, lettre, contreformes, feuillage, dorure.
    fn colors(self) -> [&'static str; 6] {
        let red = "#ad3828";
        let blue = "#153b6a";
        let green = "#17645d";
        let ivory = "#fff2cf";
        let gold = "#edbd57";
        match self {
            Self::Vermillon => [red, blue, ivory, blue, "#70c3a0", gold],
            Self::Azur => [blue, red, ivory, red, "#57b79e", gold],
            Self::VertDeGris => [green, blue, ivory, blue, "#ed7854", gold],
            Self::Or => ["#232c48", green, gold, red, "#84c9ad", gold],
        }
    }
}

/// Empreinte des octets tels qu’enregistrés, sans normaliser les fins de ligne.
pub fn fingerprint(xml: &str) -> String {
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(xml.as_bytes()) {
        write!(hex, "{byte:02x}").unwrap();
    }
    hex
}

/// Vérification de provenance. Le dessin visible peut avoir été retouché.
pub fn matches_companion(svg: &str, master: &str, xml: &str) -> bool {
    let Ok(doc) = roxmltree::Document::parse(svg) else {
        return false;
    };
    let root = doc.root_element();
    root.has_tag_name(("http://www.w3.org/2000/svg", "svg"))
        && root.attribute("data-master") == Some(master)
        && root.attribute("data-inkml-sha256") == Some(fingerprint(xml).as_str())
}

pub struct Initial<'a> {
    master: &'a str,
    inkml: &'a str,
    traces: String,
    letter: BezPath,
    counters: Vec<BezPath>,
    tips: Vec<Point>,
    hand: Option<HandPaths>,
}

impl<'a> Initial<'a> {
    /// L’identifiant désigne le modèle précis, variante comprise.
    pub fn new(master: &'a str, xml: &'a str, pen: Pen, effects: Effects) -> Result<Self, Error> {
        Self::compose(master, xml, pen, effects, None)
    }

    /// La lettre et son décor partagent le repère et le compagnon d’origine.
    pub fn with_hand(
        master: &'a str,
        xml: &'a str,
        pen: Pen,
        effects: Effects,
        hand: HandOrnament<'_>,
    ) -> Result<Self, Error> {
        Self::compose(master, xml, pen, effects, Some(hand))
    }

    fn compose(
        master: &'a str,
        xml: &'a str,
        pen: Pen,
        effects: Effects,
        hand: Option<HandOrnament<'_>>,
    ) -> Result<Self, Error> {
        if master.is_empty()
            || !master
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.:/".contains(&b))
        {
            return Err(Error::InvalidMaster);
        }
        effects.validate(pen)?;
        let mut strokes = inkml::read(xml)?;
        let mut indices: Vec<_> = (0..strokes.len()).collect();
        let hand = if let Some(h) = hand {
            if h.traces.is_empty() || h.traces.len() >= strokes.len() {
                return Err(Error::InvalidSelection);
            }
            let mut selected = vec![false; strokes.len()];
            for &i in h.traces {
                if i >= selected.len() || selected[i] {
                    return Err(Error::InvalidSelection);
                }
                selected[i] = true;
            }
            let mut ids = Vec::new();
            let mut motifs = Vec::new();
            // Parcours en ordre source, même si la sélection était désordonnée.
            indices.retain(|&i| {
                if selected[i] {
                    ids.push(i);
                    motifs.push(std::mem::take(&mut strokes[i]));
                }
                !selected[i]
            });
            strokes.retain(|s| !s.is_empty());
            Some(HandPaths::render(
                motifs, &ids, h.pen, h.effects, h.settings,
            )?)
        } else {
            None
        };
        let traces = indices
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        let letter = sweep::outline(&strokes, pen, effects)?;
        // Avec l’orientation du moteur, une aire négative délimite un trou.
        // On laisse le trou dans le chemin composé et on peint dessous.
        let mut counters = Vec::new();
        let mut ring = BezPath::new();
        for el in letter.iter() {
            ring.push(el);
            if el == PathEl::ClosePath {
                if ring.area() < 0. {
                    counters.push(ring);
                }
                ring = BezPath::new();
            }
        }
        let tips = strokes
            .iter()
            .flat_map(|s| [s[0].at, s[s.len() - 1].at])
            .collect();
        Ok(Self {
            hand,
            tips,
            master,
            inkml: xml,
            traces,
            letter,
            counters,
        })
    }

    pub fn companion(&self) -> &'a str {
        self.inkml
    }

    pub fn svg(&self, palette: Palette) -> String {
        self.render(palette, None)
    }

    /// Variante à décor déterministe. Aucun changement de geste ou de plume.
    pub fn svg_with(&self, palette: Palette, ornaments: Ornaments) -> String {
        self.render(palette, Some(ornaments))
    }

    fn render(&self, palette: Palette, ornaments: Option<Ornaments>) -> String {
        let [field, frame, letter, counter, leaf, gold] = palette.colors();
        let mut bounds = self.letter.bounding_box();
        if let Some(hand) = &self.hand {
            bounds = bounds.union(hand.outline.bounding_box());
        }
        let scale = 164. / bounds.width().max(bounds.height());
        let center = bounds.center();
        let transform = format!(
            "translate(128 128) scale({scale}) translate({} {})",
            -center.x, -center.y
        );
        let mut svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" width="512" height="512" viewBox="0 0 256 256" data-master="{}" data-inkml-sha256="{}">
<title>Lettrine · {}</title>
"##,
            self.master,
            fingerprint(self.inkml),
            self.master
        );

        layer(&mut svg, "fond", "Fond", field, None);
        svg.push_str("<rect width=\"256\" height=\"256\"/>\n</g>\n");
        layer(&mut svg, "cadre", "Cadre", frame, None);
        svg.push_str(r##"<path fill-rule="evenodd" d="M0 0H256V256H0Z M18 18H238V238H18Z"/>
<path fill="#30233a" fill-rule="evenodd" d="M0 0H256V256H0Z M3 3H253V253H3Z M16 16H240V240H16Z M19 19H237V237H19Z"/>
</g>
"##);
        layer(
            &mut svg,
            "contreformes",
            "Contreformes",
            counter,
            Some(&self.traces),
        );
        writeln!(svg, r#"<g transform="{transform}">"#,).unwrap();
        for (i, ring) in self.counters.iter().enumerate() {
            writeln!(svg, r#"<path id="vide-{i}" d="{}"/>"#, ring.to_svg()).unwrap();
        }
        svg.push_str("</g>\n</g>\n");
        layer(&mut svg, "lettre", "Lettre", letter, Some(&self.traces));
        writeln!(
            svg,
            r#"<path transform="{transform}" fill-rule="nonzero" d="{}"/>
</g>"#,
            self.letter.to_svg()
        )
        .unwrap();

        let generated = ornaments.map(|o| {
            let fit = Affine::translate((128., 128.))
                * Affine::scale(scale)
                * Affine::translate(-center.to_vec2());
            let tips: Vec<_> = self.tips.iter().map(|&p| fit * p).collect();
            let reserved = self.hand.as_ref().map(|h| fit * &h.outline);
            o.draw(
                &(fit * &self.letter),
                &tips,
                palette.colors(),
                reserved.as_ref(),
            )
        });
        layer(&mut svg, "ornements", "Ornements", leaf, None);
        if let Some((decor, _)) = &generated {
            svg.push_str(decor);
        } else {
            for angle in [0, 90, 180, 270] {
                writeln!(
                    svg,
                    r##"<g transform="rotate({angle} 128 128)">
<path d="M29 29C37 31 43 26 52 28Q47 37 34 33Q39 43 28 52Q26 44 29 29Z"/>
<path d="M46 39Q57 26 76 33Q66 41 46 39Z M39 46Q26 57 33 76Q41 66 39 46Z"/>
<path d="M85 34Q98 25 114 32Q102 38 85 34Z M171 34Q158 25 142 32Q154 38 171 34Z"/>
<path fill="{frame}" d="M116 33Q126 30 128 24Q130 30 140 33Q130 36 128 42Q126 36 116 33Z"/>
<path fill="#fff2cf" d="M11 5L17 11L11 17L5 11Z M128 5L135 10L128 15L121 10Z"/>
</g>"##
                )
                .unwrap();
            }
        }
        if let Some(hand) = &self.hand {
            writeln!(
                svg,
                r#"<g transform="{transform}" fill="{gold}">{} </g>"#,
                hand.svg
            )
            .unwrap();
        }
        svg.push_str("</g>\n");
        layer(&mut svg, "dorure", "Dorure", gold, None);
        svg.push_str(r#"<path fill-rule="evenodd" d="M3 3H253V253H3Z M5 5H251V251H5Z M14 14H242V242H14Z M16 16H240V240H16Z M19 19H237V237H19Z M21 21H235V235H21Z"/>
"#);
        if let Some((_, gilding)) = generated {
            svg.push_str(&gilding);
        } else {
            for angle in [0, 90, 180, 270] {
                writeln!(svg,r#"<g transform="rotate({angle} 128 128)">
<path d="M25 25Q33 28 41 41Q28 33 25 25Z M34 41Q30 49 32 61Q33 48 34 41Z M41 34Q49 30 61 32Q48 33 41 34Z"/>
<path d="M43 40Q54 34 65 34Q53 36 43 42Z M40 43Q34 54 34 65Q36 53 42 43Z"/>
<path d="M116 33Q92 37 84 32Q80 28 82 26Q76 28 82 34Q92 40 116 33Z M140 33Q164 37 172 32Q176 28 174 26Q180 28 174 34Q164 40 140 33Z"/>
<path d="M128 29L132 33L128 37L124 33Z M32 10L60 8L88 10L60 12Z M168 10L196 8L224 10L196 12Z"/>
<circle cx="23" cy="10" r="2"/><circle cx="233" cy="10" r="2"/>
<circle cx="108" cy="10" r="2"/><circle cx="148" cy="10" r="2"/>
</g>"#).unwrap();
            }
        }
        svg.push_str("</g>\n</svg>\n");
        svg
    }
}

fn layer(svg: &mut String, id: &str, label: &str, fill: &str, traces: Option<&str>) {
    let attr = traces
        .map(|ids| format!(r#" data-traces="{ids}""#))
        .unwrap_or_default();
    writeln!(
        svg,
        r#"<g id="{id}" inkscape:groupmode="layer" inkscape:label="{label}" fill="{fill}"{attr}>"#
    )
    .unwrap();
}

impl std::str::FromStr for Palette {
    type Err = &'static str;
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "azur" => Ok(Self::Azur),
            "vermillon" => Ok(Self::Vermillon),
            "vert-de-gris" => Ok(Self::VertDeGris),
            "or" => Ok(Self::Or),
            _ => Err("Choisir azur, vermillon, vert-de-gris ou or"),
        }
    }
}
