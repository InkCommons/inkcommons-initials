# Sous-ensemble SVG accepté par les exports

**18 décembre 2026, phase 6.** Le [SVG fourni fait foi](../decision-exports.md) pour le PDF et la police couleur. Le lecteur [`scene`](../../src/scene.rs) accepte exactement ce que le module écrit. Une retouche dans ce périmètre est exportée telle quelle. Une retouche hors périmètre arrête l’export avec un message.

## Message d’erreur

Le message donne le fichier, la ligne, l’élément, la propriété en cause, le début de sa valeur et la raison.

```text
examples/O-volute.svg : ligne 4, <rect>, propriété stroke = "red" : propriété hors du sous-ensemble
```

Corriger le fichier dans l’éditeur, ou revenir à la version produite par le module. Le contenu n’est jamais réécrit ni ignoré en silence.

## Éléments et attributs

| Élément | Place | Attributs acceptés |
|---|---|---|
| `svg` | Racine, espace de noms SVG | `width` et `height`, nombres positifs sans unité. `viewBox`, quatre nombres. `data-master`, `data-inkml-sha256`. Déclarations d’espaces de noms SVG et Inkscape. |
| `title` | Premier enfant de la racine | Aucun. Texte seul. |
| `g` de calque | Enfant de la racine | `id`, `inkscape:groupmode="layer"`, `inkscape:label`, `fill`, `transform`, `clip-path`, attributs `data-*`. |
| `g` | Dans un calque | `id`, `fill`, `transform`, `clip-path`, attributs `data-*`. Pas de sous-calque. |
| `path` | Dans un calque, ou sous la racine pour un dessin simple | `id`, `d`, `fill`, `fill-rule`, `transform`, attributs `data-*`. |
| `rect` | Dans un calque | `id`, `x`, `y`, `width`, `height`, `fill`, attributs `data-*`. |
| `circle` | Dans un calque | `id`, `cx`, `cy`, `r`, `fill`, attributs `data-*`. |
| `defs` | Dans un calque | Aucun. Contient seulement des `clipPath`. |
| `clipPath` | Dans `defs` | `id`. Contient un seul `path` avec `d` et `clip-rule`. |

Les commentaires et les espaces entre éléments sont ignorés. Un dessin simple, comme celui de `Drawing::svg`, contient seulement des chemins sous la racine. Il forme un calque unique nommé « Dessin ».

## Valeurs

- `fill` : couleur `#rrggbb`. Elle s’hérite du groupe parent. Sans valeur, le noir s’applique, comme en SVG.
- `fill-rule` et `clip-rule` : `nonzero` ou `evenodd`.
- `transform` : suite de `translate`, `scale` et `rotate`, séparés par des espaces ou des virgules. Les angles multiples de 90° restent exacts.
- `clip-path` : `url(#id)` vers un `clipPath` du même fichier. La découpe se place dans le repère de l’élément qui la référence. Les découpes de groupes imbriqués se cumulent.
- `d` : données de chemin SVG complètes, arcs compris.

## Refus courants

- Attributs de présentation absents du module : `style`, `class`, `stroke`, `opacity`, `fill-opacity`, `display`.
- Attributs d’éditeur autres que le mode et le nom de calque : `sodipodi:*`, `inkscape:transform-center-x`.
- Éléments `text`, `use`, `image`, `linearGradient`, `mask`, `filter`.
- Couleurs nommées, `rgb()`, `#rgb`, transformations `matrix` et `skewX`.

Inkscape écrit souvent une couleur retouchée dans l’attribut `style`. Il faut alors la reporter dans `fill`, par exemple avec l’éditeur XML d’Inkscape. L’ouverture de ce périmètre à `style` reste une [décision ouverte](../reports/phase-6.md#décisions-ouvertes).

## Dorure

Une forme est imprimée sur la plaque **Or** si sa couleur de remplissage effective vaut exactement `#edbd57`, la couleur d’aperçu de l’or dans les quatre palettes. Le calque ne compte pas.

- Dans le [B à entrelacs](../../examples/B-azur-42.svg), le calque Dorure contient aussi un brin ivoire et des pastilles vermillon. Ces formes restent en couleur ordinaire. Elles masquent l’or qu’elles recouvrent.
- Dans le [O à volute](../../examples/O-volute.svg), la volute dorée appartient au calque Ornements. Elle est imprimée sur la plaque Or.
- Une forme dont la couleur passe à `#57b79e` quitte la plaque. Une forme recolorée en `#edbd57` la rejoint.

La plaque est un espace `Separation` nommé `Or`. Son repli pour l’écran et les imprimantes sans plaque est `#edbd57` en RVB. Les autres couleurs restent en `DeviceRGB`. Dans la police, l’or est une couleur de palette ordinaire.

## Correspondance des sorties

| SVG | PDF | Police COLRv1 |
|---|---|---|
| Calque et son `inkscape:label` | Calque optionnel du même nom, dans le même ordre | Aucun calque. Les formes gardent l’ordre de peinture. |
| `fill` | `DeviceRGB`, ou plaque Or | Entrée de la palette CPAL |
| `fill-rule`, `clip-path` | Remplissage et découpe natifs, courbes conservées | Régions calculées par i_overlay, courbes aplaties à 0,5 unité de police |
| `data-master`, `data-inkml-sha256` | Recopiés dans les informations du document | Absents |
| `title` | Titre du document | Absent |

Le PDF mesure 0,75 point par pixel CSS de `width` et `height`. Une lettrine de 512 pixels donne une page de 384 points.
