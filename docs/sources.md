# Sources et licences

Phase 0, consultation du 17 décembre 2026. Les dates indiquées sont celles des révisions consultées, sauf mention contraire. Les liens visent les révisions pour permettre une vérification ultérieure. Aucun code, fichier de police, texte d’exemple ou autre actif amont n’entre dans les livrables.

## Dépôts consultés

| Titre et révision | Auteur ou titulaire indiqué | Date | Licence et preuve |
|---|---|---|---|
| [InkCommons Core](https://github.com/InkCommons/inkcommons-core/tree/19fd1ab9f90b39ccf6effb215a955131eefc875d) | Sébastien Celles | 17 décembre 2026 | [MIT](https://github.com/InkCommons/inkcommons-core/blob/19fd1ab9f90b39ccf6effb215a955131eefc875d/LICENSE). Notices complémentaires dans `THIRD-PARTY-LICENSES`. |
| [InkCommons Cursive](https://github.com/InkCommons/inkcommons-cursive/tree/9bc97a189994a275aac14e375d14781eeaebfa84) | Sébastien Celles | 17 décembre 2026 | [MIT](https://github.com/InkCommons/inkcommons-cursive/blob/9bc97a189994a275aac14e375d14781eeaebfa84/LICENSE). Moteur des gestes et export InkML. |
| [InkCommons Cursive, branche du générateur](https://github.com/InkCommons/inkcommons-cursive/tree/2c8b121f728985501309def9ebbb5e14bcd9bdb0) | Sébastien Celles | 16 décembre 2026 | [MIT](https://github.com/InkCommons/inkcommons-cursive/blob/2c8b121f728985501309def9ebbb5e14bcd9bdb0/LICENSE) pour le code. [SIL OFL 1.1 pour les polices produites](https://github.com/InkCommons/inkcommons-cursive/blob/2c8b121f728985501309def9ebbb5e14bcd9bdb0/docs/fonts.md#license). |
| [InkCommons Recognition](https://github.com/InkCommons/inkcommons-recognition/tree/055cb176fbb5aa31a1c7b0530d626eca9de1005e) | Sébastien Celles | 17 décembre 2026 | [MIT](https://github.com/InkCommons/inkcommons-recognition/blob/055cb176fbb5aa31a1c7b0530d626eca9de1005e/LICENSE) pour le code. [Profil InkML](https://github.com/InkCommons/inkcommons-recognition/blob/055cb176fbb5aa31a1c7b0530d626eca9de1005e/docs/spec/inkml-profile.md). Modèles et corpus exclus. |
| [Site InkCommons, générateur](https://github.com/InkCommons/inkcommons.github.io/tree/10eaddb9ae98f687967786887039f3b2de1c46d0/cursive/fonts) | InkCommons, moteur de Sébastien Celles | 17 décembre 2026 | [MIT du moteur](https://github.com/InkCommons/inkcommons.github.io/blob/10eaddb9ae98f687967786887039f3b2de1c46d0/cursive/LICENSE) et [notices du binaire](https://github.com/InkCommons/inkcommons.github.io/blob/10eaddb9ae98f687967786887039f3b2de1c46d0/cursive/fonts/notices.txt). Intégration observée uniquement. |
| [Initialis](https://github.com/azlen/initialis/tree/6cf93f7d3d2922efdbeb86cafa27f39758be9398) | Azlen Elza | 30 octobre 2026 | [MIT](https://github.com/azlen/initialis/blob/6cf93f7d3d2922efdbeb86cafa27f39758be9398/LICENSE) pour le code propre. Voir exclusions ci-dessous. |
| [Celtic Knot Generator for SVG](https://github.com/bezborodow/celtic-knot/tree/3a7c0dd5389d23ad4e10144f2a17b15235ecd570) | Damien Bezborodov | 26 février 2024 | [BSD-3-Clause](https://github.com/bezborodow/celtic-knot/blob/3a7c0dd5389d23ad4e10144f2a17b15235ecd570/LICENSE). |
| [Celtic Knot pour Blender](https://github.com/BorisTheBrave/celtic-knot/tree/f9c653351d32d5dec61b48ae8100bd0c345607b4) | Adam Newgas, copyright 2013 | 9 mars 2024 | [MIT en tête du fichier](https://github.com/BorisTheBrave/celtic-knot/blob/f9c653351d32d5dec61b48ae8100bd0c345607b4/celtic-knot.py#L4-L24), confirmée dans le README. |

Les références locales consultées sont `origin/main` pour Core, Cursive et le site, et `HEAD` pour Recognition et `inkcommons-cursive-fonts`. Ce dernier répertoire pointe vers le même dépôt distant que Cursive. Le [script de construction du site](https://github.com/InkCommons/inkcommons.github.io/blob/10eaddb9ae98f687967786887039f3b2de1c46d0/cursive/build/rebuild-fonts.sh) épingle [Cursive du 16 décembre 2026, MIT](https://github.com/InkCommons/inkcommons-cursive/blob/26565d8f125bac05e7a791ab9784c088a0c5d2e9/LICENSE).

**Limite pour le site.** Il n’y a pas de licence générale à sa racine. Son README rattache le fichier `cursive/LICENSE` au moteur. On ne déduit donc aucun droit de reprise sur les scripts, pages ou styles du site. Toute reprise de cette interface est suspendue jusqu’à clarification. Le moteur Rust dispose de sa propre licence explicite.

## Initialis et ses ressources

Les indications suivantes proviennent des [notices tierces](https://github.com/azlen/initialis/blob/6cf93f7d3d2922efdbeb86cafa27f39758be9398/THIRD-PARTY.md), du [catalogue des polices](https://github.com/azlen/initialis/blob/6cf93f7d3d2922efdbeb86cafa27f39758be9398/render/fonts/FONTS.md) et du [manifeste des initiales](https://github.com/azlen/initialis/blob/6cf93f7d3d2922efdbeb86cafa27f39758be9398/render/fonts/initials/manifest.json). Ce relevé sert à séparer les ressources. Aucun de ces éléments n’est sélectionné pour le module.

| Ressource | Attribution et indication de licence | Conséquence |
|---|---|---|
| opentype.js, gifenc, mp4-muxer | Frederik De Bleser (2020), Matt DesLauriers (2017), Vanilagy (2023), chacun sous MIT selon la notice | Trois bibliothèques distinctes, chacune avec sa notice propre. |
| 45 familles de base, dont les capitales en JSON | Auteurs des familles du catalogue Google Fonts, SIL OFL 1.1 selon le catalogue | Un contour extrait conserve une provenance à vérifier face par face. |
| ET Book | Dmitry Krasny, Bonnie Scranton et Edward Tufte, MIT selon la notice | Police de texte écartée. |
| [Hentzau Initials](https://www.dafont.com/hentzau-initials.font) et [Victorian Initials One](https://www.dafont.com/victorian-initials-.font) | Paul Lloyd (2002) et Dieter Steffmann (2001), mention « 100% Free » | Mention insuffisante pour établir les droits d’adaptation et de redistribution. Reprise bloquée. |
| [Elzevier Caps](https://www.1001fonts.com/elzevier-caps-font.html) et [Starburst](https://www.1001fonts.com/starburst-font.html) | Dieter Steffmann et David Rakowski (2000 et 1990 selon le manifeste), licence 1001Fonts FFC | Compatibilité avec une redistribution libre non établie. Reprise bloquée. |
| Césure anglaise, extraits de livres et marques | Notice spécifique de Gerard D. C. Kuiken (1990, 2004, 2005), éditions signalées du domaine public via Gutenberg, marques Claude et GitHub | Hors périmètre. Aucun droit déduit de la MIT du code. |

## Précautions pour les reprises futures

- [MIT](https://opensource.org/license/mit) demande de conserver les mentions de copyright et de permission dans les copies ou parties substantielles. Pour un port d’Initialis, joindre sa notice complète avec le crédit d’Azlen Elza.
- [BSD-3-Clause](https://opensource.org/license/bsd-3-clause) prévoit la conservation du copyright, des conditions et de la clause de non-garantie dans les sources, et leur reproduction dans la documentation ou les éléments accompagnant les binaires. Ne pas suggérer l’approbation des auteurs sans autorisation.
- La [SIL OFL 1.1](https://openfontlicense.org/open-font-license-official-text/) concerne les polices identifiées. Une décision sur la licence du module ne change pas celle de ces fichiers.

## Modèles historiques

Aucun modèle historique acquis, tracé ou approuvé en phase 0. Pour chaque future source, consigner le titre, l’auteur, la date de l’édition, la planche ou page, l’URL pérenne, la licence ou le fondement du domaine public, la preuve concernant la reproduction consultée et les transformations. Suspendre le relevé en cas de doute.

## Phase 1, 18 décembre 2026

La [revue des dépendances](dependances.md) complète ce registre avec les versions et licences des bibliothèques Rust. Le [geste du O](../examples/o.inkml) et les trois [références visuelles](../tests/references) sont générés avec InkCommons Cursive de Sébastien Celles, révision [9bc97a1 du 17 décembre 2026](https://github.com/InkCommons/inkcommons-cursive/tree/9bc97a189994a275aac14e375d14781eeaebfa84), moteur MIT. Le O utilise `eduscol-2013-a`, le R `anglaise-1900` et le S `ronde`, avec la graine 7. Ce sont des gestes simulés. Aucune police ni planche historique n’a été importée.

## Phase 2. Modèles de lombardes

Relevé du 18 décembre 2026. Vérification des notices de l’édition et du fichier numérique avant étude des formes. Les deux fichiers portent la [marque du domaine public 1.0](https://creativecommons.org/publicdomain/mark/1.0/). Cette marque signale un statut, sans constituer une nouvelle licence. Les reproductions n’entrent pas dans le dépôt.

### delamotte-12

- **Freeman Delamotte**, *The book of ornamental alphabets, ancient and mediaeval*, Londres, E. & F. N. Spon, **1862**. Titre et date sur la page 5 du PDF. Planche 12, page 33 du PDF, attribuée au XIIIe siècle et à Westminster par le recueil. Le recueil est l’édition consultée.
- **Domaine public.** La [notice du fac-similé](https://commons.wikimedia.org/wiki/File:The_book_of_ornamental_alphabets,_ancient_and_mediaeval_(IA_b24864389).pdf) indique le domaine public dans le pays d’origine et aux États-Unis. Sa rubrique de réutilisation indique explicitement PDM pour cette numérisation Medical Heritage Library, identifiant b24864389, déposée le 21 août 2020.
- [PDF consulté, page 33](https://upload.wikimedia.org/wikipedia/commons/7/70/The_book_of_ornamental_alphabets%2C_ancient_and_mediaeval_%28IA_b24864389%29.pdf#page=33). SHA-256 `9bd4a61e82df8bcd8f6916190ae06321cfeaf2c9b033f28a082b70a84c163deb`.
- Référence principale pour les 25 capitales hors J. Le A reprend la jambe gauche courbe et le S sa longue terminaison. Le T utilise la variante à hampe droite au bas de la planche. Les doubles contours et les fleurons gravés sont simplifiés pour un tracé à la plume. Les spirales terminales sont des gestes à part entière.

### goudy-1921

- **Frederic Goudy**, *The alphabet: fifteen interpretative designs drawn and arranged with explanatory text and illustrations*, **1921**, planche *Lombardic Gothic versal*.
- **Domaine public.** La [notice de la reproduction SVG](https://commons.wikimedia.org/wiki/File:Goudy_-_Lombardic_Gothic_versal.svg) indique le domaine public dans le pays d’origine et aux États-Unis, avec PDM pour le fichier déposé le 4 janvier 2019 par Groucho2018.
- [Fichier consulté](https://upload.wikimedia.org/wikipedia/commons/4/48/Goudy_-_Lombardic_Gothic_versal.svg). SHA-256 `aa9c7fb3ebf7db0d0964b4f1c6220594f5593d33e6635b1192e93e671a894078`.
- Pour le J absent comme lettre distincte de la planche 12, étude de la quatrième forme de la deuxième ligne. La grande descendante a été raccourcie et sa boucle ramenée dans la case afin que le J fonctionne seul.

### Nature de la restitution

Les deux planches montrent des silhouettes. Leurs traits d’écriture, sens, levés, reprises, pressions et temps sont reconstruits ici à des fins pédagogiques. Aucune trajectoire historique observée ou capture brute n’est revendiquée. Le repère `source` de chaque variante renvoie aux rubriques ci-dessus.

## Phases 1b et 3, 18 décembre 2026

Les six références de plume sont issues d’un tracé synthétique défini dans [les tests de rendu](../tests/rendus.rs). Le [B azur](../examples/B-azur.svg) utilise le modèle `delamotte-12` déjà documenté. Le cadre, les feuilles, les filets et les motifs de dorure sont des dessins originaux du module sous [licence MIT](../LICENSE). Les couleurs sont des choix d’illustration. Aucune nouvelle planche historique ni police n’a été importée.

## Phase 4. Port partiel d’Initialis

Le 18 décembre 2026, reprise du code propre d’**Azlen Elza**, *Initialis*, révision [6cf93f7 du 30 octobre 2026](https://github.com/azlen/initialis/tree/6cf93f7d3d2922efdbeb86cafa27f39758be9398), sous [licence MIT](../LICENSES/Initialis-MIT.txt). La notice complète a été recopiée à l’identique. Elle doit accompagner toute distribution du moteur contenant le port.

| Source amont | Adaptation locale |
|---|---|
| [util.js](https://github.com/azlen/initialis/blob/6cf93f7d3d2922efdbeb86cafa27f39758be9398/render/src/util.js) | Port de `rng` avec opérations entières sur 32 bits. Les cinq premières valeurs de la graine 42 servent de test. |
| [ornament.js](https://github.com/azlen/initialis/blob/6cf93f7d3d2922efdbeb86cafa27f39758be9398/render/src/ornament.js) | Recherche du rayon, courbure progressive, déviation, embranchement, réduction des feuilles et remplissage des grandes lacunes. Budget fixé en pas. |
| [field.js](https://github.com/azlen/initialis/blob/6cf93f7d3d2922efdbeb86cafa27f39758be9398/render/src/field.js) | Adaptation du champ de dégagement et du marquage. Mesure sur grille à partir des contours SVG calculés par le moteur de plume. |

Les extrémités du geste, les chemins en ruban, les feuilles, les fleurs, le semis et les entrelacs sont traités dans le [code Rust](../src/ornament/). La tresse à deux brins utilise une construction originale en courbes cubiques. Aucun code des deux générateurs d’entrelacs étudiés en phase 0 n’est repris. Aucun fichier de police, bibliothèque embarquée, texture ni dessin tiers supplémentaire n’est utilisé.

## Phase 5. Volute de contrôle

**Volute avec perturbations simulées**, InkCommons Initials, 18 décembre 2026, [licence MIT](../LICENSE). [InkML de référence](../examples/volute.inkml). Dessin original de neuf traits, construit à partir de courbes et de points posés. Des perturbations numériques ont été ajoutées aux positions intermédiaires. Le temps et la pression sont synthétiques. Aucune capture d’une personne n’est incluse.

Le [fichier mixte](../examples/O-volute.inkml) reprend les deux traces du O de la variante principale des [lombardes](../data/alphabets/lombardes/ductus.json), source `delamotte-12`. Les neuf traces suivantes reprennent la volute tournée d’un quart de tour vers la gauche, réduite au facteur 0,144, placée dans la contreforme et décalée de deux secondes. Les deux fichiers constituent des entrées distinctes des tests. La régularisation ne les réécrit jamais.

## Planche de contrôle des effets de phase 1b

**Effets de plume sur le B lombard**, InkCommons Initials, 18 décembre 2026. [Générateur Rust](../examples/effets_1b.rs), [SVG](../demo/effets-1b.svg) et [PNG](../demo/effets-1b.png) sous [licence MIT](../LICENSE). Le [geste du B](../examples/B-azur.inkml) provient de la variante principale des lombardes, issue de [la planche 12 de Delamotte](#delamotte-12) du domaine public.

Le générateur reprend les canaux X, Y, T et F. Il ajoute en mémoire une élévation de 55° et un azimut sinusoïdal de période 1 200 ms, d’amplitude 26° et de moyenne 30°. Ces deux valeurs angulaires sont simulées. Les légendes sont dessinées pour la planche avec des chemins originaux. Aucune police ni autre ressource externe n’est nécessaire.

## Comparaison des dessins avant export

**Deux couleurs pour la volute du O**, InkCommons Initials, 18 décembre 2026, [licence MIT](../LICENSE). La [comparaison](volutes.png) juxtapose deux rendus resvg du [O à volute](../examples/O-volute.svg) décrit en phase 5. Seule la [couleur du décor manuscrit](decision-exports.md#reproduire-le-contrôle-local) change sur la copie de droite.

## Phase 6, exports et intégrations

Aucun actif externe n’entre dans les exports. Les PDF et les polices sont calculés à partir des SVG du module. Le nom de police Rubricelle a été recherché sur le web le 18 décembre 2026. Aucune police de ce nom n’a été trouvée. Les noms proches relevés, comme Rubicela, Rubric et Rubrical, désignent d’autres polices.

Les outils externes servent seulement aux exemples et aux contrôles. Versions utilisées : pdfTeX de TeX Live 2022 avec le paquet `lettrine`, TeX Live 2025 de nixpkgs, Chromium 159, LibreOffice 26.8, Poppler et Ghostscript. Aucun de ces outils n’est distribué avec le module.
