# Phase 1b. Réglages physiques de la plume

**18 décembre 2026.** Les [effets](../../src/physics.rs) sont facultatifs. `Gesture::draw(pen)` conserve le comportement de la phase 1. `draw_with(pen, Effects::default())` donne le même résultat. Les calculs s’appliquent séparément à chaque trait et laissent les données source intactes.

## Planche de contrôle

[![Même B lombard à la même échelle, effets désactivés en haut et activés en bas. Angle variable, deux becs, débit et gouttes, lissage.](../../demo/effets-1b.png)](../../demo/effets-1b.svg)

Lire chaque colonne de haut en bas. Les huit rendus reprennent les sept traits du [B lombard](../../examples/B-azur.inkml), avec les mêmes positions, temps, pressions et levés. Les deux lignes gardent la même plume dans chaque colonne. Seul le réglage annoncé change.

| Colonne | Réglage de la ligne du bas | Détail à observer |
|---|---|---|
| Angle variable | Bec de 10 × 1,8 unités. L’azimut simulé varie de 4° à 56° autour de l’angle fixe de 30°. | La largeur varie le long de la hampe. |
| Deux becs | Plume pointue de 1,4 à 18 unités. Ouverture hors descente de 18 %, asymétrie de 0,4 et fermeture sur 42 ms. | Les montées s’affinent et les pleins se décalent. |
| Débit et gouttes | Même plume pointue. Vitesse de référence de 140 unités par seconde, réduction maximale de 72 %, rayon de 1,9 unité à l’attaque et de 1,5 unité à l’arrêt. | Sur la barre médiane du B, les gouttes se fondent dans le délié. L’effilement est plus long à l’attaque. |
| Lissage | Bec de 10 × 1,8 unités à 30°, tolérance de 3 unités. | La loupe agrandit 20 fois la même jonction pour montrer le passage de l’angle vif à l’arrondi. |

Le [générateur Rust](../../examples/effets_1b.rs) écrit le [SVG source](../../demo/effets-1b.svg) puis produit le [PNG](../../demo/effets-1b.png) avec resvg. Lancer `cargo run --locked --example effets_1b` pour les régénérer dans `target/effets-1b/`. Le script de contrôle compare les deux fichiers aux références de `demo/`.

## Paramètres et limites

- **Orientation.** Pour une plume large, `variable_angle` lit les [canaux InkML](https://www.w3.org/TR/InkML/#channel) OA et OE (azimut et élévation), ou OTx et OTy (inclinaisons exportées par Core). Unités en degrés par défaut, radians si indiqués. Avec y vers le bas et un bec supposé perpendiculaire au manche projeté, l’angle du bec vaut OA modulo 180° ou `atan2(tan(OTx), tan(OTy))`. OA seul est accepté. Une élévation de 90° ou deux inclinaisons nulles ne donnent pas de direction exploitable. Le moteur consulte ensuite `Effects.writer`, avec un angle de bec de `90° - Writer::grip_angle()`, puis l’angle fixe. Cursive sépare le scripteur des points. Fournir le même [Writer](https://github.com/InkCommons/inkcommons-cursive/blob/9bc97a189994a275aac14e375d14781eeaebfa84/src/writer.rs) que lors de la composition. Le balayage interpole la rotation par pas de 5° au plus sur le plus court arc. Le roulis et les transformations de canaux complexes ne sont pas interprétés.
- **Deux becs.** Pour la plume pointue, `Tines` place deux contacts de diamètre minimal sur la normale au déplacement. Leur écart maximal est la différence des diamètres. La pression et la composante descendante de la direction règlent l’ouverture. `up_ratio` fixe la part conservée en montée et à l’horizontale. `bias` de −1 à 1 déplace la répartition entre les deux côtés. L’ouverture est immédiate. La fermeture suit une décroissance exponentielle de constante `release_ms` (0 pour une fermeture immédiate, pas conventionnel de 16 ms sans intervalle valide). Un pont d’encre relie les pointes. Les becs ne se séparent jamais en deux filets secs.
- **Débit.** Avec `Flow`, le facteur de largeur est `1 - reduction × v / (reference_speed + v)`. La vitesse v est mesurée sur le segment entrant, sortant au départ, en unités du geste par seconde. T accepte ms par défaut, s ou us. Sans intervalle strictement positif, la largeur reste inchangée. À la plume large, le facteur agit sur les deux dimensions du bec.
- **Lissage.** `smooth` fixe l’écart maximal en unités du geste après union. Zéro conserve le polygone. Chaque [Bézier quadratique](https://docs.rs/kurbo/0.13.2/kurbo/struct.BezPath.html#method.quad_to) a pour contrôle le sommet initial. Chaque coupe est limitée à la tolérance, à 45 % de la plus courte arête incidente et à 40 % de la distance à toute autre arête, trous compris. Les trois contrôles restent dans le disque de coupe, donc la courbe aussi. Ces disques disjoints protègent les passages étroits. Ce lissage local conserve les détails et peut augmenter la taille du SVG.

### Forme des gouttes

Les disques ajoutés aux bouts des traits formaient des points sur la barre du B. Le [balayage](../../src/sweep.rs) élargit désormais l’empreinte elle-même. Sur la planche, les rayons passent de 3 à 1,9 unité à l’attaque et de 4,2 à 1,5 unité à l’arrêt.

Les réglages `start_drop` et `end_drop` restent indépendants et fonctionnent sans horodatage. Tous deux valent zéro par défaut. Chaque rayon vise la taille du contact après modulation du débit. Pour le bec large, on considère la demi-épaisseur. Pour les deux becs, on traite chaque pointe. Si le contact est déjà assez large, il reste intact.

À chaque extrémité, le supplément de rayon décroît vers l’intérieur du trait. Il suit la distance parcourue, y compris dans les courbes. L’attaque s’étire sur cinq rayons, l’arrêt sur deux et demi. Sur cette distance, la fraction restante vaut `(1 - t)² × (1 + 2t)`, avec `t` de 0 à 1. La pente est nulle aux deux bouts. Le moteur subdivise chaque effilement en douze intervalles et conserve les points du geste. Chaque levé termine le profil en cours.

Le rayon est limité au huitième de la longueur du trait pour séparer les deux effilements. Un point posé sans direction garde l’empreinte de pression maximale.

## Vérification

Le [script local](../../scripts/check.sh) vérifie les anciens rendus, les [effets isolés](../../tests/physique.rs), les [bornes géométriques](../../tests/geometrie.rs) et le build WebAssembly. Les tests de lissage contrôlent les coupes, puis cherchent les croisements après aplatissement à un quarantième de la tolérance sur les droites, un cercle, le O et un trait croisé. Les six références resvg utilisent le même geste synthétique. Les tests de gouttes mesurent le profil sur un segment parcouru dans les deux sens et à la verticale. Ils vérifient aussi un coude, un levé, un point répété et un trait court. Le script compare également les données et le PNG des lombardes de phase 2 octet par octet.

| Angle | Deux becs | Débit | Gouttes | Débit et gouttes | Bézier |
|---|---|---|---|---|---|
| ![Angle](../../tests/references/angle.png) | ![Becs](../../tests/references/becs.png) | ![Débit](../../tests/references/debit.png) | ![Gouttes](../../tests/references/gouttes.png) | ![Débit et gouttes](../../tests/references/debit-gouttes.png) | ![Arrondis](../../tests/references/bezier.png) |

Les méthodes WebAssembly de `Nib` sont `variable_angle`, `tines`, `flow`, `drops`, `smooth` et `reset`. Le moteur vérifie les paramètres lors du dessin. L’option `Writer` est disponible en Rust.

## À calibrer

Comparer des captures réelles à leurs empreintes sur papier. Mesurer l’orientation du tranchant par rapport au manche, la réponse pression-ouverture dans les deux sens, l’asymétrie, le temps de fermeture, la vitesse de référence, la réduction, les rayons des gouttes et leurs longueurs d’effilement. Adapter les longueurs à l’échelle de chaque capture. Ces modèles géométriques ne simulent pas les fluides. La texture du papier et les traces de pinceau sec relèvent d’une future couche de rendu indépendante.
