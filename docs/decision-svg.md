# Choix du SVG et de son compagnon

**18 décembre 2026. Décision du mainteneur, option 1.** La [comparaison de phase 2](reports/phase-2.md) reste consultable.

Le dessin est un SVG standard à groupes éditables. Le geste reste dans un InkML distinct de même nom de base. On peut ainsi transmettre le dessin seul ou retoucher ses formes sans modifier la trajectoire. Déplacer un seul fichier peut séparer les deux.

La racine SVG porte l’identifiant du maître dans `data-master` et le SHA-256 des octets exacts de l’InkML dans `data-inkml-sha256`. Aucun point du geste n’est incorporé. Les groupes dérivés du geste indiquent les traces utilisées. Les couches décoratives sont indépendantes.

Pour réassocier un fichier, relever l’identifiant du maître, retrouver les candidats, puis comparer leur empreinte avec celle du SVG. Renommer une copie du compagnon correspondant en gardant la base du nom du SVG. À défaut de correspondance, conserver le dessin et l’encre séparément. Ne pas remplacer l’empreinte sur la seule foi du nom. L’empreinte contrôle l’identité du fichier source. Elle ne garantit ni l’auteur ni l’absence de retouches du dessin.

## Correspondance dans les exports de phase 3

Le nom de base est libre. L’exemple associe [B-azur.svg](../examples/B-azur.svg) et [B-azur.inkml](../examples/B-azur.inkml). Le maître `ductus-v1/lombardes/B/principale` désigne la variante `principale` de la capitale B dans le [document des lombardes](../data/alphabets/lombardes/ductus.json). Le format de cet identifiant se lit dans l’ordre version, alphabet, lettre, variante. Pour une autre source, fournir un identifiant stable avec lettres ASCII, chiffres ou caractères `-_.:/`. Il ne s’agit pas d’une adresse à ouvrir.

Les indices de `data-traces` commencent à zéro. Ils suivent l’ordre des traces en contact avec le papier, y compris dans les groupes de traces, en ignorant les traces `type="penUp"`. Un espace sépare deux indices. Les indices restent valables quand l’InkML ne possède aucun `xml:id`. Dans le B, `0 1 2 3 4 5 6` correspond aux sept traces `t0` à `t6`.

| Groupe SVG | Rapport au geste |
|---|---|
| `fond`, `cadre` | Indépendants, sans attribut de traces. |
| `contreformes` | Même liste que la lettre. Les ouvertures sont déduites de l’union complète. Chaque surface colorée sous la lettre a un identifiant local `vide-N`. Le groupe peut être vide. |
| `lettre` | Toutes les traces indiquées contribuent au calcul du chemin composé. Les traits restent séparés dans l’InkML. Un segment du contour fusionné ne permet pas de retrouver à lui seul un trait précis. |
| `ornements`, `dorure` | Motifs fixes du spécimen, sans attribut de traces. |

Les groupes portent des noms de calque Inkscape. Le rendu utilise des éléments SVG standard. Déplacer ensemble la lettre et ses contreformes pour conserver leur alignement. La lettre reste ajourée si on masque les contreformes.

## Vérifier et réassocier

Depuis la racine du dépôt, ces commandes régénèrent les compagnons possibles puis cherchent le bon fichier en lecture seule.

```sh
cargo run --locked --example lombardes
cargo run --locked --example reassocier -- examples/B-azur.svg target/lombardes/*.inkml
```

Le programme affiche la clé du maître, l’empreinte et les noms des fichiers identiques. Il échoue si aucun candidat ne convient. Dans cet exemple, il retrouve `target/lombardes/B.inkml`. Pour un SVG renommé `chapitre.svg`, placer une copie du candidat vérifié sous le nom `chapitre.inkml`, sans écraser un autre geste. Un contrôle indépendant avec `sha256sum chapitre.inkml` doit retrouver la valeur hexadécimale de `data-inkml-sha256`.

L’encodage attendu est UTF-8. Un espace, un changement de fin de ligne ou une nouvelle sérialisation XML modifie l’empreinte. Si l’éditeur a supprimé les attributs ou si le maître a évolué, revenir à la copie d’origine ou à la révision archivée. Une régénération du SVG doit se faire à part pour préserver les retouches.

## Extension de phase 4

Le [B de graine 42](../examples/B-azur-42.svg) possède les mêmes six calques et le même [geste compagnon](../examples/B-azur-42.inkml). Le groupe `decor` porte la graine dans `data-seed`. Les sous-groupes `rinceaux` et `filigrane` appartiennent à Ornements. Les sous-groupes `semis` et `entrelacs` appartiennent à Dorure. Le moteur utilise les extrémités des traits et la géométrie des contours pour guider le décor. Ces motifs générés ne représentent aucune trace manuscrite supplémentaire. Ils ne portent donc pas de `data-traces`.

Les deux découpes SVG des rinceaux et du filigrane reprennent la géométrie au moment de la composition. Si la lettre change ensuite de place ou de forme, vérifier aussi ces découpes et le semis. Régénérer dans un autre fichier pour conserver les retouches.

## Extension de phase 5

Pour un [ornement seul](../examples/volute.inkml), le SVG utilise `data-master="ornement"`. Pour une [lettrine avec un décor manuscrit](../examples/O-volute.svg), la clé du modèle de lettre reste sur la racine. Le SHA-256 couvre le fichier InkML entier dans les deux cas.

La sélection des traces du décor se fait à l’appel de `Initial::with_hand`. Elle ne change pas le format InkML. Dans le [O de démonstration](../examples/O-volute.inkml), les indices 0 et 1 appartiennent à la lettre. Les indices 2 à 10 figurent dans `data-traces` du sous-groupe `manuscrit` du calque Ornements. Chaque trait visible y a son propre chemin `trait-N`, dans l’ordre du geste. Les indices désignent les traces en contact avec le papier. Un trait sans dépôt reste dans le compagnon et la liste du groupe.

Les attributs `data-radius` et `data-tolerance` du sous-groupe rappellent les réglages dans les unités du geste. Aucun échantillon corrigé ne remplace la capture. Toute modification du décor dans un éditeur SVG reste indépendante de l’original.
