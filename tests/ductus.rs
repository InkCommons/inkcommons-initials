use inkcommons_initials::{Gesture, Pen, ductus::sample};
use serde_json::{Value, json};

const MASTER: &str = include_str!("../data/alphabets/lombardes/ductus.json");

fn document() -> Value {
    json!({"version":1,"alphabet":"essai","variants":[{
        "letter":"A","variant":"simple","source":"essai",
        "strokes":[
            {"liftMs":0,"start":[-1,0,20],"segments":[[-1,3,2,3,2,0,80],[5,0,70]]},
            {"liftMs":120,"start":[5,0,50],"segments":[]}
        ]
    }]})
}

#[test]
fn courbe_droite_et_reprise_sur_place() {
    let replay = sample(&document().to_string()).unwrap().remove(0);
    let p = &replay.points;
    assert_eq!(p.len(), 6);
    assert_eq!((p[1].x, p[1].y, p[1].pressure), (-0.222, 2., 0.4));
    assert_eq!((p[2].x, p[2].y, p[2].pressure), (1.222, 2., 0.6));
    assert_eq!((p[3].x, p[3].time_ms, p[3].pressure), (2., 48., 0.8));
    assert_eq!((p[4].x, p[4].time_ms, p[4].pen_down), (5., 64., 1));
    assert_eq!((p[5].x, p[5].time_ms, p[5].pen_down), (5., 184., 0));
    assert!(
        replay
            .inkml
            .contains(r#"<trace xml:id="t1">5 0 184 0.5</trace>"#)
    );
}

#[test]
fn seules_les_coordonnees_et_les_listes_acceptent_des_tableaux() {
    let mut doc = document();
    let positional = json!([0, [0, 0, 50], []]);
    doc["variants"][0]["strokes"][0] = positional;
    assert!(sample(&doc.to_string()).is_err());
    doc["variants"][0] = json!(["A", "simple", "essai", [
        {"liftMs":0,"start":[0,0,50],"segments":[]}
    ]]);
    assert!(sample(&doc.to_string()).is_err());
    let positional = json!([1, "essai", document()["variants"]]);
    assert!(sample(&positional.to_string()).is_err());
}

#[test]
fn validation_du_profil_et_des_variantes() {
    let valid = document();
    for (pointer, value) in [
        ("/version", json!(2)),
        ("/alphabet", json!("a/b")),
        ("/variants/0/letter", json!("é")),
        ("/variants/0/strokes", json!([])),
        ("/variants/0/strokes/0/liftMs", json!(1)),
        ("/variants/0/strokes/1/liftMs", json!(0)),
        ("/variants/0/strokes/1/start", json!([1, 0, 101])),
        ("/variants/0/strokes/0/segments/0", json!([1, 2, 3, 4])),
        ("/variants/0/strokes/0/segments/0/2", json!(-257)),
        ("/variants/0/strokes/0/segments/0/3", json!(0.75)),
        (
            "/variants/0/strokes/0/segments",
            json!(vec![[256, 256, -256, -256, 0, 0, 0]; 64]),
        ),
    ] {
        let mut bad = valid.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        assert!(sample(&bad.to_string()).is_err(), "{pointer}");
    }
    let mut variants = valid;
    let copy = variants["variants"][0].clone();
    variants["variants"].as_array_mut().unwrap().push(copy);
    assert!(sample(&variants.to_string()).is_err());
    variants["variants"][1]["variant"] = json!("autre");
    assert_eq!(sample(&variants.to_string()).unwrap().len(), 2);
    variants["variants"][0]["inconnu"] = json!(0);
    assert!(sample(&variants.to_string()).is_err());
}

#[test]
fn exemple_de_specification_et_schema_lisibles() {
    let spec = include_str!("../docs/spec/ductus-v1.md");
    let snippet = spec
        .split("```json")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    assert_eq!(sample(snippet).unwrap()[0].letter, 'I');
    let schema: Value =
        serde_json::from_str(include_str!("../docs/spec/ductus-v1.schema.json")).unwrap();
    assert_eq!(schema["properties"]["version"]["const"], 1);
}

#[test]
fn alphabet_complet_rejouable_sans_perdre_un_point() {
    let models: Value = serde_json::from_str(MASTER).unwrap();
    let first = sample(MASTER).unwrap();
    let letters: String = first.iter().map(|r| r.letter).collect();
    assert_eq!(letters, "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    for (i, (a, b)) in first.iter().zip(sample(MASTER).unwrap()).enumerate() {
        assert_eq!(a.points, b.points);
        assert_eq!(a.inkml, b.inkml);
        assert!(include_str!("../docs/sources.md").contains(&format!("### {}\n", a.source)));
        let xml = roxmltree::Document::parse(&a.inkml).unwrap();
        let traces: Vec<_> = xml
            .descendants()
            .filter(|n| n.has_tag_name("trace"))
            .collect();
        let strokes = models["variants"][i]["strokes"].as_array().unwrap();
        assert_eq!(traces.len(), strokes.len());
        let mut points = a.points.iter();
        let mut time = 0.;
        for (k, (trace, stroke)) in traces.iter().zip(strokes).enumerate() {
            assert_eq!(
                trace
                    .attribute(("http://www.w3.org/XML/1998/namespace", "id"))
                    .unwrap(),
                format!("t{k}")
            );
            for (j, row) in trace.text().unwrap().split(',').enumerate() {
                let v: Vec<f64> = row.split_whitespace().map(|s| s.parse().unwrap()).collect();
                let p = points.next().unwrap();
                time += if j == 0 {
                    stroke["liftMs"].as_f64().unwrap()
                } else {
                    16.
                };
                assert_eq!(p.time_ms, time);
                assert_eq!(p.pen_down, u8::from(j != 0));
                assert_eq!(v, [p.x, p.y, time, p.pressure]);
            }
        }
        assert!(points.next().is_none());
    }
}

#[test]
fn le_geste_inkml_et_les_points_donnent_le_meme_contour() {
    let samples = sample(MASTER).unwrap();
    let pen = Pen::Pointed {
        min_width: 1.4,
        max_width: 18.,
    };
    for i in [0, 9, 14, 25] {
        let r = &samples[i];
        let direct = Gesture::Cursive(&r.points).draw(pen).unwrap();
        let imported = Gesture::Inkml(&r.inkml).draw(pen).unwrap();
        assert_eq!(direct.outline, imported.outline);
    }
}
