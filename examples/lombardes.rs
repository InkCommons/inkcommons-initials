//! Génère la planche et le jeu de données autonome de la démonstration.
//! Les fichiers d’échange sont toujours écrits sous target, loin du maître.
use inkcommons_initials::{Gesture, Pen, ductus};
use resvg::{tiny_skia, usvg};
use std::{fmt::Write, fs, path::Path};

const MASTER: &str = include_str!("../data/alphabets/lombardes/ductus.json");
const PEN: Pen = Pen::Pointed {
    min_width: 1.4,
    max_width: 18.0,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = Path::new("target/lombardes");
    fs::create_dir_all(dir)?;
    let replays = ductus::sample(MASTER)?;
    let letters: String = replays.iter().map(|r| r.letter).collect();
    if letters != "ABCDEFGHIJKLMNOPQRSTUVWXYZ" {
        return Err("La planche attend les 26 capitales dans l’ordre".into());
    }
    let mut sheet = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1728" height="1020" viewBox="0 0 1152 680"><rect width="1152" height="680" fill="#faf6e9"/>"##,
    );
    let mut js = String::from(
        "// Fichier généré par examples/lombardes.rs à partir du maître.\nconst lombardes = [\n",
    );
    for (i, replay) in replays.iter().enumerate() {
        let letter = replay.letter;
        let gesture = Gesture::Cursive(&replay.points);
        let drawing = gesture.draw(PEN)?;
        let broad = gesture.draw(Pen::Broad {
            width: 13.,
            thickness: 2.,
            angle_deg: 30.,
        })?;
        let brush = gesture.draw(Pen::Brush {
            width: 19.,
            taper: 0.13,
        })?;
        fs::write(dir.join(format!("{letter}.inkml")), &replay.inkml)?;
        fs::write(dir.join(format!("{letter}.svg")), drawing.svg(400))?;
        let (row, column, shift) = match i {
            0..=6 => (0, i, 0),
            7..=12 => (1, i - 7, 80),
            13..=18 => (2, i - 13, 80),
            _ => (3, i - 19, 0),
        };
        let x = 16 + shift + column * 160;
        let y = 20 + row * 160;
        let color = if (row + column) % 2 == 0 {
            "#203e69"
        } else {
            "#ae3626"
        };
        let path = drawing.outline.to_svg();
        writeln!(
            sheet,
            r#"<path transform="translate({x} {y})" fill="{color}" d="{path}"/>"#
        )?;
        let item = serde_json::json!({
            "letter":letter, "source":replay.source, "ink":replay.inkml,
            "paths":[path, broad.outline.to_svg(), brush.outline.to_svg()]
        });
        writeln!(js, "{item},")?;
    }
    sheet.push_str("</svg>");
    js.push_str("];\n");
    fs::write(dir.join("encre.js"), js)?;
    let tree = usvg::Tree::from_str(&sheet, &Default::default(), &Default::default())?;
    let size = tree.size().to_int_size();
    let mut image =
        tiny_skia::Pixmap::new(size.width(), size.height()).ok_or("Dimensions invalides")?;
    resvg::render(&tree, Default::default(), &mut image.as_mut());
    image.save_png(dir.join("lombardes.png"))?;
    Ok(())
}
