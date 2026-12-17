use inkcommons_initials::{
    Effects, Gesture, Pen, ductus,
    initial::{Initial, Palette, fingerprint, matches_companion},
};
use resvg::{tiny_skia, usvg};
use roxmltree::Document;

const MASTER: &str = "ductus-v1/lombardes/B/principale";
const INK: &str = include_str!("../examples/B-azur.inkml");
const SVG: &str = include_str!("../examples/B-azur.svg");
const PEN: Pen = Pen::Pointed {
    min_width: 1.4,
    max_width: 18.,
};
const INKSCAPE: &str = "http://www.inkscape.org/namespaces/inkscape";

#[test]
fn association_stricte_et_sans_geste_embarque() {
    assert_eq!(
        fingerprint("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert!(matches_companion(SVG, MASTER, INK));
    assert!(!matches_companion(SVG, MASTER, &format!("{INK}\n")));
    assert!(!matches_companion(SVG, "autre", INK));
    assert!(!matches_companion(
        &SVG.replace("data-inkml-sha256", "autre"),
        MASTER,
        INK
    ));
    assert!(matches_companion(
        &SVG.replace("#153b6a", "#ffffff"),
        MASTER,
        INK
    ));
    assert!(!SVG.contains("<trace") && !SVG.contains("<ink") && !SVG.contains("<metadata"));
    assert!(!SVG.contains("href=") && !SVG.contains("stroke-width"));
    assert!(Initial::new("x\"><script>", INK, PEN, Effects::default()).is_err());
    let initial = Initial::new(MASTER, INK, PEN, Effects::default()).unwrap();
    assert_eq!(initial.companion(), INK);
    assert_eq!(initial.svg(Palette::Azur), SVG);
}

#[test]
fn groupes_editables_et_ordre_des_traces() {
    let doc = Document::parse(SVG).unwrap();
    let layers: Vec<_> = doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("g"))
        .collect();
    let ids = [
        "fond",
        "cadre",
        "contreformes",
        "lettre",
        "ornements",
        "dorure",
    ];
    assert_eq!(layers.len(), ids.len());
    for (layer, id) in layers.iter().zip(ids) {
        assert_eq!(layer.attribute("id"), Some(id));
        assert_eq!(layer.attribute((INKSCAPE, "groupmode")), Some("layer"));
        assert!(layer.has_attribute((INKSCAPE, "label")));
        let expected = matches!(id, "contreformes" | "lettre").then_some("0 1 2 3 4 5 6");
        assert_eq!(layer.attribute("data-traces"), expected);
    }
    assert_eq!(
        layers[2]
            .descendants()
            .filter(|n| n.has_tag_name("path"))
            .count(),
        2
    );
    let path = layers[3].first_element_child().unwrap();
    let plain = Gesture::Inkml(INK).draw(PEN).unwrap().outline.to_svg();
    assert_eq!(path.attribute("d"), Some(plain.as_str()));
    assert_eq!(
        path.attribute("transform"),
        layers[2]
            .first_element_child()
            .unwrap()
            .attribute("transform")
    );
}

#[test]
fn correspondance_sans_identifiants_avec_leve_et_lissage() {
    let xml = r#"<ink xmlns="http://www.w3.org/2003/InkML"><trace>0 0,0 40</trace><trace type="penUp">0 40,40 0</trace><traceGroup><trace>40 0,40 40</trace></traceGroup></ink>"#;
    let initial = Initial::new(
        "essai",
        xml,
        PEN,
        Effects {
            smooth: 0.25,
            ..Default::default()
        },
    )
    .unwrap();
    let svg = initial.svg(Palette::Or);
    assert_eq!(svg.matches("data-traces=\"0 1\"").count(), 2);
    assert!(!svg.contains("vide-"));
    let doc = Document::parse(&svg).unwrap();
    let letter = doc
        .descendants()
        .find(|n| n.attribute("id") == Some("lettre"))
        .unwrap();
    assert!(
        letter
            .first_element_child()
            .unwrap()
            .attribute("d")
            .unwrap()
            .contains('Q')
    );
}

fn render(svg: &str) -> tiny_skia::Pixmap {
    let tree = usvg::Tree::from_str(svg, &Default::default(), &Default::default()).unwrap();
    let mut image = tiny_skia::Pixmap::new(128, 128).unwrap();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(0.25, 0.25),
        &mut image.as_mut(),
    );
    image
}

#[test]
fn quatre_palettes_et_masquage_des_six_calques() {
    let initial = Initial::new(MASTER, INK, PEN, Effects::default()).unwrap();
    let mut colors = Vec::new();
    for palette in [
        Palette::Azur,
        Palette::Vermillon,
        Palette::VertDeGris,
        Palette::Or,
    ] {
        let svg = initial.svg(palette);
        let full = render(&svg);
        let color = full.pixel(24, 64).unwrap();
        assert!(!colors.contains(&color));
        colors.push(color);
        for id in [
            "fond",
            "cadre",
            "contreformes",
            "lettre",
            "ornements",
            "dorure",
        ] {
            let hidden = svg.replace(&format!("id=\"{id}\""), "display=\"none\"");
            assert!(full.data() != render(&hidden).data(), "{palette:?} {id}");
        }
    }
}

#[test]
fn chaque_capitale_garde_son_compagnon() {
    let alphabet = ductus::sample(include_str!("../data/alphabets/lombardes/ductus.json")).unwrap();
    for r in alphabet {
        let id = format!("ductus-v1/lombardes/{}/{}", r.letter, r.variant);
        let svg = Initial::new(&id, &r.inkml, PEN, Effects::default())
            .unwrap()
            .svg(Palette::Azur);
        assert!(matches_companion(&svg, &id, &r.inkml));
        assert!(svg.contains("id=\"lettre\""));
    }
}
