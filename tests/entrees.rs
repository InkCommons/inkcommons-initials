use inkcommons_initials::{
    Error, Gesture, Pen,
    cursive::{FrenchHand, FrenchStyle, PenPoint, export_inkml, layout_french_hand},
};
use kurbo::{Point, Shape};

const PEN: Pen = Pen::Pointed {
    min_width: 0.01,
    max_width: 0.1,
};

#[test]
fn o_reproductible_depuis_la_main_et_la_graine() {
    let hand = FrenchHand::Eduscol2013A;
    let points = layout_french_hand("O", 7, &hand.pen(), &FrenchStyle::default(), hand).unwrap();
    let xml = export_inkml("O", &points, hand.name(), 7, "fr").unwrap();
    assert_eq!(xml, include_str!("../examples/o.inkml"));
}

#[test]
fn reprises_et_temps_du_geste_source_restent_accessibles() {
    let hand = FrenchHand::Anglaise1900;
    let points = layout_french_hand("É", 17, &hand.pen(), &FrenchStyle::default(), hand).unwrap();
    assert!(points.iter().filter(|p| p.pen_down == 0).count() >= 2);
    let drawing = Gesture::Cursive(&points).draw(PEN).unwrap();
    assert_eq!(drawing.source, Gesture::Cursive(&points));
    let xml = export_inkml("É", &points, hand.name(), 17, "fr").unwrap();
    let replay = Gesture::Inkml(&xml).draw(PEN).unwrap();
    assert_eq!(replay.source, Gesture::Inkml(&xml));
    // L’export de Cursive quantifie les coordonnées et la pression.
    assert!((drawing.outline.area() - replay.outline.area()).abs() < 0.0002);
}

#[test]
fn contextes_locaux_canaux_ordonnes_et_leves() {
    let xml = r##"<ink xmlns="http://www.w3.org/2003/InkML">
      <definitions>
        <traceFormat xml:id="fmt">
          <channel name="Y"/><channel name="X"/><channel name="F" min="0" max="1024"/>
          <channel name="T"/><channel name="OTx"/><channel name="OTy"/>
        </traceFormat>
        <context xml:id="stylet" traceFormatRef="#fmt"/>
      </definitions>
      <traceGroup contextRef="#stylet">
        <trace timeOffset="17">0 0 1024 0 10 5, 0 2 1024 100 8 4</trace>
        <trace type="penUp">0 2 0 101 5 0, 0 5 0 105 0 0</trace>
        <trace>0 5 0 106 0 0</trace>
      </traceGroup>
      <trace>9 0</trace>
    </ink>"##;
    let drawing = Gesture::Inkml(xml).draw(PEN).unwrap();
    assert_eq!(drawing.source, Gesture::Inkml(xml));
    let path = drawing.outline;
    assert!(path.contains(Point::new(1., 0.045)));
    assert!(!path.contains(Point::new(3., 0.)));
    assert!(path.contains(Point::new(5., 0.)));
    assert!(!path.contains(Point::new(5., 0.01)));
    assert!(path.contains(Point::new(9., 0.026)));
}

#[test]
fn rejet_des_traces_ambigues_et_echantillons_invalides() {
    for body in [
        "<trace>10 20, 1</trace>",
        "<trace>NaN 1</trace>",
        "<trace>1 2, '3 4</trace>",
        "<trace/>",
        "<trace contextRef='#absent'>1 2</trace>",
        "<context xml:id='a' contextRef='#a'/><trace>0 1</trace>",
        "<traceFormat><channel name='X'/></traceFormat><trace>0</trace>",
        "<traceFormat><channel name='X'/><channel name='Y'/><channel name='F'/></traceFormat><trace>0 0 1.1</trace>",
    ] {
        let xml = format!(r#"<ink xmlns="http://www.w3.org/2003/InkML">{body}</ink>"#);
        assert!(Gesture::Inkml(&xml).draw(PEN).is_err(), "{body}");
    }
    let invalid = PenPoint {
        pressure: f64::NAN,
        ..Default::default()
    };
    assert_eq!(
        Gesture::Cursive(&[invalid]).draw(PEN).unwrap_err(),
        Error::InvalidSample
    );
}

#[test]
fn cas_degeneres_et_limites_de_grille() {
    assert_eq!(Gesture::Cursive(&[]).draw(PEN).unwrap_err(), Error::NoArea);
    let far = PenPoint {
        x: 1e30,
        ..Default::default()
    };
    assert_eq!(
        Gesture::Cursive(&[far]).draw(PEN).unwrap_err(),
        Error::OutOfRange
    );
    let point = [PenPoint::default()];
    for pen in [
        Pen::Broad {
            width: 0.,
            thickness: 0.,
            angle_deg: 30.,
        },
        Pen::Broad {
            width: 2.,
            thickness: 1.,
            angle_deg: f64::INFINITY,
        },
        Pen::Pointed {
            min_width: 2.,
            max_width: 1.,
        },
        Pen::Brush {
            width: 1.,
            taper: 0.8,
        },
    ] {
        assert_eq!(
            Gesture::Cursive(&point).draw(pen).unwrap_err(),
            Error::InvalidPen
        );
    }
}
