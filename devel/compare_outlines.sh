#!/usr/bin/env bash
# Compare the same projected scene across raster and SVG treatments at three scales.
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

source source_me.sh && python3 devel/compare_svg.py
