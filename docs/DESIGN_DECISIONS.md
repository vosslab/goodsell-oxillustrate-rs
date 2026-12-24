# Design decisions

<!-- VENDORED HEADER: START -->
Record each durable decision about how this code and repository are shaped, once it is settled, with
the reasoning a later reader needs. Guidance Neil Voss states belongs in
[HUMAN_GUIDANCE.md](HUMAN_GUIDANCE.md), dated history in `docs/CHANGELOG.md`, open discussion in
`docs/active_plans/decisions/`. [PROPAGATED HEADER - ENTRIES BELOW ARE YOURS]
<!-- VENDORED HEADER: END -->

Write each decision as a level-three heading with these four fields. `Owner` names the
authoritative code or contract document, rather than a person.

```markdown
### <decision title>

**Decision.** <the durable direction>

**Why.** <the reason it was chosen>

**Consequence.** <the constraint a future change preserves>

**Owner.** <the authoritative code or contract doc>
```

### Found protein alphabet views

**Decision.** Make the Found alphabet the primary protein letter set. Build each glyph from
all eligible protein chains in PDB biological assembly 1 and require at least 5,000 eligible
protein heavy atoms. Use separate sets of PDB entries for uppercase and lowercase. Allow
different views of the same entry within a case, such as `bdpq`. Fit each view independently
to Atkinson Hyperlegible Next Bold (700).

**Why.** Including every eligible protein chain shows the shape of the modeled protein portion
of the assembly. A minimum heavy atom count keeps surfaces substantial at wordmark size.
Protein atoms alone define the letter edges. Separate sets give each case its own structures,
and a shared font sets consistent letter heights and a baseline while molecular scale varies.

**Consequence.** Reject any PDB entry shared by the two cases before rendering. Record viewing
angles and chain IDs in the generated `index.csv`. Show the structure name, RCSB PDB link,
atom count, and chain count in the writer. Print the letter, structure name, PDB ID, atom count,
and chain coverage on the sheets. Keep the posters, comparison images, and source guide aligned
with the manifest. Preserve the earlier selected-chain edition as a reproducible set.

**Owner.** [examples/alphabet_found.csv](../examples/alphabet_found.csv),
[devel/found_alphabet.py](../devel/found_alphabet.py),
[devel/render_alphabet.py](../devel/render_alphabet.py), and
[PROTEIN_ALPHABET_SOURCES.md](PROTEIN_ALPHABET_SOURCES.md).

### Earlier selected-chain alphabet views

**Decision.** Preserve the earlier selected-chain edition as a separate historical and
reproducible alphabet. It renders selected protein chains from RCSB PDB biological assembly 1
at independent scales, favoring large multimers when they improve the silhouette.

**Why.** Dense molecular surfaces show detail at wordmark sizes. Whole-chain
selections preserve subunit positions and make openings and strokes legible.

**Consequence.** Keep at least 5,000 eligible atoms per glyph and publish the PDB
accession, chain IDs, rotation, and count. Treat these drawings as letterforms with
independently fitted scales. These selected-chain rules describe this edition; the primary
Found alphabet uses all eligible protein chains and its own manifest.

**Owner.** [examples/alphabet.csv](../examples/alphabet.csv) and
[devel/render_alphabet.py](../devel/render_alphabet.py).

### Uppercase and lowercase

**Decision.** Keep uppercase and lowercase in the alphabet and support mixed-case
composition. Use Atkinson Hyperlegible Next Bold as the target and apply its
vertical metrics in the writer.

**Why.** Both cases let a wordmark retain its capitalization, and the shared
baseline preserves distinctions such as the descenders on p and q.

**Consequence.** Provide both glyph sets. Preserve each molecular view's aspect
ratio when fitting its height to the reference letter.

**Owner.** [devel/alphabet_words.py](../devel/alphabet_words.py) and
[examples/alphabet_words.html](../examples/alphabet_words.html).

### Offline wordmark palettes

**Decision.** Offer Multicolor as the default writer palette, Ocean and coral as
an approximate logo palette, and One ink with a color picker. Keep the standard
multicolor sample separate from the custom wordmark.

**Why.** Multicolor shows the protein letterforms clearly, while a restrained
palette makes the lowercase logo composition recognizable and a single ink
supports monochrome use.

**Consequence.** Keep palette selection available offline. Prepare the optional local SVG
logos, fonts, and bundles separately from the alphabet build.

**Owner.** [Writer example](../examples/alphabet_words.html),
[wordmark generator](../devel/alphabet_words.py), and
[protein alphabet guide](PROTEIN_ALPHABET.md).

### Wordmark preview and export

**Decision.** Keep preview paper contrast and on-screen fitting separate from transparent
PNG export. Build the custom Found wordmark with the Found alphabet builder. Rebuild the
earlier selected-chain wordmark by running the logo script directly.

**Why.** Light One ink needs a contrasting preview surface, and long phrases need readable
scrolling or fitting. Each wordmark build preserves its own spacing and colors.

**Consequence.** Preserve transparent PNG output independently of preview paper and scale.
Write the Found preview to [screenshots/vosslab.webp](screenshots/vosslab.webp) and the
selected-chain preview to [screenshots/vosslab_selected.webp](screenshots/vosslab_selected.webp).

**Owner.** [examples/alphabet_words.html](../examples/alphabet_words.html),
[devel/found_alphabet.py](../devel/found_alphabet.py), and
[devel/vosslab_logo.py](../devel/vosslab_logo.py).

### Classroom examples

**Decision.** Pair a downloadable figure with a question and a reproducible command.
Keep the two nucleosome scenes identical apart from orientation.

**Why.** Instructors can teach directly from the images or customize them. Holding
colors and assembly fixed helps students follow the DNA when the viewpoint changes.

**Consequence.** Check both views together after changes to the nucleosome scene.

**Owner.** [Classroom activity](../README.md#show-dna-from-two-angles).

### Comparing molecular illustrations

**Decision.** Show both molecules at the same pixels per Angstrom first. Use independently
fitted views to compare output formats at the same canvas size.

**Why.** Independent fitting makes small molecules legible but obscures the physical size
difference. Fixed-scale and fitted views answer different questions.

**Consequence.** Keep paired previews in the same orientation, identify crops and report
measurements from native renders before WebP encoding.

**Owner.** [Comparison page](COMPARISON.md) and [plate generator](../devel/render_comparison.sh).

### SVG lighting, borders and visibility

**Decision.** Combine contact gradients with bounded, directionally weighted ambient
occlusion. Draw the silhouette, chain transitions and recessed depth lines at 1.55,
1.15 and 0.55 times the scale-dependent border width. Keep both choices independent.

**Why.** The first 320-pixel trial with up to 45% ambient darkening made the ribosome
look speckled. A second trial capped darkening at 20% and strengthened silhouette and
chain widths from 1.22 and 0.88. Visual comparison favored this combination. The
[measurements](USAGE.md#svg-measurements) show the tradeoff in darkness across scales.
These weights are illustration choices based on two structures in one orientation.

**Consequence.** Evaluate lighting and chain ownership against the full projected scene.
Use the nearest underlying disk to classify each rim interval. Preserve painter order
across chain groups. Cull only when later opaque disks cover the whole operation,
including any boundary stroke, with a one-unit inset. Compute bounds before removal.
Keep uncertain cases and compare full and reduced images after changes.

**Owner.** [SVG exporter](../src/vector.rs) and its
[visibility checks](../src/vector/visibility.rs).

### Scale-aware raster borders

**Decision.** In Goodsell mode, default to adaptive outlines and keep the reference kernels selectable. Place strokes
between adjacent samples and use pixels per Angstrom to set stroke width and depth detail.

**Why.** A fixed neighborhood can darken dense assemblies and leave thin edges on close-ups.
The 2LYZ and 1JJ2 comparisons showed more consistent near-black coverage with adaptive strokes.

At 320 pixels the original minimum stroke width left 21.93% of 1JJ2 near black.
Tapering the silhouette and subunit widths below three pixels per Angstrom and adjusting
the smoothing thresholds reduced that to 10.31%. The other five benchmark PNGs stayed
byte-identical. Keep a fully black silhouette core with fractional edge coverage.

**Consequence.** Scenes that need reference kernels set `outlines.adaptive` to false.
Adaptive mode uses one extra byte per canvas pixel. Both modes share shading,
alpha composition, trim bounds and diagnostic output.

**Owner.** [src/outlines.rs](../src/outlines.rs) and [src/render.rs](../src/render.rs).

### Vector drawing as the default

**Decision.** Render a single SVG document from the prepared scene. Save it directly
or rasterize it in process with resvg for PNG and WebP. Keep the per-pixel renderer
available as `RenderStyle::Goodsell` and `--style goodsell`.

**Why.** The vector look was preferred for classroom illustrations. In the
[eight-scene comparison](COMPARISON.md#eight-gallery-structures) vector PNG export was
faster on six scenes. Goodsell required substantially less time and memory on rhinovirus.

**Consequence.** Format and style are independent. Reject incompatible options. Keep
the same crop origin for all vector formats. Skip lighting for omitted fills while
keeping every potential shadow caster. Run reference comparisons explicitly in Goodsell
mode. The choice of renderer must stay stable across molecule sizes.

**Owner.** [Render styles](../src/render.rs), [vector geometry](../src/vector.rs)
and [SVG document](../src/svg_document.rs).

### SVG contact shadows

**Decision.** Search nearby foreground spheres in a 3D grid. Use the strongest projected
contact to orient a soft shadow within the receiving atom's fill. Quantize the direction
to eight angles and both strength and edge position to three levels for gradient reuse.

**Why.** On 1JJ2 the single-fill approach kept the silhouette unchanged and rendered much
faster than adding a translucent circle per contact.

**Consequence.** Each visible atom uses one opaque fill. The shading represents one dominant
neighbor, so several weak contacts do not accumulate. The grid and contact calculation
are independent of SVG output.

**Owner.** [contact.rs](../src/vector/contact.rs) computes contacts.
[vector.rs](../src/vector.rs) defines lighting modes and paints.

### Native licensing and reference lifetime

**Decision.** Implement the documented mathematics and behavior as new native Rust code under
[LICENSE.AGPL-3.0](../LICENSE.AGPL-3.0), with scientific attribution in
[REFERENCE_SPEC.md](REFERENCE_SPEC.md).
The legacy Fortran is a temporary development reference and comparison oracle.

**Why.** The user's 2026-11-11 amendment specifies an AGPL reimplementation and deletion of the
old code when done. The reference was inspected; this is not a clean-room claim.

**Consequence.** After final fidelity evidence, delete legacy source and compiled copies,
including oracle output copies. Preserve images, hashes, commands, and provenance. Developer
regeneration may fetch a temporary upstream snapshot; end users need no legacy code or Fortran.
If copied upstream code is ever distributed, preserve its applicable license and notices.

**Owner.** The dated amendment in
[goodsell_native.md](archive/goodsell_native.md) and
[Cargo.toml](../Cargo.toml).

### Single-crate root layout

**Decision.** Keep `Cargo.toml`, `Cargo.lock`, and `src/` at the repository root.

**Why.** The user's 2026-11-11 layout preference removes an unnecessary `oxillustrate/` layer
from this single-crate repository.

**Consequence.** Run Cargo commands from the repository root; keep package `oxillustrate` and
binary `illustrate` names. Generated builds use root `target/`.

**Owner.** [Cargo.toml](../Cargo.toml) and
[goodsell_contract.md](active_plans/decisions/goodsell_contract.md).

### Owned synchronous rendering pipeline

**Decision.** Expose `load_structure`, `prepare_scene`, and `render` through the root library,
with owned `Structure`, `Scene`, and `RenderedImage` values. The CLI calls the same pipeline.

**Why.** Separate parsing, molecular selection, and pixel mathematics without requiring callers
to depend on parser-library types or a running application.

**Consequence.** Render local coordinates offline or fetch an entry through the optional RCSB
loading operation. Preserve
author/label namespaces and stable source identity across assembly expansion and scene preparation.

**Owner.** [src/lib.rs](../src/lib.rs) and
[goodsell_contract.md](active_plans/decisions/goodsell_contract.md).

### Deterministic source corrections

**Decision.** D1 initializes background/scratch state and flat-depth fog; D3 uses physical maximum
radius plus one Angstrom for native automatic depth burial.

**Why.** Undefined legacy state and mixed-unit automatic centering cannot define portable native
behavior. Preserve the remaining source equations and operation order.

**Consequence.** Compare oracle depth only with explicitly matched camera centers, and record
corrected-reference provenance separately from unmodified legacy observations.

**Owner.** [REFERENCE_SPEC.md](REFERENCE_SPEC.md) and
[goodsell_oracle.md](active_plans/reports/goodsell_oracle.md).

### Stable structural subunit identity

**Decision.** D10 uses stable structural chain identity for subunit outlines, including a chain's
hetero atoms, instead of the legacy counter that increments when adjacent input chain labels change.

**Why.** Hemoglobin HEM records follow all protein records and repeat chains A-D. The old counter
creates separate subunits for hemes belonging to those same chains, adding internal black arcs.

**Consequence.** Preserve the stable identity correction without a compatibility setting. Matched
hemoglobin geometry remains exact in silhouette; subunit-only output deliberately differs.

**Owner.** [goodsell_fidelity.md](active_plans/reports/goodsell_fidelity.md) and
[src/scene_preparation.rs](../src/scene_preparation.rs).

### Preserve PDBx coordinate precision

**Decision.** D11 converts original PDBx/mmCIF category rows directly through the shared atom-table
path used by XML, removing the synthetic pdbtbx coordinate roundtrip.

**Why.** The roundtrip changed `-3.361` into `-3.3609999999999998` and then rejected valid real
structures as a coordinate-validation disagreement. It also added avoidable projection work.

**Consequence.** Validate the original fields once while preserving their parsed values and full
identity. Real RCSB 2HHB, 1LMB, and 1CWP inputs load; a decimal-coordinate regression covers the
observed failure. Do not reintroduce a second parser projection as validation.

**Owner.** [src/cif_input.rs](../src/cif_input.rs) and [src/atom_table.rs](../src/atom_table.rs).

### Defer unmeasured raster optimizations

**Decision.** Keep the current single traversal of prepared spheres; defer persistent tile binning
and threading until a measured workload demonstrates a raster bottleneck.

**Why.** On the measured 800 x 800 hemoglobin, protein/DNA, and expanded 227040-sphere virus
assembly, raster takes 2.9-7.3% of public render time. Added indexing/concurrency does not address
the dominant measured work.

**Consequence.** Retain reproducible phase timings and revisit this choice when larger workloads
justify the implementation and maintenance cost; make no general performance extrapolation.

**Owner.** [goodsell_fidelity.md](active_plans/reports/goodsell_fidelity.md).

M12 evidence: raster accounts for 2.9-7.3% of measured public render time, so the approved plan
now explicitly defers tile binning and threading until a measured workload justifies them.

### Transparent defaults and native image formats

**Decision.** Background is an optional RGB value: absent/null is transparent and an explicit
color is opaque. One `--background transparent|white|black` option overrides JSON. Keep RGB pixels
and optional straight alpha in the owned image; choose PNG or WebP by output extension.

**Why.** Slide and poster reuse benefits from transparency. Optional color preserves existing
RGB scene files without separate color/opacity settings. Use libwebp at quality 90 to keep
slide decks and previews small while preserving alpha. The image crate supplies exact RGB
and alpha for explicit `--lossless` exports. Both paths write EXIF resolution.

**Consequence.** Atom pixels are opaque. Outline-only pixels carry black and outline coverage as
alpha, rather than a white matte. Both encoders share atomic replacement and buffer validation.
Rust callers provide `Some(rgb)` for opaque backgrounds and `alpha: None` for opaque RGB images.

**Owner.** [settings.rs](../src/settings.rs), [render.rs](../src/render.rs), and
[rendered_image.rs](../src/rendered_image.rs). Encoder capabilities:
[image WebP encoder](https://docs.rs/image/latest/image/codecs/webp/struct.WebPEncoder.html).

### Print resolution and content trimming

**Decision.** Default to 300 dpi and trim the finished image to atom/outline coverage with three
pixels of available padding. Expose `--dpi`; JSON remains optional and can save DPI alongside
appearance settings. Trimming is unconditional. Keep one JSON scene format and native SVG, PNG and WebP output.

**Why.** Print placement needs resolution metadata and enough raster pixels. Coverage-based
trimming retains white atoms on white backgrounds and faint alpha outlines. Existing pixel
dimensions already express print size without another units parser or resampling stage. The
user's correction removes the trim toggle: adding whitespace afterward is easy.

**Consequence.** DPI is metadata, independent of pixel count and molecular scale. Final dimensions
can be smaller than the requested canvas; page margins are added afterward. PNG writes pHYs
resolution and sRGB; WebP writes EXIF inch resolution. Diagnostic/reference passes keep full
canvas coordinates. SVG, YAML, PDF, CMYK separation, and bleed/page layout are outside this
version: PNG supplies a lossless transparent raster for the user's publishing application.

**Owner.** [settings.rs](../src/settings.rs), [render.rs](../src/render.rs),
[rendered_image.rs](../src/rendered_image.rs), and [USAGE.md](USAGE.md).

### Cropped frame registration

**Decision.** Preserve unconditional trimming and the existing `render` API. Add
`render_with_bounds` returning the same owned image plus `[left, top]` from the native crop.
Optional CLI `--metadata PATH` writes `canvas: [width, height]` and `crop_origin: [left, top]`.

**Why.** Animation consumers need exact canvas registration after trimming. Reusing the actual
crop bounds avoids recentering drift and repeated geometry or alpha-bound calculations.

**Consequence.** Consumers restore placement by pasting at the reported origin without scaling,
using the declared canvas and a consistent scene framing. Image types, pixels, defaults, and
struct-literal callers remain compatible. Sidecar errors fail the command; a saved image can
already exist because image and metadata are separate files.

**Owner.** [render.rs](../src/render.rs), [command_line.rs](../src/command_line.rs), and
[USAGE.md](USAGE.md).

### Direct RCSB coordinate loading

**Decision.** `--pdb ID` and `load_pdb` fetch mmCIF from a fixed RCSB HTTPS endpoint. Use the
synchronous `ureq` client, verified TLS, no redirects, a 60-second timeout, and a 1 GiB body limit.
Parse in memory using the existing CIF adapter; write no coordinate cache.

**Why.** A known accession should reach a molecular image without curl. mmCIF preserves modern
identifiers and assembly operations. This single-entry workflow needs no async runtime, arbitrary
URL support, cache policy, or retry controls.

**Consequence.** Validate legacy and extended accession syntax before networking. Report transport,
HTTP, and parse causes with the accession; leave existing output intact on failure. Local input
remains offline. The vossvolvox-rust Python downloader was a read-only behavior reference.

**Owner.** [pdb_download.rs](../src/pdb_download.rs) and
[command_line.rs](../src/command_line.rs). Endpoint contract:
[RCSB file downloads](https://www.rcsb.org/docs/programmatic-access/file-download-services).
