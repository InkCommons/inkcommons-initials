#!/usr/bin/env bash
# Générer l’atelier autonome, utilisable hors ligne depuis le système de fichiers.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
out=target/atelier
mkdir -p "$out"
cargo build --locked --lib --target wasm32-unknown-unknown --release
wasm-bindgen --target no-modules --out-dir "$out" --out-name moteur \
    target/wasm32-unknown-unknown/release/inkcommons_initials.wasm
{
    cat demo/atelier/page.html
    echo '<script>'
    cat "$out/moteur.js"
    echo
    printf 'const binaire = "'
    base64 -w 0 "$out/moteur_bg.wasm"
    printf '";\nconst exemple = "'
    base64 -w 0 examples/volute.inkml
    printf '";\n'
    cat demo/atelier/atelier.js
    echo '</script><!--'
    cat LICENSE LICENSES/Initialis-MIT.txt
    echo '--></body></html>'
} >"$out/index.html"
echo "Ouvrir $out/index.html"
