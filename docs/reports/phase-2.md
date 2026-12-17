# Phase 2. Ductus v1 et capitales lombardes

**18 décembre 2026. Phase 2 terminée.** La [planche PNG](../../demo/lombardes.png) montre les 26 lettres à la plume pointue. Ouvrir [la démonstration](../../demo/index.html) directement dans un navigateur pour suivre les traits et les levés.

## Décision et réalisation

Le mainteneur a retenu [l’option 2](../decision-ductus.md) le 18 décembre 2026. Le [maître des lombardes](../../data/alphabets/lombardes/ductus.json) suit la [spécification ouverte v1](../spec/ductus-v1.md) et le [schéma JSON](../spec/ductus-v1.schema.json). Il contient une variante principale par capitale, de A à Z. Ses 145 traits orientés comprennent 218 courbes cubiques et 73 segments de droite.

Les [deux sources et leurs reproductions numériques](../sources.md) sont documentées comme relevant du domaine public. La planche 12 de Delamotte fournit 25 modèles. Le J distinct vient de Goudy, avec une descendante raccourcie. Les planches montrent les formes finales. L’ordre, le sens, les pauses et la pression sont des hypothèses pédagogiques. Aucune capture brute n’a été utilisée. Les futures captures InkML seront conservées intactes dans le sous-répertoire `captures/` de leur alphabet.

L’[échantillonneur Rust](../../src/ductus.rs) travaille en arithmétique entière jusqu’à l’arrondi. Il produit les points et l’InkML ensemble. Un levé sépare deux traces même si la plume revient au même endroit. Les 4 730 points des lombardes peuvent être lus par les trois plumes de phase 1 sans modifier le maître. Les courbes de contrôle restent dans le JSON.

## Relecture et vérification

- `cargo run --locked --example lombardes` produit 26 InkML, 26 SVG à la plume pointue, une planche PNG et les données de lecture dans `target/lombardes/`. La démonstration embarque les 26 InkML et les 78 contours calculés en Rust. Elle interpole le déplacement entre deux points pour révéler le tracé à l’écran. Le SVG téléchargé utilise le contour final de la plume choisie.
- `CARGO_NET_OFFLINE=true ./scripts/check.sh` passe avec les dépendances en cache. Les 19 tests réussissent. Seul l’outil de remplacement volontaire des trois références de phase 1 est ignoré. Le script vérifie aussi le formatage, Clippy, la reproduction exacte du PNG et de `encre.js`, le [graphe de dépendances](../dependances.md) et la compilation optimisée pour `wasm32-unknown-unknown`.
- Les [tests du ductus](../../tests/ductus.rs) vérifient les variantes, les entrées invalides, les arrondis, l’ordre des traces et chaque quadruplet X, Y, T, F après export. Pour A, J, O et Z, les points directs et la relecture InkML donnent le même contour à la plume pointue.
- Contrôles ponctuels en complément du script local. Validation du maître par Ajv avec JSON Schema 2020-12. Comparaison octet par octet des 26 exports natifs et WebAssembly. Essai sous Chromium depuis le fichier local, avec vue mobile, lecture suivie, pause, changement de plume et téléchargements. Aucune requête HTTP effectuée.

## Suite

La v1 est limitée aux capitales latines A à Z. Un second alphabet de versales reste à étudier, avec vérification de ses propres sources. La priorité de cette phase a été la révision des raccords des lombardes et la fidélité de la relecture du geste. Aucun blocage de licence relevé pour les deux sources utilisées.

## Décision à soumettre avant la phase 3

Les deux options conserveraient des groupes SVG visibles pour le fond, le cadre, la lettre, les ornements et la dorure. Les contreformes resteraient des ouvertures dans le chemin composé de la lettre, utilisables pour délimiter un décor. Le choix porte sur la manière de garder le lien entre le dessin édité et son geste.

### Option 1. SVG standard et InkML compagnon

Le SVG porterait des identifiants de groupes, des chemins et des découpes standard. Le geste serait conservé dans un fichier InkML de même nom, avec une correspondance documentée entre les traces et le groupe de la lettre.

Cette organisation facilite l’édition dans Inkscape et la diffusion du dessin seul. Une retouche du dessin laisse le fichier de gestes intact. En revanche, déplacer le SVG seul rompt le lien avec le geste. Core peut importer l’ensemble en bloc. Il faudrait une procédure de réassociation pour reprendre le travail par trait ou confronter les retouches au modèle.

### Option 2. SVG avec geste et correspondances intégrés

Le SVG inclurait dans ses métadonnées versionnées l’InkML, la référence du maître, les paramètres de plume et les liens entre traces et formes visibles. Un adaptateur pourrait reconstruire les objets reconnus par Core. Les autres éditeurs afficheraient les groupes standard.

Un seul fichier permettrait de retrouver la lettre et de changer de plume. Il serait plus volumineux et transmettrait aussi les données du geste. Un éditeur tiers peut supprimer les métadonnées ou modifier les contours seuls. Il faudrait détecter cette divergence et demander quelle version préserver avant de régénérer la lettre.

**Choix ouvert.** Le critère à départager est la facilité d’échange du dessin seul face à la reprise complète du geste depuis un fichier unique. Aucune structure composite n’a été implémentée. La phase 3 attend la décision du mainteneur.
