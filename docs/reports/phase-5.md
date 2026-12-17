# Phase 5. Régularisation des ornements manuscrits

**18 décembre 2026. Phase 5 terminée.** Le [O à volute](../../examples/O-volute.svg) conserve les deux traits de la lettre et régularise les neuf traits du décor. Son [compagnon InkML](../../examples/O-volute.inkml) contient les positions avant correction. Les [deux exemples](../sources.md#phase-5-volute-de-contrôle) sont simulés.

| Geste brut | Axe régularisé puis encré | Composition |
|---|---|---|
| ![Avant](../../examples/volute-brute.png) | ![Après](../../examples/volute.png) | ![O à volute](../../examples/O-volute.png) |

## Méthode et décisions

Le [filtre Rust](../../src/regularize.rs) traite l’axe de chaque trait avant le calcul des empreintes. Il peut être utilisé indépendamment du lissage de contour de phase 1b. Le rayon doit être strictement positif. La tolérance est positive ou nulle. Ces longueurs sont exprimées dans le repère du geste. La volute utilise 17 et 3 unités. Le O emploie les mêmes valeurs réduites à l’échelle de son décor.

1. Mesurer les distances cumulées le long de la trace. Conserver les extrémités, les positions répétées et les angles dont le changement de direction atteint 60° à la fois localement et à l’échelle du rayon.
2. Entre ces points fixes, raccourcir la fenêtre près des extrémités. Lire par interpolation les positions à un rayon et à un demi-rayon de part et d’autre du point courant. Appliquer les poids symétriques 1, 4, 6, 4, 1 divisés par 16. Tous les calculs utilisent les positions avant correction.
3. Limiter le déplacement à la tolérance. Vers chacun des deux voisins, la projection du déplacement est aussi limitée à 45 % de la longueur de l’arête. La projection d’un segment non nul sur sa direction initiale conserve ainsi au moins 10 % de sa longueur. Une tolérance nulle désactive le filtre.
4. Garder le nombre, l’ordre et le sens des échantillons, les levés, le temps, la pression et les indications d’orientation. Seules les coordonnées de travail changent. La [correspondance SVG](../decision-svg.md#extension-de-phase-5) conserve le lien avec les octets de l’InkML original.

L’appelant sélectionne les indices décoratifs dans l’InkML commun. Le moteur respecte l’ordre du fichier, même si les indices lui sont fournis dans un autre ordre. La plume du décor et celle de la lettre peuvent différer. Le cadre tient compte des deux géométries. En présence de motifs procéduraux, le champ de croissance réserve les surfaces déjà encrées par le décor manuscrit.

## Utilisation et contrôles

- [Exemple en ligne de commande](../../examples/main_levee.rs) et [atelier local](../../scripts/atelier.sh). Les commandes figurent dans le [README](../../README.md). L’atelier compare les deux rendus dans le même repère. Il traite le fichier ouvert comme un ornement complet. La sélection des traces d’une composition mixte se fait en Rust.
- `CARGO_NET_OFFLINE=true ./scripts/check.sh` passe avec les dépendances en cache. **41 tests réussis**. Seul l’outil volontaire de remplacement des anciennes références reste ignoré. Formatage, Clippy, compilation WebAssembly, graphe audité et références de rendu vérifiés. Aucune nouvelle dépendance du moteur.
- Les [tests du geste](../../tests/main_levee.rs) vérifient les 374 points de la volute, les déplacements, les directions, les pauses, les levés, la séparation entre lettre et décor et les paramètres invalides. Un test interne compare les temps, pressions et angles avant et après filtrage. Les exports PNG, SVG et InkML du O sont comparés aux fichiers versionnés.
- Essai complémentaire dans Chromium depuis le fichier local, avec affichage large et mobile. Vérification du dessin à la souris, de l’annulation du dernier trait, des trois plumes, du réglage à zéro, de l’import, du rejet d’un document invalide et des téléchargements. Un InkML importé avec des fins de ligne CRLF ressort octet pour octet. Le SVG de la volute correspond à celui du moteur natif. Aucune requête HTTP observée.

## Limites et arrêt

Les réglages demandent un essai à l’échelle de la capture. Le filtre ne déduit pas l’intention du scripteur. Un petit détail peut être atténué. La borne concerne les positions de l’axe. Elle ne garantit pas la distance entre deux contours après passage de la plume ni la conservation de tous les croisements entre traits voisins. Les essais interactifs ne couvrent pas de tablette physique. Les paramètres restent à confronter à des gestes réels.

Aucun blocage de licence. Arrêt avant la phase 6.
