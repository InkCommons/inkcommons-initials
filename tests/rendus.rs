//! Comparaison des pixels décodés. Les tests ordinaires ne modifient aucun fichier.
use inkcommons_initials::{
    Gesture, Pen,
    cursive::{FrenchHand, FrenchStyle, layout_french_hand},
};
use resvg::{tiny_skia::Pixmap, usvg};
use std::path::Path;

fn render(svg: &str) -> Pixmap {
    let tree = usvg::Tree::from_str(svg, &Default::default(), &Default::default()).unwrap();
    let mut image = Pixmap::new(160, 160).unwrap();
    image.fill(resvg::tiny_skia::Color::WHITE);
    resvg::render(&tree, Default::default(), &mut image.as_mut());
    assert!(image.pixels().iter().any(|p| p.red() < 60));
    image
}

fn cases() -> [(&'static str, String); 3] {
    let letter = |text, hand: FrenchHand, pen| {
        let points =
            layout_french_hand(text, 7, &hand.pen(), &FrenchStyle::default(), hand).unwrap();
        Gesture::Cursive(&points).draw(pen).unwrap().svg(160)
    };
    let o = Gesture::Inkml(include_str!("../examples/o.inkml"))
        .draw(Pen::Broad {
            width: 0.155,
            thickness: 0.015,
            angle_deg: 30.,
        })
        .unwrap();
    [
        ("o-large-30", o.svg(160)),
        (
            "r-pointue",
            letter(
                "R",
                FrenchHand::Anglaise1900,
                Pen::Pointed {
                    min_width: 0.009,
                    max_width: 0.16,
                },
            ),
        ),
        (
            "s-pinceau",
            letter(
                "S",
                FrenchHand::Ronde,
                Pen::Brush {
                    width: 0.18,
                    taper: 0.13,
                },
            ),
        ),
    ]
}

fn reference(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/references")
        .join(format!("{name}.png"))
}

#[test]
fn trois_rendus_resvg() {
    for (name, svg) in cases() {
        let expected = Pixmap::load_png(reference(name)).unwrap();
        let actual = render(&svg);
        assert_eq!(expected.width(), actual.width());
        assert_eq!(expected.height(), actual.height());
        let changes = actual
            .pixels()
            .iter()
            .zip(expected.pixels())
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(changes, 0, "{name} a changé sur {changes} pixels");
    }
}

#[test]
#[ignore = "Écriture explicite des trois références, uniquement après revue"]
fn regenerer() {
    for (name, svg) in cases() {
        render(&svg).save_png(reference(name)).unwrap();
    }
}
