# The protein alphabet

Open `output/found_letters/write.html` in your browser to write with proteins. You can copy
that single file to another computer and use it offline. If you are starting from a checkout,
[build the alphabet](#build-the-alphabet) to generate the writer.

![Blue, teal, and coral proteins spelling vosslab](screenshots/vosslab.webp)

Find the structure and paper behind each letter in
[PROTEIN_ALPHABET_SOURCES.md](PROTEIN_ALPHABET_SOURCES.md). Explore Mark Howarth's alphabet
and other ways to write with molecules in
[OTHER_PROTEIN_ALPHABETS.md](OTHER_PROTEIN_ALPHABETS.md).

## Try a word

- Type **Ubuntu** to see two different structures for **U** and **u** in one word.
- Type **bdpq** to see four views of the same mouse IgG2a antibody.
  [IgG2a (1IGT)](https://www.rcsb.org/structure/1IGT)
- Type **WOW**, then turn the word upside down to read **MOM**. The **W** and **M** are
  half-turn views of BurrH. The flagellar LP ring keeps the **O** round.
  [BurrH (4CJ9)](https://www.rcsb.org/structure/4CJ9)
  [Flagellar LP ring (7BGL)](https://www.rcsb.org/structure/7BGL)
- See [eight playful specimens](screenshots/found_words.webp), including **fuzzy fox**,
  **PIZZA**, and **Unusual**.

![The word WOW and its half-turn reading MOM](screenshots/found_wow_mom.webp)

Enter up to 60 characters using English letters and spaces. Choose **As typed**,
**lowercase**, or **UPPERCASE** and use **Spacing** to move the letters closer or farther
apart. For long lines, scroll sideways or choose **Fit to width** to see the whole word.

Choose **Multicolor** for the alphabet colors, **Ocean and coral** for the wordmark palette,
or **One ink** for a color you choose. **One ink** picks light or dark preview paper for
contrast. Open **Which proteins?** to see the name, PDB link, atom count, and chain count
for each distinct letter in your text. **Download PNG** saves your word with a transparent
background. The writer and PNG export work offline, and the PDB links open online.

## See the alphabet

Every uppercase and lowercase pair shares a baseline. The writer scales each molecular view
to the height of upright Atkinson Hyperlegible Next Bold (700), including descenders, so
uppercase and lowercase letters keep their proportional heights. Each molecule has its own
scale. [Braille Institute font family](https://www.brailleinstitute.org/freefont/)

![All 26 uppercase and lowercase protein letter pairs, aligned on shared baselines with PDB IDs](screenshots/found_pairs.webp)

The [found_uppercase.webp](screenshots/found_uppercase.webp) and
[found_lowercase.webp](screenshots/found_lowercase.webp) sheets show atom counts for each letter.

Capital **U** comes from DOCK11 bound to Cdc42 with the G15A mutation. Lowercase **u** comes
from the human TLR3 ectodomain. In the earlier selected-chain edition, both letters use
a VEGF-B complex with two antibody fragments. Its capital **U** has a notch at the bottom.
[DOCK11 and Cdc42 (22VE)](https://www.rcsb.org/structure/22VE)
[Human TLR3 (2A0Z)](https://www.rcsb.org/structure/2A0Z)
[VEGF-B and antibody fragments (2VWE)](https://www.rcsb.org/structure/2VWE)

![Earlier U from 2VWE, all-chain U from 22VE, and all-chain u from 2A0Z above the word Ubuntu](screenshots/found_u_pair.webp)

## How the letters are found

Each letter is a view of all eligible protein chains in biological assembly 1 from the
Protein Data Bank. The 52 letters draw on 42 PDB entries, and each entry appears in just
one case. The silhouettes come from the deposited coordinates and the chosen viewing angles.
For **i** and **j**, gaps in the modeled coordinates of an engineered, stabilized Lpt transport
bridge leave the dots separate. Some letters are easier to spot in a word. The two lobes of
the ciliary doublet **B**, for example, give it the look of an **8**.
[Lpt transport bridge (9P7P)](https://www.rcsb.org/structure/9P7P)
[Ciliary doublet (6U42)](https://www.rcsb.org/structure/6U42)

Each letter has at least 5,000 eligible heavy atoms, including atoms hidden in projection.
[devel/render_alphabet.py](../devel/render_alphabet.py) retains model 1 `ATOM` records with
positive occupancy and alternate location `.`, `?`, or `A`. It includes atoms from the
20 standard amino acids plus selenocysteine and pyrrolysine and excludes H, D, and T. The
view covers the modeled protein portion of the deposit. Some deposits cover domains,
engineered constructs, or only part of a larger complex.

The comparison shows what happens to the earlier **v**, **s**, and **a** when the omitted
chains come back. The gray chains fill in parts of those silhouettes. The right column
shows the new letters found in other assemblies.

![Earlier selected-chain v, s, and a, the same assemblies with omitted chains restored in gray, and new all-chain letters](screenshots/found_comparison.webp)

## Build the alphabet

From the repository root, use Rust and Cargo for the native renderer and Python 3, Pillow,
and curl for the alphabet build. Download the upright Atkinson Hyperlegible Next variable
TTF and set `alphabet_font` to its local path. The builder downloads any missing RCSB
assembly coordinates into `output/survey/structures/`.
[INSTALL.md](INSTALL.md)
[Atkinson Hyperlegible Next variable TTF](https://github.com/google/fonts/blob/main/ofl/atkinsonhyperlegiblenext/AtkinsonHyperlegibleNext%5Bwght%5D.ttf)

```bash
cargo build --release --locked
alphabet_font='/path/to/AtkinsonHyperlegibleNext[wght].ttf'
source source_me.sh && python3 devel/found_alphabet.py "$alphabet_font"
```

The command writes `write.html`, the 300 dpi `pairs.png`, `uppercase.png`, and `lowercase.png`
print sheets, and the transparent `vosslab.png` logo to `output/found_letters/`. The writer
opens with **vosslab** in **Multicolor**, also saved as `sample.png`. The command writes
each glyph's filtered coordinates, scene JSON, and PNG to `upper/` or `lower/`. The
generated `index.csv` records chain IDs and atom counts. The input manifest records each
PDB accession, viewing angles, and color. [examples/alphabet_found.csv](../examples/alphabet_found.csv)

The featured **vosslab** wordmark has its own spacing and colors. In order, it uses a
retromer arch (**v**, 7BLR), a cytolysin A pore (**o**, 6MRT), an IKK-beta dimer (both
**s** letters, 4KIK), an alpha-actinin rod (**l**, 1HCI), a CRM1 export receptor (**a**,
4FGV), and the IgG2a antibody (**b**, 1IGT). [PROTEIN_ALPHABET_SOURCES.md](PROTEIN_ALPHABET_SOURCES.md)

### Optional local extras

Local bundles may be present as `output/vosslab_found.zip` and
`output/vosslab_found_sources.zip`. The extra assets are prepared separately from the
alphabet build. Look in `output/found_letters/` for `wow_mom.png`, `vosslab_turn.mp4`,
`fonts/vosslab_found.ttf`, `fonts/vosslab_found_color.ttf`, and the SVG wordmarks
`logos/vosslab.svg`, `logos/vosslab_compact.svg`, and `logos/vosslab_one_ink.svg`.
The color font uses the `sbix` table. Use the outline font for smaller text. On macOS, some
color-font pairs touch at 16 px, while 24 px and above work better.

## Earlier selected-chain edition

The earlier edition also uses views made by selecting whole protein chains. Its manifest
records the selected chains and angles, and the same reference font sets the layout.
[examples/alphabet.csv](../examples/alphabet.csv)

![Earlier vosslab wordmark with selected-chain letter views](screenshots/vosslab_selected.webp)

Build the native CLI and set `alphabet_font` as above. Then run these commands to recreate
`output/protein_type/`, including its offline `write.html`, sample, print sheets, glyphs,
and the featured `logos/vosslab_lower_matched.png`.

```bash
source source_me.sh && python3 devel/render_alphabet.py
source source_me.sh && python3 devel/alphabet_posters.py "$alphabet_font"
source source_me.sh && python3 devel/alphabet_words.py "$alphabet_font"
source source_me.sh && python3 devel/vosslab_logo.py
```

Optional local archives are `output/vosslab_kit.zip` for the writer, logos, and fonts and
`output/vosslab_protein_alphabet.zip` for the full kit with print sheets, coordinates,
and scenes. See the earlier sheets and comparison for the selected-chain views.
[screenshots/protein_alphabet.webp](screenshots/protein_alphabet.webp)
[screenshots/protein_alphabet_lowercase.webp](screenshots/protein_alphabet_lowercase.webp)
[screenshots/protein_alphabet_comparison.webp](screenshots/protein_alphabet_comparison.webp)

To make an editable SVG of the earlier **Q**, pass its coordinates and scene to
`illustrate`. Change `orientation` in a copy of the scene JSON to try another angle.
[USAGE.md](USAGE.md#scene-settings)

```bash
./target/release/illustrate output/protein_type/upper/Q.cif.gz \
  --scene output/protein_type/upper/Q.json -o output/protein_type/Q.svg
```

## Credit the illustrations

Credit the original research groups using the papers listed for each PDB entry.
Credit the molecular illustrations to Neil R. Voss, goodsell-oxillustrate-rs.
[PROTEIN_ALPHABET_SOURCES.md](PROTEIN_ALPHABET_SOURCES.md)
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
