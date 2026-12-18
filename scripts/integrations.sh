#!/usr/bin/env bash
# Exemples d’intégration LaTeX, HTML et LibreOffice, avec rendus de contrôle.
# Usage : scripts/integrations.sh [latex] [html] [odt] [verifier]
# Sans argument, toutes les étapes. Les étapes de rendu n’utilisent que les
# fichiers versionnés et les outils externes. Un outil absent est pris dans
# nixpkgs avec « nix shell » quand Nix est installé. L’étape « verifier »
# utilise Cargo pour comparer les rendus aux références.
set -euo pipefail
cd "$(dirname "$0")/.."
export LC_ALL=C.UTF-8 SOURCE_DATE_EPOCH=1797552000
out=target/integrations
mkdir -p "$out/latex" "$out/html" "$out/odt"

# outil paquet-nix argument…
run() {
    local tool=$1 package=$2
    shift 2
    if command -v "$tool" >/dev/null; then
        "$tool" "$@"
    elif command -v nix >/dev/null; then
        local nix=(nix --extra-experimental-features 'nix-command flakes' shell)
        if [ "$package" = tex ]; then
            # TeX Live medium ne contient pas le paquet lettrine.
            "${nix[@]}" --impure --expr '(builtins.getFlake "nixpkgs").legacyPackages.${builtins.currentSystem}.texlive.withPackages (ps: [ ps.scheme-medium ps.lettrine ])' \
                -c "$tool" "$@"
        else
            "${nix[@]}" "nixpkgs#$package" -c "$tool" "$@"
        fi
    else
        echo "$tool introuvable, et Nix absent pour le fournir" >&2
        return 1
    fi
}

latex() {
    (cd integrations/latex &&
        run pdflatex tex -interaction=nonstopmode -halt-on-error \
            -output-directory=../../$out/latex lettrines.tex >/dev/null)
    local pdf=$out/latex/lettrines.pdf
    run pdftotext poppler-utils "$pdf" - | grep -q 'rnements du O'
    run pdftoppm poppler-utils -r 100 -singlefile -png "$pdf" "$out/latex/rendu"
    # Le ton direct doit survivre à l’inclusion par pdfTeX.
    rm -f "$out"/latex/plaques*
    run gs ghostscript -q -dNOPAUSE -dBATCH -sDEVICE=tiffsep -r50 \
        -sOutputFile="$out/latex/plaques.tif" "$pdf"
    test -s "$out/latex/plaques(Or).tif"
    echo "LaTeX : $pdf, plaque Or présente"
}

html() {
    local browser=chromium
    for b in chromium chromium-browser google-chrome; do
        if command -v "$b" >/dev/null; then browser=$b; break; fi
    done
    run "$browser" chromium --headless --no-sandbox --disable-gpu --hide-scrollbars \
        --force-device-scale-factor=1 --window-size=900,1000 \
        --screenshot="$PWD/$out/html/rendu.png" \
        "file://$PWD/integrations/html/index.html" 2>/dev/null
    echo "HTML : $out/html/rendu.png"
}

odt() {
    run soffice libreoffice --headless --convert-to pdf \
        --outdir "$out/odt" integrations/odt/lettrines.odt >/dev/null 2>&1
    local pdf=$out/odt/lettrines.pdf
    # Les deux polices intégrées au document doivent être utilisées.
    run pdffonts poppler-utils "$pdf" | grep -q 'Rubricelle-Regular'
    run pdffonts poppler-utils "$pdf" | grep -q 'RubricelleMono-Regular'
    run pdftoppm poppler-utils -r 100 -singlefile -png "$pdf" "$out/odt/rendu"
    echo "LibreOffice : $pdf, polices Rubricelle intégrées"
}

verifier() {
    local found=0
    for name in latex html odt; do
        if [ -f "$out/$name/rendu.png" ]; then
            cargo run -q --locked --example comparer -- \
                "integrations/$name/rendu.png" "$out/$name/rendu.png"
            found=1
        fi
    done
    test "$found" = 1
}

steps=("$@")
[ ${#steps[@]} -gt 0 ] || steps=(latex html odt verifier)
for step in "${steps[@]}"; do
    case $step in
        latex | html | odt | verifier) "$step" ;;
        *) echo "Étape inconnue : $step" >&2; exit 1 ;;
    esac
done
