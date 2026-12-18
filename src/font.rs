//! Police couleur OpenType COLRv1 à partir de scènes SVG, une par capitale.
//! Chaque capitale a un glyphe de contour monochrome, utilisé quand le moteur
//! ignore COLR. Les couches de couleur sont des glyphes sans caractère.
//! Les polices produites sont sous SIL OFL 1.1 (LICENSES/OFL-1.1.txt). Le code reste MIT.
use crate::scene::{Rgb, Scene};
use i_overlay::core::{fill_rule::FillRule, overlay_rule::OverlayRule};
use i_overlay::float::{simplify::SimplifyShape, single::SingleFloatOverlay};
use kurbo::{Affine, BezPath, PathEl, Point};
use write_fonts::{
    FontBuilder,
    tables::{
        cmap::Cmap,
        colr::{
            BaseGlyphList, BaseGlyphPaint, Clip, ClipBox, ClipList, Colr, LayerList, Paint,
            PaintGlyph,
        },
        cpal::{ColorRecord, Cpal},
        glyf::{Bbox, GlyfLocaBuilder, Glyph, SimpleGlyph},
        head::{Head, MacStyle},
        hhea::Hhea,
        hmtx::{Hmtx, LongMetric},
        maxp::Maxp,
        name::{Name, NameRecord},
        os2::{Os2, SelectionFlags},
        post::Post,
    },
    types::{
        F2Dot14, FWord, Fixed, GlyphId, GlyphId16, LongDateTime, NameId, Tag, UfWord,
        Version16Dot16,
    },
};

/// Unités par cadratin. Une case de 256 unités SVG vaut 8 unités par unité.
pub const UNITS_PER_EM: u16 = 2048;
/// Tolérance d’aplatissement des courbes, en unités de police.
const FLATNESS: f64 = 0.5;

/// Noms inscrits dans la table `name`.
#[derive(Clone, Copy, Debug)]
pub struct Names<'a> {
    pub family: &'a str,
    pub version: &'a str,
    pub copyright: &'a str,
    /// Description de la licence, identifiant 13 de la table `name`.
    pub license: &'a str,
    /// Adresse de la licence, identifiant 14.
    pub license_url: &'a str,
}

pub const RUBRICELLE: Names<'static> = Names {
    family: "Rubricelle",
    version: "Version 0.1",
    copyright: "Copyright (c) Sébastien Celles 2026",
    // Formule recommandée par SIL. Aucun nom de police réservé.
    license: "This Font Software is licensed under the SIL Open Font License, Version 1.1. \
This license is available with a FAQ at: https://openfontlicense.org",
    license_url: "https://openfontlicense.org",
};

/// Les deux fichiers produits.
pub struct Fonts {
    /// COLRv1 et CPAL, avec les contours monochromes de repli.
    pub color: Vec<u8>,
    /// Les mêmes contours, sans table de couleur, sous un nom de famille distinct.
    pub mono: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontError {
    /// Caractère hors de A à Z, ou en double.
    Letter(char),
    /// Le `viewBox` de cette capitale n’est pas carré.
    NotSquare(char),
    /// Trop de couches pour une seule capitale.
    TooManyLayers(char),
    Write(String),
}

impl std::fmt::Display for FontError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Letter(c) => write!(f, "{c} : capitale A à Z attendue, une seule fois"),
            Self::NotSquare(c) => write!(f, "{c} : viewBox carré attendu"),
            Self::TooManyLayers(c) => write!(f, "{c} : trop de couches de couleur"),
            Self::Write(e) => write!(f, "écriture de la police : {e}"),
        }
    }
}

impl std::error::Error for FontError {}

type Contours = Vec<Vec<[f64; 2]>>;

/// Polygones de la forme avec ses découpes, en régions d’enroulement 0 ou 1.
/// La concaténation de deux résultats vaut leur union en règle non nulle.
fn region(path: &BezPath, even_odd: bool, clips: &[(BezPath, bool)], fit: Affine) -> Contours {
    let rule = |e| {
        if e {
            FillRule::EvenOdd
        } else {
            FillRule::NonZero
        }
    };
    let mut shapes = flatten(&(fit * path.clone())).simplify_shape(rule(even_odd));
    for (clip, e) in clips {
        let c = flatten(&(fit * clip.clone())).simplify_shape(rule(*e));
        shapes = shapes.overlay(&c, OverlayRule::Intersect, FillRule::NonZero);
    }
    shapes.into_iter().flatten().collect()
}

/// Aplatissement à pas uniforme selon la borne de Wang. Seules les opérations
/// de base et la racine carrée interviennent, pour des octets identiques
/// quel que soit le profil de compilation.
fn flatten(path: &BezPath) -> Contours {
    // Une grille de 1/64 d’unité fixe les valeurs transmises aux opérations booléennes.
    let q = |p: Point| [(p.x * 64.).round() / 64., (p.y * 64.).round() / 64.];
    let mut out: Contours = Vec::new();
    let mut last = Point::ZERO;
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                out.push(vec![q(p)]);
                last = p;
            }
            PathEl::LineTo(p) => {
                if let Some(c) = out.last_mut() {
                    c.push(q(p));
                }
                last = p;
            }
            PathEl::QuadTo(p1, p2) => {
                let m = (last.to_vec2() - 2. * p1.to_vec2() + p2.to_vec2()).hypot();
                let n = steps(m / (4. * FLATNESS));
                if let Some(c) = out.last_mut() {
                    for i in 1..=n {
                        let t = i as f64 / n as f64;
                        let u = 1. - t;
                        let p = (u * u) * last.to_vec2()
                            + (2. * u * t) * p1.to_vec2()
                            + (t * t) * p2.to_vec2();
                        c.push(q(p.to_point()));
                    }
                }
                last = p2;
            }
            PathEl::CurveTo(p1, p2, p3) => {
                let a = (last.to_vec2() - 2. * p1.to_vec2() + p2.to_vec2()).hypot();
                let b = (p1.to_vec2() - 2. * p2.to_vec2() + p3.to_vec2()).hypot();
                let n = steps(0.75 * a.max(b) / FLATNESS);
                if let Some(c) = out.last_mut() {
                    for i in 1..=n {
                        let t = i as f64 / n as f64;
                        let u = 1. - t;
                        let p = (u * u * u) * last.to_vec2()
                            + (3. * u * u * t) * p1.to_vec2()
                            + (3. * u * t * t) * p2.to_vec2()
                            + (t * t * t) * p3.to_vec2();
                        c.push(q(p.to_point()));
                    }
                }
                last = p3;
            }
            PathEl::ClosePath => {}
        }
    }
    out.retain(|c| c.len() >= 3);
    out
}

fn steps(x: f64) -> usize {
    (x.sqrt().ceil() as usize).clamp(1, 1000)
}

/// Contours arrondis à l’unité, sans point répété ni contour dégénéré.
fn glyph(contours: &Contours) -> Option<SimpleGlyph> {
    let mut path = BezPath::new();
    for c in contours {
        let mut pts: Vec<(i32, i32)> = c
            .iter()
            .map(|p| (p[0].round() as i32, p[1].round() as i32))
            .collect();
        pts.dedup();
        while pts.len() > 1 && pts.first() == pts.last() {
            pts.pop();
        }
        if pts.len() < 3 {
            continue;
        }
        path.move_to((pts[0].0 as f64, pts[0].1 as f64));
        for p in &pts[1..] {
            path.line_to((p.0 as f64, p.1 as f64));
        }
        path.close_path();
    }
    if path.elements().is_empty() {
        return None;
    }
    SimpleGlyph::from_bezpath(&path).ok()
}

struct Letter {
    ch: char,
    advance: u16,
    outline: Option<SimpleGlyph>,
    /// Couches consécutives de même couleur fusionnées.
    layers: Vec<(SimpleGlyph, Rgb)>,
}

fn letter(ch: char, scene: &Scene) -> Result<Letter, FontError> {
    let v = scene.view_box;
    if (v.width() - v.height()).abs() > 1e-9 {
        return Err(FontError::NotSquare(ch));
    }
    let s = UNITS_PER_EM as f64 / v.height();
    // Axe y vers le haut, ligne de base au bas de la case.
    let fit = Affine::new([s, 0., 0., -s, -v.x0 * s, v.y1 * s]);
    let mut layers: Vec<(Contours, Rgb)> = Vec::new();
    let mut outline = Contours::new();
    let frame_and_letter = scene.layer("lettre").is_some();
    for layer in &scene.layers {
        for shape in &layer.shapes {
            let clips: Vec<_> = shape
                .clips
                .iter()
                .map(|c| (c.path.clone(), c.even_odd))
                .collect();
            let r = region(&shape.path, shape.even_odd, &clips, fit);
            if r.is_empty() {
                continue;
            }
            if !frame_and_letter || layer.id == "cadre" || layer.id == "lettre" {
                outline.extend(r.iter().cloned());
            }
            match layers.last_mut() {
                Some((c, color)) if *color == shape.color => c.extend(r),
                _ => layers.push((r, shape.color)),
            }
        }
    }
    Ok(Letter {
        ch,
        advance: (v.width() * s).round() as u16,
        outline: glyph(&outline),
        layers: layers
            .iter()
            .filter_map(|(c, color)| glyph(c).map(|g| (g, *color)))
            .collect(),
    })
}

/// Construit les deux polices. Les lettres sont rangées de A à Z.
pub fn build(letters: &[(char, &Scene)], names: Names) -> Result<Fonts, FontError> {
    let mut sorted: Vec<_> = letters.to_vec();
    sorted.sort_by_key(|(c, _)| *c);
    for w in sorted.windows(2) {
        if w[0].0 == w[1].0 {
            return Err(FontError::Letter(w[0].0));
        }
    }
    if let Some((c, _)) = sorted.iter().find(|(c, _)| !c.is_ascii_uppercase()) {
        return Err(FontError::Letter(*c));
    }
    let letters = sorted
        .iter()
        .map(|(c, s)| letter(*c, s))
        .collect::<Result<Vec<_>, _>>()?;
    let mono = assemble(&letters, names, false)?;
    let color = assemble(&letters, names, true)?;
    Ok(Fonts { color, mono })
}

fn assemble(letters: &[Letter], names: Names, color: bool) -> Result<Vec<u8>, FontError> {
    let err = |e: &dyn std::fmt::Display| FontError::Write(e.to_string());
    let em = UNITS_PER_EM;
    // 0 .notdef, 1 espace, puis les capitales, puis les couches.
    let mut glyphs: Vec<(Option<SimpleGlyph>, u16)> = Vec::new();
    let mut notdef = BezPath::new();
    notdef.move_to((128., 0.));
    notdef.line_to((128., 1536.));
    notdef.line_to((1152., 1536.));
    notdef.line_to((1152., 0.));
    notdef.close_path();
    notdef.move_to((256., 128.));
    notdef.line_to((1024., 128.));
    notdef.line_to((1024., 1408.));
    notdef.line_to((256., 1408.));
    notdef.close_path();
    glyphs.push((SimpleGlyph::from_bezpath(&notdef).ok(), 1280));
    glyphs.push((None, em / 4));
    for l in letters {
        glyphs.push((l.outline.clone(), l.advance));
    }

    let mut palette: Vec<Rgb> = Vec::new();
    let mut layer_paints: Vec<Paint> = Vec::new();
    let mut bases = Vec::new();
    let mut clips = Vec::new();
    if color {
        for (i, l) in letters.iter().enumerate() {
            let base = GlyphId16::new((2 + i) as u16);
            let first = layer_paints.len();
            for (g, rgb) in &l.layers {
                let index = match palette.iter().position(|c| c == rgb) {
                    Some(p) => p,
                    None => {
                        palette.push(*rgb);
                        palette.len() - 1
                    }
                };
                let gid = GlyphId16::new(glyphs.len() as u16);
                glyphs.push((Some(g.clone()), 0));
                layer_paints
                    .push(PaintGlyph::new(Paint::solid(index as u16, F2Dot14::ONE), gid).into());
            }
            let count = layer_paints.len() - first;
            // Une liste de couches compte au plus 255 éléments. On imbrique au besoin.
            let paint = if count <= 255 {
                Paint::colr_layers(count as u8, first as u32)
            } else {
                let chunks: Vec<_> = (first..first + count).step_by(255).collect();
                if chunks.len() > 255 {
                    return Err(FontError::TooManyLayers(l.ch));
                }
                let top = layer_paints.len();
                for &start in &chunks {
                    let n = (first + count - start).min(255);
                    layer_paints.push(Paint::colr_layers(n as u8, start as u32));
                }
                Paint::colr_layers(chunks.len() as u8, top as u32)
            };
            bases.push(BaseGlyphPaint::new(base, paint));
            let clip = ClipBox::format_1(
                FWord::new(0),
                FWord::new(0),
                FWord::new(l.advance as i16),
                FWord::new(em as i16),
            );
            clips.push(Clip::new(base, base, clip));
        }
    }
    if glyphs.len() > u16::MAX as usize {
        return Err(FontError::Write("plus de 65 535 glyphes".into()));
    }

    let mut builder = GlyfLocaBuilder::new();
    let mut metrics = Vec::new();
    let mut bbox: Option<Bbox> = None;
    let (mut max_points, mut max_contours) = (0u16, 0u16);
    let (mut min_lsb, mut min_rsb, mut max_extent) = (i16::MAX, i16::MAX, i16::MIN);
    for (g, advance) in &glyphs {
        match g {
            Some(g) => {
                builder.add_glyph(g).map_err(|e| err(&e))?;
                let b = g.bbox;
                bbox = Some(bbox.map_or(b, |a| a.union(b)));
                max_points =
                    max_points.max(g.contours.iter().map(|c| c.len()).sum::<usize>() as u16);
                max_contours = max_contours.max(g.contours.len() as u16);
                metrics.push(LongMetric::new(*advance, b.x_min));
                if *advance > 0 {
                    min_lsb = min_lsb.min(b.x_min);
                    min_rsb = min_rsb.min(*advance as i16 - b.x_max);
                    max_extent = max_extent.max(b.x_max);
                }
            }
            None => {
                builder.add_glyph(&Glyph::Empty).map_err(|e| err(&e))?;
                metrics.push(LongMetric::new(*advance, 0));
            }
        }
    }
    let (glyf, loca, loca_format) = builder.build();
    let bbox = bbox.unwrap_or_default();
    let num_glyphs = glyphs.len() as u16;
    let max_advance = glyphs.iter().map(|g| g.1).max().unwrap_or(0);

    // Dates fixes pour des octets reproductibles : 18 décembre 2026.
    let date = LongDateTime::new(3_849_062_400);
    let mut head = Head::new(
        Fixed::from_f64(0.1),
        0,
        Default::default(),
        em,
        date,
        date,
        bbox.x_min,
        bbox.y_min,
        bbox.x_max,
        bbox.y_max,
        MacStyle::empty(),
        8,
        loca_format as i16,
    );
    head.flags = write_fonts::tables::head::Flags::BASELINE_AT_Y_0
        | write_fonts::tables::head::Flags::LSB_AT_X_0;
    let hhea = Hhea::new(
        FWord::new(em as i16),
        FWord::new(0),
        FWord::new(0),
        UfWord::new(max_advance),
        FWord::new(min_lsb),
        FWord::new(min_rsb),
        FWord::new(max_extent),
        1,
        0,
        0,
        num_glyphs,
    );
    let mut maxp = Maxp::new(num_glyphs);
    maxp.max_points = Some(max_points);
    maxp.max_contours = Some(max_contours);
    maxp.max_composite_points = Some(0);
    maxp.max_composite_contours = Some(0);
    maxp.max_zones = Some(1);
    maxp.max_twilight_points = Some(0);
    maxp.max_storage = Some(0);
    maxp.max_function_defs = Some(0);
    maxp.max_instruction_defs = Some(0);
    maxp.max_stack_elements = Some(0);
    maxp.max_size_of_instructions = Some(0);
    maxp.max_component_elements = Some(0);
    maxp.max_component_depth = Some(0);
    let hmtx = Hmtx::new(metrics, Vec::new());

    let mut map: Vec<(char, GlyphId)> = vec![(' ', GlyphId::new(1))];
    for (i, l) in letters.iter().enumerate() {
        let gid = GlyphId::new(2 + i as u32);
        map.push((l.ch, gid));
        map.push((l.ch.to_ascii_lowercase(), gid));
    }
    let cmap = Cmap::from_mappings(map).map_err(|e| err(&e))?;

    let family = if color {
        names.family.to_string()
    } else {
        format!("{} Mono", names.family)
    };
    let postscript: String = family
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let mut records: Vec<NameRecord> = [
        (0, names.copyright.to_string()),
        (1, family.clone()),
        (2, "Regular".into()),
        (3, format!("{postscript}-Regular;{}", names.version)),
        (4, family.clone()),
        (5, names.version.to_string()),
        (6, format!("{postscript}-Regular")),
        (13, names.license.to_string()),
        (14, names.license_url.to_string()),
    ]
    .into_iter()
    .map(|(id, text)| NameRecord::new(3, 1, 0x409, NameId::new(id), text.into()))
    .collect();
    records.sort();
    let name = Name::new(records);

    let mut os2 = Os2 {
        x_avg_char_width: (letters.iter().map(|l| l.advance as u32).sum::<u32>()
            / letters.len().max(1) as u32) as i16,
        fs_type: 0,
        ach_vend_id: Tag::new(b"NONE"),
        fs_selection: SelectionFlags::REGULAR | SelectionFlags::USE_TYPO_METRICS,
        us_first_char_index: 0x20,
        us_last_char_index: 'z' as u16,
        s_typo_ascender: em as i16,
        s_typo_descender: 0,
        s_typo_line_gap: 0,
        us_win_ascent: em,
        us_win_descent: 0,
        ul_unicode_range_1: 1,
        ul_code_page_range_1: Some(1),
        ul_code_page_range_2: Some(0),
        sx_height: Some(em as i16),
        s_cap_height: Some(em as i16),
        us_default_char: Some(0),
        us_break_char: Some(0x20),
        us_max_context: Some(0),
        y_strikeout_size: 100,
        y_strikeout_position: 1024,
        ..Default::default()
    };
    os2.y_subscript_x_size = 1300;
    os2.y_subscript_y_size = 1200;
    os2.y_superscript_x_size = 1300;
    os2.y_superscript_y_size = 1200;
    os2.y_superscript_y_offset = 700;
    os2.y_subscript_y_offset = 150;
    let post = Post {
        version: Version16Dot16::VERSION_3_0,
        underline_position: FWord::new(-150),
        underline_thickness: FWord::new(100),
        ..Default::default()
    };

    let mut font = FontBuilder::new();
    font.add_table(&head).map_err(|e| err(&e))?;
    font.add_table(&hhea).map_err(|e| err(&e))?;
    font.add_table(&maxp).map_err(|e| err(&e))?;
    font.add_table(&os2).map_err(|e| err(&e))?;
    font.add_table(&hmtx).map_err(|e| err(&e))?;
    font.add_table(&cmap).map_err(|e| err(&e))?;
    font.add_table(&glyf).map_err(|e| err(&e))?;
    font.add_table(&loca).map_err(|e| err(&e))?;
    font.add_table(&name).map_err(|e| err(&e))?;
    font.add_table(&post).map_err(|e| err(&e))?;
    if color {
        let mut colr = Colr::new(0, None, None, 0);
        colr.base_glyph_list = BaseGlyphList::new(bases.len() as u32, bases).into();
        colr.layer_list = LayerList::new(layer_paints.len() as u32, layer_paints).into();
        colr.clip_list = ClipList::new(1, clips.len() as u32, clips).into();
        font.add_table(&colr).map_err(|e| err(&e))?;
        let records: Vec<_> = palette
            .iter()
            .map(|[r, g, b]| ColorRecord::new(*b, *g, *r, 255))
            .collect();
        let cpal = Cpal::new(
            palette.len() as u16,
            1,
            palette.len() as u16,
            Some(records),
            vec![0],
        );
        font.add_table(&cpal).map_err(|e| err(&e))?;
    }
    Ok(font.build())
}
