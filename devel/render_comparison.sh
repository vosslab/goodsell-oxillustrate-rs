#!/usr/bin/env bash
# Build documentation plates from the native outputs of compare_outlines.sh.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
out=target/outline_comparison
images=docs/screenshots
if [[ ! -s "$out/1JJ2-1600-combined.png" ]]; then
	echo 'Run bash devel/compare_outlines.sh first.' >&2
	exit 1
fi

# Keep one physical scale across molecules. Append trimmed images without resizing.
source source_me.sh && python3 - <<'PY'
import json
import pathlib

folder = pathlib.Path('target/outline_comparison')
settings = json.loads((folder / '800.json').read_text())
settings['framing'] = {'scale': 3}
(folder / 'same_scale.json').write_text(json.dumps(settings))
PY
for id in 2LYZ 1JJ2; do
	target/release/illustrate --style goodsell "$out/$id.cif" --scene "$out/same_scale.json" -o "$out/$id-scale.png"
done
magick "$out"/{2LYZ,1JJ2}-scale.png -background none -gravity center -bordercolor none \
	-border 12x0 +append -quality 90 "$images/molecules_same_scale.webp"

# Left to right: default raster and default SVG rendered by librsvg.
for size in 320 800; do
	magick montage -background none "$out"/{2LYZ,1JJ2}-$size-{adaptive,combined}.png \
		-tile 2x2 -geometry +8+8 -quality 90 "$images/raster_svg_$size.webp"
done
magick montage -background none "$out"/{2LYZ,1JJ2}-1600-{adaptive,combined}.png \
	-gravity center -crop 420x280+0+0 -tile 2x2 -geometry +8+8 -quality 90 \
	"$images/raster_svg_1600.webp"
