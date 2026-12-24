# goodsell-oxillustrate-rs

This Rust command-line tool turns molecular coordinates into Goodsell-style figures for slides, posters, and lab reports. Adaptive black outlines help distinguish chains in small proteins and large assemblies.

## From lysozyme to the ribosome

The main renderer produces transparent PNG and lossless WebP images. An experimental
Rust example exports editable SVG circles, gradients and paths.

<!-- screenshots:begin (managed by screenshot-docs) -->
![Gold lysozyme beside the much larger 50S ribosomal subunit with blue RNA and gold proteins](docs/screenshots/molecules_same_scale.webp)

Lysozyme (2LYZ, left) and the 50S ribosomal subunit (1JJ2, right) share one physical scale.
[Compare raster and SVG at three canvas sizes](docs/COMPARISON.md) or
[open the editable lysozyme SVG](docs/screenshots/2lyz_ambient.svg).

![Hemoglobin with pink and peach protein chains and red heme groups](docs/screenshots/hemoglobin.webp)
<!-- screenshots:end -->

The quick start reproduces this view of human hemoglobin (2HHB). The pink and peach chain
pairs surround four red heme groups. The [molecular gallery](docs/GALLERY.md) includes
eight reusable scenes, from a small enzyme to a complete virus.

## Quick start

Build from the repository root with Rust 1.99.1 or newer and Cargo. The first build fetches
dependencies and the example downloads 2HHB. See [installation](docs/INSTALL.md) for setup.

```bash
cargo build --release --locked
mkdir -p output
./target/release/illustrate --pdb 2hhb --scene examples/hemoglobin.json \
  --output output/hemoglobin.png
```

Open `output/hemoglobin.png`. The transparent figure measures 844 x 730 pixels after trimming.
Rendering requires no Python, GPU or molecular viewer.

## Use your own protein

Fetch a PDB entry by ID or supply a local file. These examples show both input routes.

```bash
./target/release/illustrate --pdb 1lmb --output output/my_protein.webp
./target/release/illustrate examples/sample.cif --output output/sample.png
```

Replace the [four-atom test file](examples/README.md) with your own PDB, mmCIF or PDBML XML
file. Gzip input also works. By default the renderer fits the first model's deposited
coordinates into an 800 x 800 canvas, colors chains and trims empty space to three pixels
of padding. It hides water and hydrogen and retains other bound molecules.

## Make the figure yours

- **Background.** PNG and WebP preserve transparency. Use `--background white`,
  `--background black` or `--background transparent` to override the scene color.
- **Print size.** Set canvas dimensions with `--width 1600 --height 1200`. At the default
  300 dpi, 2400 **output** pixels span 8 inches. Check the cropped size the CLI reports.
- **Assembly.** Use `--assembly 1` when the file defines that biological assembly.
  Deposited coordinates alone may show only part of a complex.
- **Colors and view.** An optional [JSON scene](examples/hemoglobin.json) can color chains,
  highlight a ligand and rotate the view.
- **Vector editing.** Use the [SVG example](docs/USAGE.md#experimental-svg-output)
  with local coordinates and a scene file. Its projected circles approximate the raster
  renderer's shading and overlap.

For a larger print image of lambda repressor bound to DNA, run the following command.

```bash
./target/release/illustrate --pdb 1lmb --width 2400 --height 1800 --dpi 300 \
  --output output/protein_print.png
```

## Documentation and methods

- [Install](docs/INSTALL.md) covers requirements and tested platforms.
- [Usage](docs/USAGE.md) explains models, assemblies, scenes and command options.
- [Raster and SVG comparison](docs/COMPARISON.md) shows how borders and shadows change with scale.
- [Gallery](docs/GALLERY.md) provides scene files and commands for eight illustrations.
- [Rendering method](docs/REFERENCE_SPEC.md) describes the reference comparisons.
- [Project layout](docs/FILE_STRUCTURE.md) maps the source and further documentation.

The tool makes static space-filling illustrations. Ribbons, molecular surface meshes,
animations and interactive views are outside its scope.

## Citation and license

The rendering method follows Goodsell DS, Autin L, Olson AJ (2019),
[*Illustrate: Software for Biomolecular Illustration*](https://doi.org/10.1016/j.str.2019.08.011).
This Rust implementation used the legacy code for comparison. The repository no longer
includes that code.

Source code uses [AGPL-3.0-only](LICENSE.AGPL-3.0). Documentation and other non-code
materials use [CC BY 4.0](LICENSE.CC-BY-4.0).
