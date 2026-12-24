# Usage

Render a local molecular structure or an RCSB entry to SVG, PNG or WebP with `illustrate`.
Build the executable first using [INSTALL.md](INSTALL.md). Commands below run from the repo root.

For spelling words with the protein alphabet, see [PROTEIN_ALPHABET.md](PROTEIN_ALPHABET.md). The
Found edition uses `examples/alphabet_found.csv` and the upright Atkinson Hyperlegible Next variable
TTF, caches structures in `output/survey/structures/`, and writes `write.html` and `pairs.png` to
`output/found_letters/`.

## Quick start

```bash
mkdir -p output
./target/release/illustrate examples/sample.pdb --output output/sample.png
```

The original synthetic four-atom example uses an 800 x 800 canvas with automatic framing and warm chain colors,
ambient lighting and hierarchical outlines. Its background is transparent.
Native defaults hide H, D, and water
and retain other hetero atoms. The first model in source order is selected.
Output is trimmed to the molecule and its outlines, with three pixels of padding where the
canvas allows. Add any page margins or whitespace in your slide or publishing application.

Replace the sample with your local structure path, or use the public hemoglobin example:

```bash
./target/release/illustrate --pdb 2hhb --output output/hemoglobin.png \
  --scene examples/hemoglobin.json
```

[hemoglobin.json](../examples/hemoglobin.json) specifies a 922 x 750 canvas, source-style
orientation and ordered pink/peach protein and red-heme rules.
This reference scene fixes `framing.scale` at 12 pixels per Angstrom. Remove that field when
editing it for automatic fitting to a larger print canvas.

## Transparency and output format

The output extension selects the file format, independent of style. Case does not matter.
The default `--style vector` builds an editable SVG. A `.svg` file contains that drawing.
A `.png` or `.webp` file contains the drawing rasterized in Rust with resvg. WebP uses
quality 90 by default. It preserves transparency exactly and compresses colors to reduce
file size. For exact colors, choose PNG or add `--lossless` to a WebP command. SVG viewers may antialias edges differently.

Use `--style goodsell` with PNG or WebP for the per-pixel sphere renderer. This style
supports adaptive or reference outline kernels, residue lines and conical shadows.
[Compare the styles](COMPARISON.md#eight-gallery-structures).

New scenes have a transparent background by default.
Use `--background white` or `--background black` for an opaque image, or
`--background transparent` to override an RGB background in a scene file.

```bash
./target/release/illustrate --pdb 1lmb --output output/protein.webp
./target/release/illustrate --pdb 1lmb --background white --output output/protein_white.png
```

In JSON, `"background": null` means transparent; an RGB triple such as `[1,1,1]` means opaque.
Atom surfaces remain opaque;
outline-only pixels carry black with fractional alpha, avoiding a white fringe when composited.
Depth fog still uses the scene's explicit fog color; transparency does not recolor molecular atoms.
In a browser, transparent areas show the page background. All bundled scenes and documentation
images have real alpha, with no colored background or checkerboard baked into the files.

## More molecular examples

These images were rendered by the same `illustrate` program. The first shows lambda repressor
bound to DNA (PDB 1LMB), with colors distinguishing the chains. The second shows the complete
biological assembly 1 of cowpea chlorotic mottle virus (PDB 1CWP), using the default vector style.
All three images have transparent backgrounds; their surroundings follow the page color.

<!-- screenshots:begin (managed by screenshot-docs) -->
![Lambda repressor bound to DNA, with different colors for each chain](screenshots/lambda_dna.webp)
![Complete cowpea chlorotic mottle virus capsid, showing its repeating protein subunits](screenshots/cowpea_capsid.webp)
![Hemoglobin with a transparent background that shows the browser page behind the molecule](screenshots/transparent_backgrounds.webp)
<!-- screenshots:end -->

Download the coordinates and make the images:

```bash
mkdir -p output
./target/release/illustrate --pdb 1lmb --output output/lambda_dna.png \
  --width 960 --height 600
./target/release/illustrate --pdb 1cwp --scene examples/cowpea_capsid.json \
  --output output/cowpea_capsid.png
./target/release/illustrate --pdb 2hhb --scene examples/hemoglobin.json \
  --background transparent --output output/hemoglobin_transparent.webp
```

The first two commands use 960 x 600 and 1600 x 1000 canvases, respectively; the final PNGs are
cropped to content. The virus scene
selects assembly 1 to build the complete capsid from the deposited coordinates and assembly
operations. That choice is saved in [cowpea_capsid.json](../examples/cowpea_capsid.json).

## Command-line options

```text
illustrate [INPUT | --pdb ID] --output <OUTPUT> [OPTIONS]
```

| Option | Behavior |
| --- | --- |
| `--pdb` | Download one RCSB entry by case-insensitive accession; replaces local INPUT |
| `--output`, `-o` | Required destination `.svg`, `.png` or `.webp` filename |
| `--lossless` | Preserve exact RGB and alpha values in WebP. Only valid with `.webp` |
| `--style` | `vector` (default) or `goodsell` (PNG and WebP only) |
| `--lighting` | Vector shading with `ambient`, `contact`, `gradient` or `flat` |
| `--outlines` | Vector boundaries with `hierarchical` or `depth` |
| `--keep-hidden` | Retain covered shapes for SVG editing |
| `--metadata PATH` | Optional JSON with original canvas dimensions and crop origin |
| `--background` | Override JSON with `transparent`, `white`, or `black` |
| `--scene` | Read partial scene settings from a JSON file |
| `--adaptive-outlines` | Select Goodsell and force adaptive borders |
| `--reference-outlines` | Select Goodsell and force the original outline kernels |
| `--width`, `--height` | Override render canvas dimensions in pixels, before trimming |
| `--dpi` | Print resolution in pixels per inch; default 300; does not resample |
| `--model` | Select a positive deposited model number |
| `--assembly` | Select an assembly ID defined by the input |
| `--help`, `--version` | Show command help or package version |

Explicit flags take precedence over JSON settings. Deposited coordinates are the default;
assembly selection requires metadata in the input. For example:

```bash
./target/release/illustrate --pdb 2hhb --output output/assembly.png \
  --assembly 1 --width 1000 --height 1000
```

## Printing and content trimming

Use PNG for a print-layout workflow. Both bitmap formats preserve transparency.
PNG records resolution in its standard
[physical pixel dimensions](https://www.w3.org/TR/png/#11pHYs) metadata; WebP records X/Y resolution
and inch units in [EXIF metadata](https://developers.google.com/speed/webp/docs/riff_container#metadata).
PNG also identifies its colors as sRGB. Programs may choose their own placement size, so check
the dimensions when inserting an image into your poster or document.

Print width in inches is final pixel width divided by DPI. For example, 2400 output pixels at
300 dpi spans 8 inches. To prepare a larger image, render on a 2400 x 1800 canvas:

```bash
./target/release/illustrate --pdb 1lmb --width 2400 --height 1800 --dpi 300 \
  --output output/protein_print.png
```

The CLI reports the cropped dimensions and, for bitmaps, print size. The vector renderer
bounds projected circles and outlines before painting. Goodsell trims pixel coverage after
composition. Both retain atoms matching the background and allow three pixels of padding. Pixel colors and alpha are copied
without resizing. A molecule already touching a canvas edge has less padding there.

DPI metadata alone adds no detail: choose more pixels for a larger or sharper print. Increasing
the canvas dimensions provides more pixels when using automatic framing; an explicit
`framing.scale` fixes the molecular scale in pixels per Angstrom. The existing canvas limit is
16,777,216 pixels. Trimming can change the aspect ratio and printed size. Add any whitespace
afterward in your publishing application. PNG/WebP remain RGB formats; CMYK conversion and page layout
belong in your publishing application. SVG uses intrinsic canvas units and a viewBox. DPI applies only to bitmaps.

## Scene settings

JSON is optional and may provide only changed fields; unknown keys are errors. Everyday size,
resolution, background, and assembly controls are available on the CLI. Keep detailed coloring,
orientation, shadows, and outline choices in JSON. YAML is not supported.
For example, save this as a scene
file and pass its path with `--scene`:

```json
{
  "width": 1000,
  "height": 800,
  "dpi": 300,
  "orientation": [0, 0, 90],
  "fog": {"front": 1, "back": 0.5}
}
```

Colors are RGB triples in [0,1]. `orientation` uses source-compatible x/y/z degrees, applied Z,
then Y, then X. `framing.scale` sets pixels per Angstrom; absent scale fits sphere bounds with
30-pixel margins. `translation` follows rotation and centering. Source x points down image rows,
y points right along columns, and z points toward the viewer.

`atom_rules` use first-match selection by element, chain, residue, atom name, or kind. Chain and
residue-number selectors default to the author namespace; use `"namespace": "label"` explicitly
for label IDs. A matching rule changes only supplied appearance fields; `"omit": false` can restore
water or hydrogen. Full field definitions and defaults are documented on `SceneSettings` in
[src/settings.rs](../src/settings.rs) and in generated Rust API documentation.

### Adaptive black outlines

With `--style goodsell`, PNG and WebP use adaptive outlines by default. To reproduce the previous appearance, pass
`--reference-outlines` or set `{"outlines": {"adaptive": false}}`. When migrating an older
scene with a custom kernel or count thresholds, add `"adaptive": false` inside `outlines`
to keep those settings active.

The bundled GroEL/GroES scene specifies reference outlines. Override it with this command.

```bash
./target/release/illustrate --pdb 1aon --scene examples/gallery/groel_groes.json \
  --width 800 --height 800 --adaptive-outlines --output output/groel.png
```

The silhouette grows from about 2 to 6 pixels wide as you zoom in. Subunit boundaries
stay prominent while depth lines fade as atoms get smaller. Scale follows pixels per
Angstrom, so changing DPI alone leaves the strokes unchanged. Adaptive mode uses the three
pass switches, depth range and residue difference. The kernel and count thresholds apply
only to reference outlines.

**From left to right** the columns show the original reference settings, adaptive Goodsell outlines and flat vector output. The top row shows [lysozyme](https://www.rcsb.org/structure/1LZ1) and the bottom
row shows [GroEL/GroES](https://www.rcsb.org/structure/1AON). Each render uses the corresponding
[gallery scene](../examples/gallery/) with width and height set to 320 pixels before trimming.

![Gallery, adaptive and SVG views at 320 pixels](screenshots/outline_comparison_320.webp)

[Open the same comparison at 800 pixels](screenshots/outline_comparison_800.webp).
The middle column shows the clearest separation between blue subunits at the smaller size.
The SVG column retains more fine lines inside those subunits.

### Lysozyme and the 50S subunit

The top row shows [2LYZ lysozyme](https://www.rcsb.org/structure/2LYZ) and the bottom row
shows the [1JJ2 large ribosomal subunit](https://www.rcsb.org/structure/1JJ2). Both use
[one scene](../examples/outline_comparison.json) with gold protein and blue ribosomal RNA
(author chains 0 and 9). Each molecule fits its own square canvas. The two rows show
different molecular scales, with 1,001 and 90,418 polymer atoms respectively.

**Left to right** are reference raster, adaptive Goodsell raster and flat SVG. At 320 pixels
the reference kernel obscures much of the ribosome. Adaptive outlines keep narrow strips of protein
visible between the RNA regions. The SVG keeps finer detail with flatter shading.

![2LYZ and 1JJ2 across three rendering modes](screenshots/2lyz_1jj2_320.webp)

[View the 800-pixel comparison](screenshots/2lyz_1jj2_800.webp).

| Canvas side | Structure | Reference | Adaptive | Flat SVG |
| --- | --- | ---: | ---: | ---: |
| 320 px | 2LYZ | 13.8% | 8.2% | 9.2% |
| 800 px | 2LYZ | 4.7% | 8.1% | 7.0% |
| 320 px | 1JJ2 | 66.8% | 10.3% | 11.3% |
| 800 px | 1JJ2 | 23.4% | 8.7% | 9.2% |

Percentages measure near-black coverage. Pixels with all RGB channels below 32 out of 255
count toward the numerator. Both numerator and total image area are weighted by alpha.
This measures how much of the molecule appears dark, including shadows. It cannot distinguish
a continuous border from scattered black dots.

Run `bash devel/compare_outlines.sh` with Cargo, curl, Python with Pillow, rsvg-convert and ImageMagick 7.
The [script](../devel/compare_outlines.sh) caches the coordinates, writes metrics.csv
and saves PNGs, editable SVGs and comparison sheets under `target/outline_comparison/`.

### Lighter outlines and shadows

For lighter depth outlines in `--style goodsell`, set these scene options.

```json
{"outlines": {"adaptive": false, "kernel": 3}}
```

This uses a 3 x 3 contour neighborhood. Reference kernel 4 uses a 5 x 5 neighborhood. The smaller
neighborhood keeps fine surface detail from turning into thick black lines when many atoms fit
in a small image. The capsid scene and the larger gallery assemblies use this setting; shadows
and subunit boundaries stay enabled.

For softer shadows, use `"shadows": {"brightness_floor": 0.7}`. A larger floor limits how dark
shadows can become; the default is 0.2. To disable shadows entirely, use
`"shadows": {"enabled": false}`. To disable depth contours while retaining subunit boundaries,
use `"outlines": {"contour_enabled": false}`. These are scene settings passed with `--scene`.

## Vector style and SVG

[Compare raster and SVG](COMPARISON.md) at a shared physical scale and three canvas sizes.

[Open the editable 2LYZ SVG](screenshots/2lyz_ambient.svg) or
[compare the 800-pixel renders](screenshots/svg_surface_800.webp).

The top row shows lysozyme and the bottom row shows the 50S ribosomal subunit.
Read across from adaptive raster to four SVG treatments. The first SVG uses contact
shadows with depth outlines. The next two add ambient lighting or hierarchical outlines
independently. The last column combines both, the new SVG default.

![Raster, contact, ambient, hierarchy and combined at 320 pixels](screenshots/svg_surface_320.webp)

The [1600-pixel center crops](screenshots/svg_detail_1600.webp) show adaptive raster,
contact with depth outlines and the new default. Notice the thin internal lines and
darker recesses on lysozyme. Individual atoms remain more distinct in the ribosome SVG.

### Earlier lighting comparisons

**Left to right** are adaptive raster, uniform gradient SVG and contact-shadow SVG.
The top row shows 2LYZ and the bottom row shows 1JJ2. Contact lighting moves the dark
edge toward a nearby foreground atom. Look at the overlapping gold lobes in lysozyme.
The effect is subtler on the ribosome because each atom covers fewer pixels.

![Adaptive raster, gradients and contact shadows at 320 pixels](screenshots/svg_contact_320.webp)

[Compare at 800 pixels](screenshots/svg_contact_800.webp) or
[open the editable lysozyme SVG with contact shadows](screenshots/2lyz_contact.svg).
The [320-pixel](screenshots/svg_gradient_320.webp) and
[800-pixel](screenshots/svg_gradient_800.webp) baseline sheets compare adaptive raster,
flat fills and [uniform gradients](screenshots/2lyz_gradient.svg).

### Export and edit

Supply a local coordinate file or a PDB ID. Scene JSON is optional.
Choose the extension to export the same scene in different formats.

```bash
mkdir -p output
./target/release/illustrate --pdb 2lyz -o output/lysozyme.svg
./target/release/illustrate --pdb 2lyz -o output/lysozyme.png
./target/release/illustrate --pdb 2lyz --style goodsell -o output/lysozyme_goodsell.png
```

Vector output uses
the scene's assembly, orientation, atom rules, fog and background. It paints black circles
behind nearby colored circles so adjacent atoms merge. The file contains editable vector
circles and scales without a pixel grid.

These options apply to the vector style. The CLI rejects incompatible combinations.

| Option | Effect |
| --- | --- |
| `--lighting ambient` (default) | Add local exposure to contact lighting |
| `--lighting contact` | Shade the strongest local overlap and use uniform lighting elsewhere |
| `--lighting gradient` | Light every atom from the upper left |
| `--lighting flat` | Keep depth tint alone |
| `--outlines hierarchical` (default) | Emphasize outer edges and chain boundaries over interior depth gaps |
| `--outlines depth` | Use the original single-width recessed outlines |
| `--keep-hidden` | Keep covered circles and paths for editing an SVG |

Disable shadows in the scene to retain just the base colors and fog. Changing a gradient
in `<defs>` updates all atoms that share that color and lighting.

Circle order follows atom centers, so intersecting surfaces can overlap differently.
Contact shadows require projected overlap and fade out when the 3D gap reaches one
receiving atom radius. This lighting cue does not indicate chemical bonding.

Ambient lighting samples 17 directions from the front of each atom. Nearby atoms
block more light, especially toward the upper left. Hierarchical outlines follow the
scene's `contour_enabled` and `subunit_enabled` switches. Either enables the silhouette.
Residue lines and pixel-based raster settings have no SVG equivalent.

Select all groups matching `.chain-0` or `.copy-0` to edit a chain or assembly instance.
These numeric indices come from the prepared scene. Groups repeat to preserve depth
order. Use `--keep-hidden` before moving or deleting foreground shapes. Lighting and
boundary paths stay fixed after editing.

### SVG measurements

Near-black area as a percentage of the molecule, using the same alpha weighting as above.

| Entry | Canvas | Adaptive raster | Contact | Ambient | Hierarchy | Combined |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2LYZ | 320 | 8.15 | 9.24 | 9.51 | 6.90 | 7.26 |
| 2LYZ | 800 | 8.12 | 7.05 | 7.15 | 6.08 | 6.18 |
| 2LYZ | 1600 | 6.52 | 5.43 | 5.48 | 4.75 | 4.80 |
| 1JJ2 | 320 | 10.31 | 11.28 | 11.70 | 12.97 | 13.39 |
| 1JJ2 | 800 | 8.71 | 9.21 | 9.58 | 5.34 | 5.58 |
| 1JJ2 | 1600 | 8.24 | 7.25 | 7.47 | 4.88 | 5.14 |

At 800 pixels, adding ambient lighting moved lysozyme's tenth percentile brightness
from 168 to 141, close to the raster's 139. On 1JJ2 it moved from 100 to 93, further
from the raster's 105. The combined treatment favors visible relief and chain separation.
It does not consistently match raster darkness.

The [measurements](svg_measurements.csv) include output bytes, single-run export and
rsvg-convert times in seconds, alpha-weighted mean brightness on a 0-1 scale and
10th and 90th percentiles for opaque pixels on a 0-255 scale. Brightness excludes
near-black pixels. Raster export includes rendering. SVG preview time is separate.

The script checks SVG elements, IDs and paint references. It compares decoded RGBA
pixels with and without hidden geometry at each native size. All six pairs matched.
At 800 pixels the 1JJ2 file fell from 32.78 to 6.39 MB. Export took 1.73 seconds
instead of 1.19, while preview took 0.52 seconds instead of 2.60. Other viewers and
display scales may antialias differently.

## Rust API

```rust,no_run
use oxillustrate::{RenderStyle, SceneSettings, load_structure, prepare_scene, render, render_svg};

fn main() -> Result<(), oxillustrate::Error> {
    let structure = load_structure("structure.cif")?;
    let scene = prepare_scene(&structure, &SceneSettings::default())?;
    render(&scene)?.save("structure.webp")?;
    let drawing = render_svg(&scene, Default::default())?;
    drawing.save("structure.svg")?;
    drawing.rasterize()?.save("structure.png")?;
    RenderStyle::Goodsell.render(&scene)?.save("goodsell.png")?;
    Ok(())
}
```

Replace `load_structure("structure.cif")` with `oxillustrate::load_pdb("1lmb")` to download by ID.
`RenderedImage.pixels` holds RGB bytes; its optional `alpha` vector holds one straight-alpha byte
per pixel. `RenderedImage.dpi` holds print resolution. The returned width/height are the cropped
dimensions. `RenderedImage::save` selects PNG or WebP by extension.
Use `save_png`, `save_webp` (quality 90), or `save_webp_lossless` to select the encoder explicitly.

For animation frames, use `render_with_bounds(&scene)` to receive `(image, [left, top])`.
The CLI exposes the same registration through an optional sidecar:

```bash
./target/release/illustrate examples/sample.pdb --width 800 --height 600 \
  --output output/frame.webp --metadata output/frame.json
```

The JSON contains `{"canvas":[800,600],"crop_origin":[left,top]}`, where `left` and `top`
are integer pixel offsets from the original canvas's top-left corner, including the retained
padding. Paste the decoded image without scaling at `[left, top]` on an 800 x 600 canvas to
restore its original placement. Initialize the canvas with transparency for RGBA images, or
the scene background for opaque images. Keep scene framing consistent across frames.
Trimming remains unconditional; metadata does not change image pixels or dimensions. Metadata
must use a different path from the structural input, scene settings, and image. A sidecar write
failure returns a nonzero status; an image saved before that failure may already exist.

Run `cargo doc --no-deps --locked --open` to browse the public API. `Scene` owns prepared spheres;
rendering does not reread the input. Diagnostics are retained on the prepared scene and printed
by the CLI.

## Inputs, output, and limits

`--pdb` uses RCSB's HTTPS mmCIF service, preserving chain IDs and assembly definitions. It accepts
four-character IDs such as `1lmb` and extended IDs such as `pdb_00001lmb`. The response is parsed
in memory with a 60-second timeout and 1 GiB limit; no coordinate cache is written. A download
failure leaves an existing image untouched. Local-file rendering needs no network connection.
Service details: [RCSB file downloads](https://www.rcsb.org/docs/programmatic-access/file-download-services).

Input supports PDB/ENT, macromolecular PDBx/mmCIF, and PDBML XML, optionally gzip compressed.
CIF accepts one data block and no save frames. Alternate locations use highest mean occupancy
per residue, lexical ties, and retained shared blank-location atoms.

Create the output parent directory first. Saving uses a sibling temporary file followed by rename;
an existing destination is replaced only after successful encoding and flushing. The CLI rejects
an output path that resolves to its structure or JSON input. Errors print to stderr and exit nonzero.

Limits are 1 GiB decompressed input, 16,777,216 image pixels, 1,000,000 expanded assembly operations,
and 20,000,000 assembly atom references. Unsupported selections, empty visible scenes, and invalid
numeric settings return errors. These limits bound work; they do not guarantee sufficient memory
for every permitted input.

Very large vector drawings can exceed the embedded SVG parser's one-million-element
limit for bitmap output. Use `--style goodsell` for a bitmap in that case.
WebP limits each dimension to 16383 pixels at quality 90 or 16384 in lossless mode. An unsupported format or size
returns an error and preserves an existing destination file.
