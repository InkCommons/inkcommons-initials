use inkcommons_initials::{
    Effects, Error, Gesture, Pen,
    initial::{Initial, Palette, matches_companion},
    ornament::Ornaments,
    regularize::{self, HandOrnament, Regularization},
};
use kurbo::Point;
use roxmltree::Document;

const SAMPLE: &str = include_str!("../examples/volute.inkml");
const MIXED: &str = include_str!("../examples/O-volute.inkml");
const SETTINGS: Regularization = Regularization {
    radius: 17.,
    tolerance: 3.,
};
const PEN: Pen = Pen::Pointed {
    min_width: 1.4,
    max_width: 14.,
};

fn axes(xml: &str, settings: Regularization) -> Vec<Vec<Point>> {
    Gesture::Inkml(xml)
        .regularize(settings)
        .unwrap()
        .centerlines()
        .map(|s| s.collect())
        .collect()
}

#[test]
fn limiter_le_deplacement_et_preserver_chaque_direction() {
    let brut = axes(
        SAMPLE,
        Regularization {
            tolerance: 0.,
            ..SETTINGS
        },
    );
    let clean = axes(SAMPLE, SETTINGS);
    assert_eq!(brut.len(), 9);
    assert_eq!(clean.len(), brut.len());
    let length = |p: &[Point]| p.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>();
    for (a, b) in brut.iter().zip(&clean) {
        assert_eq!(a.len(), b.len());
        assert_eq!(a.first(), b.first());
        assert_eq!(a.last(), b.last());
        for (u, v) in a.iter().zip(b) {
            assert!(u.distance(*v) <= SETTINGS.tolerance + 1e-10);
        }
        for (u, v) in a.windows(2).zip(b.windows(2)) {
            assert!((u[1] - u[0]).dot(v[1] - v[0]) > 0.);
        }
    }
    assert!(length(&clean[0]) < 0.97 * length(&brut[0]));
    assert_eq!(clean, axes(SAMPLE, SETTINGS));
}

#[test]
fn angles_retours_pauses_et_leves() {
    let xml = r#"<ink xmlns="http://www.w3.org/2003/InkML">
    <trace>0 0,10 0,20 0,20 10,20 20,20 10,20 0</trace>
    <trace type="penUp">20 0,90 0</trace>
    <trace>90 0,95 2,95 2,100 0</trace><trace>100 0</trace>
    <trace>0 0,1.5 0,22 0,23 0</trace></ink>"#;
    let lines = axes(xml, SETTINGS);
    assert_eq!(lines.len(), 4);
    assert_eq!(
        lines,
        axes(
            xml,
            Regularization {
                tolerance: 0.,
                ..SETTINGS
            }
        )
    );
    let svg = regularize::svg(xml, PEN, Effects::default(), SETTINGS).unwrap();
    assert!(svg.contains("data-traces=\"0 1 2 3\""));
    assert_eq!(svg.matches("<path ").count(), 4);
}

#[test]
fn conserver_la_source_et_desactiver_le_filtre() {
    let xml = format!("{}\r\n<!-- original -->", SAMPLE.replace('\n', "\r\n"));
    let g = Gesture::Inkml(&xml);
    let unchanged = g
        .regularize(Regularization {
            tolerance: 0.,
            ..SETTINGS
        })
        .unwrap();
    assert_eq!(unchanged.source(), g);
    for pen in [
        PEN,
        Pen::Broad {
            width: 7.,
            thickness: 0.9,
            angle_deg: 30.,
        },
        Pen::Brush {
            width: 9.,
            taper: 0.1,
        },
    ] {
        let d = unchanged.draw(pen, Effects::default()).unwrap();
        assert_eq!(d.source, g);
        assert_eq!(d.outline, g.draw(pen).unwrap().outline);
    }
    let svg = regularize::svg(&xml, PEN, Effects::default(), SETTINGS).unwrap();
    assert!(matches_companion(&svg, "ornement", &xml));
    assert!(!matches_companion(&svg, "ornement", SAMPLE));
    assert!(!svg.contains("<trace") && !svg.contains("stroke-width"));
}

#[test]
fn selection_manuelle_independante_de_la_lettre() {
    let xml = r#"<ink xmlns="http://www.w3.org/2003/InkML">
    <trace>1 2,6 3,12 2</trace><trace>0 0,20 0</trace>
    <trace>1 8,5 9,10 8</trace><trace>0 0,0 10</trace></ink>"#;
    let make = |settings| {
        Initial::with_hand(
            "essai",
            xml,
            PEN,
            Effects::default(),
            HandOrnament {
                pen: PEN,
                effects: Effects::default(),
                settings,
                traces: &[2, 0],
            },
        )
        .unwrap()
    };
    let initial = make(SETTINGS);
    let svg = initial.svg(Palette::Azur);
    let brut = make(Regularization {
        tolerance: 0.,
        ..SETTINGS
    })
    .svg(Palette::Azur);
    let path = |svg: &str, id: &str| {
        let doc = Document::parse(svg).unwrap();
        let n = doc
            .descendants()
            .find(|n| n.attribute("id") == Some(id))
            .unwrap();
        n.descendants()
            .find_map(|p| p.attribute("d"))
            .unwrap()
            .to_string()
    };
    assert_eq!(initial.companion(), xml);
    assert_eq!(path(&svg, "lettre"), path(&brut, "lettre"));
    assert_ne!(path(&svg, "trait-0"), path(&brut, "trait-0"));
    assert_eq!(svg.matches("data-traces=\"1 3\"").count(), 2);
    assert!(svg.contains("data-traces=\"0 2\""));
    assert!(svg.find("id=\"trait-0\"") < svg.find("id=\"trait-2\""));
    let auto = initial.svg_with(Palette::Azur, Ornaments::all(7));
    assert!(matches_companion(&auto, "essai", xml));
    assert_eq!(path(&auto, "trait-0"), path(&svg, "trait-0"));
}

#[test]
fn refuser_les_parametres_invalides() {
    for (radius, tolerance) in [
        (0., 1.),
        (-1., 1.),
        (1., -1.),
        (1., f64::NAN),
        (f64::INFINITY, 1.),
    ] {
        assert!(matches!(
            Gesture::Inkml(SAMPLE).regularize(Regularization { radius, tolerance }),
            Err(Error::InvalidRegularization)
        ));
    }
    for traces in [&[][..], &[1, 1], &[11], &(0..11).collect::<Vec<_>>()] {
        let hand = HandOrnament {
            traces,
            pen: PEN,
            effects: Effects::default(),
            settings: SETTINGS,
        };
        assert!(matches!(
            Initial::with_hand("essai", MIXED, PEN, Effects::default(), hand),
            Err(Error::InvalidSelection)
        ));
    }
}
