//! Régénère dans le dossier choisi la lettre visible et le geste qui permet de la rejouer.
use inkcommons_initials::{
    Gesture, Pen,
    cursive::{FrenchHand, FrenchStyle, export_inkml, layout_french_hand},
};
use std::{fs, path::PathBuf};

fn main() -> Result<(), String> {
    let dir = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .unwrap_or_else(|| "target/o".into()),
    );
    let hand = FrenchHand::Eduscol2013A;
    let points = layout_french_hand("O", 7, &hand.pen(), &FrenchStyle::default(), hand)
        .map_err(|e| format!("Composition impossible ({e:?})"))?;
    let xml = export_inkml("O", &points, hand.name(), 7, "fr")
        .map_err(|e| format!("Export impossible ({e:?})"))?;
    let pen = Pen::Broad {
        width: 0.155,
        thickness: 0.015,
        angle_deg: 30.0,
    };
    // Le fichier livré peut être rejoué à l’identique après l’arrondi de Cursive.
    let drawing = Gesture::Inkml(&xml).draw(pen).map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir)
        .and_then(|_| fs::write(dir.join("o.inkml"), xml.as_bytes()))
        .and_then(|_| fs::write(dir.join("o.svg"), drawing.svg(256)))
        .map_err(|e| e.to_string())
}
