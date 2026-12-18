//! Exports de phase 6 à partir des SVG fournis. Le SVG fait foi pour le dessin.
//!
//! Sans argument, régénère les références dans `target/exports/`.
//! `exporter pdf ENTRÉE.svg SORTIE.pdf` convertit un fichier seul.
use inkcommons_initials::{
    pdf,
    scene::{GOLD, Scene},
};
use std::{env, fs, path::Path, process::ExitCode};

fn export(input: &Path, output: &Path) -> Result<(), String> {
    let svg = fs::read_to_string(input).map_err(|e| format!("{} : {e}", input.display()))?;
    let scene = Scene::parse(&svg).map_err(|e| format!("{} : {e}", input.display()))?;
    fs::write(output, pdf::write(&scene, &[GOLD]))
        .map_err(|e| format!("{} : {e}", output.display()))
}

fn references() -> Result<(), String> {
    let out = Path::new("target/exports");
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    for name in ["O-volute", "B-azur-42"] {
        export(
            &Path::new("examples").join(format!("{name}.svg")),
            &out.join(format!("{name}.pdf")),
        )?;
    }
    // Copie de la décision du 18 décembre 2026 : seule la volute passe au vert.
    let svg = fs::read_to_string("examples/O-volute.svg").map_err(|e| e.to_string())?;
    let green: String = svg
        .lines()
        .map(|l| {
            if l.contains(r#"id="manuscrit""#) {
                l.replace("#edbd57", "#57b79e")
            } else {
                l.to_string()
            }
        })
        .map(|l| l + "\n")
        .collect();
    let copy = out.join("O-volute-vert.svg");
    fs::write(&copy, green).map_err(|e| e.to_string())?;
    export(&copy, &out.join("O-volute-vert.pdf"))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match args.as_slice() {
        [] => references(),
        [mode, input, output] if mode == "pdf" => export(Path::new(input), Path::new(output)),
        _ => Err("Usage : exporter [pdf ENTRÉE.svg SORTIE.pdf]".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
