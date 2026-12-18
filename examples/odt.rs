//! Document LibreOffice avec deux lettrines.
//!
//! Le premier paragraphe utilise la lettrine native de Writer et la police
//! Rubricelle intégrée au fichier. Le second place le SVG du O à volute comme
//! image ancrée au paragraphe. Le fichier est écrit dans
//! `target/integrations/odt/lettrines.odt`, avec des octets reproductibles.
use std::{fs, path::Path};

const MIMETYPE: &str = "application/vnd.oasis.opendocument.text";

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3">
 <manifest:file-entry manifest:full-path="/" manifest:version="1.3" manifest:media-type="application/vnd.oasis.opendocument.text"/>
 <manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>
 <manifest:file-entry manifest:full-path="styles.xml" manifest:media-type="text/xml"/>
 <manifest:file-entry manifest:full-path="settings.xml" manifest:media-type="text/xml"/>
 <manifest:file-entry manifest:full-path="meta.xml" manifest:media-type="text/xml"/>
 <manifest:file-entry manifest:full-path="Fonts/Rubricelle.ttf" manifest:media-type="application/x-font-ttf"/>
 <manifest:file-entry manifest:full-path="Fonts/RubricelleMono.ttf" manifest:media-type="application/x-font-ttf"/>
 <manifest:file-entry manifest:full-path="Pictures/O-volute.svg" manifest:media-type="image/svg+xml"/>
</manifest:manifest>
"#;

const NS: &str = r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.3""#;

fn font_face(name: &str, file: &str) -> String {
    format!(
        r#"<style:font-face style:name="{name}" svg:font-family="'{name}'" style:font-pitch="variable"><svg:font-face-src><svg:font-face-uri xlink:href="Fonts/{file}" xlink:type="simple"><svg:font-face-format svg:string="truetype"/></svg:font-face-uri></svg:font-face-src></style:font-face>"#
    )
}

fn styles() -> String {
    format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document-styles {NS}>
<office:font-face-decls>
{}
{}
<style:font-face style:name="Liberation Serif" svg:font-family="'Liberation Serif'" style:font-family-generic="roman" style:font-pitch="variable"/>
</office:font-face-decls>
<office:styles>
<style:default-style style:family="paragraph"><style:text-properties style:font-name="Liberation Serif" fo:font-size="12pt" fo:language="fr" fo:country="FR"/></style:default-style>
<style:style style:name="Standard" style:family="paragraph"><style:paragraph-properties fo:text-align="justify" fo:margin-bottom="0.3cm" fo:line-height="115%"/></style:style>
<style:style style:name="Titre" style:family="paragraph" style:parent-style-name="Standard"><style:paragraph-properties fo:text-align="start" fo:margin-bottom="0.5cm"/><style:text-properties fo:font-size="16pt"/></style:style>
<style:style style:name="Lettrine" style:family="text"><style:text-properties style:font-name="Rubricelle"/></style:style>
<style:style style:name="LettrineMono" style:family="text"><style:text-properties style:font-name="Rubricelle Mono" fo:color="#153b6a"/></style:style>
</office:styles>
<office:automatic-styles>
<style:page-layout style:name="pm1"><style:page-layout-properties fo:page-width="14.8cm" fo:page-height="21cm" fo:margin-top="1.5cm" fo:margin-bottom="1.5cm" fo:margin-left="1.8cm" fo:margin-right="1.8cm"/></style:page-layout>
</office:automatic-styles>
<office:master-styles><style:master-page style:name="Standard" style:page-layout-name="pm1"/></office:master-styles>
</office:document-styles>
"##,
        font_face("Rubricelle", "Rubricelle.ttf"),
        font_face("Rubricelle Mono", "RubricelleMono.ttf")
    )
}

fn content() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content {NS}>
<office:font-face-decls>
{}
{}
</office:font-face-decls>
<office:automatic-styles>
<style:style style:name="P1" style:family="paragraph" style:parent-style-name="Standard"><style:paragraph-properties><style:drop-cap style:lines="3" style:length="1" style:distance="0.15cm" style:style-name="Lettrine"/></style:paragraph-properties></style:style>
<style:style style:name="P2" style:family="paragraph" style:parent-style-name="Standard"><style:paragraph-properties><style:drop-cap style:lines="3" style:length="1" style:distance="0.15cm" style:style-name="LettrineMono"/></style:paragraph-properties></style:style>
<style:style style:name="fr1" style:family="graphic"><style:graphic-properties style:wrap="right" style:number-wrapped-paragraphs="no-limit" style:vertical-pos="top" style:vertical-rel="paragraph" style:horizontal-pos="left" style:horizontal-rel="paragraph" fo:margin-right="0.2cm" fo:margin-bottom="0.05cm" style:run-through="foreground" fo:padding="0cm" fo:border="none"/></style:style>
</office:automatic-styles>
<office:body><office:text>
<text:p text:style-name="Titre">Rubricelle, lettrines InkCommons</text:p>
<text:p text:style-name="P1">Bien avant l’imprimerie, le rubricateur traçait à l’encre de couleur la première lettre de chaque chapitre. Ce paragraphe utilise la lettrine de Writer sur trois lignes. Son premier caractère reçoit le style « Lettrine », qui applique la police Rubricelle intégrée au document. Le texte reste complet et la recherche trouve « Bien ».</text:p>
<text:p text:style-name="Standard"><draw:frame draw:style-name="fr1" draw:name="Lettrine O" text:anchor-type="paragraph" svg:width="1.75cm" svg:height="1.75cm" draw:z-index="0"><draw:image xlink:href="Pictures/O-volute.svg" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/><svg:title>O</svg:title></draw:frame>rnements, cadre et contreformes viennent ici du SVG du O à volute, inséré comme image ancrée au paragraphe. Le texte l’habille à droite. Cette méthode montre le dessin fourni tel quel, dorure comprise, quelle que soit la prise en charge des polices couleur. La capitale n’existe alors que dans l’image et son titre.</text:p>
<text:p text:style-name="P2">Quand le logiciel ne lit pas les tables de couleur, la police de contours prend le relais. Ce dernier paragraphe utilise la police Rubricelle Mono, également intégrée, pour montrer ce repli. Le cadre et la lettre suivent la couleur du style de caractère.</text:p>
</office:text></office:body>
</office:document-content>
"#,
        font_face("Rubricelle", "Rubricelle.ttf"),
        font_face("Rubricelle Mono", "RubricelleMono.ttf")
    )
}

const SETTINGS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-settings xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0" office:version="1.3">
<office:settings><config:config-item-set config:name="ooo:configuration-settings">
<config:config-item config:name="EmbedFonts" config:type="boolean">true</config:config-item>
<config:config-item config:name="EmbedOnlyUsedFonts" config:type="boolean">false</config:config-item>
</config:config-item-set></office:settings>
</office:document-settings>
"#;

fn meta() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-meta {NS}><office:meta><dc:title>Rubricelle, lettrines InkCommons</dc:title><meta:generator>InkCommons Initials</meta:generator></office:meta></office:document-meta>
"#
    )
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

/// Archive zip sans compression, à date fixe. Le type MIME est en tête.
fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    // 18 décembre 2026, 00:00, au format DOS.
    let (time, date) = (0u16, ((2026 - 1980) << 9 | 12 << 5 | 18) as u16);
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let offset = out.len() as u32;
        let crc = crc32(data);
        let size = data.len() as u32;
        let header = |sig: u32, central_entry: bool| {
            let mut h = Vec::new();
            h.extend(sig.to_le_bytes());
            if central_entry {
                h.extend(20u16.to_le_bytes());
            }
            h.extend(20u16.to_le_bytes());
            h.extend(0u16.to_le_bytes());
            h.extend(0u16.to_le_bytes());
            h.extend(time.to_le_bytes());
            h.extend(date.to_le_bytes());
            h.extend(crc.to_le_bytes());
            h.extend(size.to_le_bytes());
            h.extend(size.to_le_bytes());
            h.extend((name.len() as u16).to_le_bytes());
            h.extend(0u16.to_le_bytes());
            if central_entry {
                h.extend([0u8; 6]);
                h.extend(0u32.to_le_bytes());
                h.extend(offset.to_le_bytes());
            }
            h.extend(name.as_bytes());
            h
        };
        out.extend(header(0x0403_4b50, false));
        out.extend_from_slice(data);
        central.extend(header(0x0201_4b50, true));
    }
    let start = out.len() as u32;
    out.extend(&central);
    out.extend(0x0605_4b50u32.to_le_bytes());
    out.extend([0u8; 4]);
    out.extend((entries.len() as u16).to_le_bytes());
    out.extend((entries.len() as u16).to_le_bytes());
    out.extend((central.len() as u32).to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let color = fs::read("integrations/polices/Rubricelle.ttf")?;
    let mono = fs::read("integrations/polices/RubricelleMono.ttf")?;
    let svg = fs::read("examples/O-volute.svg")?;
    let (styles, content, meta) = (styles(), content(), meta());
    let odt = zip(&[
        ("mimetype", MIMETYPE.as_bytes()),
        ("META-INF/manifest.xml", MANIFEST.as_bytes()),
        ("styles.xml", styles.as_bytes()),
        ("content.xml", content.as_bytes()),
        ("settings.xml", SETTINGS.as_bytes()),
        ("meta.xml", meta.as_bytes()),
        ("Fonts/Rubricelle.ttf", &color),
        ("Fonts/RubricelleMono.ttf", &mono),
        ("Pictures/O-volute.svg", &svg),
    ]);
    let dir = Path::new("target/integrations/odt");
    fs::create_dir_all(dir)?;
    fs::write(dir.join("lettrines.odt"), odt)?;
    Ok(())
}

#[test]
fn crc_connu() {
    assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
}
