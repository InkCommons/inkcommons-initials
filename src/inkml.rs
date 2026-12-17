//! Projection des traces explicites de Cursive et Core. Le XML reste la source.
use super::{Error, Error::InvalidInkml, Sample};
use roxmltree::{Document, Node};
use std::collections::BTreeMap;

const NS: &str = "http://www.w3.org/2003/InkML";
const XML: &str = "http://www.w3.org/XML/1998/namespace";

fn number(raw: &str) -> Result<f64, Error> {
    raw.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .ok_or(Error::InvalidSample)
}

#[derive(Clone, Copy, Default)]
struct Format {
    count: usize,
    x: usize,
    y: usize,
    force: Option<(usize, f64, f64)>,
    time: Option<(usize, f64)>,
    tilt_x: Option<(usize, f64)>,
    tilt_y: Option<(usize, f64)>,
    azimuth: Option<(usize, f64)>,
    elevation: Option<(usize, f64)>,
}

impl Format {
    fn parse(node: Node) -> Result<Self, Error> {
        let mut x = None;
        let mut y = None;
        let mut force = None;
        let mut count = 0;
        let mut extra = Self::default();
        for channel in node.children().filter(Node::is_element) {
            if !channel.has_tag_name((NS, "channel")) {
                return Err(InvalidInkml);
            }
            let units = channel.attribute("units");
            let angle = match units {
                None | Some("deg") => Some((count, 1.0)),
                Some("rad") => Some((count, 1_f64.to_degrees())),
                _ => None,
            };
            match channel.attribute("name").ok_or(InvalidInkml)? {
                "T" => {
                    extra.time = match units {
                        None | Some("ms") => Some((count, 1.0)),
                        Some("s") => Some((count, 1000.0)),
                        Some("us") => Some((count, 0.001)),
                        _ => None,
                    }
                }
                "OTx" => extra.tilt_x = angle,
                "OTy" => extra.tilt_y = angle,
                "OA" => extra.azimuth = angle,
                "OE" => extra.elevation = angle,
                "X" if x.is_none() => x = Some(count),
                "Y" if y.is_none() => y = Some(count),
                "F" if force.is_none() => {
                    let min = number(channel.attribute("min").unwrap_or("0"))?;
                    let max = number(channel.attribute("max").unwrap_or("1"))?;
                    if max <= min || !(max - min).is_finite() {
                        return Err(InvalidInkml);
                    }
                    force = Some((count, min, max));
                }
                "X" | "Y" | "F" => return Err(InvalidInkml),
                _ => {}
            }
            count += 1;
        }
        Ok(Self {
            count,
            x: x.ok_or(InvalidInkml)?,
            y: y.ok_or(InvalidInkml)?,
            force,
            ..extra
        })
    }

    fn trace(self, trace: Node) -> Result<Vec<Sample>, Error> {
        if trace.children().any(|n| n.is_element()) {
            return Err(InvalidInkml);
        }
        let text: String = trace
            .children()
            .filter(Node::is_text)
            .filter_map(|n| n.text())
            .collect();
        let data = text.trim().strip_suffix(',').unwrap_or(text.trim());
        data.split(',')
            .map(|row| {
                let v = row
                    .split_whitespace()
                    .map(number)
                    .collect::<Result<Vec<_>, _>>()?;
                if v.len() != self.count {
                    return Err(InvalidInkml);
                }
                let pressure = self
                    .force
                    .map_or(0.5, |(i, lo, hi)| (v[i] - lo) / (hi - lo));
                let get =
                    |ch: Option<(usize, f64)>| ch.map(|(i, k)| v[i] * k).filter(|x| x.is_finite());
                let mut sample = Sample::new(v[self.x], v[self.y], pressure)?;
                sample.ms = get(self.time);
                // Axe y descendant. Le bec est perpendiculaire au manche projeté.
                sample.angle = match (get(self.azimuth), get(self.elevation)) {
                    (Some(a), None) => Some(a),
                    (Some(a), Some(e)) if (0.0..90.0).contains(&e) => Some(a),
                    _ => get(self.tilt_x).zip(get(self.tilt_y)).and_then(|(x, y)| {
                        if x.abs() > 90. || y.abs() > 90. || (x == 0. && y == 0.) {
                            return None;
                        }
                        Some(
                            x.to_radians()
                                .tan()
                                .atan2(y.to_radians().tan())
                                .to_degrees(),
                        )
                    }),
                };
                Ok(sample)
            })
            .collect()
    }
}

type Definitions<'a> = BTreeMap<&'a str, Node<'a, 'a>>;

fn resolve(
    node: Node,
    inherited: Format,
    defs: &Definitions,
    depth: usize,
) -> Result<Format, Error> {
    if depth > 32 {
        return Err(InvalidInkml);
    }
    let reference = |value: &str, tag: &str| {
        let id = value.strip_prefix('#').ok_or(InvalidInkml)?;
        defs.get(id)
            .copied()
            .filter(|n| n.has_tag_name((NS, tag)))
            .ok_or(InvalidInkml)
    };
    if let Some(id) = node.attribute("traceFormatRef") {
        return Format::parse(reference(id, "traceFormat")?);
    }
    if let Some(id) = node.attribute("contextRef") {
        return resolve(reference(id, "context")?, inherited, defs, depth + 1);
    }
    if node.has_tag_name((NS, "context"))
        && let Some(local) = node
            .children()
            .find(|c| c.has_tag_name((NS, "traceFormat")))
    {
        return Format::parse(local);
    }
    Ok(inherited)
}

fn group(
    parent: Node,
    mut format: Format,
    defs: &Definitions,
    strokes: &mut Vec<Vec<Sample>>,
    depth: usize,
) -> Result<(), Error> {
    if depth > 32 {
        return Err(InvalidInkml);
    }
    for el in parent.children().filter(Node::is_element) {
        if el.tag_name().namespace() != Some(NS) {
            continue;
        }
        match el.tag_name().name() {
            "traceFormat" => format = Format::parse(el)?,
            "context" => format = resolve(el, format, defs, 0)?,
            "traceGroup" => group(el, resolve(el, format, defs, 0)?, defs, strokes, depth + 1)?,
            "trace" => match el.attribute("type").unwrap_or("penDown") {
                "penUp" => continue,
                "penDown" if !el.has_attribute("continuation") => {
                    strokes.push(resolve(el, format, defs, 0)?.trace(el)?);
                }
                _ => return Err(InvalidInkml),
            },
            _ => {}
        }
    }
    Ok(())
}

pub(super) fn read(xml: &str) -> Result<Vec<Vec<Sample>>, Error> {
    let doc = Document::parse(xml).map_err(|_| InvalidInkml)?;
    let root = doc.root_element();
    if !root.has_tag_name((NS, "ink")) {
        return Err(InvalidInkml);
    }
    let mut defs = Definitions::new();
    for node in root.descendants().filter(Node::is_element) {
        if let Some(id) = node.attribute((XML, "id"))
            && defs.insert(id, node).is_some()
        {
            return Err(InvalidInkml);
        }
    }
    let xy = Format {
        count: 2,
        x: 0,
        y: 1,
        force: None,
        ..Format::default()
    };
    let mut strokes = Vec::new();
    group(root, xy, &defs, &mut strokes, 0)?;
    Ok(strokes)
}
