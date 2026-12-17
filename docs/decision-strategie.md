# Stratégie retenue par le mainteneur

**Décision du mainteneur du 18 décembre 2026.** L’option A est retenue. InkCommons Initials produira le SVG éditable dans un module Rust autonome. Le port du décor reste limité à la géométrie utile.

## Même objectif pour les deux options

Garder le geste ordonné, ses levés, ses reprises et son InkML source. Obtenir une lettre avec ses contreformes, un cadre, un fond et un ornement modifiables dans un SVG. Le cœur Rust doit rester compatible avec `wasm32-unknown-unknown` sans dépendance C/C++. Core et Cursive restent inchangés.

Les estimations ci-dessous sont des ordres de grandeur en jours-personne pour une première intégration comparable. Elles supposent un geste et un contour déjà disponibles, un cadre simple, un motif géométrique, une famille de rinceaux et des tests de reproductibilité et d’ouverture du SVG. Le travail commun sur la plume et les alphabets, la recherche historique, les effets d’impression, le PDF et les polices couleur sont exclus. Ces chiffres ne valent pas engagement de calendrier.

## A. Module autonome en Rust

Cursive fournit le geste. Le module calcule le contour, construit les éléments géométriques du décor et écrit le SVG. Core peut ouvrir la composition. Le port reprendrait les principes de `frame.js`, `field.js`, `ornament.js` et une sélection de formes sous MIT, avec les notices correspondantes.

| Travail spécifique | Estimation |
|---|---:|
| Placement, cadre, fond et découpe | 3 à 5 jours |
| Champ de distance, points de départ, croissance et formes | 7 à 12 jours |
| Composition SVG, réserves et groupes | 3 à 5 jours |
| Vérifications Rust, WebAssembly, reproductibilité et édition | 3 à 5 jours |
| **Total A** | **16 à 27 jours** |

**Dépendances.** Cursive, un lecteur InkML, des bibliothèques de géométrie Rust à vérifier et l’éditeur Core pour l’intégration facultative au navigateur. Les algorithmes portés doivent fonctionner hors navigateur. Aucune police du catalogue Initialis ni aucun service distant nécessaire.

**Risques.** Le port crée un second moteur d’ornement à maintenir. Une grille trop grossière peut fermer une contreforme ou laisser passer une branche. L’arrêt chronométré d’Initialis compromet la reproductibilité. Limiter le premier port, fixer le nombre d’essais et tester des lettres avec trou, accent et croisement réduisent ces risques. Les textures WebGL2 resteront hors de cette première cible.

**Intérêt pour InkCommons.** Le module peut exploiter les extrémités et les tangentes réelles du geste, garder le lien avec l’InkML et produire le même type de fichier en natif et dans le navigateur. Son calendrier reste indépendant.

**Intérêt pour Initialis.** Un port crédité pourrait fournir des cas de comparaison et des pistes de rendu vectoriel. Le projet ne reçoit pas directement un export SVG et les deux moteurs peuvent diverger.

## B. Contribution croisée avec Initialis

Limiter le module Rust à la plume et aux alphabets. InkCommons garderait le geste et transmettrait à Initialis les contours fermés et leurs métriques. Deux évolutions distinctes seraient à proposer avec accord humain. La première ouvrirait une source de lettres avant `layoutLetter`. La seconde ajouterait un rendu SVG qui reprendrait la géométrie de scène et les opérations vectorisables aujourd’hui effectuées dans `paintScene`.

| Travail spécifique réparti entre les deux projets | Estimation |
|---|---:|
| Adaptation des contours, métriques, worker et cache | 3 à 5 jours |
| Rendu SVG des formes, motifs, réserves et superpositions | 6 à 11 jours |
| Stabilisation de la croissance, tests croisés et documentation | 4 à 7 jours |
| **Total B, hors attente de revue** | **13 à 23 jours** |

**Dépendances.** Accord et disponibilité de l’amont, code JavaScript d’Initialis, modules de formes et environnement navigateur pour le chemin actuel. Le lecteur interne `capsFont` est une piste. La bibliothèque publique n’accepte pas encore une nouvelle source de glyphes. Le rendu actuel passe par Canvas 2D et WebGL2. Une voie SVG devrait pouvoir contourner l’initialisation obligatoire de `Ink`.

**Risques.** Accepter les contours seuls laisserait le livrable SVG sans solution. Un contour ne transporte ni le temps ni le sens des traits. Le lien avec l’original InkML resterait à la charge d’InkCommons. Les masques de pixels, les valeurs par défaut changeantes et le budget temporel demandent des adaptations. Un refus ou un changement d’API rendrait le calendrier incertain. L’attente de revue est impossible à chiffrer ici.

**Intérêt pour InkCommons.** L’accès au catalogue de formes procédurales réduirait l’entretien du décor. La composition complète dépendrait néanmoins de l’environnement d’Initialis. La vérification des licences des ressources utilisées resterait nécessaire.

**Intérêt pour Initialis.** Le projet gagnerait une source de formes manuscrites et une sortie vectorielle utile à l’impression et à l’édition. Il devrait maintenir ces deux interfaces et préciser quels effets restent exclus du SVG.

## Arbitrage

Les fourchettes se recouvrent. Le critère déterminant est de pouvoir produire un SVG reproductible depuis un geste sans dépendre de deux modifications amont. **A** est préférable avec les informations actuelles. **B** deviendrait intéressante si Initialis souhaitait maintenir les deux interfaces et si une composition dans le navigateur convenait au mainteneur. Aucun contact n’a été pris.

Deux choix ont été soumis séparément. Le 18 décembre 2026, le mainteneur a retenu la [seconde possibilité pour le ductus](decision-ductus.md) et la [première pour le SVG](decision-svg.md).

| Sujet | Première possibilité | Seconde possibilité |
|---|---|---|
| Source du ductus | InkML par exemple de lettre. Il préserve les échantillons et s’échange directement. Retoucher les courbes maîtresses est difficile. | Modèle paramétrique de traits ordonnés compatible avec Cursive, avec export InkML. Il facilite les variantes mais requiert une spécification et un contrôle de l’échantillonnage. |
| SVG éditable | Groupes SVG standards et InkML associé. L’édition externe est naturelle, mais Core manipule les groupes importés en bloc. | Dessin Core enrichi de ses métadonnées et d’une représentation visible. Core retrouve ses formes, mais les éditeurs tiers peuvent laisser les métadonnées périmées. |

## Validation du 18 décembre 2026

- [x] Retenir **A**, module Rust autonome. Le premier rendu couvre la lettre seule.
- [x] Adopter la [licence MIT](licence-proposee.md), copyright 2026 Sébastien Celles.
- [x] Autoriser la phase 1, consacrée au modèle de plume.

Aucun de ces choix ne vaut autorisation de publier, de contacter un projet ou de modifier un dépôt tiers.
