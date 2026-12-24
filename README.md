# goodsell-oxillustrate-rs

Biology instructors can turn a Protein Data Bank entry into a colorful, space-filling illustration for a lecture slide, lab handout, or exam. Goodsell-style outlines help students follow individual chains through a crowded molecule.

## How big is a ribosomal subunit?

<!-- screenshots:begin (managed by screenshot-docs) -->
![Gold lysozyme beside the much larger 50S ribosomal subunit with blue RNA and gold proteins](docs/screenshots/molecules_same_scale.webp)

Ask students to predict how large a single enzyme will look next to a ribosomal subunit.
Then show this image. Lysozyme (2LYZ, left) and the 50S subunit (1JJ2, right) share the
same scale. Gold marks protein and blue marks RNA.

[Save the same-scale image](docs/screenshots/molecules_same_scale.webp) for a slide.
Keep the two molecules together when resizing so the comparison holds.

## Where is the heme?

![Hemoglobin with pink and peach protein chains and red heme groups](docs/screenshots/hemoglobin.webp)
<!-- screenshots:end -->

Show [human hemoglobin](docs/screenshots/hemoglobin.webp) without a legend. Ask students
to trace the boundaries between the four protein chains and point out the smaller groups
tucked into them. On the next slide, reveal the key. Pink and peach distinguish the two
pairs of chains, and red marks heme.

**Teaching today?** The [molecular gallery](docs/GALLERY.md) has eight ready-to-use
illustrations with transparent backgrounds. Each comes with the settings and command
to make your own version. See [credits and reuse](#credits-and-reuse) for attribution.

## Quick start

To make the hemoglobin figure above, open a terminal in the repository folder. You'll
need [Rust 1.99.1 or newer with Cargo](docs/INSTALL.md) and internet access to download
the build dependencies and structure. The first command builds the tool once.

```bash
cargo build --release --locked
mkdir -p output
./target/release/illustrate --pdb 2hhb --scene examples/hemoglobin.json \
  --output output/hemoglobin.png
```

Drag `output/hemoglobin.png` onto a slide. The transparent image measures 850 x 736 pixels.
The PDB ID `2hhb` selects the structure. The [scene file](examples/hemoglobin.json)
sets the viewing angle and colors. Rendering requires no Python, GPU or molecular viewer.

**Want to edit the figure?** Change the filename to `output/hemoglobin.svg`.
The same drawing powers SVG, PNG and quality-90 WebP. Use SVG to edit the shapes and
gradients, or PNG for a slide that should look the same in any viewer.

```bash
./target/release/illustrate --pdb 2hhb --scene examples/hemoglobin.json \
  --output output/hemoglobin.svg
```

## Write a word in proteins

![Colorful lowercase vosslab wordmark made from molecular letterforms](docs/screenshots/vosslab.webp)

Build the [offline protein alphabet writer](docs/PROTEIN_ALPHABET.md) to spell a word in
either case and export it as a transparent PNG.
## Pick a classroom question

| Ask your students | Figure to show | What to point out |
| --- | --- | --- |
| Where could an ion pass through? | [Potassium channel](docs/GALLERY.md#potassium-channel) | Four subunits surround a central pore. |
| Which parts of an antibody repeat? | [Antibody](docs/GALLERY.md#antibody) | Follow the coral heavy chains and gold light chains into both arms. |
| How does DNA fit around proteins? | [Nucleosome](docs/GALLERY.md#nucleosome) | Trace the gold DNA around the blue histone core. |
| How can a few proteins build a shell? | [Rhinovirus](docs/GALLERY.md#rhinovirus) | Find a pattern of colored patches that repeats across the capsid. |

## Show DNA from two angles

Show the [first view](docs/screenshots/gallery_nucleosome.webp) of a nucleosome.
Ask students to sketch where the gold DNA will appear if they turn the molecule
on its side. Then reveal the [side view](docs/screenshots/nucleosome_side.webp).
Can they trace the path of the DNA around the blue histone core in both views?

Both images use PDB entry 1AOI. The [first scene](examples/gallery/nucleosome.json)
and [side scene](examples/nucleosome_side.json) differ only in the viewing angle.
These commands give you two transparent PNGs for consecutive slides.

```bash
./target/release/illustrate --pdb 1aoi --scene examples/gallery/nucleosome.json \
  --output output/nucleosome.png
./target/release/illustrate --pdb 1aoi --scene examples/nucleosome_side.json \
  --output output/nucleosome_side.png
```

## Bring your own protein

Start with a PDB ID. This example shows [lambda repressor bound to DNA](docs/USAGE.md#more-molecular-examples).
Replace `1lmb` with your entry and give the output a new name.

```bash
./target/release/illustrate --pdb 1lmb --output output/lambda_dna.webp
```

Without a scene file, the tool colors the chains and fits the structure into an 800 x 800
canvas. It trims empty space, hides water and hydrogen, and keeps other bound molecules.
You can also [render local files](docs/USAGE.md#quick-start) in PDB, mmCIF or PDBML XML
format, including gzip files.

**Check the assembly before asking students to count subunits.** The default view uses
the first model's deposited coordinates. These may show only part of a complex.
Use `--assembly 1` when the entry defines that assembly and it matches your lesson.

## Prepare slides and handouts

- **Slides.** PNG and quality-90 WebP preserve transparency. Add `--background white` for
  a white page or `--background black` for a dark slide.
- **Exact colors.** Use PNG or add `--lossless` to a WebP command.
- **Print.** Increase the canvas size and check the final cropped dimensions. At 300 dpi,
  2400 output pixels span 8 inches. The tool reports the final size in inches.
- **Scale comparisons.** Automatic fitting enlarges small proteins. See the
  [same-scale comparison](docs/COMPARISON.md) before placing two structures side by side.
- **Editable diagrams.** [Open the lysozyme SVG](docs/screenshots/2lyz_ambient.svg) or
  [export your own](docs/USAGE.md#vector-style-and-svg).
- **Large complexes.** Add `--style goodsell` to PNG or WebP for broader areas of color
  and softer shading. It used less memory on the complete rhinovirus capsid.
  [Compare both styles](docs/COMPARISON.md#eight-gallery-structures).

```bash
./target/release/illustrate --pdb 1lmb --width 2400 --height 1800 --dpi 300 \
  --output output/lambda_dna.png
```

For more control, see [colors, angles and assemblies](docs/USAGE.md#scene-settings)
and [two rendering styles at three sizes](docs/COMPARISON.md). The tool produces static
space-filling illustrations. For implementation details, see the
[rendering method](docs/REFERENCE_SPEC.md) and [project layout](docs/FILE_STRUCTURE.md).

## Credits and reuse

The repository's illustrations and documentation use [CC BY 4.0](LICENSE.CC-BY-4.0).
When reusing a figure, credit the source, link the license and note any changes.
Keep the PDB ID in the caption so students can find the structure. For example,

> Human hemoglobin (PDB 2HHB). Illustration by [Neil R. Voss](docs/AUTHORS.md),
> [goodsell-oxillustrate-rs](README.md), [CC BY 4.0](LICENSE.CC-BY-4.0).

The rendering method follows Goodsell DS, Autin L, Olson AJ (2019),
[*Illustrate: Software for Biomolecular Illustration*](https://doi.org/10.1016/j.str.2019.08.011).
This Rust implementation used the legacy code for comparison. The repository no longer
includes that code. Source code uses [AGPL-3.0-only](LICENSE.AGPL-3.0).
