//! Port partiel de grow, fitRadius et tryStem d’Initialis (Azlen Elza).
//! Voir LICENSES/Initialis-MIT.txt. Les budgets sont des nombres de pas.
use super::{Rng, field::Field};
use kurbo::{Point, Vec2};
use std::f64::consts::TAU;
use std::fmt::Write;

fn axis(angle: f64) -> Vec2 {
    Vec2::from_angle(angle)
}

fn fit_radius(f: &Field, p: Point, dir: f64, sign: f64, min: f64, need: f64) -> f64 {
    let n = axis(dir).turn_90() * sign;
    let mut r = min * 6.;
    while r > min {
        let center = p + n * r;
        if [0.9, 1.7, 2.6, 3.5].iter().all(|a| {
            let radial = axis(dir + sign * a).turn_90() * -sign;
            f.at(center + radial * r) >= need
        }) {
            return r;
        }
        r /= 1.35;
    }
    min
}

#[derive(Clone, Copy)]
struct Stem {
    origin: Point,
    angle: f64,
    sign: f64,
    width: f64,
    steps: usize,
}

impl Stem {
    fn grow(self, f: &Field, fine: bool) -> Vec<Point> {
        let (step, min, need) = if fine { (1., 2.8, 2.) } else { (1.8, 5.8, 3.) };
        let mut path = vec![self.origin];
        let mut p = self.origin;
        let mut dir = self.angle;
        let mut radius = min;
        for i in 0..self.steps {
            if i % 3 == 0 {
                radius = fit_radius(f, p, dir, self.sign, min, need);
            }
            let age = (i as f64 / (self.steps as f64 * 0.36)).min(1.);
            let turn = self.sign * step / radius * (0.12 + 0.88 * age * age);
            let chosen = (0_i32..15).find_map(|k| {
                let deviation =
                    ((k + 1) / 2) as f64 * 0.075 * if k % 2 == 1 { self.sign } else { -self.sign };
                let a = dir + turn + deviation;
                let v = axis(a);
                let next = p + v * step;
                // Une branche peut démarrer sur sa tige mère. Le reste de la
                // pousse évite aussi ses propres points, sauf les plus récents.
                let too_close = path[..path.len().saturating_sub(5)]
                    .iter()
                    .any(|q| q.distance(next) < 2.2 * step);
                if too_close
                    || (i > 1 && f.at(next) < need)
                    || f.at(p + v * (step + need)) < need - 1.
                {
                    return None;
                }
                Some((a, next))
            });
            let Some((a, next)) = chosen else { break };
            dir = a;
            p = next;
            path.push(p);
            if (dir - self.angle).abs() > 1.4 * TAU {
                break;
            }
        }
        path
    }
}

// Ruban fermé à largeur décroissante. Les milieux des arêtes assurent la
// continuité des tangentes entre les petites quadratiques successives.
fn ribbon(out: &mut String, pts: &[Point], width: f64) {
    let last = pts.len() - 1;
    let offset = |i: usize, sign: f64| {
        let v = pts[(i + 1).min(last)] - pts[i.saturating_sub(1)];
        pts[i]
            + v.normalize().turn_90() * (sign * width * 0.5 * (1. - 0.68 * i as f64 / last as f64))
    };
    let start = offset(0, 1.);
    write!(out, r#"<path d="M{:.2} {:.2}"#, start.x, start.y).unwrap();
    for sign in [1., -1.] {
        let side = |i| offset(if sign > 0. { i } else { last - i }, sign);
        if sign < 0. {
            let p = side(0);
            write!(out, "L{:.2} {:.2}", p.x, p.y).unwrap();
        }
        for i in 1..last {
            let c = side(i);
            let p = if i + 1 == last {
                side(last)
            } else {
                c.lerp(side(i + 1), 0.5)
            };
            write!(out, "Q{:.2} {:.2} {:.2} {:.2}", c.x, c.y, p.x, p.y).unwrap();
        }
    }
    out.push_str("Z\"/>\n");
}

fn leaf(out: &mut String, f: &mut Field, p: Point, angle: f64, length: f64, color: &str) {
    let v = axis(angle);
    let mut l = length;
    while l >= 4.5 {
        let mid = p + v * (l * 0.5);
        let tip = p + v * l;
        if f.at(mid) > l * 0.22 + 1. && f.at(tip) >= 2. && f.at(p + v * (0.75 * l)) >= l * 0.2 + 1.
        {
            let n = v.turn_90() * l;
            let a = mid + n * 0.39;
            let b = mid - n * 0.32;
            writeln!(out,r#"<path fill="{color}" d="M{:.2} {:.2}Q{:.2} {:.2} {:.2} {:.2}Q{:.2} {:.2} {:.2} {:.2}Z"/>"#,
                p.x,p.y,a.x,a.y,tip.x,tip.y,b.x,b.y,p.x,p.y).unwrap();
            let vein = mid + v * (l * 0.27);
            let edge = mid + n * 0.06;
            writeln!(
                out,
                r#"<path d="M{:.2} {:.2}Q{:.2} {:.2} {:.2} {:.2}Z"/>"#,
                p.x, p.y, edge.x, edge.y, vein.x, vein.y
            )
            .unwrap();
            f.stamp(mid, l * 0.18);
            f.stamp(tip, 0.);
            break;
        }
        l *= 0.84;
    }
}

/// Les premiers départs cherchent les abords des attaques et fins de traits.
/// Les suivants partent du bord le plus proche d’une grande lacune.
pub(super) fn grow(
    f: &mut Field,
    tips: &[Point],
    rng: &mut Rng,
    fine: bool,
    leaf_color: &str,
) -> String {
    let mut out = String::new();
    let mut starts = Vec::new();
    if !fine {
        for &tip in tips.iter().take(24) {
            let offset = TAU * rng.next();
            let angle = (0..16)
                .map(|k| offset + k as f64 * TAU / 16.)
                .max_by_key(|a| f.at(tip + axis(*a) * 17.) as u8)
                .unwrap();
            if let Some(origin) = (0..15)
                .map(|k| tip + axis(angle) * k as f64)
                .find(|p| f.at(*p) >= 1.)
            {
                starts.push((origin, angle));
            }
        }
        starts.reverse();
    }
    let mut branch: Option<Stem> = None;
    let limit = if fine { 16 } else { 22 };
    for _ in 0..limit {
        let child = branch.take();
        let stem = if let Some(s) = child {
            s
        } else {
            let start = starts
                .pop()
                .filter(|(p, a)| f.at(*p) > 0. && f.at(*p + axis(*a) * 6.) >= 4.);
            let (origin, angle) = if let Some(pair) = start {
                pair
            } else {
                let (gap, d) = f.gap();
                if d < if fine { 4. } else { 9. } {
                    break;
                }
                let angle = TAU * rng.next();
                let mut origin = gap;
                for _ in 0..36 {
                    let p = origin - axis(angle);
                    if f.at(p) < if fine { 2. } else { 1. } {
                        break;
                    }
                    origin = p;
                }
                (origin, angle)
            };
            let sign =
                if f.at(origin + axis(angle + 1.) * 10.) > f.at(origin + axis(angle - 1.) * 10.) {
                    1.
                } else {
                    -1.
                };
            Stem {
                origin,
                angle,
                sign,
                width: if fine { 0.95 } else { 2.25 },
                steps: if fine { 48 } else { 72 },
            }
        };
        let pts = stem.grow(f, fine);
        if pts.len() < 7 {
            f.stamp(stem.origin, 1.);
            continue;
        }
        ribbon(&mut out, &pts, stem.width);
        let tip = pts[pts.len() - 1];
        let radius = if fine { 0.82 } else { 1.65 };
        writeln!(
            out,
            r#"<circle cx="{:.2}" cy="{:.2}" r="{radius}"/>"#,
            tip.x, tip.y
        )
        .unwrap();
        if fine {
            // Petites perles sur le bord convexe du fil.
            for i in (3..pts.len() - 1).step_by(4) {
                let tangent = (pts[i + 1] - pts[i - 1]).normalize();
                let bead = pts[i] - tangent.turn_90() * stem.sign * 1.65;
                if f.at(bead) >= 2. {
                    writeln!(
                        out,
                        r#"<circle cx="{:.2}" cy="{:.2}" r="0.46"/>"#,
                        bead.x, bead.y
                    )
                    .unwrap();
                }
            }
        } else {
            if child.is_none() {
                let p = stem.origin;
                writeln!(out, r#"<circle cx="{:.2}" cy="{:.2}" r="2.15"/>"#, p.x, p.y).unwrap();
            }
            if child.is_none() && pts.len() > 23 {
                let i = pts.len() / 3;
                let angle = (pts[i + 1] - pts[i - 1]).atan2() - stem.sign * 1.1;
                if f.at(pts[i] + axis(angle) * 7.) >= 4. {
                    branch = Some(Stem {
                        origin: pts[i],
                        angle,
                        sign: -stem.sign,
                        width: 1.55,
                        steps: 32,
                    });
                }
            }
            for i in (5..pts.len() - 2).step_by(6) {
                let dir = (pts[i + 1] - pts[i - 1]).atan2();
                let side = if i % 12 == 5 { -1. } else { 1. };
                leaf(
                    &mut out,
                    f,
                    pts[i],
                    dir + side * 0.97,
                    10. + 7. * rng.next(),
                    leaf_color,
                );
            }
        }
        for &p in pts.iter().step_by(2) {
            f.stamp(p, stem.width * 0.45);
        }
        f.stamp(tip, radius);
    }
    if !fine {
        // Comme dans Initialis, finir par les plus grands vides encore libres.
        for _ in 0..18 {
            let (p, d) = f.gap();
            if d < 8. {
                break;
            }
            let r = (d * 0.52).min(7.);
            writeln!(
                out,
                r#"<g transform="translate({:.2} {:.2}) scale({r:.2})">"#,
                p.x, p.y
            )
            .unwrap();
            for angle in [0, 60, 120, 180, 240, 300] {
                writeln!(out,r#"<path transform="rotate({angle})" d="M0 -.22Q-.48 -.81 0 -1Q.48 -.81 0 -.22Z"/>"#).unwrap();
            }
            writeln!(out, r#"<circle r=".24" fill="{leaf_color}"/></g>"#).unwrap();
            f.stamp(p, r);
        }
    }
    out
}
