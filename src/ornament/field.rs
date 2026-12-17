//! Champ de dégagement adapté de field.js, Initialis, Azlen Elza (MIT).
//! Une cellule par unité du dessin. Seul le calcul utilise une grille.
use kurbo::{BezPath, PathEl, Point};

const N: usize = 256;
const CAP: u8 = 32;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Zone {
    Blocked,
    Ground,
    Ink,
    Counter,
}

pub(super) struct Map(Vec<Zone>);

impl Map {
    /// Écarter les motifs générés du décor déjà tracé à la main.
    pub fn reserve(&mut self, hand: &BezPath) {
        for (zone, cover) in self.0.iter_mut().zip(Self::new(hand).0) {
            if matches!(cover, Zone::Ink | Zone::Blocked) {
                *zone = Zone::Blocked;
            }
        }
    }

    pub fn new(path: &BezPath) -> Self {
        let mut rows = vec![Vec::<(f64, i32, bool)>::new(); N];
        let mut boundary = Vec::new();
        let mut ring = Vec::new();
        kurbo::flatten(path.iter(), 0.05, |el| match el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => ring.push(p),
            PathEl::ClosePath => {
                let hole = ring
                    .iter()
                    .enumerate()
                    .map(|(i, p)| p.to_vec2().cross(ring[(i + 1) % ring.len()].to_vec2()))
                    .sum::<f64>()
                    < 0.;
                for (i, &a) in ring.iter().enumerate() {
                    let b = ring[(i + 1) % ring.len()];
                    let lo = a.y.min(b.y).ceil() as usize;
                    let hi = a.y.max(b.y).ceil() as usize;
                    for (y, row) in rows.iter_mut().enumerate().take(hi).skip(lo) {
                        let x = a.x + (y as f64 - a.y) * (b.x - a.x) / (b.y - a.y);
                        row.push((x, if a.y > b.y { 1 } else { -1 }, hole));
                    }
                    // Ne pas perdre les déliés plus fins qu’une cellule.
                    let n = (a.distance(b) * 2.).ceil().max(1.) as usize;
                    for k in 0..n {
                        let p = a.lerp(b, k as f64 / n as f64);
                        boundary.push(p.y.round() as usize * N + p.x.round() as usize);
                    }
                }
                ring.clear();
            }
            _ => unreachable!(),
        });
        let mut zones = vec![Zone::Blocked; N * N];
        for (y, row) in rows.iter_mut().enumerate().take(235).skip(22) {
            row.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (mut winding, mut holes, mut i) = (0, 0, 0);
            for x in 22..235 {
                while i < row.len() && row[i].0 <= x as f64 {
                    let (_, dir, hole) = row[i];
                    winding += dir;
                    if hole {
                        holes += dir;
                    }
                    i += 1;
                }
                zones[y * N + x] = if winding != 0 {
                    Zone::Ink
                } else if holes != 0 {
                    Zone::Counter
                } else {
                    Zone::Ground
                };
            }
        }
        for i in boundary {
            zones[i] = Zone::Blocked;
        }
        Self(zones)
    }

    pub fn field(&self, zone: Zone) -> Field {
        let mut d: Vec<u8> = self
            .0
            .iter()
            .map(|&z| if z == zone { CAP } else { 0 })
            .collect();
        // Distance de Chebyshev en deux passes, minorant la distance euclidienne.
        for i in N + 1..N * N - N - 1 {
            d[i] = d[i].min(1 + d[i - 1].min(d[i - N - 1]).min(d[i - N]).min(d[i - N + 1]));
        }
        for i in (N + 1..N * N - N - 1).rev() {
            d[i] = d[i].min(1 + d[i + 1].min(d[i + N - 1]).min(d[i + N]).min(d[i + N + 1]));
        }
        Field {
            base: d,
            placed: vec![CAP; N * N],
        }
    }
}

pub(super) struct Field {
    base: Vec<u8>,
    placed: Vec<u8>,
}

impl Field {
    pub fn at(&self, p: Point) -> f64 {
        let x = p.x.round() as usize;
        let y = p.y.round() as usize;
        if x >= N || y >= N {
            return 0.;
        }
        let i = y * N + x;
        self.base[i].min(self.placed[i]) as f64
    }

    pub fn stamp(&mut self, p: Point, r: f64) {
        let x = p.x.round() as usize;
        let y = p.y.round() as usize;
        // La mise à jour est locale. La distance sature à 32 unités.
        for j in y.saturating_sub(36)..(y + 37).min(N) {
            let dy = y.abs_diff(j);
            for i in x.saturating_sub(36)..(x + 37).min(N) {
                let v = dy.max(x.abs_diff(i)).saturating_sub(r.ceil() as usize) as u8;
                let cell = &mut self.placed[j * N + i];
                *cell = (*cell).min(v);
            }
        }
    }

    pub fn gap(&self) -> (Point, f64) {
        let mut best = (Point::ORIGIN, 0.);
        for y in (22..235).step_by(2) {
            for x in (22..235).step_by(2) {
                let i = y * N + x;
                let d = self.base[i].min(self.placed[i]) as f64;
                if d > best.1 {
                    best = (Point::new(x as f64, y as f64), d);
                }
            }
        }
        best
    }
}
