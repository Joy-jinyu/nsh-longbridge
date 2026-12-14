#!/bin/sh
# Puts the whole Pages site together in one folder:
#   - the gallery's web build (gallery/, NSH wasm): every component page at
#     `<id>.html`, the theme studio, `404.html`, and the home page's live demos
#     at `embed/<name>.html`, each a copy of the gallery's entry with a head of
#     its own (`scripts/gallery-heads.ts`: `<base href>`, the title, the
#     description and the link previews);
#   - the website's home page (website/, Astro) as `index.html`, its files under
#     `_site/`;
#   - `llms-full.txt`, the agent skill's references in one file
#     (`scripts/llms-full.mjs`), beside `llms.txt` from `public/`.
# Usage: website/scripts/build-site.sh [out-dir]   (default website/site)
# Env: SITE_BASE (default /nsh-longbridge/), PUBLIC_SITE_URL; the gallery's web
# build needs clang and llvm-ar for wasm32 (AR_wasm32_unknown_unknown=llvm-ar).
set -eu

website=$(cd "$(dirname "$0")/.." && pwd)
repo=$(dirname "$website")
out=${1:-"$website/site"}
base=${SITE_BASE:-/nsh-longbridge/}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

echo "› gallery (nsh package --target web)"
(cd "$repo/gallery" && nsh package --target web App.tsx -o "$tmp/web")
gallery=$(find "$tmp/web" -mindepth 1 -maxdepth 1 -type d | head -n 1)
# Pages compresses on its own; the precompressed copies only add weight.
find "$gallery" \( -name '*.br' -o -name '*.gz' \) -delete

rm -rf "$out"
mkdir -p "$out"
cp -R "$gallery"/. "$out"/
mv "$out/index.html" "$tmp/entry.html"
(cd "$website" && PUBLIC_SITE_BASE="$base" bun scripts/gallery-heads.ts "$tmp/entry.html" "$out")

echo "› website (astro build)"
(cd "$website" && PUBLIC_SITE_BASE="$base" SITE_OUT_DIR="$tmp/astro" bunx --bun astro build)
cp -R "$tmp/astro"/. "$out"/

echo "› llms-full.txt"
(cd "$website" && bun scripts/llms-full.mjs "$out/llms-full.txt")

echo "✓ $out"
