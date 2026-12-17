# Phase 1. Modèle de plume

**18 décembre 2026. Phase 1 terminée. Arrêt avant la phase 2.**

Le mainteneur a retenu [l’option A](../decision-strategie.md) et adopté la [licence MIT](../../LICENSE), copyright 2026 Sébastien Celles. Le module autonome produit un chemin SVG fermé et rempli. Le [O à 30°](../../examples/o.svg) se rejoue depuis son [encre source](../../examples/o.inkml).

## Modèle réalisé

Le geste entre sous forme de `PenPoint` ordonnés ou d’InkML. Le dessin emprunte la source intacte. La fusion des contours ne modifie ni l’ordre des échantillons, ni le sens des traits, ni les reprises. Le fichier SVG contient le dessin visible. L’exemple enregistre l’InkML séparément.

- **Plume large.** Le bec rectangulaire garde son angle. Une épaisseur nulle permet aussi un bec idéal. Pour une largeur W, une épaisseur E et un écart angulaire α entre trait et bec, la largeur transversale attendue est `W × |sin α| + E × |cos α|`.
- **Plume pointue.** La pression normalisée interpole le diamètre entre deux bornes. Un disque est approché par un polygone régulier inscrit de 48 côtés.
- **Pinceau.** La pression module le diamètre. L’effilement dépend de la distance parcourue depuis chaque extrémité et recommence à chaque levé. Le calcul ajoute les limites des rampes sur les segments clairsemés et affine leur échantillonnage lorsque la pression varie. Un point isolé garde une empreinte.

Pour chaque segment, l’enveloppe convexe des deux empreintes donne la somme de Minkowski avec un bec fixe. Elle interpole les empreintes homothétiques dans le cas variable. Sur une grille décimale de pas maximal W/10 000, `i_overlay` unit ces surfaces en remplissage non nul, sépare les boucles et supprime les sommets colinéaires. `kurbo` écrit les sous-chemins fermés de sens opposés pour les contours et les trous. Aucun `stroke-width` ne participe au résultat.

## Vérifications

Le [script local](../../scripts/check.sh) a réussi, y compris hors ligne après chargement du cache. Formatage et Clippy passent sur le projet, avec Clippy également sur la cible WebAssembly. **13 tests réussis**. La commande de renouvellement des références reste désactivée pendant les tests ordinaires.

| Contrôle | Résultat |
|---|---|
| 5 tests d’entrée | Rejeu du O, accent différé, temps et pression conservés dans la source, contextes et canaux de Core, données invalides et limites numériques. |
| 7 tests géométriques | Horizontale, verticale, deux diagonales à 45°, direction du bec, cercle, O, pression, effilements et repassages. Aucune intersection entre arêtes non adjacentes dans les contours contrôlés, y compris R, S et É. |
| 1 test de rendu | Comparaison exacte des pixels des [trois PNG](../../tests/references) de 160 × 160 produits avec resvg. Ensemble de 9 823 octets. |
| WebAssembly | Compilation optimisée de `wasm32-unknown-unknown`. Graphe `cargo tree` contrôlé, avec 25 dépendances de compilation et d’exécution, sans C/C++. resvg reste réservé à l’hôte. |
| Exécution complémentaire | Avec wasm-bindgen 0.2.130 et Node.js, les trois plumes produisent un SVG. L’InkML et le SVG du O correspondent octet pour octet aux fichiers natifs sur cette machine. |

Pour le O de Cursive, main `eduscol-2013-a`, graine 7, le bec mesure 0,155 × 0,015 unité. Les écarts entre droites d’appui de la boucle et de sa contreforme valent environ 0,155 dans les deux sens de l’axe du bec et 0,026 à 0,027 selon la normale. La lettre entoure une seule contreforme et le centre reste sans encre.

## Limites et suites

Les contours sont polygonaux. La grille impose une plage de coordonnées contrôlée. Les tests de non-intersection portent sur les cas exercés. Le lecteur accepte les traces numériques explicites du profil étudié avec références locales. Il ne décode ni différences, ni canaux intermittents, ni traces fragmentées. Une pression absente vaut 0,5 dans la projection. Le temps et l’inclinaison éventuels restent dans la source. Les modèles sont géométriques, sans simulation de capillarité. La [revue des dépendances](../dependances.md) couvre les versions et licences retenues.

## Phase 2. Comparaison des formats de ductus

Le choix concerne le modèle maître de chaque lettre. Dans les deux cas, la trajectoire jouée doit pouvoir être exportée en InkML avec son ordre et ses levés. À la clôture technique de la phase 1, ce choix restait ouvert.

| Critère | Option 1. Un InkML de référence par variante | Option 2. Un modèle de courbes ordonnées par variante |
|---|---|---|
| Geste | Chaque trace porte ses échantillons dans le sens d’écriture. Conserver les pauses et la pression quand elles sont attestées. | Chaque trait possède un départ et des segments orientés. L’ordre, les levés et les reprises sont explicites, sur le principe des glyphes internes de Cursive. |
| Intérêt | Échange immédiat avec Core et le lecteur actuel. Fidélité à une capture ou à une restitution annotée, avec peu d’outillage supplémentaire. | Retouche des formes et des proportions avec peu de points de contrôle. Possibilité de rejouer le même modèle à plusieurs résolutions et avec plusieurs dynamiques. |
| Coût et risque | Les retouches locales et les variantes multiplient les échantillons. Il faut distinguer les données observées des temps ou pressions simulés et documenter les ancrages. | Il faut spécifier et versionner un format ouvert, un échantillonneur et les correspondances avec les marques. Les types internes de Cursive ne constituent pas une API stable. Une capture brute reste à archiver. |
| Critère pour départager | Priorité à la conservation et à la relecture immédiate d’un exemplaire précis. | Priorité à l’édition d’un modèle calligraphique et à la génération de variantes. |

**Décision du mainteneur du 18 décembre 2026.** [Option 2 retenue](../decision-ductus.md). Le modèle maître utilise des courbes ordonnées par variante. Chaque échantillonnage donne un InkML. Les captures brutes restent séparées. La phase 2 est autorisée.
