# Raster and SVG across scales

Choose **PNG or lossless WebP** for a finished figure with soft shadows and a compact file.
Choose the **experimental SVG** to edit chains, outlines and gradients or enlarge a figure
without a fixed pixel grid. [Open the editable lysozyme SVG](screenshots/2lyz_ambient.svg).

## One physical scale

[Lysozyme (2LYZ)](https://www.rcsb.org/structure/2LYZ) contributes 1,001 polymer atoms to
this scene. The [50S ribosomal subunit (1JJ2)](https://www.rcsb.org/structure/1JJ2)
contributes 90,418. Gold identifies protein and blue identifies RNA.

<!-- screenshots:begin (managed by screenshot-docs) -->
![Small gold lysozyme on the left and the much larger blue and gold 50S subunit on the right](screenshots/molecules_same_scale.webp)

Both raster images use three pixels per Angstrom before display scaling. The renderer trims
each image separately. The two images are joined without resizing.

## Equal canvas sizes

In every panel below, **left is adaptive raster** and **right is the default SVG** preview.
Lysozyme is on top and the 50S subunit is below. Each molecule now fills its own square
canvas, so compare detail and line weight within a row. The physical scales differ between
rows. At 800 pixels, lysozyme gets 15.48 pixels per Angstrom and the subunit gets 3.22.

### 320 pixels per side

![At 320 pixels the raster groups the ribosomal proteins into broad gold shapes while SVG shows finer edges](screenshots/raster_svg_320.webp)

Look at the gold regions in the bottom row. Raster outlines merge into dark patches around
small features. The SVG separates more individual atoms. In lysozyme, both versions keep
the outer shape clear.

### 800 pixels per side

![At 800 pixels the raster has broad areas of even color and the SVG has more individually shaded atoms](screenshots/raster_svg_800.webp)

The larger canvas gives the ribosome's chain boundaries more room. The raster emphasizes
the larger shapes. In the SVG, upper-left lighting and contact shadows give the overlapping
gold atoms in lysozyme more relief. Open the image to inspect it at full resolution.

### 1600 pixels per side

![Center crops show shaded lysozyme contacts above and the boundary between protein and RNA below](screenshots/raster_svg_1600.webp)
<!-- screenshots:end -->

These are 420 x 280 center crops from new 1600-pixel renders. The raster computes the
visible surface at each pixel. The SVG paints circles in order of atom-center depth and
adds arcs along chain boundaries. Overlapping atoms can hide different parts of a neighbor.
Enlarging an existing SVG scales its strokes too. Render again at the intended canvas size
to recalculate line weights.

## What the measurements show

Near-black coverage counts pixels with all three color channels below 32 out of 255,
weighted by opacity. It includes dark shadows and cannot measure border continuity.
File sizes below use decimal MB and refer to the original outputs before preview conversion.

| Molecule | Canvas side | PNG dark area | SVG dark area | PNG size | SVG size |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2LYZ | 320 | 8.15% | 7.26% | 0.04 MB | 0.20 MB |
| 2LYZ | 800 | 8.12% | 6.18% | 0.24 MB | 0.18 MB |
| 2LYZ | 1600 | 6.52% | 4.80% | 0.80 MB | 0.17 MB |
| 1JJ2 | 320 | 21.93% | 13.39% | 0.06 MB | 10.40 MB |
| 1JJ2 | 800 | 8.71% | 5.58% | 0.38 MB | 6.39 MB |
| 1JJ2 | 1600 | 8.24% | 5.14% | 1.44 MB | 5.51 MB |

The largest change came from giving the ribosome more room. Moving from 320 to 800 pixels
cut its raster dark area from 21.93% to 8.71%. Lysozyme changed by only 0.03 percentage
points. The ribosome SVG is largest at 320 pixels because the one-unit safety margin
for removing hidden geometry occupies more of each small atom.

These results cover two structures in one orientation. The [measurements](svg_measurements.csv)
include lighting and border variants, export times and preview times. See
[SVG measurements](USAGE.md#svg-measurements) for the individual effects of each setting.

## Reproduce the comparison

From the repository root, use [Cargo](INSTALL.md), curl, Python with Pillow, rsvg-convert
and ImageMagick 7. The first command caches coordinates from RCSB PDB, renders both
structures and checks that removing hidden geometry preserves every preview pixel.
The second refreshes the four WebP plates on this page.

```bash
bash devel/compare_outlines.sh
bash devel/render_comparison.sh
```

Find the original PNGs, SVGs and metrics in `target/outline_comparison/`.
The [shared scene](../examples/outline_comparison.json) fixes orientation and colors.
To reproduce just the 800-pixel lysozyme pair from the cached coordinates, run the
following commands.

```bash
mkdir -p output
./target/release/illustrate target/outline_comparison/2LYZ.cif \
  --scene examples/outline_comparison.json --output output/lysozyme.png
cargo run --release --locked --example protein_svg -- \
  target/outline_comparison/2LYZ.cif examples/outline_comparison.json > output/lysozyme.svg
```

The page shows WebP previews for consistent display. The measurements use the original
PNG and the SVG rendered with rsvg-convert. See [SVG export options](USAGE.md#export-and-edit)
to keep hidden geometry for editing or choose different lighting.
