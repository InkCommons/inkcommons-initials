//! Régularise une volute seule ou les traces de décor du O de démonstration.
use inkcommons_initials::{
    Effects, Pen,
    initial::{Initial, Palette},
    regularize::{self, HandOrnament, Regularization},
};
use resvg::{tiny_skia, usvg};
use std::{env, fs, path::Path};

const POINT: Pen = Pen::Pointed {
    min_width: 1.4,
    max_width: 14.,
};

fn save(name: &str, svg: &str, xml: &str) -> Result<(), Box<dyn std::error::Error>> {
    let dir = Path::new("target/main-levee");
    fs::create_dir_all(dir)?;
    let base = dir.join(name);
    let tree = usvg::Tree::from_str(svg, &Default::default(), &Default::default())?;
    let mut image = tiny_skia::Pixmap::new(512, 512).ok_or("Dimensions invalides")?;
    resvg::render(&tree, Default::default(), &mut image.as_mut());
    image.save_png(base.with_extension("png"))?;
    fs::write(base.with_extension("svg"), svg)?;
    fs::write(base.with_extension("inkml"), xml)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let mut settings = Regularization {
        radius: 17.,
        tolerance: 3.,
    };
    if let [file, radius, tolerance, width] = args.as_slice() {
        let xml = fs::read_to_string(file)?;
        let width: f64 = width.parse()?;
        let pen = Pen::Pointed {
            min_width: width * 0.1,
            max_width: width,
        };
        let settings = Regularization {
            radius: radius.parse()?,
            tolerance: tolerance.parse()?,
        };
        let svg = regularize::svg(&xml, pen, Effects::default(), settings)?;
        return save("ornement", &svg, &xml);
    }
    if !args.is_empty() {
        return Err(
            "Fournir le fichier InkML, le rayon, la tolérance et la largeur maximale".into(),
        );
    }
    let xml = include_str!("volute.inkml");
    for (name, tolerance) in [("brut", 0.), ("volute", 3.)] {
        settings.tolerance = tolerance;
        let svg = regularize::svg(xml, POINT, Effects::default(), settings)?;
        save(name, &svg, xml)?;
    }
    // Le même motif a été tourné et réduit dans la capture mixte.
    let mixed = include_str!("O-volute.inkml");
    let scale = 0.144;
    let hand = HandOrnament {
        traces: &[2, 3, 4, 5, 6, 7, 8, 9, 10],
        pen: Pen::Pointed {
            min_width: 1.4 * scale,
            max_width: 14. * scale,
        },
        effects: Effects::default(),
        settings: Regularization {
            radius: 17. * scale,
            tolerance: 3. * scale,
        },
    };
    let pen = Pen::Pointed {
        min_width: 1.4,
        max_width: 18.,
    };
    let letter = Initial::with_hand(
        "ductus-v1/lombardes/O/principale",
        mixed,
        pen,
        Effects::default(),
        hand,
    )?;
    save("O-volute", &letter.svg(Palette::Azur), letter.companion())
}
