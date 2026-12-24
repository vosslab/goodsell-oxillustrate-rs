# The protein alphabet

Type a name or a short phrase in the offline writer. Try **Wow** to see the two
W shapes and find out which proteins make them in
[OTHER_PROTEIN_ALPHABETS.md](OTHER_PROTEIN_ALPHABETS.md).

![Colorful lowercase vosslab wordmark made from molecular letterforms](screenshots/vosslab.webp)

Open `output/protein_type/write.html` after [building the alphabet](#build-the-alphabet).
Enter up to 60 English letters and spaces, then adjust the case, spacing, or palette.
For long phrases, choose **Fit to width** to see the whole line or scroll sideways
to read it at a larger size. **One ink** picks light or dark preview paper for
contrast with your ink color. **Download PNG** saves the letters on a transparent
background.

**Multicolor** is the default palette for the writer and `sample.png`.
The writer's **Ocean and coral** palette takes its colors from the custom
**vosslab** wordmark above. Its two teal **s** letters use the same
light-harvesting complex.

Use the two sheets to see how your word looks in different cases. Each sheet
shows the printed letter alongside the molecular view, its PDB code, and its
atom count.

![Uppercase protein alphabet with letter targets, protein names, PDB codes, and atom counts](screenshots/protein_alphabet.webp)

![Lowercase protein alphabet with letter targets, protein names, PDB codes, and atom counts](screenshots/protein_alphabet_lowercase.webp)

The build also makes 300 dpi sheets (`uppercase.png` and `lowercase.png`) and a
colorful lowercase `sample.png` spelling **vosslab** in `output/protein_type/`.
The writer uses the letter heights and baselines of Atkinson Hyperlegible Next
Bold (700), including the descenders in lowercase.
[Braille Institute font family](https://www.brailleinstitute.org/freefont/)

## Build the featured wordmark

After `devel/render_alphabet.py`, run the wordmark builder from the repository
root. It uses the native CLI and the lowercase scenes and coordinate selections
to reproduce the featured 4198 x 1107 transparent PNG at
`output/protein_type/logos/vosslab_lower_matched.png` and refresh the transparent
README preview at `docs/screenshots/vosslab.webp`.

```bash
source source_me.sh && python3 devel/vosslab_logo.py
```

## Use the optional local files

Optional local bundles may be present as `output/vosslab_kit.zip` and
`output/vosslab_protein_alphabet.zip`. The full kit contains 52 coordinate
selections, logo scenes, and sheets.

Optional SVGs in `output/protein_type/logos/` include `vosslab_compact.svg`
(about 104 KB), `vosslab_one_ink.svg` for monochrome use, and `vosslab.svg`,
the editable seven-group version (about 36 MB). The files in
`output/protein_type/fonts/` include `vosslab_protein.ttf` for single-color
use and `vosslab_protein_color.ttf` for apps that support the sbix color table.

## Read the molecular views

Each letter projects coordinates from RCSB PDB biological assembly 1 at its own
scale. Some views include every eligible protein chain in the assembly. Others
use whole chains selected for their silhouette, including chains from viral
capsids and ciliary doublets. The dots of lowercase **i** and **j** come from
chains in the same assemblies as their stems. Chain selection and orientation
create the gaps.

Each glyph includes at least 5,000 protein atom records, including atoms hidden
in the projection. The count includes model 1 `ATOM` rows from the selected
chains with positive occupancy and alternate location `.`, `?`, or `A`. It uses
heavy atoms (elements H, D, and T are excluded) from the 20 standard amino
acids, selenocysteine, and pyrrolysine.

The 52 glyphs use 28 structures. Fifty glyphs use multiple chains, and
uppercase G and lowercase w use one chain each.

[examples/alphabet.csv](../examples/alphabet.csv) gives each accession, exact
mmCIF label chain IDs, orientation in degrees, and color. The generated
`output/protein_type/index.csv` adds the atom count for each letter.

## Compare the shapes

The [comparison sheet](screenshots/protein_alphabet_comparison.webp) pairs ten
revised capitals with our earlier alpha-carbon views adapted from Howarth's list.
Look for the clearer curves of **S** and the longer horizontal bars of **Z**.

- **C/c and S/s.** In C/c, 14 pairs of LH1 antenna subunits trace the open arc
  of a single photosynthetic core complex from *Rhodobacter sphaeroides*.
  Each S/s glyph uses 52 LH1 antenna chains from the 7VY2 dimer, with 20,548
  atom records per glyph.
  [C/c structure, Tani et al.](https://www.rcsb.org/structure/7F0L)
  [S/s structure, Tani et al.](https://www.rcsb.org/structure/7VY2)
- **O/o and Q.** O/o uses one 12-subunit cytolysin A pore from the two-ring
  assembly. In Q, three PCNA subunits make the sliding-clamp ring and one flap
  endonuclease (FEN1) forms the tail.
  [O/o structure, Mueller et al.](https://www.rcsb.org/structure/2WCD)
  [Q structure, Sakurai et al.](https://www.rcsb.org/structure/1UL1)
- **V/v.** V uses the clathrin hub, and v uses six microtubule chains from 5SYF.
  [V structure](https://www.rcsb.org/structure/6SCT)
  [v structure](https://www.rcsb.org/structure/5SYF)
- **G.** A single chain of bacterial alpha-2-macroglobulin is large enough to
  make the letter. [G structure, Wong and Dessen](https://www.rcsb.org/structure/4U48)

## Build the alphabet

From the repository root, build the release CLI and run the three builders with
Python 3, Pillow, and curl. Download the upright variable TTF and set
`alphabet_font` to its local path. The first run downloads assembly coordinates
from RCSB PDB and caches them in `output/survey/structures/`.
[INSTALL.md](INSTALL.md)
[Atkinson Hyperlegible Next variable TTF](https://github.com/google/fonts/blob/main/ofl/atkinsonhyperlegiblenext/AtkinsonHyperlegibleNext%5Bwght%5D.ttf)

```bash
cargo build --release --locked
alphabet_font='/path/to/AtkinsonHyperlegibleNext[wght].ttf'
source source_me.sh && python3 devel/render_alphabet.py
source source_me.sh && python3 devel/alphabet_posters.py "$alphabet_font"
source source_me.sh && python3 devel/alphabet_words.py "$alphabet_font"
```

The renderer writes the selected coordinates, scene JSON, and PNG for each
glyph in `output/protein_type/upper/` and `output/protein_type/lower/`.
Render the Q scene to an editable SVG with `illustrate`. Change `orientation`
in a copy of the JSON to view it from a different angle.
[USAGE.md](USAGE.md#scene-settings)

```bash
./target/release/illustrate output/protein_type/upper/Q.cif.gz \
  --scene output/protein_type/upper/Q.json -o output/protein_type/Q.svg
```

## Sources and credit

The alphabet takes inspiration from
[Soutick Saha's uppercase word function](https://resources.wolframcloud.com/FunctionRepository/resources/ProteinImageString/).

Mark Howarth curated a set of capital letters from the Protein Data Bank in
2015. Seven of our capitals use his PDB entries for the same letters, and
four lowercase letters also use entries from his set. We render the letters
afresh from PDB assembly coordinates. The NIH National Institute of General
Medical Sciences hosts a resource based on Howarth's alphabet.
[Howarth Lab protein alphabet](https://www.howarthgroup.org/alphabet)
[Say it with proteins (PDF)](https://www.howarthgroup.org/publications_htm_files/AlphabetNSMBmerge.pdf)
[NIH Protein Alphabet](https://nigms.nih.gov/education/Pages/Protein-Alphabet)

Credit the original research groups for the structures using the primary
citations on each PDB entry. Credit the molecular illustrations to Neil R. Voss,
goodsell-oxillustrate-rs, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
