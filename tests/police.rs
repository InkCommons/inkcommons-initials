//! Police couleur COLRv1 et repli monochrome, relus avec read-fonts.
use inkcommons_initials::{
    font::{self, RUBRICELLE, UNITS_PER_EM},
    scene::{GOLD, Scene},
};
use read_fonts::{
    FontRef, TableProvider,
    tables::colr::{LayerList, Paint},
};
use std::{fs, path::Path};

fn scene(name: &str) -> Scene {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("examples/{name}.svg"));
    Scene::parse(&fs::read_to_string(path).unwrap()).unwrap()
}

/// Couleurs des feuilles, dans l’ordre de peinture.
fn leaves(paint: &Paint, layers: &LayerList, out: &mut Vec<u16>) {
    match paint {
        Paint::ColrLayers(p) => {
            let first = p.first_layer_index() as usize;
            for i in first..first + p.num_layers() as usize {
                leaves(&layers.paints().get(i).unwrap(), layers, out);
            }
        }
        Paint::Glyph(g) => match g.paint().unwrap() {
            Paint::Solid(s) => out.push(s.palette_index()),
            _ => panic!("peinture inattendue"),
        },
        _ => panic!("peinture inattendue"),
    }
}

#[test]
fn deux_specimens_en_couleur_et_en_contours() {
    let (b, o) = (scene("B-azur-42"), scene("O-volute"));
    let fonts = font::build(&[('O', &o), ('B', &b)], RUBRICELLE).unwrap();
    // Octets reproductibles.
    let again = font::build(&[('B', &b), ('O', &o)], RUBRICELLE).unwrap();
    assert_eq!(fonts.color, again.color);
    assert_eq!(fonts.mono, again.mono);

    let color = FontRef::new(&fonts.color).unwrap();
    assert_eq!(color.head().unwrap().units_per_em(), UNITS_PER_EM);
    let cmap = color.cmap().unwrap();
    let gid = |c: char| cmap.map_codepoint(c).unwrap().to_u32();
    assert_eq!((gid('B'), gid('b'), gid('O'), gid('o')), (2, 2, 3, 3));

    let colr = color.colr().unwrap();
    assert_eq!(colr.version(), 1);
    let cpal = color.cpal().unwrap();
    let records = cpal.color_records_array().unwrap().unwrap();
    let rgb: Vec<[u8; 3]> = records.iter().map(|r| [r.red, r.green, r.blue]).collect();
    let gold = rgb.iter().position(|c| *c == GOLD.preview).unwrap() as u16;
    let layers = colr.layer_list().unwrap().unwrap();
    let bases = colr.base_glyph_list().unwrap().unwrap();
    let records = bases.base_glyph_paint_records();
    assert_eq!(records.len(), 2);
    for (record, scene) in records.iter().zip([&b, &o]) {
        let mut out = Vec::new();
        leaves(
            &record.paint(bases.offset_data()).unwrap(),
            &layers,
            &mut out,
        );
        // Deux couches voisines ont toujours des couleurs différentes.
        assert!(out.windows(2).all(|w| w[0] != w[1]));
        assert!(out.contains(&gold));
        let mut used: Vec<_> = out.iter().map(|&i| rgb[i as usize]).collect();
        used.sort();
        used.dedup();
        let mut expected: Vec<_> = scene.shapes().map(|s| s.color).collect();
        expected.sort();
        expected.dedup();
        assert_eq!(used, expected);
    }

    // Le repli garde les mêmes glyphes de base, sans table de couleur.
    let mono = FontRef::new(&fonts.mono).unwrap();
    assert!(mono.colr().is_err() && mono.cpal().is_err());
    assert_eq!(mono.cmap().unwrap().map_codepoint('B').unwrap().to_u32(), 2);
    assert_eq!(mono.maxp().unwrap().num_glyphs(), 4);
    let glyf = mono.glyf().unwrap();
    let loca = mono.loca(None).unwrap();
    for g in [2u32, 3] {
        let glyph = loca.get_glyf(g.into(), &glyf).unwrap().unwrap();
        assert!(glyph.number_of_contours() > 2);
        assert!(glyph.y_max() <= UNITS_PER_EM as i16 && glyph.y_min() >= 0);
    }
}

#[test]
fn noms_originaux_et_licence_ofl() {
    let b = scene("B-azur-42");
    let fonts = font::build(&[('B', &b)], RUBRICELLE).unwrap();
    for (bytes, family) in [
        (&fonts.color, "Rubricelle"),
        (&fonts.mono, "Rubricelle Mono"),
    ] {
        let font = FontRef::new(bytes).unwrap();
        let name = font.name().unwrap();
        let found: Vec<String> = name
            .name_record()
            .iter()
            .filter(|r| r.name_id().to_u16() == 1)
            .map(|r| r.string(name.string_data()).unwrap().to_string())
            .collect();
        assert_eq!(found, [family]);
        let text = |id: u16| {
            name.name_record()
                .iter()
                .find(|r| r.name_id().to_u16() == id)
                .map(|r| r.string(name.string_data()).unwrap().to_string())
                .unwrap()
        };
        assert_eq!(text(0), "Copyright (c) Sébastien Celles 2026");
        assert!(text(13).contains("SIL Open Font License, Version 1.1"));
        assert_eq!(text(14), "https://openfontlicense.org");
        // Aucun nom réservé n’est déclaré.
        assert!(!text(13).contains("Reserved"));
        assert_eq!(font.os2().unwrap().fs_type(), 0);
    }
}

#[test]
fn capitales_refusees() {
    let b = scene("B-azur-42");
    assert!(font::build(&[('é', &b)], RUBRICELLE).is_err());
    assert!(font::build(&[('B', &b), ('B', &b)], RUBRICELLE).is_err());
}
