#!/usr/bin/env bash
# Compare the same projected scene in all three renderers at two scales.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
cargo build --release --locked --bin illustrate --example protein_svg
out=target/outline_comparison
mkdir -p "$out"

for id in 2LYZ 1JJ2; do
	if [[ ! -s "$out/$id.cif" ]]; then
		curl -fsSL "https://files.rcsb.org/download/$id.cif" -o "$out/$id.cif.tmp"
		mv "$out/$id.cif.tmp" "$out/$id.cif"
	fi
done

for size in 320 800; do
	scene="$out/$size.json"
	jq --argjson size "$size" '(.width, .height) = $size' examples/outline_comparison.json > "$scene"
	for id in 2LYZ 1JJ2; do
		base="$out/$id-$size"
		target/release/illustrate "$out/$id.cif" --scene "$scene" --reference-outlines -o "$base-reference.png"
		target/release/illustrate "$out/$id.cif" --scene "$scene" -o "$base-adaptive.png"
		target/release/examples/protein_svg "$out/$id.cif" "$scene" > "$base.svg"
		rsvg-convert "$base.svg" > "$base-vector.png"
		target/release/examples/protein_svg --flat "$out/$id.cif" "$scene" > "$base-flat.svg"
		rsvg-convert "$base-flat.svg" > "$base-flat.png"
		for image in "$base"-{reference,adaptive,flat,vector}.png; do
			# Weight near-black pixels by alpha so transparent padding contributes nothing.
			magick "$image" -channel R -fx 'max(max(r,g),b)<32/255 ? a : 0' +channel \
				-format '%f near-black coverage = %[fx:100*mean.r/mean.a] percent\n' info:
		done
	done
	magick montage -background none "$out"/{2LYZ,1JJ2}-$size-{reference,adaptive,flat}.png \
		-tile 3x2 -geometry +6+6 -define webp:lossless=true "$out/comparison_$size.webp"
	magick montage -background none "$out"/{2LYZ,1JJ2}-$size-{adaptive,flat,vector}.png \
		-tile 3x2 -geometry +6+6 -define webp:lossless=true "$out/gradient_$size.webp"
done
