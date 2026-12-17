# Rapport de phase 0

17 décembre 2026. **Arrêt à la décision de stratégie.**

## Travail effectué

- Vérification des licences, des révisions et des exclusions dans le [registre des sources](../sources.md). Lecture des dépôts voisins et des trois clones sous `/tmp/initials-upstream/`, sans intervention sur les sources amont.
- [État des lieux](../etat-des-lieux.md) du trajet entre Cursive, InkML et Core, du générateur de polices et des API de Recognition. Étude de la croissance, des masques, des encres, des réglages et des interfaces d’Initialis. Évaluation des deux générateurs d’entrelacs.
- [Comparaison des options A et B](../decision-strategie.md) et [proposition MIT](../licence-proposee.md). La recommandation A privilégie la maîtrise du geste et du SVG.

## Vérifications et limites

Les cinq tests existants de `tests/inkml.rs` de Cursive à `9bc97a1` ont réussi dans une extraction temporaire de la révision. La commande suivante a été exécutée dans cette copie, hors du dépôt voisin.

```sh
cargo test --offline --locked --no-default-features --test inkml -j 1
```

Ces tests couvrent les dix mains, les canaux, les identifiants, les plages de caractères, les marques différées, les traces ponctuelles, les erreurs et les tampons d’export. L’arbre Git `src/font` est identique aux trois révisions comparées (`556491e5`). L’intégration Core et Initialis a été étudiée par lecture des sources. Aucun essai de rendu, de compilation du futur module ou d’aller-retour dans Inkscape n’a été réalisé.

## Décisions et points bloquants

La phase est exclusivement documentaire. La trajectoire et la voie de composition sont identifiées. La validation humaine de la stratégie reste nécessaire pour remplir le dernier critère. La licence du module et son titulaire sont à confirmer. Aucune structure de SVG ni aucun format maître de ductus n’est adopté.

Les licences du code envisagé sont explicites. La reprise de l’interface du site sans licence générale établie et celle des quatre faces décoratives aux droits insuffisamment établis sont bloquées. Elles ne sont nécessaires à aucune des deux options. Aucune source historique n’est engagée.

Aucun développement de phase 1, changement amont, contact ou publication. Attendre la décision du mainteneur.
