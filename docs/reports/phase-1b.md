# Phase 1b. Réglages physiques de la plume

**18 décembre 2026.** Les [effets](../../src/physics.rs) sont facultatifs. `Gesture::draw(pen)` conserve le comportement de la phase 1. `draw_with(pen, Effects::default())` donne le même résultat. Les calculs s’appliquent séparément à chaque trait et laissent les données source intactes.

## Paramètres et limites

- **Orientation.** Pour une plume large, `variable_angle` lit les [canaux InkML](https://www.w3.org/TR/InkML/#channel) OA et OE (azimut et élévation), ou OTx et OTy (inclinaisons exportées par Core). Unités en degrés par défaut, radians si indiqués. Avec y vers le bas et un bec supposé perpendiculaire au manche projeté, l’angle du bec vaut OA modulo 180° ou `atan2(tan(OTx), tan(OTy))`. OA seul est accepté. Une élévation de 90° ou deux inclinaisons nulles ne donnent pas de direction exploitable. Le moteur consulte ensuite `Effects.writer`, avec un angle de bec de `90° - Writer::grip_angle()`, puis l’angle fixe. Cursive sépare le scripteur des points. Fournir le même [Writer](https://github.com/InkCommons/inkcommons-cursive/blob/9bc97a189994a275aac14e375d14781eeaebfa84/src/writer.rs) que lors de la composition. Le balayage interpole la rotation par pas de 5° au plus sur le plus court arc. Le roulis et les transformations de canaux complexes ne sont pas interprétés.
- **Deux becs.** Pour la plume pointue, `Tines` place deux contacts de diamètre minimal sur la normale au déplacement. Leur écart maximal est la différence des diamètres. La pression et la composante descendante de la direction règlent l’ouverture. `up_ratio` fixe la part conservée en montée et à l’horizontale. `bias` de −1 à 1 déplace la répartition entre les deux côtés. L’ouverture est immédiate. La fermeture suit une décroissance exponentielle de constante `release_ms` (0 pour une fermeture immédiate, pas conventionnel de 16 ms sans intervalle valide). Un pont d’encre relie les pointes. Les becs ne se séparent jamais en deux filets secs.
- **Débit.** Avec `Flow`, le facteur de largeur est `1 - reduction × v / (reference_speed + v)`. La vitesse v est mesurée sur le segment entrant, sortant au départ, en unités du geste par seconde. T accepte ms par défaut, s ou us. Sans intervalle strictement positif, la largeur reste inchangée. À la plume large, le facteur agit sur les deux dimensions du bec. Les rayons `start_drop` et `end_drop` commandent séparément deux dépôts circulaires par trait, y compris sans temps. Zéro les désactive.
- **Lissage.** `smooth` fixe l’écart maximal en unités du geste après union. Zéro conserve le polygone. Chaque [Bézier quadratique](https://docs.rs/kurbo/0.13.2/kurbo/struct.BezPath.html#method.quad_to) a pour contrôle le sommet initial. Chaque coupe est limitée à la tolérance, à 45 % de la plus courte arête incidente et à 40 % de la distance à toute autre arête, trous compris. Les trois contrôles restent dans le disque de coupe, donc la courbe aussi. Ces disques disjoints protègent les passages étroits. Ce lissage local conserve les détails et peut augmenter la taille du SVG.

## Vérification

Le [script local](../../scripts/check.sh) vérifie les anciens rendus, les [effets isolés](../../tests/physique.rs), les [bornes géométriques](../../tests/geometrie.rs) et le build WebAssembly. Les tests de lissage contrôlent les coupes, puis cherchent les croisements après aplatissement à un quarantième de la tolérance sur les droites, un cercle, le O et un trait croisé. Les cinq nouvelles références resvg utilisent un même geste synthétique. Le script compare également les données et le PNG des lombardes de phase 2 octet par octet.

| Angle | Deux becs | Débit | Gouttes | Bézier |
|---|---|---|---|---|
| ![Angle](../../tests/references/angle.png) | ![Becs](../../tests/references/becs.png) | ![Débit](../../tests/references/debit.png) | ![Gouttes](../../tests/references/gouttes.png) | ![Arrondis](../../tests/references/bezier.png) |

Les méthodes WebAssembly de `Nib` sont `variable_angle`, `tines`, `flow`, `drops`, `smooth` et `reset`. Le moteur vérifie les paramètres lors du dessin. L’option `Writer` est disponible en Rust.

## À calibrer

Comparer des captures réelles à leurs empreintes sur papier. Mesurer l’orientation du tranchant par rapport au manche, la réponse pression-ouverture dans les deux sens, l’asymétrie, le temps de fermeture, la vitesse de référence, la réduction et les rayons de dépôt. Adapter les longueurs à l’échelle de chaque capture. Ces modèles géométriques ne simulent pas les fluides. La texture du papier et les traces de pinceau sec relèvent d’une future couche de rendu indépendante.
