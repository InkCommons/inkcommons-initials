//! Phase 6. Le SVG fourni fait foi. Contrôle séparé des deux spécimens.
use inkcommons_initials::{
    initial::{fingerprint, matches_companion},
    pdf,
    scene::{GOLD, Scene},
};
use resvg::{tiny_skia::Pixmap, usvg};
use std::{fs, path::Path};

const IVORY: [u8; 3] = [0xff, 0xf2, 0xcf];
const RED: [u8; 3] = [0xad, 0x38, 0x28];

fn read(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap()
}

fn gold_ops(pdf: &[u8]) -> usize {
    pdf.windows(7).filter(|w| w == b"/S0 cs\n").count()
}

/// Copie de la décision du 18 décembre : seule la volute passe au vert.
fn green_copy(svg: &str) -> String {
    svg.lines()
        .map(|l| {
            if l.contains(r#"id="manuscrit""#) {
                l.replace("#edbd57", "#57b79e")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

#[test]
fn b_entrelacs_dorure_sans_brin_ivoire_ni_vermillon() {
    let scene = Scene::parse(&read("examples/B-azur-42.svg")).unwrap();
    let ids: Vec<_> = scene.layers.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "fond",
            "cadre",
            "contreformes",
            "lettre",
            "ornements",
            "dorure"
        ]
    );
    let dorure = scene.layer("dorure").unwrap();
    let gold = dorure
        .shapes
        .iter()
        .filter(|s| s.color == GOLD.preview)
        .count();
    let ivory = dorure.shapes.iter().filter(|s| s.color == IVORY).count();
    let red = dorure.shapes.iter().filter(|s| s.color == RED).count();
    // Brin ivoire et pastilles des quatre angles.
    assert_eq!((ivory, red), (8, 4));
    assert_eq!(gold + ivory + red, dorure.shapes.len());
    // Aucune forme dorée hors du calque Dorure dans ce spécimen.
    let all_gold = scene.shapes().filter(|s| s.color == GOLD.preview).count();
    assert_eq!(all_gold, gold);
    let bytes = pdf::write(&scene, &[GOLD]);
    assert!(bytes.windows(15).any(|w| w == b"/Separation /Or"));
    assert_eq!(gold_ops(&bytes), gold);
    // Les six calques SVG deviennent six calques PDF, dans le même ordre.
    let ocgs = bytes.windows(10).filter(|w| w == b"/Type /OCG").count();
    assert_eq!(ocgs, 6);
    let text = String::from_utf8_lossy(&bytes);
    let mut at = 0;
    for label in [
        "(Fond)",
        "(Cadre)",
        "(Contreformes)",
        "(Lettre)",
        "(Ornements)",
        "(Dorure)",
    ] {
        at += text[at..].find(label).expect(label);
    }
}

#[test]
fn o_volute_dorure_dans_le_calque_ornements() {
    let scene = Scene::parse(&read("examples/O-volute.svg")).unwrap();
    let ornements = scene.layer("ornements").unwrap();
    let hand: Vec<_> = ornements
        .shapes
        .iter()
        .filter(|s| s.color == GOLD.preview)
        .collect();
    // Les neuf traits manuscrits de la volute.
    assert_eq!(hand.len(), 9);
    let dorure = scene.layer("dorure").unwrap();
    assert!(dorure.shapes.iter().all(|s| s.color == GOLD.preview));
    let bytes = pdf::write(&scene, &[GOLD]);
    assert_eq!(gold_ops(&bytes), 9 + dorure.shapes.len());
}

#[test]
fn deux_dessins_distincts_et_compagnon_intact() {
    let inkml_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/O-volute.inkml");
    let before = fs::read(&inkml_path).unwrap();
    let original = read("examples/O-volute.svg");
    let copy = green_copy(&original);
    assert_ne!(original, copy);
    let xml = String::from_utf8(before.clone()).unwrap();
    let master = "ductus-v1/lombardes/O/principale";
    assert!(matches_companion(&original, master, &xml));
    assert!(matches_companion(&copy, master, &xml));

    let a = pdf::write(&Scene::parse(&original).unwrap(), &[GOLD]);
    let b = pdf::write(&Scene::parse(&copy).unwrap(), &[GOLD]);
    assert_ne!(a, b);
    assert_eq!(gold_ops(&a), gold_ops(&b) + 9);
    // La provenance suit le dessin dans les deux PDF.
    let sha = fingerprint(&xml);
    for bytes in [&a, &b] {
        assert!(bytes.windows(64).any(|w| w == sha.as_bytes()));
    }
    assert_eq!(fs::read(&inkml_path).unwrap(), before);
}

#[test]
fn retouches_hors_perimetre_signalees() {
    let svg = read("examples/O-volute.svg");
    let cases = [
        (
            r#"<rect width="256" height="256"/>"#,
            r#"<rect width="256" height="256" stroke="red"/>"#,
            "stroke",
        ),
        (
            r#"<rect width="256" height="256"/>"#,
            r#"<rect width="256" height="256" style="opacity:.5"/>"#,
            "opacity",
        ),
        (
            r#"<g transform="rotate(90 128 128)">"#,
            r#"<g transform="matrix(0 1 -1 0 256 0)">"#,
            "transform",
        ),
        (r##"fill="#153b6a""##, r#"fill="navy""#, "fill"),
        (
            r#"<rect width="256" height="256"/>"#,
            r#"<rect width="256" height="256" inkscape:transform-center-x="3"/>"#,
            "inkscape:transform-center-x",
        ),
    ];
    for (from, to, property) in cases {
        let edited = svg.replacen(from, to, 1);
        let err = Scene::parse(&edited).unwrap_err();
        assert_eq!(err.property.as_deref(), Some(property), "{err}");
        let line = edited.lines().position(|l| l.contains(to)).unwrap() as u32 + 1;
        assert_eq!(err.line, line, "{err}");
    }
    let edited = svg.replacen("<rect", "<text>B</text><rect", 1);
    let err = Scene::parse(&edited).unwrap_err();
    assert_eq!(
        (err.element.as_str(), err.property.as_deref()),
        ("text", None)
    );
    assert!(err.to_string().starts_with("ligne 4, <text>"), "{err}");
}

fn plate(scene: &Scene) -> Pixmap {
    let svg = scene.plate_svg(GOLD);
    let tree = usvg::Tree::from_str(&svg, &Default::default(), &Default::default()).unwrap();
    let mut image = Pixmap::new(256, 256).unwrap();
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(0.5, 0.5),
        &mut image.as_mut(),
    );
    image
}

fn plate_reference(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/references/plaque-or-{name}.png"))
}

const SPECIMENS: [&str; 2] = ["O-volute", "B-azur-42"];

#[test]
fn plaques_or_des_deux_specimens() {
    for name in SPECIMENS {
        let scene = Scene::parse(&read(&format!("examples/{name}.svg"))).unwrap();
        let actual = plate(&scene);
        let expected = Pixmap::load_png(plate_reference(name)).unwrap();
        let changes = actual
            .pixels()
            .iter()
            .zip(expected.pixels())
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(changes, 0, "plaque {name} changée sur {changes} pixels");
    }
}

#[test]
#[ignore = "remplace les plaques de référence"]
fn remplacer_les_plaques() {
    for name in SPECIMENS {
        let scene = Scene::parse(&read(&format!("examples/{name}.svg"))).unwrap();
        plate(&scene).save_png(plate_reference(name)).unwrap();
    }
}

#[test]
fn les_exemples_du_module_sont_acceptes() {
    for name in ["B-azur", "B-azur-42", "O-volute", "o"] {
        let scene = Scene::parse(&read(&format!("examples/{name}.svg"))).unwrap();
        assert!(scene.shapes().count() > 0, "{name}");
    }
}

/// Remplace la première occurrence sur la ligne qui contient `marker`.
fn on_line(svg: &str, marker: &str, from: &str, to: &str) -> String {
    let out: String = svg
        .lines()
        .map(|l| {
            if l.contains(marker) {
                l.replacen(from, to, 1)
            } else {
                l.to_string()
            }
        })
        .map(|l| l + "\n")
        .collect();
    assert_ne!(out, svg, "{marker} : rien remplacé");
    out
}

fn export(svg: &str) -> Vec<u8> {
    pdf::write(&Scene::parse(svg).unwrap(), &[GOLD])
}

#[test]
fn style_recolore_la_volute() {
    let svg = read("examples/O-volute.svg");
    let green = export(&green_copy(&svg));
    // Inkscape écrit la couleur retouchée dans style à la place de fill.
    let edited = on_line(
        &svg,
        r#"id="manuscrit""#,
        r##"fill="#edbd57""##,
        r#"style="fill:#57b79e""#,
    );
    let bytes = export(&edited);
    assert_eq!(gold_ops(&bytes), gold_ops(&export(&svg)) - 9);
    assert_eq!(bytes, green);
}

#[test]
fn style_l_emporte_sur_fill() {
    let svg = read("examples/O-volute.svg");
    let original = export(&svg);
    let green = export(&green_copy(&svg));
    let both = on_line(
        &svg,
        r#"id="manuscrit""#,
        r##"fill="#edbd57""##,
        r##"fill="#edbd57" style="fill:#57b79e""##,
    );
    assert_eq!(export(&both), green);
    // Et dans l’autre sens, avec un !important sans effet.
    let back = on_line(
        &svg,
        r#"id="manuscrit""#,
        r##"fill="#edbd57""##,
        r##"fill="#57b79e" style="fill:#edbd57!important""##,
    );
    assert_eq!(export(&back), original);
    // Le style d’un groupe parent cède devant l’attribut d’un enfant.
    let svg_b = read("examples/B-azur-42.svg");
    let parent = on_line(
        &svg_b,
        r#"id="dorure""#,
        r##"fill="#edbd57""##,
        r##"style="fill:#edbd57;fill-rule:nonzero""##,
    );
    assert_eq!(export(&parent), export(&svg_b));
}

#[test]
fn style_clip_rule_sur_une_decoupe() {
    let svg = read("examples/B-azur-42.svg");
    let edited = on_line(
        &svg,
        r#"id="hors-lettre""#,
        r#"clip-rule="evenodd""#,
        r#"style="clip-rule:evenodd""#,
    );
    assert_eq!(export(&edited), export(&svg));
}

#[test]
fn style_hors_perimetre_refuse() {
    let svg = read("examples/O-volute.svg");
    let rect = r#"<rect width="256" height="256"/>"#;
    let cases = [
        (
            r#"<rect width="256" height="256" style="stroke:red"/>"#,
            "stroke",
            "red",
        ),
        (
            r##"<rect width="256" height="256" style="fill:#000;opacity:.5"/>"##,
            "opacity",
            ".5",
        ),
        (
            r##"<rect width="256" height="256" style="fill: #000"/>"##,
            "style",
            "fill: #000",
        ),
        (
            r##"<rect width="256" height="256" style="fill:#000;fill:#111"/>"##,
            "fill",
            "#111",
        ),
        (
            r#"<rect width="256" height="256" style="fill:navy"/>"#,
            "fill",
            "navy",
        ),
        (
            r#"<rect width="256" height="256" style="clip-rule:evenodd"/>"#,
            "clip-rule",
            "evenodd",
        ),
        (
            r#"<rect width="256" height="256" style="fill-rule:pair"/>"#,
            "fill-rule",
            "pair",
        ),
    ];
    for (to, property, value) in cases {
        let edited = svg.replacen(rect, to, 1);
        let err = Scene::parse(&edited).unwrap_err();
        assert_eq!(err.line, 4, "{err}");
        assert_eq!(err.element, "rect", "{err}");
        assert_eq!(err.property.as_deref(), Some(property), "{err}");
        assert_eq!(err.value.as_deref(), Some(value), "{err}");
    }
}
