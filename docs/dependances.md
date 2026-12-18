# Dépendances

La revue initiale porte sur la phase 1. Les sections suivantes ajoutent les phases 2 à 6.

## Phase 1

Revue du 18 décembre 2026. La sélection porte sur les versions de [Cargo.lock](../Cargo.lock). Les API utilisées ont été vérifiées dans la documentation et les sources de ces versions. Les licences déclarées ont été relevées pour tout le graphe, tests compris.

## Bibliothèques utilisées directement

| Documentation | Rôle et limites observées | Licence |
|---|---|---|
| [Cursive, révision 9bc97a1](https://github.com/InkCommons/inkcommons-cursive/tree/9bc97a189994a275aac14e375d14781eeaebfa84/src) | `layout_french_hand`, `PenPoint`, `export_inkml`. Fonctions françaises seules, sans les fonctions de police. | MIT |
| [kurbo 0.13.2](https://docs.rs/kurbo/0.13.2/kurbo/struct.BezPath.html) | Points, vecteurs, chemin composé, bornes et écriture SVG. Le balayage anisotrope est propre au module. | Apache-2.0 OR MIT |
| [i_overlay 9.3.0](https://docs.rs/i_overlay/9.3.0/i_overlay/core/overlay/struct.Overlay.html) | Union `Subject` et `NonZero`, extraction OGC. [Plage entière](https://docs.rs/i_overlay/9.3.0/i_overlay/core/integer/index.html) contrôlée via [i_float 5.0.0](https://docs.rs/i_float/5.0.0/i_float/int/point/struct.IntPoint.html), réexporté. | MIT OR Apache-2.0 pour i_overlay, MIT pour i_float |
| [roxmltree 0.21.3](https://docs.rs/roxmltree/0.21.3/roxmltree/) | Arbre XML emprunté, espaces de noms et attributs. La documentation signale aussi une adaptation de la structure d’ego-tree sous ISC. | MIT OR Apache-2.0 |
| [wasm-bindgen 0.2.130](https://docs.rs/wasm-bindgen/0.2.130/wasm_bindgen/) | Interface JavaScript sur wasm32. Les [résultats en erreur](https://wasm-bindgen.github.io/wasm-bindgen/reference/types/result.html) lèvent une exception. La génération des liaisons JavaScript utilise la même version de l’outil. | MIT OR Apache-2.0 |
| [resvg 0.51.0](https://docs.rs/resvg/0.51.0/resvg/fn.render.html) et [usvg 0.51.0](https://docs.rs/usvg/0.51.0/usvg/struct.Tree.html) | Seulement pour les tests natifs. Analyse avec options et résolveurs par défaut, puis rendu sans chargement de polices. Les fonctions par défaut de resvg sont désactivées. | Apache-2.0 OR MIT |
| [tiny-skia 0.12.0](https://docs.rs/tiny-skia/0.12.0/tiny_skia/struct.Pixmap.html) | Surface RGBA et lecture ou écriture des PNG, via le réexport de resvg. | BSD-3-Clause |

Le lecteur InkML de Recognition reste une référence. Ici, une projection restreinte sur `roxmltree` garde la précision `f64`, normalise les bornes déclarées de F et évite de lier le moteur de reconnaissance et ses dépendances. Les données non projetées restent accessibles dans la source.

## Inventaire des licences déclarées

Les 62 entrées externes de `cargo metadata --locked --format-version 1` sont regroupées par expression SPDX. Une entrée du verrou peut être réservée aux tests, aux macros ou à une autre configuration. La liste [contrôlée pour WebAssembly](../scripts/wasm-deps.txt) est plus courte. Les liens ci-dessous donnent le manifeste publié de chaque version. Les obligations de notice de chaque composant restent applicables lors d’une éventuelle redistribution.

| Expression | Paquets et versions |
|---|---|
| `(MIT OR Apache-2.0) AND Unicode-3.0` | [unicode-ident 1.0.27](https://docs.rs/crate/unicode-ident/1.0.27/source/Cargo.toml) |
| `0BSD OR MIT OR Apache-2.0` | [adler2 2.0.1](https://docs.rs/crate/adler2/2.0.1/source/Cargo.toml) |
| `Apache-2.0 OR MIT` | [autocfg 1.5.2](https://docs.rs/crate/autocfg/1.5.2/source/Cargo.toml), [fearless_simd 1.3.0](https://docs.rs/crate/fearless_simd/1.3.0/source/Cargo.toml), [filtra 0.1.1](https://docs.rs/crate/filtra/0.1.1/source/Cargo.toml), [filtra_core 0.1.1](https://docs.rs/crate/filtra_core/0.1.1/source/Cargo.toml), [filtra_kernels 0.1.1](https://docs.rs/crate/filtra_kernels/0.1.1/source/Cargo.toml), [filtra_types 0.1.1](https://docs.rs/crate/filtra_types/0.1.1/source/Cargo.toml), [kurbo 0.13.2](https://docs.rs/crate/kurbo/0.13.2/source/Cargo.toml), [resvg 0.51.0](https://docs.rs/crate/resvg/0.51.0/source/Cargo.toml), [simplecss 0.2.2](https://docs.rs/crate/simplecss/0.2.2/source/Cargo.toml), [svgtypes 0.16.2](https://docs.rs/crate/svgtypes/0.16.2/source/Cargo.toml), [usvg 0.51.0](https://docs.rs/crate/usvg/0.51.0/source/Cargo.toml) |
| `BSD-2-Clause` | [arrayref 0.3.9](https://docs.rs/crate/arrayref/0.3.9/source/Cargo.toml) |
| `BSD-3-Clause` | [tiny-skia 0.12.0](https://docs.rs/crate/tiny-skia/0.12.0/source/Cargo.toml), [tiny-skia-path 0.12.0](https://docs.rs/crate/tiny-skia-path/0.12.0/source/Cargo.toml) |
| `MIT` | [float-cmp 0.9.0](https://docs.rs/crate/float-cmp/0.9.0/source/Cargo.toml), [i_float 5.0.0](https://docs.rs/crate/i_float/5.0.0/source/Cargo.toml), [i_key_sort 0.12.0](https://docs.rs/crate/i_key_sort/0.12.0/source/Cargo.toml), [i_shape 5.0.0](https://docs.rs/crate/i_shape/5.0.0/source/Cargo.toml), [i_tree 0.20.0](https://docs.rs/crate/i_tree/0.20.0/source/Cargo.toml), [imagesize 0.15.0](https://docs.rs/crate/imagesize/0.15.0/source/Cargo.toml), [inkcommons-cursive 0.1.0](https://github.com/InkCommons/inkcommons-cursive/blob/9bc97a189994a275aac14e375d14781eeaebfa84/Cargo.toml), [libm 0.2.16](https://docs.rs/crate/libm/0.2.16/source/Cargo.toml), [oxilangtag 0.1.6](https://docs.rs/crate/oxilangtag/0.1.6/source/Cargo.toml), [pico-args 0.5.0](https://docs.rs/crate/pico-args/0.5.0/source/Cargo.toml), [rgb 0.8.53](https://docs.rs/crate/rgb/0.8.53/source/Cargo.toml), [simd-adler32 0.3.10](https://docs.rs/crate/simd-adler32/0.3.10/source/Cargo.toml), [strict-num 0.1.1](https://docs.rs/crate/strict-num/0.1.1/source/Cargo.toml) |
| `MIT OR Apache-2.0` | [arrayvec 0.7.9](https://docs.rs/crate/arrayvec/0.7.9/source/Cargo.toml), [bitflags 2.13.2](https://docs.rs/crate/bitflags/2.13.2/source/Cargo.toml), [bumpalo 3.20.4](https://docs.rs/crate/bumpalo/3.20.4/source/Cargo.toml), [cfg-if 1.0.5](https://docs.rs/crate/cfg-if/1.0.5/source/Cargo.toml), [crc32fast 1.5.6](https://docs.rs/crate/crc32fast/1.5.6/source/Cargo.toml), [data-url 0.3.2](https://docs.rs/crate/data-url/0.3.2/source/Cargo.toml), [euclid 0.22.14](https://docs.rs/crate/euclid/0.22.14/source/Cargo.toml), [fdeflate 0.3.7](https://docs.rs/crate/fdeflate/0.3.7/source/Cargo.toml), [flate2 1.1.11](https://docs.rs/crate/flate2/1.1.11/source/Cargo.toml), [i_overlay 9.3.0](https://docs.rs/crate/i_overlay/9.3.0/source/Cargo.toml), [log 0.4.35](https://docs.rs/crate/log/0.4.35/source/Cargo.toml), [num-traits 0.2.19](https://docs.rs/crate/num-traits/0.2.19/source/Cargo.toml), [png 0.18.1](https://docs.rs/crate/png/0.18.1/source/Cargo.toml), [polycool 0.4.0](https://docs.rs/crate/polycool/0.4.0/source/Cargo.toml), [proc-macro2 1.0.107](https://docs.rs/crate/proc-macro2/1.0.107/source/Cargo.toml), [quote 1.0.47](https://docs.rs/crate/quote/1.0.47/source/Cargo.toml), [roxmltree 0.21.3](https://docs.rs/crate/roxmltree/0.21.3/source/Cargo.toml), [rustversion 1.0.23](https://docs.rs/crate/rustversion/1.0.23/source/Cargo.toml), [serde 1.0.230](https://docs.rs/crate/serde/1.0.230/source/Cargo.toml), [serde_core 1.0.230](https://docs.rs/crate/serde_core/1.0.230/source/Cargo.toml), [serde_derive 1.0.230](https://docs.rs/crate/serde_derive/1.0.230/source/Cargo.toml), [siphasher 1.0.5](https://docs.rs/crate/siphasher/1.0.5/source/Cargo.toml), [smallvec 1.16.6](https://docs.rs/crate/smallvec/1.16.6/source/Cargo.toml), [syn 3.0.10](https://docs.rs/crate/syn/3.0.10/source/Cargo.toml), [wasm-bindgen 0.2.130](https://docs.rs/crate/wasm-bindgen/0.2.130/source/Cargo.toml), [wasm-bindgen-macro 0.2.130](https://docs.rs/crate/wasm-bindgen-macro/0.2.130/source/Cargo.toml), [wasm-bindgen-macro-support 0.2.130](https://docs.rs/crate/wasm-bindgen-macro-support/0.2.130/source/Cargo.toml), [wasm-bindgen-shared 0.2.130](https://docs.rs/crate/wasm-bindgen-shared/0.2.130/source/Cargo.toml) |
| `MIT OR Zlib OR Apache-2.0` | [miniz_oxide 0.8.9](https://docs.rs/crate/miniz_oxide/0.8.9/source/Cargo.toml), [miniz_oxide 0.9.1](https://docs.rs/crate/miniz_oxide/0.9.1/source/Cargo.toml) |
| `Unlicense OR MIT` | [memchr 2.8.4](https://docs.rs/crate/memchr/2.8.4/source/Cargo.toml) |
| `Zlib` | [zlib-rs 0.6.10](https://docs.rs/crate/zlib-rs/0.6.10/source/Cargo.toml) |
| `Zlib OR Apache-2.0 OR MIT` | [bytemuck 1.25.2](https://docs.rs/crate/bytemuck/1.25.2/source/Cargo.toml) |

## Vérification de la cible

`cargo tree --locked --target wasm32-unknown-unknown --edges normal,build` inclut les macros et dépendances de construction. Cette revue n’a identifié aucune dépendance C ou C++. En particulier, `libm` est une implémentation Rust et `wasm-bindgen-shared` utilise le champ Cargo `links` pour identifier son protocole. Son script de construction Rust ne lie aucune bibliothèque native. Le script de contrôle compare les noms et versions à l’inventaire audité. Cette comparaison signale une évolution du graphe, sans remplacer la lecture des nouveaux manifestes et scripts de construction.

## Phase 2, 18 décembre 2026

Le tableau précédent décrit le verrou de phase 1. Le verrou de phase 2 ajoute trois entrées et contient donc 65 paquets externes. Le lecteur du maître utilise [serde 1.0.230](https://docs.rs/serde/1.0.230/serde/) avec dérivation et [serde_json 1.0.157](https://docs.rs/serde_json/1.0.157/serde_json/) pour le décodage. Les [attributs de conteneur](https://serde.rs/container-attrs.html) permettent de refuser les champs inconnus. La [spécification JSON Schema 2020-12](https://json-schema.org/draft/2020-12/json-schema-core) fournit le vocabulaire du schéma.

- Serde, serde_core et serde_derive 1.0.230 figuraient déjà dans le verrou. Ils sont désormais dans le graphe WebAssembly. Tous trois déclarent MIT OR Apache-2.0.
- [serde_json 1.0.157](https://docs.rs/crate/serde_json/1.0.157/source/Cargo.toml) et [itoa 1.0.19](https://docs.rs/crate/itoa/1.0.19/source/Cargo.toml) déclarent MIT OR Apache-2.0. [zmij 1.0.23](https://docs.rs/crate/zmij/1.0.23/source/Cargo.toml) déclare MIT. Ces trois paquets sont écrits en Rust. Le contrôle de la cible inclut les six entrées supplémentaires.

## Phases 1b et 3, 18 décembre 2026

La phase 1b réutilise kurbo et les lecteurs existants. La phase 3 calcule l’empreinte du compagnon avec [sha2](https://docs.rs/sha2/latest/sha2/) 0.11.3, sans fonctionnalités par défaut, et [Digest](https://docs.rs/digest/0.11.3/digest/trait.Digest.html). La documentation embarquée et les manifestes des versions verrouillées ont été consultés. Les huit nouveaux paquets déclarent tous `MIT OR Apache-2.0`. Le verrou contient désormais 73 paquets externes.

| Cible | Paquets ajoutés au verrou | Rôle |
|---|---|---|
| WebAssembly et hôte | sha2 0.11.3, digest 0.11.3, block-buffer 0.12.2, crypto-common 0.2.2, hybrid-array 0.4.16, typenum 1.20.1 | SHA-256 en Rust, interfaces et tampons de taille fixe. Aucun script de construction dans ces six paquets. |
| Selon l’architecture native | cpufeatures 0.3.2, libc 0.2.191 | Détection de capacités matérielles et interfaces système pour certaines plateformes. Absents du graphe `wasm32-unknown-unknown`. |

L’[inventaire vérifié](../scripts/wasm-deps.txt) inclut le module et 37 dépendances pour WebAssembly. Inkscape 1.2.2 a servi à un essai d’édition indépendant. Aucun binaire de cet éditeur n’est distribué ni nécessaire au script de contrôle.

## Phase 6, export PDF, 18 décembre 2026

L’export PDF utilise [pdf-writer 0.16.0](https://docs.rs/pdf-writer/0.16.0/pdf_writer/), `MIT OR Apache-2.0`. Ce paquet écrit les objets PDF sans dépendance native. Il fournit directement l’espace [`Separation`](https://docs.rs/pdf-writer/0.16.0/pdf_writer/writers/struct.Separation.html) nécessaire au ton direct de l’or, les fonctions exponentielles de repli et les listes de propriétés des calques.

[krilla 0.8.2](https://docs.rs/crate/krilla/0.8.2/source/Cargo.toml) a été écarté. Il sait écrire une couleur `Separation`, mais il ajoute une couche de haut niveau au-dessus de pdf-writer, avec le texte, les polices, les images et une vingtaine de dépendances directes, dont flate2, skrifa et subsetter. Ses sources 0.8.2 ne proposent pas de calques optionnels. Le module n’a besoin que de tracés pleins, de découpes, d’une plaque nommée et des calques. pdf-writer donne aussi un contrôle direct des octets, utile pour comparer les PDF de référence.

| Paquet ajouté au graphe WebAssembly | Licence déclarée | Rôle |
|---|---|---|
| [pdf-writer 0.16.0](https://docs.rs/crate/pdf-writer/0.16.0/source/Cargo.toml) | MIT OR Apache-2.0 | Écriture des objets et du flux de contenu. |
| [bitflags 2.13.2](https://docs.rs/crate/bitflags/2.13.2/source/Cargo.toml) | MIT OR Apache-2.0 | Drapeaux typés. Déjà présent pour les tests. |
| [ryu 1.0.23](https://docs.rs/crate/ryu/1.0.23/source/Cargo.toml) | Apache-2.0 OR BSL-1.0 | Écriture des nombres. Les deux licences permettent l’usage commercial. |
| itoa 1.0.19, memchr 2.8.4 | MIT OR Apache-2.0, Unlicense OR MIT | Déjà présents dans le graphe WebAssembly. |

Aucun de ces paquets ne contient de script de construction ni de code C. La fonctionnalité `positions` de roxmltree, déjà présente, est activée pour indiquer la ligne fautive d’un SVG refusé.

## Phase 6, police COLRv1, 18 décembre 2026

La police est écrite avec [write-fonts 0.56.0](https://docs.rs/write-fonts/0.56.0/write_fonts/) du projet fontations, `MIT OR Apache-2.0`. Ce paquet fournit les tables [COLR](https://docs.rs/write-fonts/0.56.0/write_fonts/tables/colr/index.html) version 1, CPAL, `glyf` et les tables d’en-tête, et calcule les sommes de contrôle. Il utilise déjà kurbo 0.13, comme le module. [read-fonts 0.47.0](https://docs.rs/read-fonts/0.47.0/read_fonts/) arrive avec lui. Les tests l’utilisent aussi directement pour relire les polices produites. read-fonts seul ne sait pas écrire de police. Les découpes et les règles de remplissage sont résolues avec i_overlay, déjà présent.

Tous les paquets ajoutés sont écrits en Rust, sans script de construction. Quatre d’entre eux sont des macros de compilation.

| Paquet ajouté au graphe WebAssembly | Licence déclarée |
|---|---|
| [write-fonts 0.56.0](https://docs.rs/crate/write-fonts/0.56.0/source/Cargo.toml), [read-fonts 0.47.0](https://docs.rs/crate/read-fonts/0.47.0/source/Cargo.toml), [font-types 0.12.7](https://docs.rs/crate/font-types/0.12.7/source/Cargo.toml) | MIT OR Apache-2.0 |
| [indexmap 2.15.0](https://docs.rs/crate/indexmap/2.15.0/source/Cargo.toml), [equivalent 1.0.3](https://docs.rs/crate/equivalent/1.0.3/source/Cargo.toml), [hashbrown 0.17.2](https://docs.rs/crate/hashbrown/0.17.2/source/Cargo.toml), [log 0.4.35](https://docs.rs/crate/log/0.4.35/source/Cargo.toml), [once_cell 1.21.4](https://docs.rs/crate/once_cell/1.21.4/source/Cargo.toml), [stable_deref_trait 1.2.1](https://docs.rs/crate/stable_deref_trait/1.2.1/source/Cargo.toml) | MIT OR Apache-2.0 |
| [bytemuck 1.25.2](https://docs.rs/crate/bytemuck/1.25.2/source/Cargo.toml), [bytemuck_derive 1.12.1](https://docs.rs/crate/bytemuck_derive/1.12.1/source/Cargo.toml) (macro) | Zlib OR Apache-2.0 OR MIT |
| [foldhash 0.2.0](https://docs.rs/crate/foldhash/0.2.0/source/Cargo.toml) | Zlib |
| [yoke 0.8.4](https://docs.rs/crate/yoke/0.8.4/source/Cargo.toml), [yoke-derive 0.8.4](https://docs.rs/crate/yoke-derive/0.8.4/source/Cargo.toml) (macro), [zerofrom 0.1.8](https://docs.rs/crate/zerofrom/0.1.8/source/Cargo.toml), [zerofrom-derive 0.1.8](https://docs.rs/crate/zerofrom-derive/0.1.8/source/Cargo.toml) (macro) | Unicode-3.0 |
| [synstructure 0.14.0](https://docs.rs/crate/synstructure/0.14.0/source/Cargo.toml) (macro) | MIT |

Les licences Zlib et [Unicode-3.0](https://spdx.org/licenses/Unicode-3.0.html) sont permissives et autorisent l’usage commercial, avec conservation de la notice lors d’une redistribution du code source. La police produite ne contient aucun code de ces paquets. Elle est sous SIL OFL 1.1, alors que le code du module reste sous MIT. Voir la [répartition des licences](licence-proposee.md#polices-produites).

Les autres choix ne conviennent pas pour écrire le fichier depuis la bibliothèque. `ttf-parser` et `skrifa` servent à lire. `fonttools` est écrit en Python.
