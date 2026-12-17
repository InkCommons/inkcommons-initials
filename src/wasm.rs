//! Façade WebAssembly. L’appelant garde le document InkML ou les points Cursive.
use super::{Gesture, Pen, cursive};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Nib(Pen);

#[wasm_bindgen]
impl Nib {
    pub fn broad(width: f64, thickness: f64, angle_deg: f64) -> Self {
        Self(Pen::Broad {
            width,
            thickness,
            angle_deg,
        })
    }

    pub fn pointed(min_width: f64, max_width: f64) -> Self {
        Self(Pen::Pointed {
            min_width,
            max_width,
        })
    }

    pub fn brush(width: f64, taper: f64) -> Self {
        Self(Pen::Brush { width, taper })
    }

    pub fn inkml(&self, xml: &str, size: u32) -> Result<String, String> {
        Gesture::Inkml(xml)
            .draw(self.0)
            .map(|d| d.svg(size))
            .map_err(|e| e.to_string())
    }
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
