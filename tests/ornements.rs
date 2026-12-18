use inkcommons_initials::{
    Effects, Pen,
    initial::{Initial, Palette, matches_companion},
    ornament::Ornaments,
};
use roxmltree::Document;

const MASTER: &str = "ductus-v1/lombardes/B/principale";
const INK: &str = include_str!("../examples/B-azur.inkml");
const PEN: Pen = Pen::Pointed {
    min_width: 1.4,
    max_width: 18.,
};

fn group<'a>(svg: &'a str, id: &str) -> &'a str {
    let doc = Document::parse(svg).unwrap();
    let node = doc
        .descendants()
        .find(|n| n.attribute("id") == Some(id))
        .unwrap();
    &svg[node.range()]
}

#[test]
fn graine_reproductible_et_geste_inchange() {
    let initial = Initial::new(MASTER, INK, PEN, Effects::default()).unwrap();
    let render = |seed| initial.svg_with(Palette::Azur, Ornaments::all(seed));
    let svg = render(42);
    assert_eq!(svg, render(42));
    let other = render(43);
    for id in ["filigrane", "rinceaux", "semis"] {
        assert!(group(&svg, id).contains("<path"));
        assert_ne!(group(&svg, id), group(&other, id));
    }
    let plain = initial.svg(Palette::Azur);
    for id in ["lettre", "contreformes", "cadre", "fond"] {
        assert_eq!(group(&plain, id), group(&svg, id));
    }
    assert!(matches_companion(&svg, MASTER, INK));
    assert!(!svg.contains("<image") && !svg.contains("stroke-width") && !svg.contains("NaN"));
}

#[test]
fn quatre_familles_independantes() {
    let initial = Initial::new(MASTER, INK, PEN, Effects::default()).unwrap();
    let all = Ornaments::all(7);
    let render = |o| initial.svg_with(Palette::Or, o);
    let svg = render(all);
    let a = render(Ornaments {
        poisson: false,
        filigree: false,
        ..all
    });
    let b = render(Ornaments {
        vines: false,
        braid: false,
        ..all
    });
    for (id, on, off) in [
        ("filigrane", &b, &a),
        ("semis", &b, &a),
        ("entrelacs", &a, &b),
        ("rinceaux", &a, &b),
    ] {
        assert_eq!(group(&svg, id), group(on, id));
        assert!(!off.contains(&format!("id=\"{id}\"")));
    }
}

#[test]
fn pas_de_semis_sans_contreforme() {
    let ink = r#"<ink xmlns="http://www.w3.org/2003/InkML"><trace>0 0,10 80,20 0</trace></ink>"#;
    let initial = Initial::new(
        "test",
        ink,
        PEN,
        Effects {
            smooth: 0.1,
            ..Default::default()
        },
    )
    .unwrap();
    let svg = initial.svg_with(Palette::Vermillon, Ornaments::all(u32::MAX));
    let semis = group(&svg, "semis");
    assert!(!semis.contains("<circle") && !semis.contains("<path"));
}

#[test]
fn chaque_motif_est_visible_sur_sa_surface() {
    use resvg::{tiny_skia, usvg};

    let initial = Initial::new(MASTER, INK, PEN, Effects::default()).unwrap();
    let render = |options| {
        let svg = initial.svg_with(Palette::Azur, options);
        let tree = usvg::Tree::from_str(&svg, &Default::default(), &Default::default()).unwrap();
        let mut pixels = tiny_skia::Pixmap::new(512, 512).unwrap();
        resvg::render(&tree, Default::default(), &mut pixels.as_mut());
        pixels
    };
    let none = Ornaments {
        seed: 42,
        vines: false,
        filigree: false,
        poisson: false,
        braid: false,
    };
    let base = render(none);
    // En azur, le cadre et les contreformes sont tous deux vermillon.
    // Les positions des pixels permettent de distinguer les deux surfaces.
    for (name, options, color) in [
        (
            "rinceaux",
            Ornaments {
                vines: true,
                ..none
            },
            [21, 59, 106],
        ),
        (
            "filigrane",
            Ornaments {
                filigree: true,
                ..none
            },
            [255, 242, 207],
        ),
        (
            "semis",
            Ornaments {
                poisson: true,
                ..none
            },
            [173, 56, 40],
        ),
        (
            "entrelacs",
            Ornaments {
                braid: true,
                ..none
            },
            [173, 56, 40],
        ),
    ] {
        let image = render(options);
        let mut visible = 0;
        for (i, (a, b)) in base.pixels().iter().zip(image.pixels()).enumerate() {
            if a == b {
                continue;
            }
            let (x, y) = (i % 512, i / 512);
            let frame = !(42..470).contains(&x) || !(42..470).contains(&y);
            assert_eq!(frame, options.braid, "{name} à ({x}, {y})");
            if [a.red(), a.green(), a.blue()] == color {
                visible += 1;
            }
        }
        assert!(
            visible > 100,
            "{name} ne modifie que {visible} pixels de la surface attendue"
        );
    }
}
