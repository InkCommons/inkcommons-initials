//! PDF vectoriel d’une page à partir d’une scène SVG lue par `scene`.
//! Chaque encre d’accompagnement devient un espace `Separation` nommé. Les autres
//! couleurs restent en `DeviceRGB`. Les calques SVG deviennent des calques PDF.
use crate::scene::{Rgb, Scene, Shape, SpotInk};
use kurbo::{BezPath, PathEl};
use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str, TextStr};

/// Écrit le PDF. Les octets ne dépendent que de la scène et des encres.
pub fn write(scene: &Scene, inks: &[SpotInk]) -> Vec<u8> {
    let mut next = Ref::new(1);
    let mut alloc = || next.bump();
    let catalog = alloc();
    let info = alloc();
    let tree = alloc();
    let page = alloc();
    let content = alloc();
    let layers: Vec<Ref> = scene.layers.iter().map(|_| alloc()).collect();

    // Une page en points. Un pixel CSS vaut 0,75 point.
    let (w, h) = (scene.width * 0.75, scene.height * 0.75);
    let v = scene.view_box;
    let (sx, sy) = (w / v.width(), h / v.height());
    let used: Vec<usize> = (0..inks.len())
        .filter(|&i| scene.shapes().any(|s| s.color == inks[i].preview))
        .collect();

    let mut c = Content::new();
    // Repère SVG, axe y vers le bas, dans la page PDF.
    c.transform([
        sx as f32,
        0.,
        0.,
        -sy as f32,
        (-v.x0 * sx) as f32,
        (h + v.y0 * sy) as f32,
    ]);
    for (i, layer) in scene.layers.iter().enumerate() {
        c.begin_marked_content_with_properties(Name(b"OC"))
            .properties_named(Name(format!("L{i}").as_bytes()));
        // Les formes consécutives sous la même découpe partagent un seul état.
        let mut start = 0;
        while start < layer.shapes.len() {
            let clips = &layer.shapes[start].clips;
            let end = start
                + layer.shapes[start..]
                    .iter()
                    .take_while(|s| same_clips(&s.clips, clips))
                    .count();
            c.save_state();
            for clip in clips {
                trace(&mut c, &clip.path);
                if clip.even_odd {
                    c.clip_even_odd();
                } else {
                    c.clip_nonzero();
                }
                c.end_path();
            }
            for shape in &layer.shapes[start..end] {
                paint(&mut c, shape, inks);
            }
            c.restore_state();
            start = end;
        }
        c.end_marked_content();
    }
    let data = c.finish();

    let mut pdf = Pdf::new();
    pdf.set_version(1, 5);
    {
        let mut cat = pdf.catalog(catalog);
        cat.pages(tree);
        let mut oc = cat.insert(Name(b"OCProperties")).dict();
        oc.insert(Name(b"OCGs"))
            .array()
            .items(layers.iter().copied());
        let mut d = oc.insert(Name(b"D")).dict();
        d.insert(Name(b"Order"))
            .array()
            .items(layers.iter().copied());
        d.insert(Name(b"ON")).array().items(layers.iter().copied());
    }
    {
        let mut di = pdf.document_info(info);
        if let Some(t) = &scene.title {
            di.title(TextStr(t));
        }
        di.producer(TextStr("InkCommons Initials"));
        // Provenance du dessin, recopiée telle quelle depuis la racine SVG.
        if let Some(m) = &scene.master {
            di.pair(Name(b"InkCommonsMaster"), TextStr(m));
        }
        if let Some(s) = &scene.inkml_sha256 {
            di.pair(Name(b"InkCommonsInkmlSha256"), Str(s.as_bytes()));
        }
    }
    pdf.pages(tree).kids([page]).count(1);
    {
        let mut p = pdf.page(page);
        p.parent(tree)
            .media_box(Rect::new(0., 0., w as f32, h as f32))
            .contents(content);
        let mut res = p.resources();
        {
            let mut spaces = res.color_spaces();
            for &i in &used {
                let ink = inks[i];
                let [r, g, b] = unit(ink.preview);
                let mut sep = spaces
                    .insert(Name(format!("S{i}").as_bytes()))
                    .start::<pdf_writer::writers::ColorSpace>()
                    .separation(Name(ink.name.as_bytes()));
                sep.alternate_color_space().device_rgb();
                sep.tint_exponential()
                    .domain([0., 1.])
                    .c0([1., 1., 1.])
                    .c1([r, g, b])
                    .n(1.);
            }
        }
        let mut props = res.insert(Name(b"Properties")).dict();
        for (i, &r) in layers.iter().enumerate() {
            props.pair(Name(format!("L{i}").as_bytes()), r);
        }
    }
    pdf.stream(content, &data);
    for (layer, &r) in scene.layers.iter().zip(&layers) {
        let mut d = pdf.indirect(r).dict();
        d.pair(Name(b"Type"), Name(b"OCG"));
        d.pair(Name(b"Name"), TextStr(&layer.label));
        d.finish();
    }
    pdf.finish()
}

fn unit(c: Rgb) -> [f32; 3] {
    c.map(|v| v as f32 / 255.)
}

fn same_clips(a: &[crate::scene::Clip], b: &[crate::scene::Clip]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.even_odd == y.even_odd && x.path == y.path)
}

fn paint(c: &mut Content, shape: &Shape, inks: &[SpotInk]) {
    if let Some(i) = inks.iter().position(|ink| ink.preview == shape.color) {
        c.set_fill_color_space(pdf_writer::types::ColorSpaceOperand::Named(Name(
            format!("S{i}").as_bytes(),
        )));
        c.set_fill_color([1.]);
    } else {
        let [r, g, b] = unit(shape.color);
        c.set_fill_rgb(r, g, b);
    }
    trace(c, &shape.path);
    if shape.even_odd {
        c.fill_even_odd();
    } else {
        c.fill_nonzero();
    }
}

fn trace(c: &mut Content, path: &BezPath) {
    let mut last = kurbo::Point::ZERO;
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                c.move_to(p.x as f32, p.y as f32);
                last = p;
            }
            PathEl::LineTo(p) => {
                c.line_to(p.x as f32, p.y as f32);
                last = p;
            }
            PathEl::QuadTo(p1, p2) => {
                let q = kurbo::QuadBez::new(last, p1, p2).raise();
                c.cubic_to(
                    q.p1.x as f32,
                    q.p1.y as f32,
                    q.p2.x as f32,
                    q.p2.y as f32,
                    q.p3.x as f32,
                    q.p3.y as f32,
                );
                last = p2;
            }
            PathEl::CurveTo(p1, p2, p3) => {
                c.cubic_to(
                    p1.x as f32,
                    p1.y as f32,
                    p2.x as f32,
                    p2.y as f32,
                    p3.x as f32,
                    p3.y as f32,
                );
                last = p3;
            }
            PathEl::ClosePath => {
                c.close_path();
            }
        }
    }
}
