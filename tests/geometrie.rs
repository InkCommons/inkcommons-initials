use inkcommons_initials::{Gesture, Pen, cursive::PenPoint};
use kurbo::{BezPath, PathEl, Point, Shape, Vec2};
use std::f64::consts::TAU;

const BROAD: Pen = Pen::Broad {
    width: 10.0,
    thickness: 1.0,
    angle_deg: 30.0,
};

fn line(x: f64, y: f64) -> [PenPoint; 2] {
    [
        PenPoint {
            pressure: 1.,
            ..Default::default()
        },
        PenPoint {
            x,
            y,
            pen_down: 1,
            pressure: 1.,
            ..Default::default()
        },
    ]
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} au lieu de {expected}"
    );
}

// Vérification indépendante du moteur booléen, sur les arêtes effectivement publiées.
fn intersects(a: Point, b: Point, c: Point, d: Point) -> bool {
    if a.x.max(b.x) < c.x.min(d.x)
        || c.x.max(d.x) < a.x.min(b.x)
        || a.y.max(b.y) < c.y.min(d.y)
        || c.y.max(d.y) < a.y.min(b.y)
    {
        return false;
    }
    let side = |p: Point, q: Point, r: Point| (q - p).cross(r - p);
    side(a, b, c) * side(a, b, d) <= 0. && side(c, d, a) * side(c, d, b) <= 0.
}

fn rings(path: &BezPath) -> Vec<Vec<Point>> {
    let mut rings = Vec::new();
    let mut points = Vec::new();
    for &el in path.elements() {
        match el {
            PathEl::MoveTo(p) => {
                assert!(points.is_empty());
                points.push(p);
            }
            PathEl::LineTo(p) => points.push(p),
            PathEl::ClosePath => {
                assert!(points.len() >= 3);
                rings.push(std::mem::take(&mut points));
            }
            _ => panic!("Segment non polygonal"),
        }
    }
    assert!(points.is_empty() && !rings.is_empty());
    let mut edges = Vec::new();
    for (r, ring) in rings.iter().enumerate() {
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            assert_ne!(a, b);
            assert!(a.is_finite());
            for &(s, j, c, d) in &edges {
                if r == s && (i == j + 1 || (j == 0 && i + 1 == ring.len())) {
                    continue;
                }
                assert!(
                    !intersects(a, b, c, d),
                    "Intersection entre {a:?} {b:?} et {c:?} {d:?}"
                );
            }
            edges.push((r, i, a, b));
        }
    }
    rings
}

#[test]
fn projections_de_la_plume_a_trente_degres() {
    // Axe y descendant. Les deux diagonales distinguent le signe de l’angle.
    for angle in [0_f64, 90., 45., -45., -30.] {
        let v = Vec2::from_angle(-angle.to_radians());
        let points = line(v.x * 80., v.y * 80.);
        let path = Gesture::Cursive(&points).draw(BROAD).unwrap().outline;
        let ring = rings(&path).remove(0);
        let normal = Vec2::new(-v.y, v.x);
        let projections = ring.iter().map(|p| normal.dot(p.to_vec2()));
        let span = projections.clone().fold(f64::NEG_INFINITY, f64::max)
            - projections.fold(f64::INFINITY, f64::min);
        let delta = (angle - 30.).to_radians();
        let width = 10. * delta.sin().abs() + delta.cos().abs();
        near(span, width, 0.003);
        near(path.area().abs(), 10. + 80. * width, 0.15);
    }
}

fn contrast(rings: &[Vec<Point>], width: f64, thin_limit: f64) {
    assert_eq!(rings.len(), 2);
    // Écart entre les deux droites d’appui de la boucle et de sa contreforme.
    let gap = |angle: f64| {
        let axis = Vec2::from_angle(-angle.to_radians());
        let support = |ring: &[Point]| {
            ring.iter()
                .map(|p| p.to_vec2().dot(axis))
                .fold(f64::NEG_INFINITY, f64::max)
        };
        support(&rings[0]) - support(&rings[1])
    };
    for angle in [30., 210.] {
        near(gap(angle), width, width * 0.01);
        let thin = gap(angle + 90.);
        assert!(thin > 0. && thin < thin_limit, "Délié de {thin}");
    }
}

#[test]
fn cercle_avec_contreforme() {
    let points: Vec<_> = (0..=360)
        .map(|i| {
            let v = Vec2::from_angle(TAU * i as f64 / 360.) * 50.;
            PenPoint {
                x: v.x,
                y: v.y,
                pen_down: u8::from(i != 0),
                ..Default::default()
            }
        })
        .collect();
    let path = Gesture::Cursive(&points).draw(BROAD).unwrap().outline;
    assert!(!path.contains(Point::ORIGIN));
    assert!(path.contains((50., 0.).into()));
    contrast(&rings(&path), 10., 1.4);
}

#[test]
fn o_de_cursive_ferme_avec_pleins_et_delies() {
    let xml = include_str!("../examples/o.inkml");
    let pen = Pen::Broad {
        width: 0.155,
        thickness: 0.015,
        angle_deg: 30.,
    };
    let drawing = Gesture::Inkml(xml).draw(pen).unwrap();
    contrast(&rings(&drawing.outline), 0.155, 0.030);
    assert!(
        !drawing
            .outline
            .contains(drawing.outline.bounding_box().center())
    );
    let svg = drawing.svg(256);
    assert_eq!(svg, include_str!("../examples/o.svg"));
    assert_eq!(svg.matches("<path ").count(), 1);
    assert!(svg.contains("fill=") && !svg.contains("stroke"));
}

#[test]
fn croisement_repassage_et_simplification() {
    let xml = r#"<ink xmlns="http://www.w3.org/2003/InkML"><trace>0 0, 60 60, 0 60, 60 0</trace><trace>0 0, 60 60</trace></ink>"#;
    for pen in [
        BROAD,
        Pen::Pointed {
            min_width: 1.,
            max_width: 8.,
        },
        Pen::Brush {
            width: 10.,
            taper: 0.2,
        },
    ] {
        let path = Gesture::Inkml(xml).draw(pen).unwrap().outline;
        assert!(path.contains((30., 30.).into()));
        rings(&path);
    }
    let simple = Gesture::Cursive(&line(60., 0.))
        .draw(BROAD)
        .unwrap()
        .outline;
    let repeated = Gesture::Inkml(
        r#"<ink xmlns="http://www.w3.org/2003/InkML"><trace>0 0, 20 0, 60 0, 0 0</trace></ink>"#,
    )
    .draw(BROAD)
    .unwrap()
    .outline;
    assert_eq!(rings(&simple)[0].len(), rings(&repeated)[0].len());
    near(repeated.area(), simple.area(), 1e-8);
}

#[test]
fn pression_variable_et_effilements_par_trait() {
    let mut points = line(100., 0.);
    points[0].pressure = 0.;
    let pen = Pen::Pointed {
        min_width: 2.,
        max_width: 10.,
    };
    let path = Gesture::Cursive(&points).draw(pen).unwrap().outline;
    let bounds = path.bounding_box();
    near(bounds.x0, -1., 0.001);
    near(bounds.x1, 105., 0.001);
    assert!(!path.contains((5., 2.).into()) && path.contains((95., 4.).into()));
    let brush = Pen::Brush {
        width: 10.,
        taper: 0.25,
    };
    let mut strokes = line(100., 0.).to_vec();
    strokes.extend(line(100., 0.).map(|mut p| {
        p.y = 25.;
        p
    }));
    let path = Gesture::Cursive(&strokes).draw(brush).unwrap().outline;
    assert_eq!(rings(&path).len(), 2);
    near(path.bounding_box().width(), 100., 0.001);
    for y in [0., 25.] {
        for x in [2., 98.] {
            assert!(path.contains((x, y).into()));
            assert!(!path.contains((x, y + 1.).into()));
        }
        assert!(path.contains((50., y + 4.9).into()));
    }
}

#[test]
fn contours_simples_sur_les_gestes_simules_de_cursive() {
    use inkcommons_initials::cursive::{FrenchHand, FrenchStyle, layout_french_hand};
    for (text, hand, pen) in [
        (
            "R",
            FrenchHand::Anglaise1900,
            Pen::Pointed {
                min_width: 0.009,
                max_width: 0.16,
            },
        ),
        (
            "S",
            FrenchHand::Ronde,
            Pen::Brush {
                width: 0.18,
                taper: 0.13,
            },
        ),
        (
            "É",
            FrenchHand::Anglaise1900,
            Pen::Broad {
                width: 0.09,
                thickness: 0.01,
                angle_deg: 30.,
            },
        ),
    ] {
        let points =
            layout_french_hand(text, 7, &hand.pen(), &FrenchStyle::default(), hand).unwrap();
        let drawing = Gesture::Cursive(&points).draw(pen).unwrap();
        rings(&drawing.outline);
    }
}

#[test]
fn pinceau_avec_pression_decroissante_pendant_attaque() {
    // Une pression déjà nulle à la fin de l’attaque ne doit pas effacer son début.
    let [start, mut end] = line(100., 0.);
    end.pressure = 0.;
    let mid = PenPoint { x: 25., ..end };
    let pen = Pen::Brush {
        width: 10.,
        taper: 0.25,
    };
    let path = Gesture::Cursive(&[start, mid, end])
        .draw(pen)
        .unwrap()
        .outline;
    assert!(path.contains((12.5, 1.2).into()));
    assert!(!path.contains((12.5, 1.3).into()));
}

fn check_rounding(gesture: Gesture<'_>, pen: Pen, tolerance: f64) -> Vec<Vec<Point>> {
    use inkcommons_initials::Effects;
    let original = gesture.draw(pen).unwrap().outline;
    let rounded = gesture
        .draw_with(
            pen,
            Effects {
                smooth: tolerance,
                ..Default::default()
            },
        )
        .unwrap()
        .outline;
    let vertices: Vec<_> = original
        .elements()
        .iter()
        .filter_map(|el| match el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => Some(*p),
            _ => None,
        })
        .collect();
    let mut prev = Point::ORIGIN;
    let mut count = 0;
    for &el in rounded.elements() {
        match el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => prev = p,
            PathEl::QuadTo(c, p) => {
                assert_eq!(c, vertices[count]);
                assert!(prev.distance(c) <= tolerance + 1e-10);
                assert!(p.distance(c) <= tolerance + 1e-10);
                prev = p;
                count += 1;
            }
            PathEl::ClosePath => (),
            _ => panic!("Courbe inattendue"),
        }
    }
    assert_eq!(count, vertices.len());
    let mut flat = BezPath::new();
    kurbo::flatten(rounded.iter(), tolerance / 40., |el| flat.push(el));
    rings(&flat)
}

#[test]
fn arrondis_bornes_sans_intersection_et_contreformes_conservees() {
    for angle in [0_f64, 90., 45., -45.] {
        let v = Vec2::from_angle(angle.to_radians()) * 80.;
        check_rounding(Gesture::Cursive(&line(v.x, v.y)), BROAD, 0.2);
    }
    let circle: Vec<_> = (0..=180)
        .map(|i| {
            let v = Vec2::from_angle(TAU * i as f64 / 180.) * 50.;
            PenPoint {
                x: v.x,
                y: v.y,
                pen_down: u8::from(i != 0),
                ..Default::default()
            }
        })
        .collect();
    contrast(
        &check_rounding(Gesture::Cursive(&circle), BROAD, 0.02),
        10.,
        1.4,
    );
    let pen = Pen::Broad {
        width: 0.155,
        thickness: 0.015,
        angle_deg: 30.,
    };
    let o = Gesture::Inkml(include_str!("../examples/o.inkml"));
    contrast(&check_rounding(o, pen, 0.0005), 0.155, 0.030);
    let crossing = Gesture::Inkml(
        r#"<ink xmlns="http://www.w3.org/2003/InkML"><trace>0 0,60 60,0 60,60 0</trace></ink>"#,
    );
    check_rounding(crossing, BROAD, 12.);
}
