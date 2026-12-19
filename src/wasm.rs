//! Façade WebAssembly. L’appelant garde le document InkML ou les points Cursive.
use super::{Effects, Flow, Gesture, Pen, Tines, cursive};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Nib(Pen, Effects);

#[wasm_bindgen]
impl Nib {
    pub fn broad(width: f64, thickness: f64, angle_deg: f64) -> Self {
        Self(
            Pen::Broad {
                width,
                thickness,
                angle_deg,
            },
            Effects::default(),
        )
    }

    pub fn pointed(min_width: f64, max_width: f64) -> Self {
        Self(
            Pen::Pointed {
                min_width,
                max_width,
            },
            Effects::default(),
        )
    }

    pub fn brush(width: f64, taper: f64) -> Self {
        Self(Pen::Brush { width, taper }, Effects::default())
    }

    pub fn reset(&mut self) {
        self.1 = Effects::default();
    }

    pub fn variable_angle(&mut self, active: bool) {
        self.1.variable_angle = active;
    }

    pub fn tines(&mut self, up_ratio: f64, bias: f64, release_ms: f64) {
        self.1.tines = Some(Tines {
            up_ratio,
            bias,
            release_ms,
        });
    }

    pub fn flow(&mut self, reference_speed: f64, reduction: f64) {
        self.1.flow = Some(Flow {
            reference_speed,
            reduction,
        });
    }

    pub fn drops(&mut self, start: f64, end: f64) {
        self.1.start_drop = start;
        self.1.end_drop = end;
    }

    pub fn smooth(&mut self, tolerance: f64) {
        self.1.smooth = tolerance;
    }

    pub fn inkml(&self, xml: &str, size: u32) -> Result<String, String> {
        Gesture::Inkml(xml)
            .draw_with(self.0, self.1)
            .map(|d| d.svg(size))
            .map_err(|e| e.to_string())
    }

    /// Ornement seul, pour l’atelier de tracé à main levée.
    pub fn regularized(&self, xml: &str, radius: f64, tolerance: f64) -> Result<String, String> {
        crate::regularize::svg(
            xml,
            self.0,
            self.1,
            crate::regularize::Regularization { radius, tolerance },
        )
        .map_err(|e| e.to_string())
    }

    /// La chaîne XML reçue est le compagnon à enregistrer à côté du SVG.
    pub fn initial(&self, master: &str, xml: &str, palette: &str) -> Result<String, String> {
        let initial =
            crate::initial::Initial::new(master, xml, self.0, self.1).map_err(|e| e.to_string())?;
        Ok(initial.svg(palette.parse()?))
    }

    pub fn ornamented(
        &self,
        master: &str,
        xml: &str,
        palette: &str,
        seed: u32,
    ) -> Result<String, String> {
        let initial =
            crate::initial::Initial::new(master, xml, self.0, self.1).map_err(|e| e.to_string())?;
        Ok(initial.svg_with(palette.parse()?, crate::ornament::Ornaments::all(seed)))
    }

    /// Comme `ornamented`, avec un interrupteur par famille de motifs.
    #[allow(clippy::too_many_arguments)]
    pub fn ornamented_with(
        &self,
        master: &str,
        xml: &str,
        palette: &str,
        seed: u32,
        vines: bool,
        filigree: bool,
        poisson: bool,
        braid: bool,
    ) -> Result<String, String> {
        let initial =
            crate::initial::Initial::new(master, xml, self.0, self.1).map_err(|e| e.to_string())?;
        let ornaments = crate::ornament::Ornaments {
            seed,
            vines,
            filigree,
            poisson,
            braid,
        };
        Ok(initial.svg_with(palette.parse()?, ornaments))
    }
}

#[wasm_bindgen]
pub fn matches_companion(svg: &str, master: &str, xml: &str) -> bool {
    crate::initial::matches_companion(svg, master, xml)
}

/// Renvoie l’encre avant tout calcul de contour pour conserver la source côté hôte.
#[wasm_bindgen]
pub fn cursive_inkml(text: &str, name: &str, seed: u64) -> Result<String, String> {
    let hand = cursive::FrenchHand::from_name(name).ok_or("Main inconnue")?;
    let points = cursive::layout_french_hand(text, seed, &hand.pen(), &Default::default(), hand)
        .map_err(|e| format!("Composition impossible ({e:?})"))?;
    cursive::export_inkml(text, &points, name, seed, "fr")
        .map_err(|e| format!("Export impossible ({e:?})"))
}

/// Transforme une variante du maître en encre, rejouable par chacune des plumes.
#[wasm_bindgen]
pub fn ductus_inkml(json: &str, letter: char, variant: &str) -> Result<String, String> {
    crate::ductus::sample(json)?
        .into_iter()
        .find(|r| r.letter == letter && r.variant == variant)
        .map(|r| r.inkml)
        .ok_or_else(|| "Variante inconnue".into())
}

/// Échantillonne le maître une seule fois. Renvoie un tableau JSON d’objets
/// `{"letter", "variant", "inkml"}` dans l’ordre du maître.
#[wasm_bindgen]
pub fn ductus_inkml_all(json: &str) -> Result<String, String> {
    let replays: Vec<_> = crate::ductus::sample(json)?
        .into_iter()
        .map(|r| {
            serde_json::json!({
                "letter": r.letter.to_string(),
                "variant": r.variant,
                "inkml": r.inkml,
            })
        })
        .collect();
    serde_json::to_string(&replays).map_err(|e| e.to_string())
}
