#!/usr/bin/env bash
# Contrôles locaux. Les tests de rendu s’exécutent uniquement sur l’hôte.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export LC_ALL=C
target=wasm32-unknown-unknown

cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --lib --target "$target" -- -D warnings
cargo test --locked

# Régénérer les exports en dehors des sources et contrôler la démonstration.
cargo run --locked --example effets_1b
cmp target/effets-1b/effets-1b.svg demo/effets-1b.svg
cmp target/effets-1b/effets-1b.png demo/effets-1b.png
cargo run --locked --example lombardes
cmp target/lombardes/encre.js demo/encre.js
cmp target/lombardes/lombardes.png demo/lombardes.png
cargo run --locked --example lettrine
for extension in svg inkml png; do
    cmp "target/lettrines/B-azur.$extension" "examples/B-azur.$extension"
done
cargo run --locked --example reassocier -- examples/B-azur.svg target/lombardes/*.inkml
cargo run --locked --example lettrine -- B azur 42
for extension in svg inkml png; do
    cmp "target/lettrines/B-azur-42.$extension" "examples/B-azur-42.$extension"
done
cmp examples/B-azur.inkml examples/B-azur-42.inkml
cargo run --locked --example main_levee
for extension in svg inkml png; do
    cmp "target/main-levee/O-volute.$extension" "examples/O-volute.$extension"
done
cmp target/main-levee/volute.inkml examples/volute.inkml
cmp target/main-levee/volute.png examples/volute.png
cmp target/main-levee/brut.png examples/volute-brute.png
cargo run --locked --example exporter
for name in O-volute B-azur-42; do
    cmp "target/exports/$name.pdf" "examples/$name.pdf"
done
# Deux dessins distincts, un seul compagnon inchangé.
if cmp -s target/exports/O-volute.pdf target/exports/O-volute-vert.pdf; then
    echo "La retouche de la volute a disparu du PDF" >&2
    exit 1
fi
for svg in examples/O-volute.svg target/exports/O-volute-vert.svg; do
    cargo run --locked --example reassocier -- "$svg" examples/O-volute.inkml
done
cargo run --locked --example police
for font in Rubricelle RubricelleMono; do
    cmp "target/police/$font.ttf" "integrations/polices/$font.ttf"
done
cargo run --locked --example odt
cmp target/integrations/odt/lettrines.odt integrations/odt/lettrines.odt

# Une nouvelle dépendance ou version demande une revue avant ajout à la liste.
# On inclut les scripts de construction et les macros, en excluant les tests.
tree=$(cargo tree --locked --target "$target" --edges normal,build --prefix none)
printf '%s\n' "$tree" | awk '$2 ~ /^v[0-9]/ {print $1, $2}' | sort -u |
    diff -u scripts/wasm-deps.txt -
cargo build --locked --lib --target "$target" --release
