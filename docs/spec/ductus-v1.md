# Ductus v1

Spécification ouverte du 18 décembre 2026, [licence MIT](../../LICENSE). Le [schéma JSON Schema 2020-12](ductus-v1.schema.json) décrit la structure. Les règles sémantiques et l’algorithme ci-dessous complètent la validation. Le format n’impose aucune bibliothèque.

## Document maître

Un document JSON UTF-8 par alphabet, sans clé dupliquée ou inconnue. Écrire les entiers en base dix, sans fraction ni exposant. Un lecteur v1 refuse toute autre version. Toute modification du sens des champs ou de l’échantillonnage impose une nouvelle version. Exemple structurel minimal avec un trait descendant et deux reprises.

```json
{
  "version": 1,
  "alphabet": "exemple",
  "variants": [{
    "letter": "I", "variant": "simple", "source": "exemple",
    "strokes": [
      {"liftMs": 0, "start": [80,28,40], "segments": [[80,50,80,100,80,128,80]]},
      {"liftMs": 128, "start": [55,28,10], "segments": [[105,28,10]]},
      {"liftMs": 128, "start": [55,128,10], "segments": [[105,128,10]]}
    ]
  }]
}
```

- `alphabet`, `variant` et `source` sont des identifiants ASCII de 1 à 48 caractères. Première lettre minuscule, puis minuscules, chiffres ou traits d’union. Pour les données publiables, `source` renvoie à une rubrique du [registre](../sources.md).
- `variants` contient de 1 à 256 modèles dans l’ordre de présentation. Le couple `(letter, variant)` est unique. La v1 couvre les capitales latines A à Z. Une variante est jouée séparément.
- `strokes` ordonne de 1 à 32 traits. Chaque objet commence un trait avec un nouveau point de départ. `liftMs` est le temps depuis la fin du précédent, nul pour le premier, de 1 à 2 000 ms ensuite. Même à position identique, la reprise reste distincte. Un retour sans lever appartient au même trait.
- `start` est un triplet `[x,y,p]`. L’origine est en haut à gauche, x à droite, y vers le bas. La case de référence mesure 160 × 160 unités, la hauteur nominale de capitale 100 unités, du sommet y = 28 à la ligne y = 128. Des dépassements sont permis. Toutes les coordonnées sont entières de −256 à 256 et les pressions entières de 0 à 100.
- `segments` contient de 0 à 64 segments absolus orientés. Un triplet `[x,y,p]` trace une droite. Un septuplet `[x1,y1,x2,y2,x,y,p]` trace une Bézier cubique avec deux contrôles dans cet ordre. Chaque départ est la fin précédente. Un tableau vide donne un point posé. La fermeture exige un retour explicite au départ.
- La pression est une consigne de restitution. La forme du bec, son angle et sa largeur sont des paramètres de rendu indépendants du maître.

## Échantillonnage normatif

1. Commencer à t = 0 ms. Ajouter `liftMs` avant chaque départ. Émettre celui-ci une seule fois avec `pen_down = 0`. L’indice de lettre vaut zéro pour tout le modèle isolé.
2. Pour chaque segment, sommer les distances de Chebyshev `max(|Δx|, |Δy|)` entre points successifs du polygone de contrôle, départ et arrivée compris. Avec cette somme L, prendre `n = max(1, plafond(L / 3))`.
3. Émettre les indices i de 1 à n, avec u = i/n. Utiliser l’interpolation linéaire sur la droite. Pour la cubique, pondérer le départ, les deux contrôles et la fin par `(1-u)³`, `3(1-u)²u`, `3(1-u)u²` et `u³`. Interpoler p linéairement en u entre les deux pressions d’extrémité.
4. Évaluer les fractions en arithmétique entière. Arrondir les coordonnées au millième et la pression divisée par 100 au dix-millième, au plus proche et les demi-unités à l’opposé de zéro. Ne jamais réinjecter un arrondi dans le calcul suivant. Avancer de 16 ms par point émis dans le segment et fixer `pen_down = 1`. Aucun tirage aléatoire ni horloge système.
5. Le profil de lecture limite chaque variante à 20 000 points, départs compris. Rejeter le modèle en cas de dépassement. L’unicité, le budget de points et la graphie des entiers sont contrôlés au-delà du schéma.

## Échange et conservation

L’échantillonnage livre ensemble les points et un InkML UTF-8 du [profil InkCommons v1](https://github.com/InkCommons/inkcommons-recognition/blob/055cb176fbb5aa31a1c7b0530d626eca9de1005e/docs/spec/inkml-profile.md). Chaque trait produit une trace dans l’ordre, identifiée par `t0`, `t1`, etc. Les canaux sont X, Y, T en millisecondes absolues depuis le début et F normalisée. Un départ ouvre une trace et ne relie jamais deux traits. `truth` porte la lettre, `hand` vaut `alphabet/variante`, `language` vaut `und` et la graine conventionnelle vaut 0. Le fichier maître conserve les contrôles et les références historiques.

Le répertoire de l’alphabet contient `ductus.json`. Les éventuelles captures brutes vont dans `captures/` à côté du maître. Elles restent intactes, avec provenance, conditions d’usage et correspondance de variante consignées. Les exports calculés vont dans un répertoire séparé. La régénération ne touche jamais les captures.
