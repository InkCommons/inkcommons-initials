use inkcommons_initials::{
    Effects, Error, Flow, Gesture, Pen, Tines,
    cursive::{PenPoint, Writer},
};
use kurbo::{BezPath, Shape};

const BROAD: Pen = Pen::Broad {
    width: 10.,
    thickness: 1.,
    angle_deg: 30.,
};
const POINT: Pen = Pen::Pointed {
    min_width: 2.,
    max_width: 10.,
};
const ANGLE: Effects = Effects {
    variable_angle: true,
    writer: None,
    flow: None,
    tines: None,
    start_drop: 0.,
    end_drop: 0.,
    smooth: 0.,
};

fn draw(extra: &str, trace: &str, pen: Pen, fx: Effects) -> BezPath {
    let xml = format!(
        r#"<ink xmlns="http://www.w3.org/2003/InkML"><traceFormat><channel name="X"/><channel name="Y"/>{extra}</traceFormat><trace>{trace}</trace></ink>"#
    );
    Gesture::Inkml(&xml).draw_with(pen, fx).unwrap().outline
}

#[test]
fn inclinaison_azimut_et_replis() {
    let tilt = r#"<channel name="OTx"/><channel name="OTy"/>"#;
    let polar = r#"<channel name="OA" units="rad"/><channel name="OE"/>"#;
    let fixed = draw("", "0 0,40 0", BROAD, Effects::default());
    assert_eq!(
        draw(tilt, "0 0 45 0,40 0 45 0", BROAD, Effects::default()),
        fixed
    );
    assert_eq!(draw(tilt, "0 0 0 0,40 0 0 0", BROAD, ANGLE), fixed);
    assert_eq!(draw(polar, "0 0 1 90,40 0 1 90", BROAD, ANGLE), fixed);
    let varying = draw(tilt, "0 0 0 45,40 0 45 0", BROAD, ANGLE);
    assert_eq!(
        varying,
        draw(polar, "0 0 0 45,40 0 1.5707963267948966 45", BROAD, ANGLE)
    );
    assert!(!varying.contains((1., 3.).into()));
    assert!(varying.contains((39., 4.).into()));
    let writer = Effects {
        writer: Some(Writer {
            pen_angle: 45.,
            ..Writer::default()
        }),
        ..ANGLE
    };
    let pts = [
        PenPoint::default(),
        PenPoint {
            x: 40.,
            pen_down: 1,
            ..Default::default()
        },
    ];
    let actual = Gesture::Cursive(&pts).draw_with(BROAD, writer).unwrap();
    assert_eq!(actual.outline.bounding_box().height(), 1.);
    assert_eq!(draw(tilt, "0 0 0 45,40 0 45 0", BROAD, writer), varying);
}

#[test]
fn ouverture_asymetrique_et_memoire_entre_points_seulement() {
    let tines = Tines {
        up_ratio: 0.25,
        bias: 0.5,
        release_ms: 40.,
    };
    let fx = Effects {
        tines: Some(tines),
        ..Default::default()
    };
    let fmt = r#"<channel name="F"/><channel name="T"/>"#;
    let down = draw(fmt, "0 0 1 0,0 30 1 30", POINT, fx).bounding_box();
    assert_eq!((down.x0, down.x1), (-7., 3.));
    assert_eq!(
        draw(fmt, "0 30 1 0,0 0 1 30", POINT, fx)
            .bounding_box()
            .width(),
        4.
    );
    let falling = "0 0 1 0,0 30 0 10,0 60 0 500";
    let lag = draw(fmt, falling, POINT, fx);
    let instant = draw(
        fmt,
        falling,
        POINT,
        Effects {
            tines: Some(Tines {
                release_ms: 0.,
                ..tines
            }),
            ..fx
        },
    );
    assert!(lag.contains((-4., 30.).into()) && !instant.contains((-4., 30.).into()));
    assert!(!lag.contains((-4., 60.).into()));
    let xml = format!(
        r#"<ink xmlns="http://www.w3.org/2003/InkML"><traceFormat><channel name="X"/><channel name="Y"/>{fmt}</traceFormat><trace>0 0 1 0,0 30 1 10</trace><trace>30 0 0 12,30 30 0 20</trace></ink>"#
    );
    let p = Gesture::Inkml(&xml).draw_with(POINT, fx).unwrap().outline;
    assert!(!p.contains((26., 0.).into()));
}

#[test]
fn debit_conditionne_par_le_temps_et_gouttes_independantes() {
    let fx = Effects {
        flow: Some(Flow {
            reference_speed: 100.,
            reduction: 0.6,
        }),
        ..Default::default()
    };
    let time = r#"<channel name="T" units="s"/>"#;
    let width = |fmt, trace| draw(fmt, trace, POINT, fx).bounding_box().height();
    assert_eq!(width("", "0 0,100 0"), 6.);
    assert_eq!(width(time, "0 0 1,100 0 1"), 6.);
    assert_eq!(width(time, "0 0 0,100 0 1"), 4.2);
    assert!(width(time, "0 0 0,100 0 0.1") < 4.2);
    let drops = draw(
        "",
        "0 0,100 0",
        POINT,
        Effects {
            start_drop: 4.,
            end_drop: 5.,
            ..fx
        },
    );
    assert_eq!(
        (drops.bounding_box().x0, drops.bounding_box().x1),
        (-4., 105.)
    );
    assert!(!drops.contains((50., 3.1).into()));
}

#[test]
fn gouttes_effilees_dans_le_sens_du_trait() {
    let fx = Effects {
        start_drop: 4.,
        end_drop: 4.,
        ..Default::default()
    };
    // Même rayon aux deux bouts. Le contact seul a un rayon de 3.
    let direct = draw("", "0 0,100 0", POINT, fx);
    let inverse = draw("", "100 0,0 0", POINT, fx);
    let vertical = draw("", "0 0,0 100", POINT, fx);
    assert_eq!(
        direct
            .elements()
            .iter()
            .filter(|e| matches!(e, kurbo::PathEl::MoveTo(_)))
            .count(),
        1
    );
    // Sur un seul segment, la demi-largeur décroît jusqu’au raccord
    // à 20 unités de l’attaque et à 10 unités de l’arrêt.
    for (x, radius) in [
        (0., 4.),
        (5., 3.844),
        (10., 3.5),
        (15., 3.156),
        (20., 3.),
        (90., 3.),
        (92.5, 3.156),
        (95., 3.5),
        (97.5, 3.844),
        (100., 4.),
    ] {
        for sign in [-1., 1.] {
            for (delta, inside) in [(-0.06, true), (0.06, false)] {
                let y = sign * (radius + delta);
                assert_eq!(direct.contains((x, y).into()), inside, "{x}, {y}");
                assert_eq!(inverse.contains((100. - x, y).into()), inside);
                assert_eq!(vertical.contains((y, x).into()), inside);
            }
        }
    }
}

#[test]
fn goutte_suit_le_coude_et_respecte_les_leves() {
    let fx = Effects {
        start_drop: 4.,
        ..Default::default()
    };
    let p = draw("", "0 0,0 0,5 0,5 50</trace><trace>40 0,40 50", POINT, fx);
    assert!(p.contains((8.4, 5.).into()));
    assert!(!p.contains((8.1, 15.).into()));
    assert!(!p.contains((8.1, 50.).into()));
    assert!(p.contains((43.4, 10.).into()));
    // Un point posé, un trait très court ou un contact déjà large
    // ne doivent pas se transformer en tache.
    for trace in ["0 0,0 0", "0 0,2 0"] {
        assert_eq!(
            draw("", trace, POINT, fx),
            draw("", trace, POINT, Effects::default())
        );
    }
    let pressure = r#"<channel name="F"/>"#;
    let wide = "0 0 1,100 0 1";
    assert_eq!(
        draw(pressure, wide, POINT, fx),
        draw(pressure, wide, POINT, Effects::default())
    );
}

#[test]
fn rejeter_les_reglages_incoherents() {
    for fx in [
        Effects {
            smooth: f64::NAN,
            ..Default::default()
        },
        Effects {
            start_drop: -1.,
            ..Default::default()
        },
        Effects {
            flow: Some(Flow {
                reference_speed: 0.,
                reduction: 0.1,
            }),
            ..Default::default()
        },
        Effects {
            tines: Some(Tines {
                up_ratio: 0.3,
                bias: 0.,
                release_ms: 10.,
            }),
            ..Default::default()
        },
    ] {
        assert_eq!(
            Gesture::Cursive(&[]).draw_with(BROAD, fx).unwrap_err(),
            Error::InvalidPen
        );
    }
}
