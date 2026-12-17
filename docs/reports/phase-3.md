# Phase 3. Lettrine éditable et geste compagnon

**18 décembre 2026. Phase 3 terminée.** Le mainteneur a retenu [l’option 1](../decision-svg.md). Le [B azur en SVG](../../examples/B-azur.svg) et son [compagnon InkML](../../examples/B-azur.inkml) constituent le spécimen de référence.

[![B azur](../../examples/B-azur.png)](../../examples/B-azur.svg)

## Réalisation

L’[objet Rust Initial](../../src/initial.rs) reçoit un identifiant de maître, le texte InkML, une plume et ses réglages. Il conserve le texte exact et calcule les contours une seule fois. La palette peut ensuite changer sans recalculer la lettre. Les quatre variantes sont vermillon, azur, vert-de-gris et or. La [phase 1b](phase-1b.md) permet d’activer séparément les effets de plume. Le spécimen utilise la plume pointue de la planche de phase 2, sans effet supplémentaire.

Les six calques se nomment Fond, Cadre, Contreformes, Lettre, Ornements et Dorure. Le chemin de la lettre garde ses ouvertures. Chaque contreforme reçoit un chemin coloré indépendant sous la lettre. L’ensemble est centré dans un carré de 256 unités. Le cadre et ses motifs sont fixes. La dorure est un aplat vectoriel.

Le SVG conserve la clé du modèle et l’empreinte des octets du compagnon. Les groupes Lettre et Contreformes référencent les traces dans l’ordre du geste. L’[outil de réassociation](../../examples/reassocier.rs) recherche les candidats identiques sans modifier les fichiers. La [procédure](../decision-svg.md) explique aussi le contrôle manuel et les limites en cas de perte des attributs.

## Contrôles effectués

- `CARGO_NET_OFFLINE=true ./scripts/check.sh` passe avec le cache local. **29 tests réussis**. Seul l’outil explicite de renouvellement des références de plume reste ignoré. Le script contrôle le format, Clippy, les références de rendu, le graphe audité et la compilation optimisée WebAssembly sans dépendance C ou C++.
- Les [tests de composition](../../tests/lettrine.rs) couvrent les 26 associations, les quatre palettes, le masquage de chacun des six calques sur le B, les deux contreformes, les traces sans identifiants, les levés et le lissage. Une modification du compagnon ou de la clé fait échouer la vérification. La CI régénère et compare le SVG, le PNG et l’InkML du B.
- Essai complémentaire dans Inkscape 1.2.2 en ligne de commande. Sur une copie, déplacer la lettre de 1 px, enregistrer puis rouvrir décale son abscisse de 106,103 à 107,103 px. Les cinq autres calques restent en place. Les correspondances, l’empreinte et la clé sont conservées. La recherche parmi les 26 InkML retrouve B.inkml.
- Essai avec wasm-bindgen et Node.js. Le SVG natif du B et sa version WebAssembly sont identiques octet par octet. La vérification accepte le SVG retouché avec son compagnon et refuse une encre modifiée. Les effets et leur réinitialisation fonctionnent aussi sur le SVG composite.

## Limites et arrêt

Les retouches SVG ne sont pas reportées sur le maître. L’empreinte identifie le fichier d’encre et ne détecte pas une modification du dessin. Les paramètres physiques restent à calibrer sur des captures réelles. Aucun blocage de licence relevé lors de la [revue](../dependances.md).

Les ornements procéduraux restent en attente. Aucun travail de phase 4 engagé.
