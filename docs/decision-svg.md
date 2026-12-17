# Choix du SVG et de son compagnon

**18 décembre 2026. Décision du mainteneur, option 1.** La [comparaison de phase 2](reports/phase-2.md) reste consultable.

Le dessin est un SVG standard à groupes éditables. Le geste reste dans un InkML distinct de même nom de base. On peut ainsi transmettre le dessin seul ou retoucher ses formes sans modifier la trajectoire. Déplacer un seul fichier peut séparer les deux.

La racine SVG porte l’identifiant du maître dans `data-master` et le SHA-256 des octets exacts de l’InkML dans `data-inkml-sha256`. Aucun point du geste n’est incorporé. Les groupes dérivés du geste indiquent les traces utilisées. Les couches décoratives sont indépendantes.

Pour réassocier un fichier, relever l’identifiant du maître, retrouver les candidats, puis comparer leur empreinte avec celle du SVG. Renommer une copie du compagnon correspondant en gardant la base du nom du SVG. À défaut de correspondance, conserver le dessin et l’encre séparément. Ne pas remplacer l’empreinte sur la seule foi du nom. L’empreinte contrôle l’identité du fichier source. Elle ne garantit ni l’auteur ni l’absence de retouches du dessin.
