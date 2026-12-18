//! Même B, même échelle, quatre expériences indépendantes.
use inkcommons_initials::{Effects, Flow, Gesture, Pen, Tines};
use resvg::{tiny_skia, usvg};
use std::{fmt::Write, fs, path::Path};

const B: &str = include_str!("B-azur.inkml");
const LARGE: Pen = Pen::Broad {
    width: 10.,
    thickness: 1.8,
    angle_deg: 30.,
};
const POINTUE: Pen = Pen::Pointed {
    min_width: 1.4,
    max_width: 18.,
};

// Le geste de phase 2 fournit X, Y, T, F. L’orientation est simulée
// seulement pour cette planche. Le compagnon original reste intact.
fn geste() -> String {
    let source = roxmltree::Document::parse(B).unwrap();
    let mut xml = String::from(
        r#"<ink xmlns="http://www.w3.org/2003/InkML"><traceFormat>
<channel name="X"/><channel name="Y"/><channel name="T" units="ms"/><channel name="F"/>
<channel name="OA" units="deg"/><channel name="OE" units="deg"/></traceFormat>"#,
    );
    for trace in source.descendants().filter(|n| n.has_tag_name("trace")) {
        xml.push_str("<trace>");
        for (i, p) in trace.text().unwrap().split(',').enumerate() {
            if i > 0 {
                xml.push(',');
            }
            let t = p.split_whitespace().nth(2).unwrap().parse::<f64>().unwrap();
            let angle = 30. + 26. * (std::f64::consts::TAU * t / 1200.).sin();
            write!(xml, "{p} {angle:.3} 55").unwrap();
        }
        xml.push_str("</trace>");
    }
    xml.push_str("</ink>");
    xml
}

// Lettrage original des légendes. Les chemins évitent de dépendre d’une
// police installée et restent visibles dans resvg sans sa fonction de texte.
fn legend(svg: &mut String, label: &str, x: f64, y: f64, size: f64) {
    let mut left = 0.;
    let mut paths = String::new();
    for c in label.chars() {
        let d = match c {
            'A' => "M0 10L3.5 0L7 10M1.4 6.5H5.6",
            'B' => "M0 0H3.5C7 0 7 4.7 3.5 4.7H0H4C7.6 4.7 7.6 10 4 10H0Z",
            'C' => "M6.5 1.2C-2 -5 -2 15 6.5 8.8",
            'D' => "M0 0H2C8.5 0 8.5 10 2 10H0Z",
            'E' => "M6 0H0V10H6M0 4.8H5",
            'É' => "M6 0H0V10H6M0 4.8H5M2 -2L4 -3.8",
            'F' => "M6 0H0V10M0 4.8H5",
            'G' => "M6.5 1C-2 -4 -2 14 6.5 9V5.5H4",
            'I' => "M0 0V10",
            'L' => "M0 0V10H5.8",
            'N' => "M0 10V0L6.5 10V0",
            'O' => "M3.5 0C-1.3 0 -1.3 10 3.5 10C8.3 10 8.3 0 3.5 0Z",
            'R' => "M0 10V0H3.5C7.4 0 7.4 5 3.5 5H0M3 5L6.5 10",
            'S' => "M6 1C1 -2 -2 3 2.5 4.5L4 5C9 6.6 6 12 0 9",
            'T' => "M0 0H7M3.5 0V10",
            'U' => "M0 0V6.8C0 11.2 6.5 11.2 6.5 6.8V0",
            'V' => "M0 0L3.5 10L7 0",
            'X' => "M0 0L6.5 10M0 10L6.5 0",
            '×' => "M0 2L6 8M0 8L6 2",
            '1' => "M0 2L2.5 0V10",
            '2' => "M0 2C1 -1.5 6 -0.5 6 2.5Q6 4 4 6L0 10H6",
            '0' => "M3 0C-1 0 -1 10 3 10C7 10 7 0 3 0Z",
            ' ' => {
                left += 5.;
                continue;
            }
            _ => panic!("Légende inconnue"),
        };
        write!(paths, r#"<path transform="translate({left} 0)" d="{d}"/>"#).unwrap();
        left += match c {
            'I' => 3.5,
            '1' => 6.,
            _ => 10.,
        };
    }
    let start = x - size * (left - 3.) / 2.;
    writeln!(svg,r##"<g aria-label="{label}" transform="translate({start} {y}) scale({size})" fill="none" stroke="#a63525" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round">{paths}</g>"##).unwrap();
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = geste();
    let g = Gesture::Inkml(&xml);
    let columns = [
        (
            "angle",
            "ANGLE VARIABLE",
            LARGE,
            Effects {
                variable_angle: true,
                ..Default::default()
            },
        ),
        (
            "becs",
            "DEUX BECS",
            POINTUE,
            Effects {
                tines: Some(Tines {
                    up_ratio: 0.18,
                    bias: 0.4,
                    release_ms: 42.,
                }),
                ..Default::default()
            },
        ),
        (
            "debit",
            "DÉBIT ET GOUTTES",
            POINTUE,
            Effects {
                flow: Some(Flow {
                    reference_speed: 140.,
                    reduction: 0.72,
                }),
                start_drop: 1.9,
                end_drop: 1.5,
                ..Default::default()
            },
        ),
        (
            "lissage",
            "LISSAGE",
            LARGE,
            Effects {
                smooth: 3.,
                ..Default::default()
            },
        ),
    ];
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="1180" height="532" viewBox="0 0 1180 532" fill="#153b6a">
<title>Effets de plume sur le B lombard</title>
<desc>Angle variable, deux becs, débit et gouttes, lissage. Effet désactivé en haut, activé en bas. Le détail de la jonction centrale est agrandi vingt fois.</desc>
<defs><clipPath id="loupe"><circle r="42"/></clipPath></defs>
<rect width="1180" height="532" fill="#fffaf0"/>
<path fill="#f3ead4" d="M0 0H1180V68H0Z"/>
<path d="M20 68H1160M20 295H1160M139 12V517M373 12V517M607 12V517M841 12V517" fill="none" stroke="#dac69e"/>
<path fill="#b18b40" d="M65 16L72 23L65 30L58 23Z M32 23H98" stroke="#b18b40"/>
"##,
    );
    legend(&mut svg, "EFFETS 1B", 66., 41., 1.14);
    for (state, y) in [("DÉSACTIVÉ", 182.), ("ACTIVÉ", 410.)] {
        legend(&mut svg, state, 70., y - 6., 1.26);
    }
    for (i, (id, label, pen, fx)) in columns.into_iter().enumerate() {
        let x = 256 + 234 * i;
        legend(
            &mut svg,
            label,
            if i == 3 { 1010. } else { x as f64 },
            28.,
            1.42,
        );
        let raw = g.draw(pen)?.outline;
        let active = g.draw_with(pen, fx)?.outline;
        assert_ne!(raw, active, "Aucune différence pour {label}");
        for (row, y, path) in [("sans", 182, &raw), ("avec", 410, &active)] {
            writeln!(
                svg,
                r#"<g id="{id}-{row}" transform="translate({x} {y})">
<path id="trace-{id}-{row}" transform="scale(1.52) translate(-73 -78)" d="{}"/>"#,
                path.to_svg()
            )
            .unwrap();
            if id == "lissage" {
                // Même jonction de la hampe et de la panse, à chaque ligne.
                writeln!(svg,r##"<circle cx="-32.25" cy="-0.92" r="6" fill="none" stroke="#c38729" stroke-width="1.6"/>
<g transform="translate(145 -4)">
<circle r="43" fill="#fffaf0" stroke="#c38729" stroke-width="2"/>
<g clip-path="url(#loupe)"><use xlink:href="#trace-{id}-{row}" transform="scale(20) translate(32.25 0.92)"/></g>
</g>"##).unwrap();
                legend(&mut svg, "×20", 145., 54., 1.04);
            }
            svg.push_str("</g>\n");
        }
    }
    svg.push_str("</svg>\n");
    let dir = Path::new("target/effets-1b");
    fs::create_dir_all(dir)?;
    fs::write(dir.join("effets-1b.svg"), &svg)?;
    let tree = usvg::Tree::from_str(&svg, &Default::default(), &Default::default())?;
    let size = tree.size().to_int_size();
    let mut pixels =
        tiny_skia::Pixmap::new(size.width(), size.height()).ok_or("Dimensions invalides")?;
    resvg::render(&tree, Default::default(), &mut pixels.as_mut());
    pixels.save_png(dir.join("effets-1b.png"))?;
    Ok(())
}
