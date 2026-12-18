//! Compare un rendu PNG à sa référence versionnée, avec une tolérance.
//! `comparer RÉFÉRENCE.png RENDU.png [PART]` échoue si plus de PART pixels
//! (0,02 par défaut) diffèrent de plus de 48 niveaux sur une composante.
use resvg::tiny_skia::Pixmap;
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let (Some(reference), Some(actual)) = (args.first(), args.get(1)) else {
        eprintln!("Usage : comparer RÉFÉRENCE.png RENDU.png [PART]");
        return ExitCode::FAILURE;
    };
    let limit: f64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.02);
    let (Ok(a), Ok(b)) = (Pixmap::load_png(reference), Pixmap::load_png(actual)) else {
        eprintln!("{reference} ou {actual} : PNG illisible");
        return ExitCode::FAILURE;
    };
    if (a.width(), a.height()) != (b.width(), b.height()) {
        eprintln!(
            "{actual} : {}×{} au lieu de {}×{}",
            b.width(),
            b.height(),
            a.width(),
            a.height()
        );
        return ExitCode::FAILURE;
    }
    let far = |x: u8, y: u8| x.abs_diff(y) > 48;
    let changed = a
        .pixels()
        .iter()
        .zip(b.pixels())
        .filter(|(p, q)| {
            far(p.red(), q.red()) || far(p.green(), q.green()) || far(p.blue(), q.blue())
        })
        .count();
    let part = changed as f64 / a.pixels().len() as f64;
    println!("{actual} : {:.3} % des pixels diffèrent", part * 100.);
    if part > limit {
        eprintln!("{actual} : écart supérieur à {:.3} %", limit * 100.);
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
