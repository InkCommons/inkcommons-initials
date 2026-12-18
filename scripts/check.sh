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

# Une nouvelle dépendance ou version demande une revue avant ajout à la liste.
# On inclut les scripts de construction et les macros, en excluant les tests.
tree=$(cargo tree --locked --target "$target" --edges normal,build --prefix none)
printf '%s\n' "$tree" | awk '$2 ~ /^v[0-9]/ {print $1, $2}' | sort -u |
    diff -u scripts/wasm-deps.txt -
cargo build --locked --lib --target "$target" --release
