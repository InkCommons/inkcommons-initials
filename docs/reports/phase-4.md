# Phase 4. Ornements procéduraux

**18 décembre 2026. Phase 4 terminée.** Le [B azur de graine 42](../../examples/B-azur-42.svg) se régénère avec `cargo run --locked --example lettrine -- B azur 42`. Sa [trajectoire InkML](../../examples/B-azur-42.inkml) est identique à celle du B de phase 3.

[![B azur de graine 42](../../examples/B-azur-42.png)](../../examples/B-azur-42.svg)

## Réalisation

Le [module Rust](../../src/ornament/mod.rs) expose `Ornaments::all(seed)`. Quatre interrupteurs indépendants permettent de choisir les motifs. Chaque famille utilise sa propre suite de nombres pseudo-aléatoires. La géométrie se construit sans horloge et sans source d’aléa externe. La même méthode de composition est disponible en WebAssembly avec `Nib.ornamented`. L’appel sans graine conserve les motifs fixes de phase 3.

Le [port partiel d’Initialis](../sources.md#phase-4-port-partiel-dinitialis) conserve la [notice MIT d’Azlen Elza](../../LICENSES/Initialis-MIT.txt). Le générateur aléatoire, la recherche d’un rayon libre et la croissance des tiges sont portés en premier. La [grille de dégagement](../../src/ornament/field.rs) est calculée à partir des contours de plume dans la case de 256 unités. Les zones de fond, de lettre et de contreforme sont distinguées par le sens et l’imbrication des contours. Le résultat SVG contient uniquement des formes vectorielles.

| Famille | Méthode |
|---|---|
| Rinceaux | Les [pousses](../../src/ornament/growth.rs) explorent d’abord les abords des départs et fins de traits. Le rayon diminue selon l’espace disponible. Les tiges se courbent avec l’âge, essaient des déviations, se ramifient et portent des feuilles ajustées à l’espace libre. Des fleurs occupent les grandes lacunes restantes. |
| Filigrane | Le même calcul s’applique à l’intérieur de l’encre avec un pas plus fin. Des perles suivent le bord convexe des volutes. Des découpes SVG protègent le tracé exact de la lettre. |
| Semis | Le [semis de Poisson](../../src/ornament/patterns.rs) par rejet essaie 4 800 positions. Les centres des étoiles et points restent distants d’au moins 10 unités avant arrondi SVG. Le rayon et une marge de 2 unités doivent tenir dans une contreforme. Un îlot d’encre reste protégé. |
| Entrelacs | Chaque côté du cadre reçoit deux brins cubiques. La graine détermine le premier passage et le nombre pair de cellules. Un brin s’interrompt à chaque croisement, en alternance. Les angles se terminent en losanges. |

## Vérifications

- `CARGO_NET_OFFLINE=true ./scripts/check.sh` passe avec le cache local. **35 tests réussis**. Seul le remplacement volontaire des références de plume reste ignoré. Aucun ajout de dépendance. Compilation optimisée de `wasm32-unknown-unknown` et graphe vérifiés.
- La suite de la graine 42 est contrôlée sur cinq valeurs issues du JavaScript amont. Les tests vérifient les distances du semis, deux poches disjointes avec îlot, les croisements de la tresse, la répétabilité, l’indépendance des familles et la conservation des calques de lettre. Le script compare également les fichiers SVG, InkML et PNG du spécimen après régénération.
- Essai complémentaire sur les 26 lombardes en azur avec la graine 42. Les 26 SVG produits par Rust natif et par WebAssembly avec Node.js sont identiques octet par octet. Tous les compagnons sont identiques aux exports de phase 2. Contrôle visuel du B azur, du A vermillon et du Q or. Inkscape 1.2.2 retrouve les six calques et les quatre sous-groupes du B.

## Contrôle complémentaire du 18 décembre 2026

Le [test de rendu des quatre familles](../../tests/ornements.rs) compare le B azur sans décor procédural à quatre rendus de graine 42, chacun avec une seule famille active. Il vérifie que les rinceaux modifient le fond, le filigrane la lettre, le semis les contreformes et les entrelacs le cadre. Il contrôle aussi la séparation entre le cadre et le champ intérieur.

Le [script local](../../scripts/check.sh) passe avec 42 tests réussis dans l’état actuel du dépôt. Il régénère aussi la [planche des effets de plume](phase-1b.md#planche-de-contrôle) en SVG et PNG. Une nouvelle comparaison des 26 lombardes ornées confirme que les deux moteurs, Rust natif et WebAssembly, produisent les mêmes SVG octet par octet. Les compagnons InkML restent identiques aux gestes sources. La notice MIT du port correspond à celle de la révision `6cf93f7` d’Initialis.

## Limites et arrêt

Les budgets limitent la croissance à 22 essais pour les rinceaux et 16 pour le filigrane. Une zone très étroite peut rester vide. Les amorces issues des traits sont des candidats. Une lacune peut aussi recevoir une pousse indépendante. Le port ne reproduit pas l’ensemble des réglages ni le rendu WebGL d’Initialis. La tresse couvre les côtés d’un cadre carré. Les raccords en angle ne forment pas un nœud continu.

Aucun blocage de licence. Arrêt avant la phase 5 et la régularisation des ornements manuscrits.
