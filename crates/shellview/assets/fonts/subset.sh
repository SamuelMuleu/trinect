#!/bin/sh
# Rebuilds the embedded Inter files from the Debian package fonts-inter,
# cut to the Latin ranges the pt-BR and English texts use. Needs uv.
set -eu
src=${1:-/usr/share/fonts/opentype/inter}
out=$(dirname "$0")
ranges="U+0020-007E,U+00A0-017F,U+0192,U+02C6-02DD,U+2000-206F,U+20AC,U+2122,U+2190-21FF,U+2212,U+2215,U+2318,U+2325,U+2715,U+2713,U+25B2-25BC"
for weight in Regular Medium SemiBold; do
    uvx --from fonttools pyftsubset "$src/Inter-$weight.otf" \
        --unicodes="$ranges" --layout-features='kern' --no-hinting \
        --output-file="$out/Inter-$weight.otf"
done
