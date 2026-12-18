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
fn rendus_resvg() {
    for (name, svg) in cases().into_iter().chain(effects()) {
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
#[ignore = "Écriture explicite des références, uniquement après revue"]
fn regenerer() {
    for (name, svg) in cases().into_iter().chain(effects()) {
        render(&svg).save_png(reference(name)).unwrap();
    }
}

fn effects() -> [(&'static str, String); 6] {
    use inkcommons_initials::{Effects, Flow, Tines};
    let broad = Pen::Broad {
        width: 14.,
        thickness: 2.,
        angle_deg: 30.,
    };
    let point = Pen::Pointed {
        min_width: 1.6,
        max_width: 14.,
    };
    let flow = Some(Flow {
        reference_speed: 300.,
        reduction: 0.8,
    });
    let xml = r#"<ink xmlns="http://www.w3.org/2003/InkML"><traceFormat>
        <channel name="X"/><channel name="Y"/><channel name="F"/><channel name="T"/>
        <channel name="OA"/><channel name="OE"/></traceFormat>
        <trace>5 50 0.6 0 15 50, 20 5 0.7 240 30 55, 32 40 1 270 70 60,
        38 55 0.1 290 80 65, 50 15 0.7 470 45 60, 65 55 0.6 620 0 40</trace></ink>"#;
    let case = |pen, fx| {
        let d = Gesture::Inkml(xml).draw_with(pen, fx).unwrap();
        assert_ne!(d.outline, Gesture::Inkml(xml).draw(pen).unwrap().outline);
        d.svg(160)
    };
    [
        (
            "angle",
            case(
                broad,
                Effects {
                    variable_angle: true,
                    ..Default::default()
                },
            ),
        ),
        (
            "becs",
            case(
                point,
                Effects {
                    tines: Some(Tines {
                        up_ratio: 0.18,
                        bias: 0.35,
                        release_ms: 32.,
                    }),
                    ..Default::default()
                },
            ),
        ),
        (
            "debit",
            case(
                point,
                Effects {
                    flow,
                    ..Default::default()
                },
            ),
        ),
        (
            "gouttes",
            case(
                point,
                Effects {
                    start_drop: 5.4,
                    end_drop: 5.1,
                    ..Default::default()
                },
            ),
        ),
        (
            "debit-gouttes",
            case(
                point,
                Effects {
                    flow,
                    start_drop: 4.2,
                    end_drop: 3.8,
                    ..Default::default()
                },
            ),
        ),
        (
            "bezier",
            case(
                broad,
                Effects {
                    smooth: 3.,
                    ..Default::default()
                },
            ),
        ),
    ]
}
