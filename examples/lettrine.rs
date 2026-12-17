//! Exemple local. La lettre et la palette nomment le couple de fichiers.
use inkcommons_initials::{
    Effects, Pen, ductus,
    initial::{Initial, Palette},
};
use resvg::{tiny_skia, usvg};
use std::{env, fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let name = args.next().unwrap_or_else(|| "B".into());
    let color = args.next().unwrap_or_else(|| "azur".into());
    let seed = args.next().map(|s| s.parse::<u32>()).transpose()?;
    if args.next().is_some() {
        return Err("Fournir une capitale, une palette et éventuellement une graine".into());
    }
    let palette = color.parse::<Palette>()?;
    let master = include_str!("../data/alphabets/lombardes/ductus.json");
    let r = ductus::sample(master)?
        .into_iter()
        .find(|r| r.letter.to_string() == name)
        .ok_or("Capitale attendue de A à Z")?;
    let key = format!("ductus-v1/lombardes/{name}/{}", r.variant);
    let pen = Pen::Pointed {
        min_width: 1.4,
        max_width: 18.,
    };
    let initial = Initial::new(&key, &r.inkml, pen, Effects::default())?;
    let dir = Path::new("target/lettrines");
    fs::create_dir_all(dir)?;
    let suffix = seed.map(|s| format!("-{s}")).unwrap_or_default();
    let base = dir.join(format!("{name}-{color}{suffix}"));
    let svg = match seed {
        Some(s) => initial.svg_with(palette, inkcommons_initials::ornament::Ornaments::all(s)),
        None => initial.svg(palette),
    };
    fs::write(base.with_extension("inkml"), initial.companion())?;
    fs::write(base.with_extension("svg"), &svg)?;
    let tree = usvg::Tree::from_str(&svg, &Default::default(), &Default::default())?;
    let mut pixels = tiny_skia::Pixmap::new(512, 512).ok_or("Taille de rendu invalide")?;
    resvg::render(&tree, Default::default(), &mut pixels.as_mut());
    pixels.save_png(base.with_extension("png"))?;
    Ok(())
}
