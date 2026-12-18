# Exemples d’intégration

Trois exemples utilisent les exports de phase 6. Chacun a un rendu de référence versionné. Depuis la racine du dépôt, la commande suivante compile les trois exemples puis compare les rendus.

```sh
./scripts/integrations.sh
```

Le script cherche d’abord les outils installés. Sinon, il les prend dans nixpkgs avec `nix shell`. Pour une seule étape, passer `latex`, `html`, `odt` ou `verifier`. Les résultats sont écrits dans `target/integrations/`. Les étapes de rendu n’ont pas besoin de Cargo. L’étape `verifier` lance `cargo run --example comparer`, qui tolère 2 % de pixels différents d’une version d’outil à l’autre.

## LaTeX avec le paquet lettrine

[lettrines.tex](latex/lettrines.tex) insère les PDF [B-azur-42.pdf](../examples/B-azur-42.pdf) et [O-volute.pdf](../examples/O-volute.pdf) avec l’option `image=true` du paquet `lettrine`. Les images occupent trois lignes.

```sh
cd integrations/latex
pdflatex lettrines.tex
```

Sans TeX Live, la variante `scheme-medium` de nixpkgs ne suffit pas, car elle ne contient pas `lettrine`. Le script ajoute ce paquet.

```sh
nix shell --impure --expr '(builtins.getFlake "nixpkgs").legacyPackages.${builtins.currentSystem}.texlive.withPackages (ps: [ ps.scheme-medium ps.lettrine ])' -c pdflatex lettrines.tex
```

pdfTeX conserve la plaque Or. Le script le vérifie avec le périphérique `tiffsep` de Ghostscript, qui écrit une plaque par encre.

La capitale n’existe que dans l’image. Le texte extrait commence donc par « ien avant ». Pour un document accessible, préférer une solution qui garde la lettre en texte.

## Page HTML

Ouvrir [index.html](html/index.html) directement dans un navigateur. La page fonctionne hors ligne. Elle charge les polices de [polices/](polices/) avec ces règles.

```css
@font-face {
  font-family: "Rubricelle";
  src: url("../polices/Rubricelle.ttf") format("truetype") tech(color-COLRv1),
       url("../polices/RubricelleMono.ttf") format("truetype");
}
p.lettrine::first-letter {
  font-family: "Rubricelle";
  float: left;
  font-size: 4.5em;
  line-height: 1;
  margin: 0.06em 0.12em 0 0;
}
```

Une taille de 4,5 fois le corps couvre trois lignes avec un interlignage de 1,5. La lettre reste dans le texte. Un navigateur sans COLRv1 ignore la première source et charge la police de contours. La page montre aussi ce repli, forcé pour comparaison. Le rendu de référence vient de Chromium 159 en mode sans interface.

```sh
chromium --headless --screenshot=rendu.png --window-size=900,1000 integrations/html/index.html
```

## Document LibreOffice

[lettrines.odt](odt/lettrines.odt) intègre les deux polices et le SVG du O. Il contient trois paragraphes.

1. Une lettrine native de Writer sur trois lignes, avec la police Rubricelle.
2. Le SVG du O à volute, inséré comme image ancrée au paragraphe, avec habillage à droite.
3. Une lettrine native avec la police Rubricelle Mono.

```sh
soffice --headless --convert-to pdf integrations/odt/lettrines.odt
```

Sans LibreOffice, préfixer la commande par `nix shell nixpkgs#libreoffice -c`. Le document est produit par `cargo run --example odt` dans `target/integrations/odt/`. Le script de contrôle vérifie que ce fichier reste identique à la version versionnée.

LibreOffice 26.8 utilise la police intégrée, mais son export PDF dessine les contours monochromes de repli. La couleur passe par l’image SVG. Le rendu de référence a été produit par cette version.
