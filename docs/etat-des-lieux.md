# Du geste à la lettrine SVG

**Constat de phase 0, 17 décembre 2026.** Cursive donne déjà le trajet de la plume. Core sait enregistrer des traits et des formes dans un même SVG. Le travail manquant consiste à produire un contour de plume à partir du geste et à composer le décor autour de ce contour. Une silhouette de lettre seule ne permet pas de retrouver le sens des traits.

## Périmètre et licences

Les [révisions et justificatifs](sources.md) font partie du constat. Core, Cursive, sa variante de génération de polices et Recognition ont une licence MIT. Le site conserve la licence MIT du moteur dans `cursive/LICENSE`. La consultation du site porte uniquement sur l’intégration. Les polices produites portent la SIL OFL 1.1. Initialis est sous MIT pour son code propre. Les entrelacs relèvent de BSD-3-Clause chez Bezborodow et de MIT chez Newgas. Aucune police ni ressource tierce n’est reprise.

Les branches ouvertes des dépôts voisins ne sont pas toutes à jour avec leurs références locales `origin/main`. La branche ouverte de Cursive (`a3950e0`) ne contient pas `src/inkml.rs` et celle du site (`e57ed7f`) ne contient pas `cursive/fonts/`. Les références étudiées ci-dessous sont celles du registre, lues sans changer ces branches.

## Circulation actuelle des données

```mermaid
flowchart TD
  T["Texte, main, graine, réglages"] --> C["Cursive · composition et dynamique"]
  C --> P["PenPoint en ordre d’écriture"]
  P --> X["export_inkml · profil v1"]
  X --> I["InkML"]
  I --> R["Recognition · inkcommons-inkml"]
  I --> E["Core · éditeur de dessin"]
  E -->|traits libres| I
  E -->|traits et autres formes| S["SVG avec métadonnées Core"]
  F["Site · paramètres de police"] --> W["Worker et moteur Cursive font"]
  W --> B["TrueType statique avec ICgs facultatif"]
  B -->|si ICgs présent| O["Cursive · GestureFont"]
  O --> P
  J["Initialis · réglages JSON"] --> G["Glyphe, cadre, fond et ornement"]
  L["Contour de capitale du catalogue"] --> G
  G --> D["Rendu WebGL2 et composition"]
  D --> A["Image ou animation matricielle"]
```

Le schéma indique des chemins disponibles, dont certains passent par un fichier. Il n’existe pas de liaison directe de Cursive à Initialis dans les versions lues.

## Récupérer une lettre de Cursive

### Du modèle au geste

Dans `src/letters.rs`, `Glyph` décrit un départ, des cubiques successives, des traits supplémentaires, une avance éventuelle et des marques. Les coordonnées du modèle sont en hauteurs de corps, y vers le haut. Ces types sont internes. Dans `src/handwriting.rs`, `Frame::map` place la lettre et inverse l’axe vertical. `Pen::trace` échantillonne les cubiques. `dynamics` module le temps selon les distances, les courbures et les levés. La pression dépend notamment de la tangente dans le repère de la plume et de la main. La largeur et l’inclinaison modifient ensuite les coordonnées.

Les dix valeurs de `FrenchHand::ALL` sont `connected`, `everyday`, `anglaise`, `ronde`, `manuscript`, `ecole`, `anglaise-1900`, `traditionnelle`, `eduscol-2013-a` et `eduscol-2013-b`. Ce sont des interprétations. La dynamique est simulée. L’angle du stylo et la rotation du papier sont des réglages de `Writer` en degrés horaires. Aucun canal d’angle instantané n’est fourni dans les points.

### Recette vérifiable pour une capitale isolée

1. Dans la bibliothèque Rust `inkcommons_cursive` à `9bc97a1`, choisir par exemple `hand = FrenchHand::Anglaise1900` et la graine `7_u64`. Le parcours français fonctionne avec les fonctionnalités par défaut désactivées. `layout_text` est le raccourci sans choix explicite de main.
2. Appeler `layout_french_hand("É", 7, &hand.pen(), &FrenchStyle::default(), hand)`. La réussite donne un `Vec<PenPoint>`. Le style par défaut situe la capitale en début de phrase. `OrnateCapitals` règle la variante de capitale indépendamment de la main. La ligne française accepte jusqu’à 128 scalaires Unicode. Traiter les erreurs de texte vide, de caractère inconnu, de longueur et d’options.
3. Pour contrôler le sens de la barre du t ou les angles, utiliser `layout_french_writer` avec un `&Writer` supplémentaire. Pour distinguer les reprises, passer aussi un `MarkSchedule` à `layout_french_with_marks`. Le résultat `Gesture` donne `points` et `marks` avec plages et moments de reprise.
4. Parcourir les points dans leur ordre d’émission. **Un point avec `pen_down == 0` commence un nouveau trait et en est le premier échantillon.** Pour chaque autre point, tracer depuis le précédent. Conserver même les traits d’un seul point. Pour « É », conserver la reprise de l’accent. Ne jamais trier par abscisse ou fusionner les traces qui se touchent.
5. Conserver les points en mémoire pour le calcul. Pour l’échange, appeler `export_inkml("É", &points, hand.name(), 7, "fr")`. Conserver séparément les réglages de style et de scripteur si une régénération exacte est voulue.

| Champ de `PenPoint` | Sens et précaution |
|---|---|
| `x, y: f64` | Position sur la page, y croissant vers le bas. Des valeurs négatives sont normales. |
| `pressure, time_ms: f64` | Pression normalisée et temps depuis le début du geste, pauses comprises. |
| `letter: u32` | Indice du scalaire source, distinct de l’indice d’octet UTF-8. Les marques peuvent revenir à un indice antérieur. |
| `pen_down: u8` | Indique la liaison entrante. Une valeur nulle interdit le segment depuis le point précédent. |

Dans un mot, une trace peut traverser plusieurs lettres. Utiliser les plages contiguës du même indice dans chaque trace, dans l’ordre global. Un découpage en cours de liaison peut tronquer l’attaque. Pour une initiale indépendante, composer directement la capitale. Pour une sélection dans un enregistrement, garder les plages et le fichier entier.

### Formats et limites

- L’export UTF-8 `src/inkml.rs` donne une trace par trait, identifiée par `t0`, `t1`, etc. Les canaux sont `X Y T F` avec au plus 5, 5, 2 et 4 décimales respectivement. Le corps de `decimal` et les tolérances de `tests/inkml.rs` précisent l’arrondi malgré le commentaire de l’API. Les annotations portent le texte, la source, la main, la graine et la langue. Le JSON `inkcommons-profile` v1 contient `traceIds`, `truthSpans` et `recognition: null`. Les plages de caractères et de points sont semi-ouvertes, avec `stroke` indexé à partir de zéro.
- L’interface de `src/lib.rs` expose notamment `inkcommons_layout_french_v3` et `inkcommons_export_inkml_v1`. Une sortie nulle demande la capacité en points pour la première fonction et en octets pour la seconde. Cette interface binaire n’impose aucune bibliothèque C. L’appel Rust direct évite de gérer les tampons.
- `multiscript` ajoute `layout_page`. `opentype` ajoute `GestureFont::new` puis `layout` pour une police préparée avec la table expérimentale `ICgs`. Le résultat contient placements et points. Le chemin français ne lit pas d’InkML et ne produit pas de SVG composite. `trace_mask` traite un masque matriciel et ne reconstitue pas le ductus.

## Lire l’encre et composer un SVG

**Entrée Rust.** Dans Recognition, `inkcommons_inkml::read(xml)` renvoie un `Document` avec `ink.strokes`, identifiants et annotations. Chaque `Stroke` donne des `Point` ordonnés avec x et y en `f32`, t et pression facultatifs. La fonctionnalité `profile` donne `profile::read` et `profile::update`. Les contextes locaux et échantillons explicites sont pris en charge. Des canaux supplémentaires comme l’inclinaison sont ignorés dans cette projection. Les codages différentiels ne sont pas acceptés. Garder le XML original pour les unités, les décalages de session et les données non projetées. Le lecteur dépend de `inkcommons-recognizer`. Aucun modèle de reconnaissance n’est requis pour lire l’encre. `crates/wasm` illustre le découpage en bibliothèque Rust et interface WebAssembly.

**Entrée dans le navigateur.** Utiliser les exports de `@inkcommons/core/editor` dans `src/editor/index.ts`. Le `Drawing` à la racine du paquet ne décrit que des traits libres. Celui de l’éditeur accepte également chemins, figures, images, texte, Mermaid et fragments SVG. `fromInkml(xml, { preserveCoordinates: true })` évite la remise à l’échelle automatique. Même ainsi les coordonnées et pressions sont arrondies au centième et les temps deviennent des millisecondes entières relatives à chaque trait. Les données de session existent lorsque le fichier les fournit. La reprise d’un InkML Cursive par cette seule voie peut perdre la durée des levés.

### Composer un aperçu avec Core

Les étapes suivantes s’appuient sur les fichiers `model.ts`, `inkml.ts`, `svg.ts` et `pressure.ts` de `src/editor/draw/`.

1. Déterminer les bornes sur tous les traits, y compris les marques. Utiliser une même échelle positive et une même translation pour loger la lettre dans la zone intérieure avec marge. Les points publics ont déjà l’orientation du SVG. Éviter tout étirement indépendant des axes.
2. Créer un `emptyDrawing(largeur, hauteur)` de l’éditeur. Pour un aperçu du geste, ajouter par trait une `FreeShape` avec identifiant unique, `kind: 'free'`, tableau de paires `points`, couleur `stroke`, largeur et tableaux parallèles disponibles. Pour le temps, soustraire le premier instant du trait et conserver son décalage dans une session commune. Une pression complète déclenche `outlinePath`, sinon Core lisse la ligne. Ce rendu utilise un rayon variable et ne décrit pas une plume large orientée.
3. Ajouter les formes dans l’ordre de peinture voulu, par exemple fond, cadre, lettre et décor. Un contour rempli peut être une `PathShape` avec `d`, `fill` et trait désactivé. Un groupe SVG produit localement peut être une `RawShape` avec `markup`. Ne pas injecter de balisage externe non vérifié. Éviter de peindre deux fois le squelette et le contour.
4. `toSvg(drawing)` écrit la scène visible et les métadonnées `pwo-drawing`, avec `pwo-ink` si des traits libres existent. `pictureSvg` donne la partie visible. `fromSvg` retrouve le dessin interne ou importe les formes simples d’un SVG externe. Les groupes et transformations externes restent déplaçables en bloc. Un SVG fait seulement de contours ne conserve pas automatiquement le geste. Préserver l’InkML source indépendamment des métadonnées de l’éditeur.
5. Pour sauvegarder les traits libres modifiés, utiliser `toInkml(drawing, { original })` avec le dessin importé comme référence. Le mode compact omet le temps et l’inclinaison. Core peut écrire `X Y F T OTx OTy` selon les données disponibles. Lire les noms des canaux dans chaque contexte évite d’inverser temps et pression par rapport à Cursive.

Ce chemin démontre les possibilités de l’API. Le choix de la représentation durable des groupes et du geste reste ouvert.

## Ce qu’apporte le générateur de polices

`inkcommons-cursive-fonts` est une autre copie de Cursive sur la branche `feat/font-generator`. Le site épingle `26565d8` dans `cursive/build/rebuild-fonts.sh`. Le sous-arbre `src/font` est identique sur cette révision, `2c8b121` et `9bc97a1`. Dans `cursive/fonts/`, `fonts.js` pilote les réglages et l’aperçu. `worker.js` transmet la requête UTF-8 à `engine.wasm`. Le pont `cursive/build/fonts.rs` utilise `FontParams::from_query` et `font::build`, qui rend les octets d’une TrueType statique.

Le module privé `src/font/outline.rs` simplifie les échantillons, calcule une largeur selon pression, poids et contraste, puis emploie `i_overlay` pour l’expansion variable et `kurbo::BezPath` avant la conversion TrueType. C’est une référence pour les contours et les trous. L’API publique renvoie une police. La table facultative `ICgs` v2 conserve squelettes, ordre, direction, levés et marques. Le lecteur recalcule temps et pression. Passer par une police ajouterait une conversion inutile pour une lettrine isolée.

## Initialis, du réglage à l’image

Les chemins courts de cette section partent de `render/src/` chez [Initialis](sources.md#initialis-et-ses-ressources). La séparation la plus utile se situe entre la géométrie des éléments et leur peinture. La construction de la scène elle-même emploie déjà des masques matriciels.

### Réglages et API publique

Dans `src/app.js` à la racine, le fichier d’une initiale a quatre champs. `letter` reprend `P.text`, `font` identifie la face, `link` encode le champ de variations et `params` contient les différences aux valeurs par défaut. Le fichier d’une collection contient `link` et `initials`. Dans `src/codes.js`, `diff` ne garde que les clés connues dont la valeur diffère. Aucune trajectoire, géométrie finale ou version de schéma n’est enregistrée dans ce document.

`params.js` définit `PARAMS`, `BY_KEY` et `DEFAULTS`. Chaque réglage a une section, une étape, une valeur par défaut et une spécification de type, plage ou choix. Les clés sont à plat. Cet exemple de réglages partiels peut être fourni directement à `settings` sans lien court.

```json
{
  "text": "Q",
  "frame": "circle",
  "oSeeds": "letter",
  "oDensity": 0.6,
  "seed": 42,
  "inkA": "#23305e"
}
```

Dans `render.js`, l’étape `geo` invalide la scène, `paint` modifie la couverture et `ink` règle l’impression. Changer la couleur réelle d’une encre peut donc laisser le dessin intact. Le fichier doit être interprété avec les valeurs par défaut de sa révision.

| Entrée de `lib/initialis.js` | Comportement observé |
|---|---|
| `settings(x)` | Accepte un objet, le JSON téléchargé ou son texte, un code ou un lien. Fusionne `x.params` s’il existe, sinon l’objet, avec les défauts. La lettre effective est `text`. Les liens courts demandent une requête au site. |
| `random(seed)` | Produit des réglages à partir d’une graine. |
| `render(x, options)` | Promesse d’un `ImageBitmap` carré. Options `size` (512 par défaut), `paper`, `time` entre 0 et 1 ou nul, `budget` en ms et rappel `timed`. |
| `draw(canvas, x, options)` | Dessine l’image sur le canevas et le renvoie. |
| `grow(canvas, x, options)` | Anime la croissance du décor. Durée, cadence, boucle et pause réglables. Ce temps ne mesure pas l’écriture. |
| `use(url)` et `<initialis-cap>` | Chargement de modules ou intégration déclarative avec réglages, lien ou graine. Les familles de `kinds.js` sont motifs, textures, cadres, bandes, coins, feuilles et fleurs. |

`worker.js` charge les ressources, appelle `Renderer` et transfère l’image. Le téléchargement de l’application propose PNG, WebP animé ou GIF de secours, MP4 si l’encodeur est disponible, et JSON. Aucun point d’entrée public pour une lettre SVG externe ou une scène SVG complète n’a été trouvé.

### De la lettre au cadre et au fond

1. **Lettre.** `fonts.js` charge les manifestes et les capitales en JSON. Le format interne de `capsFont` contient `upm` et, par caractère, une paire avance et données de chemin SVG, y vers le bas. Le lecteur réduit les commandes absolues `M L Q C Z` en contours polygonaux à 1 000 unités par cadratin. Une police entière passe par opentype.js. `compose.js::layoutLetter` dispose jusqu’à trois caractères, en ligne ou empilés, puis les centre et les dimensionne. La hauteur de référence vient de H, E ou I avec repli à 700. L’union des recouvrements et le gonflement passent par des pixels et une reconstruction des contours dans `outline.js`.
2. **Cadre.** Dans un carré de 1 000 unités de côté, `frameGeometry` appelle le module de forme sur la boîte réduite de `fMargin`. Il décale le polygone vers l’intérieur selon le nombre de filets, leurs largeurs et `fGap`. Le dernier retrait borne le fond. Une bande peut occuper le premier intervalle. `bandGeometry` répartit les motifs suivant la longueur et la tangente. `cornerGeometry` intersecte les diagonales avec le bord. Sans cadre, la marge délimite encore la zone de croissance.
3. **Fond.** `paintScene` peint l’ombre éventuelle, la bordure et le champ `fField`. Pour les motifs ordinaires, `patterns.js::patternGeometry` génère lignes, polygones et points orientés, découpés au champ. Les motifs qui épousent la forme utilisent un masque privé de la lettre et de sa marge, puis `fill.js` et parfois `relief.js` pour la profondeur et le rendu par pixel. Les filets, bandes et coins sont peints en dernier.
4. **Point d’entrée envisageable pour B.** Fournir des contours fermés avec leurs trous et des métriques avant `layoutLetter`, par une source analogue à `capsFont`. Garder les courbes originales avant l’aplatissement. Il faudrait transmettre la source au worker, gérer la hauteur d’une capitale isolée et distinguer deux gestes d’une même lettre dans la clé du cache. Ajouter une famille via `use` ne suffit pas.

### Croissance des ornements

1. **Délimiter.** `compose.js::buildScene` hache la graine, le texte et un sel éventuel. `util.js` fournit générateur pseudo-aléatoire et bruit. Canvas 2D produit des masques de la lettre, du cadre et des obstacles, dont coins, ombres et halo. La zone libre peut être limitée au voisinage de la lettre ou à ses contreformes. Le mode `counters` utilise une dilatation puis une érosion à partir des distances. Un petit passage ouvert peut donc être refermé. En miroir, les deux moitiés doivent autoriser le motif.
2. **Mesurer.** `field.js::Field` calcule par transformée de distance euclidienne la place disponible jusqu’à l’obstacle le plus proche. La distance est plafonnée et interpolée entre cellules. Le pas de grille dépend de la qualité. Les maxima par blocs de 16 × 16 accélèrent la recherche des grands vides. Chaque élément posé réduit localement les distances.
3. **Amorcer.** Le défaut `oSeeds = gaps` exploite les grands vides. Les autres choix sont coins, base, cadre et lettre. Pour `letter`, `letterTips` rééchantillonne le contour, classe les virages convexes, espace les candidats et cherche un départ libre suivant la normale extérieure. Ces pointes visuelles peuvent différer des extrémités réelles du geste. InkCommons pourrait aussi proposer les attaques et sorties authentiques comme ancrages.
4. **Faire avancer.** Dans `ornament.js::grow`, une file contient les tiges à tenter. `tryStem` affine la largeur, adapte le rayon aux obstacles et augmente la courbure avec l’âge, ou suit une ondulation. Le bruit module la direction. Jusqu’à quinze directions sont sondées par pas avec une marge de demi-largeur plus espacement. L’inscription retardée des points évite une collision immédiate avec la tige elle-même. Une pousse trop courte entraîne un retour arrière.
5. **Ramifier et combler.** Les feuilles rétrécissent pour tenir près de la tige. Fleurs, terminaisons, perles et branches tiennent compte de la place restante. Les branches sont limitées en profondeur. Les plus grands vides restants reçoivent pousses, fleurs, feuilles ou baies jusqu’au seuil de densité, puis des points occupent les petits intervalles. `stemPoly` transforme axe et largeurs en polygone. Les instants de croissance suivent notamment la longueur parcourue par la tige mère.
6. **Distinguer les surfaces.** Le filigrane `lFil` réutilise la croissance sur un champ intérieur à la matière de la lettre. Les contreformes sont les espaces vides. Une texture `tWhere = ground` dispose de son propre champ avant l’ornement, tandis que `gaps` utilise les intervalles restants.

**Limite de reproductibilité.** `ornament.js` interrompt des boucles d’après `performance.now()`. La bibliothèque passe par défaut un budget de 8 000 ms et une qualité de 0,6. Une même graine peut produire moins de branches sur une machine occupée. Pour un port reproductible, fixer la résolution de calcul, l’ordre des essais et une limite en opérations. Une interruption de l’hôte devrait être signalée explicitement.

### Encres et limites du rendu vectoriel

`Painter` code la couverture des encres A, B et C dans les canaux rouge, vert et bleu d’un canevas 2D. Le noir indique le papier et peut effacer une encre déjà posée. `none` omet l’élément. `auto` sélectionne un contraste selon le contexte. `inkA`, `inkB`, `inkC` et `paper` sont les couleurs réelles. Dans `ink.js`, les programmes WebGL2 combinent multiplicativement les contributions, sur papier ou transparence. Ils simulent aussi grain, bavure, rugosité, mouchetures et décalage d’impression. La texture corail emploie une réaction-diffusion de Gray-Scott sur GPU.

Pour un SVG éditable, conserver les rôles d’encre, l’ordre de peinture et les réserves. Une zone papier sur fond transparent demande une découpe ou un masque. Un simple aplat blanc changerait le résultat. Les motifs géométriques peuvent devenir des chemins découpés. Les effets d’impression par pixel exigeraient une approximation explicitée ou une exclusion. La géométrie de certaines bandes et de certains motifs est calculée pendant `paintScene`. Sérialiser seulement le résultat de `buildScene` laisserait donc des éléments de côté.

## Entrelacs

- **Damien Bezborodov, BSD-3-Clause.** Le programme Ruby `knot` transmet un SVG sur la sortie standard. `lib/knot/grid.rb` et `cell.rb` précalculent les points d’une grille rectangulaire. `lib/knot.rb` distingue le ruban, le contour et un masque de croisement. Les segments et arcs conviennent à une bordure régulière. Adapter les cellules aux angles d’un cadre creux et aux courbes demande du travail. C’est la référence la plus directe en 2D. Le programme et son générateur XML Nokogiri restent hors de la pile Rust.
- **Adam Newgas, MIT.** L’extension Blender de BorisTheBrave parcourt un maillage. Dans `celtic-knot.py`, `DirectedLoop` et `visit_strands` suivent chaque brin selon les torsions aux arêtes. Les constructeurs donnent des Bézier, rubans ou tubes. Cette séparation entre topologie et rendu serait utile pour des réseaux irréguliers. Il faudrait traduire les hauteurs de croisement en interruptions ou masques 2D. Aucune sortie SVG directe identifiée. Lecture statique uniquement.

## Réutiliser, porter ou écrire

Orientations pour l’option A, à valider. Un port désigne ici une adaptation future en Rust avec conservation des notices applicables.

| Brique | Choix proposé | Point d’accroche ou limite |
|---|---|---|
| Geste français et reprises | Réutiliser | Cursive, `layout_french_with_marks`, `PenPoint`, `export_inkml`. |
| Lecture d’encre | Réutiliser | Recognition, `inkcommons-inkml` avec profil si nécessaire. Mesurer la dépendance au recognizer avant intégration. |
| Édition dans le navigateur | Réutiliser | Core, `@inkcommons/core/editor`, import et export SVG. Garder la source InkML. |
| Modèle de plume et contours | Écrire | Partir du geste. Comparer aux contours à largeur variable de Core et Cursive. |
| Modèles historiques | Écrire ultérieurement | Vérifier les sources avant tout relevé. Aucun alphabet retenu ici. |
| Profils de police et table ICgs | Réutiliser comme référence | Relire le geste si disponible. Aucune construction de police de texte nécessaire. |
| Cadres, bandes, coins et motifs simples | Porter | `frame.js`, `patterns.js`, modules géométriques de `kinds/`. |
| Champ, croissance, formes et bruit | Porter | `field.js`, `ornament.js`, `shapes.js`, `util.js`. Remplacer les arrêts chronométrés. |
| Zones autorisées et croisements | Écrire | Remplacer Canvas, conserver les courbes et contreformes exactes hors de la grille de placement. |
| Palettes et réserves | Porter | Conserver les rôles A, B, C et papier. Traiter séparément l’éventuelle dorure. |
| Textures géométriques | Porter au cas par cas | Retenir les primitives éditables. Écarter du premier périmètre les effets WebGL2 et remplissages par pixel. |
| Entrelacs | Porter si retenus | Priorité à la grille 2D de Bezborodov. Garder la topologie de Newgas en référence. |
| Composition et écriture SVG | Écrire | Sérialiser les groupes sémantiques en Rust, avec un chemin d’import dans Core. |
| Réglages Initialis | Réutiliser comme référence | Conserver la révision des défauts. La compatibilité d’échange dépend de la [stratégie](decision-strategie.md). |

Aucune dépendance du futur module n’est installée ou sélectionnée ici. Les versions, les licences transitives, la documentation des bibliothèques et la compatibilité `wasm32-unknown-unknown` sans C/C++ resteront à vérifier avant emploi.
