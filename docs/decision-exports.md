# Quel dessin exporter en PDF et en police couleur ?

**18 décembre 2026. Décision du mainteneur, option 1. Le SVG fourni fait foi pour le dessin.** La comparaison ci-dessous reste consultable. Le [choix du SVG et de son compagnon](decision-svg.md) reste acquis. Le geste original reste dans l’InkML. La question porte sur les retouches du dessin après sa génération.

![Deux O identiques sauf la volute centrale, dorée à gauche et verte à droite](volutes.png)

À gauche, le [O généré par le moteur](../examples/O-volute.svg). À droite, une copie dont seule la couleur de la volute a changé. Les deux fichiers retrouvent le [même compagnon](../examples/O-volute.inkml) avec le même SHA-256. Cette vérification identifie le geste. Elle ne permet pas de choisir le dessin à livrer.

## Option 1. Exporter le SVG fourni

Le PDF et chaque glyphe COLRv1 reprennent le dessin du fichier choisi. Dans l’exemple, fournir la copie de droite donne la volute verte. Pour retrouver le dessin de gauche, il suffit de fournir le SVG initial.

- **Intérêt.** On peut retoucher les formes dans Inkscape et conserver ces corrections dans les deux exports. Un lot de 26 SVG permet de corriger une seule capitale.
- **Coût et risque.** Il faut définir les éléments SVG acceptés et tester les transformations, les couleurs héritées, les évidements et les découpes. Si une retouche sort du périmètre pris en charge, signaler le fichier et la propriété en cause. Une régénération automatique ferait perdre la retouche.

## Option 2. Exporter la composition Rust

Le moteur construit une représentation commune des formes et des encres, puis produit le SVG, le PDF et les glyphes à partir de cette composition. Dans l’exemple, une nouvelle génération avec les réglages initiaux donne la volute dorée de gauche. Pour obtenir le vert, il faut aussi modifier les réglages du décor dans le moteur.

- **Intérêt.** Les trois sorties partagent les mêmes paramètres et les mêmes rôles d’encre. La production en série ne dépend pas des particularités d’un éditeur SVG.
- **Coût et risque.** Il faut reprendre la [composition](../src/initial.rs) et les [ornements](../src/ornament/mod.rs) qui écrivent aujourd’hui une partie des formes directement en SVG. Une retouche manuelle du seul SVG reste limitée à ce fichier.

## Un contrôle commun aux deux options

La [volute](../examples/O-volute.svg) est dorée dans le calque Ornements. Dans le [B à entrelacs](../examples/B-azur-42.svg), le calque Dorure contient aussi un brin ivoire et des détails vermillon. Traiter tout le calque comme un ton direct donnerait une plaque incorrecte. Il faudra distinguer les formes à dorer de leur couleur d’aperçu et contrôler séparément ces deux spécimens.

## Recommandation et décision

Recommandation soumise avant la décision : **l’option 1** pour conserver les retouches dans la chaîne d’édition. Commencer par le sous-ensemble SVG produit par le module. Vérifier que les deux dessins ci-dessus restent distincts après export et que les octets du compagnon restent intacts.

- [x] **Option 1**. Le SVG fourni fait foi pour le dessin.
- [ ] **Option 2**. La composition Rust fait foi pour le dessin.

Le 18 décembre 2026, le mainteneur a retenu l’option 1. Les exports de phase 6 lisent le SVG fourni. Le moteur ne recompose pas le dessin. Le [rapport de phase 6](reports/phase-6.md) décrit le sous-ensemble SVG accepté et le traitement de la dorure.

## Reproduire le contrôle local

Les deux appels suivants ont retrouvé le même compagnon. La copie de travail reste sous `target/`.

```sh
mkdir -p target/decision-exports
sed '/id="manuscrit"/s/#edbd57/#57b79e/' examples/O-volute.svg > target/decision-exports/O-volute.svg
for svg in examples/O-volute.svg target/decision-exports/O-volute.svg
do
    cargo run --locked --offline --example reassocier -- "$svg" examples/O-volute.inkml
done
```
