# Raster and SVG across scales

**Vector is the default style for SVG, PNG and WebP.** The three formats share a drawing.
Choose SVG to edit the shapes and gradients. Choose PNG or quality-90 WebP for a slide or
handout. [Open the editable lysozyme SVG](screenshots/2lyz_ambient.svg).

**Goodsell** computes surface depth at each pixel. Use `--style goodsell` with PNG or
WebP for softer shading or to simplify a crowded assembly. The differences below come
from the rendering methods. Changing the output extension alone keeps the style.

## Eight gallery structures

Each pair shows **Goodsell on the left and vector on the right**, both exported as PNG.
Read the pairs from left to right, then down. The rows show lysozyme and GFP, an antibody
and a potassium channel, tRNA and a nucleosome, then GroEL/GroES and rhinovirus.

![Eight pairs of molecular illustrations with smoother Goodsell surfaces and more distinct vector atoms](screenshots/gallery_styles.webp)

On the potassium channel, vector shading helps separate atoms around the central pore.
On rhinovirus, the broader color patches in Goodsell help trace repeating subunits.
The [gallery](GALLERY.md) includes a command and a scene for each structure.

| Structure | Goodsell PNG (s) | Vector PNG (s) | Goodsell peak (MiB) | Vector peak (MiB) | SVG (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Lysozyme | 0.330 | 0.075 | 38.0 | 18.7 | 0.17 |
| GFP | 0.234 | 0.079 | 50.8 | 31.5 | 0.25 |
| Antibody | 0.353 | 0.250 | 83.6 | 84.6 | 1.64 |
| Potassium channel | 0.286 | 0.099 | 45.3 | 30.2 | 0.46 |
| tRNA | 0.208 | 0.069 | 45.7 | 25.5 | 0.25 |
| Nucleosome | 0.368 | 0.309 | 83.0 | 90.1 | 2.59 |
| GroEL/GroES | 0.461 | 0.997 | 292.5 | 321.7 | 5.45 |
| Rhinovirus | 0.935 | 5.633 | 139.1 | 435.6 | 21.49 |

These are median wall times and maximum peak resident memory for three local release
runs per case on macOS. Each process loaded a cached CIF, prepared the scene, rendered
and saved the file. The two styles used identical gallery settings. Downloads and builds
are excluded. Timing and memory depend on hardware, scene settings and other system load.

The eight quality-90 WebP files totaled 1.04 MB, down from 3.81 MB for lossless WebP.
All eight preserved the PNG dimensions and transparency. For rhinovirus, WebP used
0.37 MB, PNG used 1.36 MB and the editable SVG used 21.49 MB. Choose PNG or
`--lossless` WebP when exact colors matter. See the [full measurements](style_measurements.csv).

Run the [gallery benchmark](../devel/compare_styles.py) from the repository root on
macOS or Linux with Cargo, curl and Python with Pillow. It writes files to `target/styles/`.

```bash
source source_me.sh && python3 devel/compare_styles.py
```

To regenerate the preview above with ImageMagick 7, run this command in Bash.

```bash
magick montage -background none \
  target/styles/{1lz1,1gfl,1igt,1bl8,4tna,1aoi,1aon,4rhv}-{goodsell,vector}.png \
  -tile 4x4 -geometry '396x334+6+6' -quality 90 docs/screenshots/gallery_styles.webp
```

## One physical scale

[Lysozyme (2LYZ)](https://www.rcsb.org/structure/2LYZ) contributes 1,001 polymer atoms to
this scene. The [50S ribosomal subunit (1JJ2)](https://www.rcsb.org/structure/1JJ2)
contributes 90,418. Gold identifies protein and blue identifies RNA.

<!-- screenshots:begin (managed by screenshot-docs) -->
![Small gold lysozyme on the left and the much larger blue and gold 50S subunit on the right](screenshots/molecules_same_scale.webp)

Both Goodsell images use three pixels per Angstrom before display scaling. The renderer trims
each image separately. The two images are joined without resizing.

## Equal canvas sizes

In every panel below, **left is Goodsell with adaptive outlines** and
**right is the default vector drawing** previewed with rsvg-convert.
Lysozyme is on top and the 50S subunit is below. Each molecule now fills its own square
canvas, so compare detail and line weight within a row. The physical scales differ between
rows. At 800 pixels, lysozyme gets 15.48 pixels per Angstrom and the subunit gets 3.22.

### 320 pixels per side

![At 320 pixels the raster groups the ribosomal proteins into broad gold shapes while SVG shows finer edges](screenshots/raster_svg_320.webp)

Look at the gold regions in the bottom row. Thin raster borders separate protein from RNA
while keeping the gold areas visible. The SVG separates more individual atoms. In lysozyme, both versions keep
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

| Molecule | Canvas side | Goodsell PNG dark area | Vector SVG dark area | PNG size | SVG size |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2LYZ | 320 | 8.15% | 7.26% | 0.04 MB | 0.20 MB |
| 2LYZ | 800 | 8.12% | 6.18% | 0.24 MB | 0.18 MB |
| 2LYZ | 1600 | 6.52% | 4.80% | 0.80 MB | 0.17 MB |
| 1JJ2 | 320 | 10.31% | 13.39% | 0.05 MB | 10.40 MB |
| 1JJ2 | 800 | 8.71% | 5.58% | 0.38 MB | 6.39 MB |
| 1JJ2 | 1600 | 8.24% | 5.14% | 1.44 MB | 5.51 MB |

Moving from 320 to 800 pixels reduced the ribosome's Goodsell dark area from 10.31% to
8.71%. Lysozyme changed by only 0.03 percentage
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
  --style goodsell --scene examples/outline_comparison.json --output output/lysozyme.png
./target/release/illustrate target/outline_comparison/2LYZ.cif \
  --scene examples/outline_comparison.json --output output/lysozyme.svg
```

The page shows WebP previews for consistent display. The scale measurements use the Goodsell
PNG and the SVG rendered with rsvg-convert. Native vector PNG output uses resvg, so edge
antialiasing can vary slightly from these previews. See [SVG export options](USAGE.md#export-and-edit)
to keep hidden geometry for editing or choose different lighting.
