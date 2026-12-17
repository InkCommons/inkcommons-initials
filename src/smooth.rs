//! Arrondis quadratiques locaux sur les polygones déjà unis par le moteur.
use kurbo::{BezPath, Point, Rect};

#[derive(Clone, Copy)]
struct Edge {
    ring: usize,
    index: usize,
    a: Point,
    b: Point,
}

// Index des arêtes de tous les anneaux, contreformes comprises.
struct Index {
    bounds: Rect,
    edges: Vec<Edge>,
    children: Option<Box<[Index; 2]>>,
}

impl Index {
    fn new(mut edges: Vec<Edge>) -> Self {
        let bounds = edges
            .iter()
            .map(|e| Rect::from_points(e.a, e.b))
            .reduce(|a, b| a.union(b))
            .unwrap();
        let children = if edges.len() > 12 {
            let axis = |e: &Edge| {
                if bounds.width() > bounds.height() {
                    e.a.x + e.b.x
                } else {
                    e.a.y + e.b.y
                }
            };
            let mid = edges.len() / 2;
            edges.select_nth_unstable_by(mid, |a, b| axis(a).total_cmp(&axis(b)));
            let right = edges.split_off(mid);
            Some(Box::new([
                Self::new(std::mem::take(&mut edges)),
                Self::new(right),
            ]))
        } else {
            None
        };
        Self {
            bounds,
            edges,
            children,
        }
    }

    fn limit(&self, p: Point, ring: usize, adjacent: [usize; 2], cut: &mut f64) {
        if p.x + 3. * *cut < self.bounds.x0
            || p.x - 3. * *cut > self.bounds.x1
            || p.y + 3. * *cut < self.bounds.y0
            || p.y - 3. * *cut > self.bounds.y1
        {
            return;
        }
        if let Some(children) = &self.children {
            for child in children.iter() {
                child.limit(p, ring, adjacent, cut);
            }
        }
        for e in &self.edges {
            if ring == e.ring && adjacent.contains(&e.index) {
                continue;
            }
            let d = e.b - e.a;
            let u = ((p - e.a).dot(d) / d.hypot2()).clamp(0., 1.);
            *cut = cut.min(0.4 * p.distance(e.a + d * u));
        }
    }
}

pub(super) fn round(rings: &[Vec<Point>], tolerance: f64) -> BezPath {
    let index = Index::new(
        rings
            .iter()
            .enumerate()
            .flat_map(|(ring, r)| {
                r.iter().enumerate().map(move |(index, &a)| Edge {
                    ring,
                    index,
                    a,
                    b: r[(index + 1) % r.len()],
                })
            })
            .collect(),
    );
    let mut path = BezPath::new();
    for (ring, r) in rings.iter().enumerate() {
        for (i, &p) in r.iter().enumerate() {
            let prev = (i + r.len() - 1) % r.len();
            let a = r[prev] - p;
            let b = r[(i + 1) % r.len()] - p;
            // Les disques de coupe sont disjoints et ne touchent aucune autre
            // arête. La courbe reste dans le triangle de ses trois contrôles.
            let mut cut = tolerance.min(0.45 * a.hypot().min(b.hypot()));
            index.limit(p, ring, [prev, i], &mut cut);
            let start = p + a * (cut / a.hypot());
            let end = p + b * (cut / b.hypot());
            if i == 0 {
                path.move_to(start);
            } else {
                path.line_to(start);
            }
            if start != end {
                path.quad_to(p, end);
            }
        }
        path.close_path();
    }
    path
}
