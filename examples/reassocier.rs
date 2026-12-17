//! Chercher le compagnon sans renommer ni réécrire les fichiers.
use inkcommons_initials::initial::matches_companion;
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let path = args
        .next()
        .ok_or("Fournir le SVG puis les candidats InkML")?;
    let svg = fs::read_to_string(path)?;
    let doc = roxmltree::Document::parse(&svg)?;
    let root = doc.root_element();
    let master = root
        .attribute("data-master")
        .ok_or("Identifiant du maître absent")?;
    let hash = root
        .attribute("data-inkml-sha256")
        .ok_or("Empreinte absente")?;
    println!("Maître {master}\nSHA-256 {hash}");
    let mut found = false;
    for file in args.map(PathBuf::from) {
        let candidate = fs::read_to_string(&file)?;
        if matches_companion(&svg, master, &candidate) {
            println!("Compagnon trouvé dans {}", file.display());
            found = true;
        }
    }
    if !found {
        return Err("Aucun compagnon identique parmi les candidats".into());
    }
    Ok(())
}
