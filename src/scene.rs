//! Lecture du sous-ensemble SVG écrit par le module, pour les exports de phase 6.
//! Le SVG fourni fait foi. Tout écart est signalé avec sa ligne et sa propriété.
use kurbo::{Affine, BezPath, Rect, Shape as _};
use roxmltree::{Document, Node};
use std::collections::HashMap;
use std::fmt;

const SVG: &str = "http://www.w3.org/2000/svg";
const INKSCAPE: &str = "http://www.inkscape.org/namespaces/inkscape";

/// Couleur sRGB sur huit bits par composante.
pub type Rgb = [u8; 3];

/// Encre d’accompagnement. Une forme lui appartient si sa couleur de
/// remplissage effective vaut exactement `preview`. Le calque ne compte pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpotInk {
    /// Nom de la plaque pour l’imprimeur.
    pub name: &'static str,
    /// Couleur d’aperçu à l’écran et de repli sans la plaque.
    pub preview: Rgb,
}

/// L’or des quatre palettes du module.
pub const GOLD: SpotInk = SpotInk {
    name: "Or",
    preview: [0xed, 0xbd, 0x57],
};

#[derive(Clone, Debug)]
pub struct Clip {
    /// Coordonnées du `viewBox`, transformations appliquées.
    pub path: BezPath,
    pub even_odd: bool,
}

#[derive(Clone, Debug)]
pub struct Shape {
    /// Coordonnées du `viewBox`, transformations appliquées.
    pub path: BezPath,
    pub even_odd: bool,
    pub color: Rgb,
    /// Toutes les découpes s’appliquent, du groupe le plus externe au plus interne.
    pub clips: Vec<Clip>,
    /// Ligne de l’élément dans le fichier source.
    pub line: u32,
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub id: String,
    pub label: String,
    pub shapes: Vec<Shape>,
}

/// Dessin aplati dans l’ordre de peinture, calque par calque.
#[derive(Clone, Debug)]
pub struct Scene {
    /// Taille affichée en pixels CSS.
    pub width: f64,
    pub height: f64,
    pub view_box: Rect,
    pub title: Option<String>,
    pub master: Option<String>,
    pub inkml_sha256: Option<String>,
    pub layers: Vec<Layer>,
}

/// Élément ou propriété hors du sous-ensemble accepté.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsupported {
    pub line: u32,
    pub element: String,
    /// Propriété en cause, absente si l’élément entier est refusé.
    pub property: Option<String>,
    pub value: Option<String>,
    pub reason: &'static str,
}

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ligne {}, <{}>", self.line, self.element)?;
        if let Some(p) = &self.property {
            write!(f, ", propriété {p}")?;
        }
        if let Some(v) = &self.value {
            let short: String = v.chars().take(40).collect();
            let dots = if short.len() < v.len() { "…" } else { "" };
            write!(f, " = \"{short}{dots}\"")?;
        }
        write!(f, " : {}", self.reason)
    }
}

impl std::error::Error for Unsupported {}

impl Scene {
    /// Lit un SVG produit par le module, éventuellement retouché dans ce périmètre.
    pub fn parse(svg: &str) -> Result<Self, Unsupported> {
        let doc = Document::parse(svg).map_err(|e| Unsupported {
            line: e.pos().row,
            element: "?".into(),
            property: None,
            value: None,
            reason: "XML illisible",
        })?;
        Reader::new(&doc).scene()
    }

    pub fn shapes(&self) -> impl Iterator<Item = &Shape> {
        self.layers.iter().flat_map(|l| l.shapes.iter())
    }

    pub fn layer(&self, id: &str) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id == id)
    }

    /// Aperçu de la plaque d’une encre en SVG. Les formes de l’encre sont noires.
    /// Les autres formes sont blanches, car elles masquent ce qui est dessous.
    pub fn plate_svg(&self, ink: SpotInk) -> String {
        use std::fmt::Write;
        let v = self.view_box;
        let mut out = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="{} {} {} {}">
<rect x="{}" y="{}" width="{}" height="{}" fill="#fff"/>
"##,
            self.width,
            self.height,
            v.x0,
            v.y0,
            v.width(),
            v.height(),
            v.x0,
            v.y0,
            v.width(),
            v.height()
        );
        let mut next = 0;
        for shape in self.shapes() {
            let mut close = 0;
            for clip in &shape.clips {
                let rule = if clip.even_odd { "evenodd" } else { "nonzero" };
                writeln!(
                    out,
                    r##"<clipPath id="c{next}"><path clip-rule="{rule}" d="{}"/></clipPath><g clip-path="url(#c{next})">"##,
                    clip.path.to_svg()
                )
                .unwrap();
                next += 1;
                close += 1;
            }
            let fill = if shape.color == ink.preview {
                "#000"
            } else {
                "#fff"
            };
            let rule = if shape.even_odd { "evenodd" } else { "nonzero" };
            writeln!(
                out,
                r#"<path fill="{fill}" fill-rule="{rule}" d="{}"/>{}"#,
                shape.path.to_svg(),
                "</g>".repeat(close)
            )
            .unwrap();
        }
        out.push_str("</svg>\n");
        out
    }
}

#[derive(Clone)]
struct Style {
    ctm: Affine,
    color: Rgb,
    /// Règle `fill-rule` héritée.
    even_odd: bool,
    clips: Vec<Clip>,
}

struct Reader<'a, 'i> {
    doc: &'a Document<'i>,
    clip_defs: HashMap<&'a str, Node<'a, 'i>>,
}

fn line(node: Node) -> u32 {
    node.document().text_pos_at(node.range().start).row
}

fn refuse(
    node: Node,
    property: Option<&str>,
    value: Option<&str>,
    reason: &'static str,
) -> Unsupported {
    Unsupported {
        line: line(node),
        element: node.tag_name().name().to_string(),
        property: property.map(str::to_string),
        value: value.map(str::to_string),
        reason,
    }
}

impl<'a, 'i> Reader<'a, 'i> {
    fn new(doc: &'a Document<'i>) -> Self {
        let clip_defs = doc
            .descendants()
            .filter(|n| n.has_tag_name((SVG, "clipPath")))
            .filter_map(|n| n.attribute("id").map(|id| (id, n)))
            .collect();
        Self { doc, clip_defs }
    }

    fn scene(&self) -> Result<Scene, Unsupported> {
        let root = self.doc.root_element();
        if !root.has_tag_name((SVG, "svg")) {
            return Err(refuse(root, None, None, "racine SVG attendue"));
        }
        check_attributes(
            root,
            &[
                "width",
                "height",
                "viewBox",
                "data-master",
                "data-inkml-sha256",
            ],
            false,
        )?;
        let number = |name: &str| -> Result<f64, Unsupported> {
            let raw = root
                .attribute(name)
                .ok_or_else(|| refuse(root, Some(name), None, "attribut requis"))?;
            raw.parse::<f64>()
                .ok()
                .filter(|v| v.is_finite() && *v > 0.)
                .ok_or_else(|| refuse(root, Some(name), Some(raw), "nombre positif sans unité"))
        };
        let width = number("width")?;
        let height = number("height")?;
        let raw = root
            .attribute("viewBox")
            .ok_or_else(|| refuse(root, Some("viewBox"), None, "attribut requis"))?;
        let v = numbers(raw)
            .filter(|v| v.len() == 4 && v[2] > 0. && v[3] > 0.)
            .ok_or_else(|| refuse(root, Some("viewBox"), Some(raw), "quatre nombres attendus"))?;
        let view_box = Rect::new(v[0], v[1], v[0] + v[2], v[1] + v[3]);
        let mut scene = Scene {
            width,
            height,
            view_box,
            title: None,
            master: root.attribute("data-master").map(str::to_string),
            inkml_sha256: root.attribute("data-inkml-sha256").map(str::to_string),
            layers: Vec::new(),
        };
        let style = Style {
            ctm: Affine::IDENTITY,
            color: [0, 0, 0],
            even_odd: false,
            clips: Vec::new(),
        };
        for child in root.children() {
            if text_only(child)? {
                continue;
            }
            match child.tag_name().name() {
                "title" if scene.title.is_none() => {
                    check_attributes(child, &[], false)?;
                    if child.children().any(|n| !n.is_text()) {
                        return Err(refuse(child, None, None, "texte seul attendu"));
                    }
                    scene.title = Some(child.text().unwrap_or("").to_string());
                }
                "g" if child.attribute((INKSCAPE, "groupmode")) == Some("layer") => {
                    let mut shapes = Vec::new();
                    self.group(child, &style, &mut shapes, true)?;
                    scene.layers.push(Layer {
                        id: child.attribute("id").unwrap_or("").to_string(),
                        label: child
                            .attribute((INKSCAPE, "label"))
                            .or(child.attribute("id"))
                            .unwrap_or("")
                            .to_string(),
                        shapes,
                    });
                }
                // Dessin simple de `Drawing::svg`, sans calque nommé.
                "path" if scene.layers.iter().all(|l| l.id.is_empty()) => {
                    if scene.layers.is_empty() {
                        scene.layers.push(Layer {
                            id: String::new(),
                            label: "Dessin".into(),
                            shapes: Vec::new(),
                        });
                    }
                    self.element(child, &style, &mut scene.layers[0].shapes)?;
                }
                _ => {
                    return Err(refuse(
                        child,
                        None,
                        None,
                        "seuls <title>, les calques <g> ou un dessin simple sont acceptés sous la racine",
                    ));
                }
            }
        }
        Ok(scene)
    }

    fn inherit(&self, node: Node, parent: &Style) -> Result<Style, Unsupported> {
        let mut style = parent.clone();
        if let Some(raw) = node.attribute("transform") {
            style.ctm = parent.ctm
                * transform(raw).ok_or_else(|| {
                    refuse(
                        node,
                        Some("transform"),
                        Some(raw),
                        "seuls translate, scale et rotate sont acceptés",
                    )
                })?;
        }
        let declared = declarations(node)?;
        if let Some(d) = declared.iter().find(|d| d.0 == "clip-rule") {
            return Err(refuse(
                node,
                Some("clip-rule"),
                Some(d.1),
                "clip-rule n’est accepté que sur le chemin d’un <clipPath>",
            ));
        }
        if let Some(raw) = property(node, &declared, "fill") {
            style.color = color(raw)
                .ok_or_else(|| refuse(node, Some("fill"), Some(raw), "couleur #rrggbb attendue"))?;
        }
        if let Some(raw) = property(node, &declared, "fill-rule") {
            style.even_odd = rule_value(node, "fill-rule", raw)?;
        }
        if let Some(raw) = node.attribute("clip-path") {
            let def = raw
                .strip_prefix("url(#")
                .and_then(|s| s.strip_suffix(')'))
                .and_then(|id| self.clip_defs.get(id))
                .ok_or_else(|| {
                    refuse(
                        node,
                        Some("clip-path"),
                        Some(raw),
                        "référence url(#id) vers un <clipPath> du fichier attendue",
                    )
                })?;
            style.clips.push(clip(*def, style.ctm)?);
        }
        Ok(style)
    }

    fn group(
        &self,
        node: Node,
        parent: &Style,
        out: &mut Vec<Shape>,
        layer: bool,
    ) -> Result<(), Unsupported> {
        let mut allowed = vec!["id", "fill", "style", "transform", "clip-path"];
        if layer {
            allowed.extend(["inkscape:groupmode", "inkscape:label"]);
        }
        check_attributes(node, &allowed, true)?;
        let style = self.inherit(node, parent)?;
        for child in node.children() {
            if !text_only(child)? {
                self.element(child, &style, out)?;
            }
        }
        Ok(())
    }

    fn element(&self, child: Node, style: &Style, out: &mut Vec<Shape>) -> Result<(), Unsupported> {
        {
            match child.tag_name().name() {
                "g" if child.attribute((INKSCAPE, "groupmode")).is_none() => {
                    self.group(child, style, out, false)?
                }
                "g" => {
                    return Err(refuse(
                        child,
                        Some("inkscape:groupmode"),
                        child.attribute((INKSCAPE, "groupmode")),
                        "les sous-calques ne sont pas acceptés",
                    ));
                }
                "defs" => defs(child)?,
                "path" => {
                    check_attributes(
                        child,
                        &["id", "d", "fill", "fill-rule", "style", "transform"],
                        true,
                    )?;
                    let s = self.inherit(child, style)?;
                    let path = path_data(child)?;
                    out.push(shape(child, s, path));
                }
                "rect" => {
                    check_attributes(
                        child,
                        &["id", "x", "y", "width", "height", "fill", "style"],
                        true,
                    )?;
                    let s = self.inherit(child, style)?;
                    let x = length(child, "x", Some(0.))?;
                    let y = length(child, "y", Some(0.))?;
                    let w = length(child, "width", None)?;
                    let h = length(child, "height", None)?;
                    let path = Rect::new(x, y, x + w, y + h).to_path(0.01);
                    out.push(shape(child, s, path));
                }
                "circle" => {
                    check_attributes(child, &["id", "cx", "cy", "r", "fill", "style"], true)?;
                    let s = self.inherit(child, style)?;
                    let c = (
                        length(child, "cx", Some(0.))?,
                        length(child, "cy", Some(0.))?,
                    );
                    let r = length(child, "r", None)?;
                    let path = circle(c.0, c.1, r);
                    out.push(shape(child, s, path));
                }
                _ => return Err(refuse(child, None, None, "élément hors du sous-ensemble")),
            }
        }
        Ok(())
    }
}

fn shape(node: Node, style: Style, path: BezPath) -> Shape {
    Shape {
        path: style.ctm * path,
        even_odd: style.even_odd,
        color: style.color,
        clips: style.clips,
        line: line(node),
    }
}

fn defs(node: Node) -> Result<(), Unsupported> {
    check_attributes(node, &[], false)?;
    for child in node.children() {
        if text_only(child)? {
            continue;
        }
        if !child.has_tag_name((SVG, "clipPath")) {
            return Err(refuse(
                child,
                None,
                None,
                "seul <clipPath> est accepté dans <defs>",
            ));
        }
        check_attributes(child, &["id"], false)?;
        let paths: Vec<_> = child.children().filter(|n| n.is_element()).collect();
        for n in child.children() {
            text_only(n)?;
        }
        if paths.len() != 1 || !paths[0].has_tag_name((SVG, "path")) {
            return Err(refuse(
                child,
                None,
                None,
                "un seul <path> attendu dans <clipPath>",
            ));
        }
        check_attributes(paths[0], &["d", "clip-rule", "style"], false)?;
        let declared = declarations(paths[0])?;
        if let Some(raw) = property(paths[0], &declared, "fill") {
            color(raw).ok_or_else(|| {
                refuse(
                    paths[0],
                    Some("fill"),
                    Some(raw),
                    "couleur #rrggbb attendue",
                )
            })?;
        }
        if let Some(raw) = property(paths[0], &declared, "fill-rule") {
            rule_value(paths[0], "fill-rule", raw)?;
        }
    }
    Ok(())
}

fn clip(def: Node, ctm: Affine) -> Result<Clip, Unsupported> {
    let path = def
        .children()
        .find(|n| n.is_element())
        .ok_or_else(|| refuse(def, None, None, "un seul <path> attendu dans <clipPath>"))?;
    Ok(Clip {
        path: ctm * path_data(path)?,
        even_odd: match property(path, &declarations(path)?, "clip-rule") {
            Some(raw) => rule_value(path, "clip-rule", raw)?,
            None => false,
        },
    })
}

/// Vrai pour un nœud sans dessin. Le texte visible et les instructions sont refusés.
fn text_only(node: Node) -> Result<bool, Unsupported> {
    if node.is_comment() {
        return Ok(true);
    }
    if node.is_text() {
        if node.text().unwrap_or("").trim().is_empty() {
            return Ok(true);
        }
        let parent = node.parent().unwrap();
        return Err(refuse(parent, None, node.text(), "texte hors de <title>"));
    }
    if node.is_element() && node.tag_name().namespace() != Some(SVG) {
        return Err(refuse(
            node,
            None,
            node.tag_name().namespace(),
            "élément d’un autre espace de noms",
        ));
    }
    Ok(!node.is_element())
}

fn check_attributes(node: Node, allowed: &[&str], data: bool) -> Result<(), Unsupported> {
    for attr in node.attributes() {
        let name = match attr.namespace() {
            None => attr.name().to_string(),
            Some(INKSCAPE) => format!("inkscape:{}", attr.name()),
            Some(ns) => format!("{{{ns}}}{}", attr.name()),
        };
        let ok = allowed.contains(&name.as_str())
            || (data && attr.namespace().is_none() && attr.name().starts_with("data-"));
        if !ok {
            return Err(refuse(
                node,
                Some(&name),
                Some(attr.value()),
                "propriété hors du sous-ensemble",
            ));
        }
    }
    Ok(())
}

fn path_data(node: Node) -> Result<BezPath, Unsupported> {
    let raw = node
        .attribute("d")
        .ok_or_else(|| refuse(node, Some("d"), None, "attribut requis"))?;
    BezPath::from_svg(raw)
        .ok()
        .filter(|p| {
            p.elements().iter().all(|el| {
                el.end_point()
                    .is_none_or(|q| q.x.is_finite() && q.y.is_finite())
            })
        })
        .ok_or_else(|| refuse(node, Some("d"), Some(raw), "données de chemin illisibles"))
}

fn rule_value(node: Node, name: &str, raw: &str) -> Result<bool, Unsupported> {
    match raw {
        "nonzero" => Ok(false),
        "evenodd" => Ok(true),
        v => Err(refuse(
            node,
            Some(name),
            Some(v),
            "nonzero ou evenodd attendu",
        )),
    }
}

/// Déclarations de l’attribut `style`, limitées à `fill`, `fill-rule` et
/// `clip-rule`. Aucune espace n’est admise. Le suffixe `!important` est
/// accepté et sans effet, faute de feuille de style.
fn declarations<'a>(node: Node<'a, '_>) -> Result<Vec<(&'a str, &'a str)>, Unsupported> {
    let Some(raw) = node.attribute("style") else {
        return Ok(Vec::new());
    };
    if raw.chars().any(char::is_whitespace) {
        return Err(refuse(
            node,
            Some("style"),
            Some(raw),
            "espace superflue dans style, écrire par exemple fill:#57b79e",
        ));
    }
    let body = raw.strip_suffix(';').unwrap_or(raw);
    let mut out: Vec<(&str, &str)> = Vec::new();
    for decl in body.split(';') {
        let Some((name, value)) = decl.split_once(':') else {
            return Err(refuse(
                node,
                Some("style"),
                Some(raw),
                "déclaration propriété:valeur attendue",
            ));
        };
        let value = value.strip_suffix("!important").unwrap_or(value);
        if !["fill", "fill-rule", "clip-rule"].contains(&name) {
            return Err(refuse(
                node,
                Some(name),
                Some(value),
                "propriété de style hors du sous-ensemble, seules fill, fill-rule et clip-rule sont acceptées",
            ));
        }
        if out.iter().any(|d| d.0 == name) {
            return Err(refuse(
                node,
                Some(name),
                Some(value),
                "propriété déclarée deux fois dans style",
            ));
        }
        out.push((name, value));
    }
    Ok(out)
}

/// Valeur d’une propriété. Comme en CSS, `style` l’emporte sur l’attribut.
fn property<'a>(
    node: Node<'a, '_>,
    declared: &[(&'a str, &'a str)],
    name: &str,
) -> Option<&'a str> {
    declared
        .iter()
        .find(|d| d.0 == name)
        .map(|d| d.1)
        .or_else(|| node.attribute(name))
}

fn length(node: Node, name: &str, default: Option<f64>) -> Result<f64, Unsupported> {
    match (node.attribute(name), default) {
        (None, Some(d)) => Ok(d),
        (None, None) => Err(refuse(node, Some(name), None, "attribut requis")),
        (Some(raw), _) => raw
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && (*v >= 0. || default.is_some()))
            .ok_or_else(|| refuse(node, Some(name), Some(raw), "nombre sans unité attendu")),
    }
}

fn numbers(raw: &str) -> Option<Vec<f64>> {
    raw.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<f64>().ok().filter(|v| v.is_finite()))
        .collect()
}

fn color(raw: &str) -> Option<Rgb> {
    let hex = raw.strip_prefix('#').filter(|h| h.len() == 6)?;
    let byte = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

/// Quatre arcs cubiques, sans fonction trigonométrique, pour des octets stables.
fn circle(cx: f64, cy: f64, r: f64) -> BezPath {
    const K: f64 = 0.552_284_749_830_793_4;
    let k = K * r;
    let mut p = BezPath::new();
    p.move_to((cx + r, cy));
    p.curve_to((cx + r, cy + k), (cx + k, cy + r), (cx, cy + r));
    p.curve_to((cx - k, cy + r), (cx - r, cy + k), (cx - r, cy));
    p.curve_to((cx - r, cy - k), (cx - k, cy - r), (cx, cy - r));
    p.curve_to((cx + k, cy - r), (cx + r, cy - k), (cx + r, cy));
    p.close_path();
    p
}

/// Les angles droits restent exacts, quel que soit le profil de compilation.
fn rotation(degrees: f64) -> Affine {
    let snap = |v: f64| {
        if (v - v.round()).abs() < 1e-12 {
            v.round()
        } else {
            v
        }
    };
    let (s, c) = degrees.to_radians().sin_cos();
    let (s, c) = (snap(s), snap(c));
    Affine::new([c, s, -s, c, 0., 0.])
}

/// Suite de `translate`, `scale` et `rotate`, composée de gauche à droite.
fn transform(raw: &str) -> Option<Affine> {
    let mut out = Affine::IDENTITY;
    let mut rest = raw.trim();
    while !rest.is_empty() {
        let open = rest.find('(')?;
        let close = rest.find(')')?;
        let name = rest[..open].trim();
        let args = numbers(&rest[open + 1..close])?;
        let step = match (name, args.as_slice()) {
            ("translate", [x]) => Affine::translate((*x, 0.)),
            ("translate", [x, y]) => Affine::translate((*x, *y)),
            ("scale", [s]) => Affine::scale(*s),
            ("scale", [x, y]) => Affine::scale_non_uniform(*x, *y),
            ("rotate", [a]) => rotation(*a),
            ("rotate", [a, x, y]) => {
                Affine::translate((*x, *y)) * rotation(*a) * Affine::translate((-*x, -*y))
            }
            _ => return None,
        };
        out *= step;
        rest = rest[close + 1..].trim_start_matches(|c: char| c.is_whitespace() || c == ',');
    }
    Some(out)
}

#[test]
fn transformations_composees() {
    let a = transform("translate(128 128) scale(2) translate(-10 -20)").unwrap();
    assert_eq!(
        a * kurbo::Point::new(10., 20.),
        kurbo::Point::new(128., 128.)
    );
    let r = transform("rotate(90 128 128)").unwrap() * kurbo::Point::new(128., 0.);
    assert!((r.x - 256.).abs() < 1e-9 && (r.y - 128.).abs() < 1e-9);
    assert!(transform("matrix(1 0 0 1 0 0)").is_none());
    assert!(transform("skewX(10)").is_none());
}
