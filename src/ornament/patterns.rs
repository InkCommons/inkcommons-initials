//! Semis dans les contreformes et tresse bicolore à deux brins.
use super::{Rng, field::Field};
use kurbo::Point;
use std::fmt::Write;

const SPACING: f64 = 10.;

fn poisson(field: &Field, rng: &mut Rng) -> Vec<(Point, f64)> {
    // Tirage avec rejet sur toute la case, y compris les poches disjointes.
    let mut points = Vec::<(Point, f64)>::new();
    for _ in 0..4800 {
        let p = Point::new(46. + 164. * rng.next(), 46. + 164. * rng.next());
        let r = 1.3 + rng.next() * 1.8;
        if field.at(p) >= r + 2.
            && points
                .iter()
                .all(|(q, _)| q.distance_squared(p) >= SPACING * SPACING)
        {
            points.push((p, r));
        }
    }
    points
}

pub(super) fn stars(field: &Field, rng: &mut Rng) -> String {
    let mut out = String::new();
    for (p, r) in poisson(field, rng) {
        if r < 1.9 {
            writeln!(out, r#"<circle cx="{:.2}" cy="{:.2}" r="0.95"/>"#, p.x, p.y).unwrap();
        } else {
            writeln!(out,r#"<path transform="translate({:.2} {:.2}) scale({r:.2})" d="M0 -1Q.1 -.1 1 0Q.1 .1 0 1Q-.1 .1 -1 0Q-.1 -.1 0 -1Z"/>"#,p.x,p.y).unwrap();
        }
    }
    out
}

// Une demi-onde cubique par cellule. Le brin du dessous s’interrompt de
// chaque côté du croisement. Les deux couleurs s’échangent à chaque cellule.
fn strand(count: usize, first: bool, phase: bool) -> String {
    let mut path = String::new();
    let w = 216. / count as f64;
    for i in 0..count {
        let sign = if (i % 2 == 0) == first { 1. } else { -1. };
        let at = |t: f64| 10. + sign * 2.7 * (1. - 6. * t * t + 4. * t * t * t);
        let slope = |t: f64| sign * 2.7 * 12. * t * (t - 1.);
        let x = |t: f64| 20. + (i as f64 + t) * w;
        let mut part = |a: f64, b: f64| {
            let h = (b - a) / 3.;
            let l = at(a);
            let r = at(b);
            let c = l + h * slope(a);
            let d = r - h * slope(b);
            write!(path,"M{:.2} {:.2}C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}V{:.2}C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}Z",
                x(a),l-0.8,x(a+h),c-0.8,x(b-h),d-0.8,x(b),r-0.8,r+0.8,
                x(b-h),d+0.8,x(a+h),c+0.8,x(a),l+0.8).unwrap();
        };
        if ((i % 2 == 0) == first) == phase {
            part(0., 1.);
        } else {
            part(0., 0.365);
            part(0.635, 1.);
        }
    }
    path
}

pub(super) fn braid(rng: &mut Rng, gold: &str, frame: &str) -> String {
    let count = 10 + 2 * (rng.next() * 3.) as usize;
    let phase = rng.next() < 0.5;
    let a = strand(count, true, phase);
    let b = strand(count, false, phase);
    let mut out = String::new();
    for angle in [0, 90, 180, 270] {
        writeln!(
            out,
            r##"<g transform="rotate({angle} 128 128)">
<path fill="{gold}" d="{a}"/>
<path fill="#fff2cf" d="{b}"/>
<path d="M11 4L18 11L11 18L4 11Z M18 6L22 10L18 14L14 10Z M238 6L242 10L238 14L234 10Z"/>
<circle cx="11" cy="11" r="3" fill="{frame}"/><circle cx="11" cy="11" r="1.6" fill="#fff2cf"/>
</g>"##
        )
        .unwrap();
    }
    out
}

#[test]
fn semis_espaces_dans_deux_poches_avec_ilot() {
    use super::field::{Map, Zone};
    let path = kurbo::BezPath::from_svg(
        "M30 30H220V220H30Z M45 45V180H125V45Z M145 60V210H180V60Z M60 80H100V105H60Z",
    )
    .unwrap();
    let map = Map::new(&path);
    let field = map.field(Zone::Counter);
    let points = poisson(&field, &mut Rng(56));
    assert!(points.iter().any(|(p, _)| p.x < 125.));
    assert!(points.iter().any(|(p, _)| p.x > 145.));
    for (i, (p, r)) in points.iter().enumerate() {
        assert!(field.at(*p) >= r + 2.);
        assert!(!(60.0..=100.0).contains(&p.x) || !(80.0..=105.0).contains(&p.y));
        assert!(points[..i].iter().all(|(q, _)| p.distance(*q) >= SPACING));
    }
}

#[test]
fn dessus_et_dessous_alternes() {
    for phase in [true, false] {
        let a = kurbo::BezPath::from_svg(&strand(12, true, phase)).unwrap();
        let b = kurbo::BezPath::from_svg(&strand(12, false, phase)).unwrap();
        use kurbo::Shape;
        for i in 0..12 {
            let at = Point::new(29. + 18. * i as f64, 10.);
            assert_eq!(a.contains(at), (i % 2 == 0) == phase);
            assert_ne!(a.contains(at), b.contains(at));
        }
    }
}
