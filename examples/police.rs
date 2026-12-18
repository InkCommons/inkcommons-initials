//! Police couleur Rubricelle à partir d’un lot de SVG nommés A.svg à Z.svg.
//!
//! Sans argument, écrit d’abord les 26 lombardes azur de graine 42 dans
//! `target/police/svg/`, puis relit ces fichiers. Avec un dossier, relit ses SVG.
//! Les polices sont écrites dans `target/police/`.
use inkcommons_initials::{
    Effects, Pen, ductus,
    font::{self, RUBRICELLE},
    initial::{Initial, Palette},
    ornament::Ornaments,
    scene::Scene,
};
use std::{env, fs, path::PathBuf, process::ExitCode};

fn lombardes(dir: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(dir)?;
    let master = include_str!("../data/alphabets/lombardes/ductus.json");
    let pen = Pen::Pointed {
        min_width: 1.4,
        max_width: 18.,
    };
    for r in ductus::sample(master)? {
        let key = format!("ductus-v1/lombardes/{}/{}", r.letter, r.variant);
        let initial = Initial::new(&key, &r.inkml, pen, Effects::default())?;
        let svg = initial.svg_with(Palette::Azur, Ornaments::all(42));
        fs::write(dir.join(format!("{}.svg", r.letter)), svg)?;
        fs::write(dir.join(format!("{}.inkml", r.letter)), initial.companion())?;
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let dir = match args.as_slice() {
        [] => {
            let dir = PathBuf::from("target/police/svg");
            lombardes(&dir).map_err(|e| e.to_string())?;
            dir
        }
        [dir] => PathBuf::from(dir),
        _ => return Err("Usage : police [DOSSIER contenant A.svg à Z.svg]".into()),
    };
    let mut scenes = Vec::new();
    for ch in 'A'..='Z' {
        let path = dir.join(format!("{ch}.svg"));
        let Ok(svg) = fs::read_to_string(&path) else {
            continue;
        };
        let scene = Scene::parse(&svg).map_err(|e| format!("{} : {e}", path.display()))?;
        scenes.push((ch, scene));
    }
    if scenes.is_empty() {
        return Err(format!("{} : aucun fichier A.svg à Z.svg", dir.display()));
    }
    let letters: Vec<_> = scenes.iter().map(|(c, s)| (*c, s)).collect();
    let fonts = font::build(&letters, RUBRICELLE).map_err(|e| e.to_string())?;
    let out = PathBuf::from("target/police");
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    fs::write(out.join("Rubricelle.ttf"), &fonts.color).map_err(|e| e.to_string())?;
    fs::write(out.join("RubricelleMono.ttf"), &fonts.mono).map_err(|e| e.to_string())?;
    println!(
        "{} capitales, couleur {} octets, monochrome {} octets",
        letters.len(),
        fonts.color.len(),
        fonts.mono.len()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
