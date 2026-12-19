# InkCommons Initials

Un module Rust qui transforme une trajectoire manuscrite en contour SVG rempli et conserve le geste source. Il exporte les lettrines en PDF avec l’or en ton direct et en police couleur COLRv1. Le code est sous [licence MIT](LICENSE). Les polices produites sont sous [SIL OFL 1.1](LICENSES/OFL-1.1.txt), sans nom réservé ([répartition](docs/licence-proposee.md#polices-produites)).

## Exporter en PDF et en police couleur

[![Lettrines Rubricelle dans une page HTML](integrations/html/rendu.png)](integrations/html/index.html)

Le SVG fourni fait foi pour le dessin. Une retouche dans le [sous-ensemble SVG accepté](docs/spec/svg-exports.md) passe dans les deux exports. Hors de ce périmètre, l’export s’arrête et indique le fichier, la ligne et la propriété en cause.

```sh
cargo run --locked --example exporter -- pdf examples/B-azur-42.svg target/B.pdf
cargo run --locked --example police
```

La première commande écrit un PDF vectoriel avec ses six calques. Les formes de couleur `#edbd57` sont imprimées sur une plaque de ton direct nommée `Or`. Le calque ne compte pas. Ainsi le brin ivoire du calque Dorure reste hors de la plaque. Sans argument, `exporter` régénère les PDF de référence dans `target/exports/`.

La seconde commande écrit les 26 lombardes azur de graine 42 en SVG, les relit, puis construit [Rubricelle.ttf](integrations/polices/Rubricelle.ttf) en COLRv1 et [RubricelleMono.ttf](integrations/polices/RubricelleMono.ttf) en contours seuls. Ces deux polices sont sous SIL OFL 1.1. Joindre [le texte de la licence](LICENSES/OFL-1.1.txt) à toute redistribution, comme l’indique le [FONTLOG](integrations/polices/FONTLOG.txt). Pour un lot retouché, passer le dossier qui contient `A.svg` à `Z.svg`. En CSS, appliquer la police à `::first-letter`.

```css
@font-face {
  font-family: "Rubricelle";
  src: url("Rubricelle.ttf") format("truetype") tech(color-COLRv1),
       url("RubricelleMono.ttf") format("truetype");
}
p::first-letter { font-family: "Rubricelle"; float: left; font-size: 4.5em; line-height: 1; }
```

Les [exemples LaTeX, HTML et LibreOffice](integrations/README.md) se compilent et se comparent à leurs rendus de référence avec `./scripts/integrations.sh`. Un outil absent est pris dans nixpkgs avec `nix shell`. En Rust, `scene::Scene::parse(svg)?` lit le dessin, `pdf::write(&scene, &[scene::GOLD])` produit le PDF et `font::build(&lettres, font::RUBRICELLE)?` les deux polices.

## Régulariser un ornement à main levée

| Volute simulée, avant correction | Après correction | Dans le O lombard |
|---|---|---|
| [![Brut](examples/volute-brute.png)](examples/volute.inkml) | ![Régularisé](examples/volute.png) | [![Lettrine](examples/O-volute.png)](examples/O-volute.svg) |

Pour dessiner ou ouvrir un InkML, lancer `./scripts/atelier.sh` puis ouvrir `target/atelier/index.html` dans le navigateur. La génération nécessite Cargo, wasm-bindgen 0.2.130 et GNU base64. Le [code de l’atelier](demo/atelier/) utilise le moteur Rust compilé en WebAssembly. Le fichier HTML généré fonctionne seul, hors ligne.

Choisir **Dessiner** et tracer à gauche. À chaque levé, le dessin corrigé apparaît à droite. Le rayon règle la distance explorée le long du trait. L’écart maximal borne le déplacement de chaque point. À zéro, le geste retrouve ses coordonnées d’origine. Télécharger le SVG et son InkML avant de fermer la page. Les dessins restent en mémoire pendant la séance.

Le [programme Rust](examples/main_levee.rs) fonctionne aussi sans navigateur. La première commande reproduit les exemples. La seconde traite un fichier seul avec, dans l’ordre, le rayon, l’écart maximal et la largeur maximale de plume, dans les unités du fichier.

```sh
cargo run --locked --example main_levee
cargo run --locked --example main_levee -- examples/volute.inkml 17 3 14
```

Le résultat de la seconde commande se trouve dans `target/main-levee/ornement.{svg,inkml,png}`. L’InkML est la copie exacte de l’entrée. Pour régulariser uniquement certains traits d’une lettrine, voir [le O et ses neuf traits de décor](docs/reports/phase-5.md).

## Composer une lettrine

[![B azur à rinceaux et entrelacs](examples/B-azur-42.png)](examples/B-azur-42.svg)

Le [B orné](examples/B-azur-42.svg) se régénère entièrement en Rust. La troisième valeur est la graine du décor. Changer cette valeur conserve [le même InkML](examples/B-azur-42.inkml). Sans graine, on obtient les motifs fixes de phase 3.

```sh
cargo run --locked --example lettrine -- B azur 42
```

Le [programme](examples/lettrine.rs) écrit les trois fichiers `B-azur-42.svg`, `B-azur-42.inkml` et `B-azur-42.png` dans `target/lettrines/`. Pour sélectionner les familles indépendamment en Rust, voici une fonction qui conserve les rinceaux, le filigrane et le semis sans la tresse du cadre.

```rust
use inkcommons_initials::{initial::{Initial, Palette}, ornament::Ornaments};

fn decor(initial: &Initial<'_>) -> String {
    let mut motifs = Ornaments::all(42);
    motifs.braid = false;
    initial.svg_with(Palette::Azur, motifs)
}
```

Les autres interrupteurs sont `vines`, `filigree` et `poisson`. Les [algorithmes Rust](src/ornament/) incluent une adaptation partielle d’Initialis. Conserver la [notice MIT d’Azlen Elza](LICENSES/Initialis-MIT.txt) avec le code et les distributions du moteur.

## Conserver le geste

[![B lombard sur fond azur](examples/B-azur.png)](examples/B-azur.svg)

Le [SVG éditable](examples/B-azur.svg) possède six calques. Garder [le geste InkML](examples/B-azur.inkml) à côté, sous le même nom de base. L’[exemple Rust](examples/lettrine.rs) prend une capitale de A à Z et une palette parmi `vermillon`, `azur`, `vert-de-gris` et `or`.

```sh
cargo run --locked --example lettrine -- B azur
cargo run --locked --example reassocier -- examples/B-azur.svg target/lettrines/*.inkml
```

La première commande écrit le SVG, son compagnon et un aperçu PNG dans `target/lettrines/`. La seconde recherche une empreinte identique sans modifier les fichiers. Voir [la procédure de réassociation et le lien entre traces et groupes](docs/decision-svg.md). Dans Inkscape, sélectionner ensemble **Lettre** et **Contreformes** pour les déplacer.

## Rejouer les 26 lombardes

Ouvrir [demo/index.html](demo/index.html) directement dans un navigateur. La page fonctionne hors ligne, sans serveur. Choisir une lettre dans la grille ou au clavier, puis changer de plume ou de vitesse. Le point rouge disparaît pendant les levés. Les flèches changent de lettre et la lecture suivie avance jusqu’au Z. Chaque lettre propose le téléchargement de son geste InkML et du SVG obtenu avec la plume sélectionnée.

[![Planche des 26 lombardes à la plume pointue](demo/lombardes.png)](demo/lombardes.png)

Les [planches historiques](docs/sources.md) donnent les silhouettes. L’ordre, le sens, la pression et les pauses sont des reconstitutions pédagogiques. Le [maître des lombardes](data/alphabets/lombardes/ductus.json) suit la [spécification v1](docs/spec/ductus-v1.md) et son [schéma JSON](docs/spec/ductus-v1.schema.json).

Pour régénérer les 26 couples InkML et SVG à la plume pointue, la planche et les données de la démonstration dans `target/lombardes/`, exécuter la commande suivante.

```sh
cargo run --locked --example lombardes
```

Après vérification visuelle d’une modification du maître, mettre à jour les deux références avec `cp target/lombardes/encre.js target/lombardes/lombardes.png demo/`. Le script de contrôle les régénère à part et compare les fichiers octet par octet.

## Les trois plumes

| Plume large à 30° | Plume pointue | Pinceau |
|---|---|---|
| [![O](tests/references/o-large-30.png)](examples/o.svg) | ![R](tests/references/r-pointue.png) | ![S](tests/references/s-pinceau.png) |

## Rejouer le O

Avec Rustup, Cargo et Git, depuis la racine du dépôt, ces commandes exécutent les contrôles puis produisent `target/o/o.inkml` et `target/o/o.svg`.

```sh
./scripts/check.sh
cargo run --locked --example o
```

Le [programme Rust](examples/o.rs) part de la main `eduscol-2013-a` de Cursive, graine 7. Le [geste InkML](examples/o.inkml) accompagne le [SVG de référence](examples/o.svg). Le rendu utilise le fichier InkML exporté pour être rejouable avec sa précision décimale.

## Entrées et sorties

- `ductus::sample(json)?` produit un `Replay` par variante avec ses points ordonnés et son InkML. Transmettre `&replay.points` à `Gesture::Cursive` ou `&replay.inkml` à `Gesture::Inkml`.
- `Gesture::Cursive(&points)` accepte les `PenPoint` de `inkcommons_initials::cursive::layout_french_hand`. Un point avec `pen_down == 0` ouvre un trait.
- `Gesture::Inkml(xml)` lit les traces explicites de Cursive et Core. Les canaux X et Y sont requis. Une pression F absente vaut 0,5 pour le calcul. Les données originales, y compris les temps et les annotations, restent dans `Drawing::source`.
- `gesture.draw(pen)?` renvoie un dessin qui emprunte sa source. `drawing.svg_path()` fournit un chemin composé fermé et `drawing.svg(256)` un document carré de 256 pixels de côté. Enregistrer la source à côté du SVG pour conserver les gestes après fermeture.
- `gesture.draw_with(pen, effects)?` applique les [réglages facultatifs de la plume](docs/reports/phase-1b.md). Ils sont tous désactivés dans `Effects::default()`.
- `gesture.regularize(settings)?` fournit les axes corrigés par `centerlines()`, la source par `source()` et le rendu par `draw(pen, effects)`. Pour un ornement seul, `regularize::svg(xml, pen, effects, settings)?` produit le SVG lié au compagnon. L’équivalent WebAssembly est `nib.regularized(xml, radius, tolerance)`.
- `initial::Initial::new(master, xml, pen, effects)?` prépare la lettrine. Enregistrer `initial.svg(initial::Palette::Azur)` et `initial.companion()` dans deux fichiers de même nom de base.

Les largeurs sont exprimées dans les unités du geste. L’axe y descend. L’angle positif du bec monte depuis l’horizontale vers la droite. `Pen::Broad` prend une largeur, une épaisseur et un angle en degrés. `Pen::Pointed` interpole les diamètres minimal et maximal selon la pression. `Pen::Brush` multiplie la largeur par la pression et effile chaque extrémité sur une fraction de la longueur du trait, comprise dans ]0, 0,5].

## Contrôles et WebAssembly

[Rust 1.98.1](rust-toolchain.toml) et [Cargo.lock](Cargo.lock) fixent l’environnement. Le premier lancement peut télécharger les outils et dépendances, dont la révision Git de Cursive. Une fois le cache rempli, `CARGO_NET_OFFLINE=true ./scripts/check.sh` suffit. Le script contrôle le format, Clippy, les tests, les exports versionnés, le graphe audité et la compilation optimisée pour `wasm32-unknown-unknown`.

Pour obtenir les liaisons JavaScript, utiliser le programme `wasm-bindgen` 0.2.130 après la compilation.

```sh
wasm-bindgen --target web --out-dir target/web target/wasm32-unknown-unknown/release/inkcommons_initials.wasm
cp LICENSES/Initialis-MIT.txt target/web/
```

Après initialisation, `cursive_inkml("O", "eduscol-2013-a", 7n)` produit la source. `Nib.broad(0.155, 0.015, 30)` crée la plume. Appeler `inkml(xml, 256)` sur cette instance pour obtenir le SVG, puis `free()`. Les deux autres constructeurs sont `Nib.pointed(min, max)` et `Nib.brush(width, taper)`.

Pour le A lombard, passer le texte JSON du maître à `ductus_inkml(json, "A", "principale")`. Dans le repère de cet alphabet, la planche utilise `Nib.pointed(1.4, 18)`.

Sur cette plume, `initial("ductus-v1/lombardes/A/principale", xml, "azur")` produit le SVG composite. Enregistrer la chaîne `xml` en UTF-8 telle quelle. La fonction `matches_companion(svg, master, xml)` vérifie la clé et l’empreinte.

La méthode `ornamented("ductus-v1/lombardes/A/principale", xml, "azur", 42)` active les quatre familles de motifs pour la graine choisie.

`ornamented_with(master, xml, palette, seed, vines, filigree, poisson, braid)` choisit les familles une à une. Avec les quatre à `true`, le SVG est identique à celui de `ornamented`. Pour préparer un alphabet entier, `ductus_inkml_all(json)` échantillonne le maître une seule fois et renvoie un tableau JSON d’objets `{letter, variant, inkml}`, dans l’ordre du maître. Chaque `inkml` est identique à celui de `ductus_inkml`.

Les tests comparent les pixels produits par resvg aux PNG versionnés. La commande explicite `cargo test --locked --test rendus -- --ignored` remplace ces références. Examiner les différences avant de valider un changement.

## Documentation

- [Rapport de phase 6, exports et intégrations](docs/reports/phase-6.md) et [sous-ensemble SVG accepté](docs/spec/svg-exports.md)
- [Choix du dessin à exporter, option 1 retenue](docs/decision-exports.md)
- [Rapport de phase 5 et limites de la régularisation](docs/reports/phase-5.md)
- [Rapport de phase 4 et méthode de génération des ornements](docs/reports/phase-4.md)
- [Rapport de phase 3](docs/reports/phase-3.md) et [décision SVG](docs/decision-svg.md)
- [Rapport de phase 1b et paramètres physiques](docs/reports/phase-1b.md)
- [Rapport de phase 2 et comparaison des structures SVG](docs/reports/phase-2.md)
- [Rapport de phase 1](docs/reports/phase-1.md) et [choix du format de ductus](docs/decision-ductus.md)
- [Stratégie retenue](docs/decision-strategie.md) et [décision de licence](docs/licence-proposee.md)
- [Sources](docs/sources.md) et [revue des dépendances](docs/dependances.md)
- [État des lieux](docs/etat-des-lieux.md) et [rapport de phase 0](docs/reports/phase-0.md)
