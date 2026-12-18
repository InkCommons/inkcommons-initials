# Phase 6. Exports et intégrations

**18 décembre 2026. Phase 6 terminée.** Le mainteneur a retenu l’[option 1](../decision-exports.md) : le SVG fourni fait foi pour le dessin. Le module lit ce SVG, puis écrit un PDF avec l’or en ton direct et une police couleur COLRv1 de 26 capitales. Trois exemples l’utilisent dans LaTeX, une page HTML et un document LibreOffice.

![Les deux O de la comparaison après export, chacun suivi de sa plaque Or](../volutes-pdf.png)

À gauche, le [PDF du O généré](../../examples/O-volute.pdf) et sa plaque Or. À droite, le PDF de la copie à volute verte et sa plaque. La volute verte quitte la plaque. Les deux SVG retrouvent le même [compagnon InkML](../../examples/O-volute.inkml), dont les octets ne changent pas.

## SVG

Le SVG reste la sortie de la phase 3, avec six calques. Aucun code de composition n’a changé. Les tests existants vérifient toujours les six calques, les quatre palettes et le masquage de chaque calque. Le nouveau lecteur retrouve les six calques des deux spécimens dans l’ordre Fond, Cadre, Contreformes, Lettre, Ornements, Dorure.

## Sous-ensemble SVG accepté

La [spécification du sous-ensemble](../spec/svg-exports.md) liste les éléments, attributs et valeurs acceptés. C’est exactement ce que le module écrit. Le [lecteur Rust](../../src/scene.rs) aplatit le dessin en formes remplies, avec leur couleur, leur règle de remplissage et leurs découpes. Un attribut `style` limité à `fill`, `fill-rule` et `clip-rule` est aussi accepté. Toute autre propriété arrête l’export. Le message donne le fichier, la ligne, l’élément et la propriété.

```text
examples/O-volute.svg : ligne 4, <rect>, propriété stroke = "red" : propriété hors du sous-ensemble
```

## PDF avec l’or en ton direct

Le [module PDF](../../src/pdf.rs) utilise pdf-writer. Ce choix est justifié dans la [revue des dépendances](../dependances.md#phase-6-export-pdf-18-décembre-2026). Les courbes, les règles de remplissage et les découpes du SVG passent telles quelles dans le flux PDF.

- **Formes à dorer.** Une forme est dorée quand sa couleur effective vaut `#edbd57`. Le calque ne décide pas. La forme est alors peinte dans l’espace `Separation` nommé `Or`. La couleur d’aperçu `#edbd57` ne sert que de repli RVB pour l’écran.
- **Autres couleurs.** Elles restent en `DeviceRGB`, sans profil ICC.
- **Calques.** Chaque calque SVG devient un calque optionnel PDF du même nom.
- **Provenance.** `data-master` et `data-inkml-sha256` sont recopiés dans les informations du document. Le PDF ne contient aucun point du geste.
- **Octets reproductibles.** Aucune date ni identifiant aléatoire. Les formes consécutives sous la même découpe partagent un seul état graphique. Le B orné passe ainsi de 7 Mo à 270 ko.

Contrôle séparé des deux spécimens :

| Spécimen | Formes sur la plaque Or | Formes du calque Dorure hors plaque | PDF |
|---|---|---|---|
| [O-volute](../../examples/O-volute.svg) | 42 : les 9 traits de la volute, dans le calque Ornements, et 33 formes du calque Dorure | Aucune | [O-volute.pdf](../../examples/O-volute.pdf), 55 ko |
| [B-azur-42](../../examples/B-azur-42.svg) | 51, toutes dans le calque Dorure | 8 formes ivoire, dont le brin de l’entrelacs, et 4 pastilles vermillon | [B-azur-42.pdf](../../examples/B-azur-42.pdf), 270 ko |

La copie verte du O garde 33 formes sur la plaque. Les [plaques de référence](../../tests/references/plaque-or-B-azur-42.png) sont calculées en Rust. Ghostscript, avec son périphérique `tiffsep`, produit la même plaque Or à partir des PDF.

## Police Rubricelle

Le nom **Rubricelle** évoque la rubrique et le rubricateur. Une recherche sur le web le 18 décembre 2026 n’a trouvé aucune police de ce nom. Aucune police tierce ni du catalogue Initialis n’est utilisée. Le [module de police](../../src/font.rs) construit deux fichiers avec write-fonts.

- [Rubricelle.ttf](../../integrations/polices/Rubricelle.ttf), 910 ko. Tables COLR version 1 et CPAL. Les capitales A à Z et les minuscules a à z pointent vers les 26 lettrines. Chaque lettrine est une pile de couches. Une couche regroupe des formes consécutives de même couleur. Elle est peinte par un glyphe sans caractère et une couleur de palette. La police compte 6 328 glyphes et 6 couleurs.
- [RubricelleMono.ttf](../../integrations/polices/RubricelleMono.ttf), 36 ko. Famille « Rubricelle Mono ». Les mêmes glyphes de contour, sans table de couleur.

Le glyphe de base de chaque capitale réunit le cadre et la lettre. C’est le repli monochrome. Un moteur sans COLR l’affiche dans la couleur du texte. Le cadratin vaut 2 048 unités. La case de 256 unités SVG occupe un cadratin, de la ligne de base au sommet.

Les découpes et les règles pair-impair n’existent pas dans les contours TrueType. Elles sont résolues avec i_overlay. Chaque couche devient une région sans recouvrement interne. Les courbes sont aplaties à 0,5 unité de police près, soit 1/16 d’unité SVG. L’aplatissement utilise un pas uniforme et des cercles cubiques sans trigonométrie. Les octets restent ainsi identiques entre une compilation de débogage et une compilation optimisée.

```sh
cargo run --locked --example police
cargo run --locked --example police -- DOSSIER
```

La première commande écrit les 26 lombardes azur de graine 42 dans `target/police/svg/`, puis relit ces fichiers. La seconde relit un lot `A.svg` à `Z.svg` retouché. Les lettres absentes sont omises. Les polices sont écrites dans `target/police/`.

## Exemples d’intégration

Le [guide des intégrations](../../integrations/README.md) donne les commandes de chaque exemple. Le [script](../../scripts/integrations.sh) compile les trois exemples avec les outils installés ou ceux de nixpkgs. Il compare ensuite chaque rendu à sa référence.

| Exemple | Méthode | Contrôle automatique | Référence |
|---|---|---|---|
| [LaTeX](../../integrations/latex/lettrines.tex) | Paquet `lettrine`, option `image=true`, PDF exportés | Texte extrait, plaque Or présente après pdfTeX, rendu | [rendu.png](../../integrations/latex/rendu.png), TeX Live 2022 |
| [HTML](../../integrations/html/index.html) | `::first-letter` et `@font-face` avec `tech(color-COLRv1)` et repli | Rendu | [rendu.png](../../integrations/html/rendu.png), Chromium 159 |
| [ODT](../../integrations/odt/lettrines.odt) | Lettrine native de Writer, polices intégrées au fichier, image SVG ancrée | Polices Rubricelle présentes dans le PDF, rendu | [rendu.png](../../integrations/odt/rendu.png), LibreOffice 26.8 |

LaTeX a été compilé avec la TeX Live 2022 locale. Chromium et LibreOffice viennent de `nix shell`, sur une seconde machine sans Cargo. Les rendus ont été copiés puis comparés localement. Les trois comparaisons donnent 0 % d’écart avec les références. Sur la seconde machine, la TeX Live 2025 de nixpkgs donne aussi le PDF avec sa plaque Or. Son rendu diffère de 0,048 % des pixels.

## Tests et contrôles

- `CARGO_NET_OFFLINE=true ./scripts/check.sh` passe. **58 tests réussis**, dont 10 pour le PDF et 3 pour la police. Deux remplacements volontaires de références restent ignorés. Formatage, Clippy, graphe WebAssembly audité et compilation `wasm32-unknown-unknown` vérifiés.
- Le script régénère les deux PDF, la copie verte, les deux polices et le document ODT. Il les compare octet par octet aux fichiers versionnés. Il vérifie que les deux PDF de la comparaison diffèrent et que les deux SVG retrouvent le compagnon du O.
- Les [tests PDF](../../tests/exports_pdf.rs) comptent les formes dorées des deux spécimens, vérifient les couleurs du calque Dorure du B, les six calques PDF, la distinction des deux dessins, la provenance et les octets du compagnon. Ils contrôlent aussi cinq retouches hors périmètre et la ligne signalée. Quatre autres tests couvrent `style` : recoloration de la volute, priorité sur `fill` dans les deux sens, `clip-rule` sur une découpe et sept refus. La volute recolorée par `style` donne un PDF identique, octet par octet, à la copie recolorée par `fill`.
- Les [tests de police](../../tests/police.rs) relisent les fichiers avec read-fonts. Ils parcourent le graphe COLRv1, comparent les couleurs de palette à celles du SVG et contrôlent le repli, les noms et la reproductibilité.
- `./scripts/integrations.sh` compile les trois exemples et compare les rendus.

## Limites

- `style` n’accepte que la couleur et les règles de remplissage. Inkscape y ajoute parfois d’autres propriétés, comme `stroke:none`, qu’il faut alors retirer.
- Une forme est dorée par sa couleur exacte. Une forme qui doit paraître dorée sans l’être doit utiliser une autre teinte. Dans la palette `or`, la lettre est en `#edbd57` et serait donc dorée.
- Les couleurs ordinaires restent en RVB, sans profil ni conversion CMJN. La conversion revient à l’imprimeur. Le PDF ne déclare ni surimpression ni grossi pour la plaque Or.
- La police ne transporte pas le ton direct. L’or y est une couleur de palette. Les contours ne portent aucune instruction de rendu pour les petites tailles.
- La police couleur pèse 910 ko. Un sous-ensemble de lettres réduit ce poids. Aucune compression WOFF2 n’est fournie.
- LibreOffice 26.8 dessine les contours de repli dans son export PDF. La couleur dans Writer passe par l’image SVG. Dans LaTeX, la capitale n’existe que dans l’image.
- Après le passage des polices sous OFL, seule la table `name` des polices a changé. Les polices et le document ODT ont été régénérés et contrôlés octet par octet. Les rendus HTML et LibreOffice n’ont pas été refaits, faute de Chromium, de LibreOffice et de Nix sur la machine locale. Les références HTML et ODT datent donc de la version précédente des polices. Le rendu LaTeX a été refait.
- Les rendus de référence dépendent des versions d’outils citées. La comparaison tolère 2 % de pixels très différents.

## Décisions du mainteneur

1. **Licence des polices produites. Tranchée le 18 décembre 2026.** Les deux polices sont sous [SIL OFL 1.1](../../LICENSES/OFL-1.1.txt), sans nom de police réservé. Le code reste sous MIT. La table `name` porte le copyright « Copyright (c) Sébastien Celles 2026 » (identifiant 0), la formule de licence recommandée par SIL (13) et l’adresse https://openfontlicense.org (14). Le [FONTLOG](../../integrations/polices/FONTLOG.txt) accompagne les polices. La [répartition des licences](../licence-proposee.md#polices-produites) est détaillée à part. Le texte de la licence vient de [openfontlicense.org](https://openfontlicense.org/documents/OFL.txt). Seul l’en-tête du modèle a été rempli, sans ligne Reserved Font Name. Les polices, le document ODT qui les intègre et les références ont été régénérés.
2. **Attribut `style`. Tranché le 18 décembre 2026.** `style` est accepté s’il ne contient que `fill`, `fill-rule` et `clip-rule`, sans espace. `!important` est accepté et sans effet. La valeur de `style` l’emporte sur l’attribut, comme en CSS. Toute autre propriété est refusée avec le fichier, la ligne, la propriété et sa valeur. Voir la [spécification](../spec/svg-exports.md#attribut-style).

Aucune action publique. Arrêt avant la phase 7 et les propositions amont.
