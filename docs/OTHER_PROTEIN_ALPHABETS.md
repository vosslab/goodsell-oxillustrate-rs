# Other protein alphabets

Try **WOW** in the all-chain writer. Turn it upside down and it reads **MOM**.
The **M** and **W** are half-turn views of the DNA-binding protein BurrH. The **O**
looks down the axis of the 78-chain *Salmonella* flagellar LP ring, which has
26-fold rotational symmetry.
[BurrH (4CJ9)](https://www.rcsb.org/structure/4CJ9)
[Flagellar LP ring (7BGL)](https://www.rcsb.org/structure/7BGL)

Both editions use Atkinson Hyperlegible Next Bold as the visual target for 52
uppercase and lowercase letters. The all-chain edition uses every eligible protein
chain in each assembly. The earlier edition also uses views made from selected whole
chains. See the writer and both sets of letters in [PROTEIN_ALPHABET.md](PROTEIN_ALPHABET.md).

## Start with Howarth's letters

In 2015, Mark Howarth searched the Protein Data Bank (PDB) by hand for structures that looked
like capital letters. His ribbon cartoons follow the paths of the protein chains. Look for the
hole that DNA gyrase encloses in **A** or the ring that cytolysin A makes in **O**.
[Howarth Lab's alphabet](https://www.howarthgroup.org/alphabet)

The table lists the PDB entries from Howarth's alphabet that either edition uses.
We render each view from PDB assembly coordinates.
[Howarth's supplementary table (PDF)](https://www.howarthgroup.org/publications_htm_files/AlphabetNSMBmerge.pdf#page=3)

| Howarth's capital | PDB entry | All-chain letters | Selected-chain letters |
| --- | --- | --- | --- |
| A | [3IFZ](https://www.rcsb.org/structure/3IFZ) | A | A |
| F | [3J04](https://www.rcsb.org/structure/3J04) | F | F |
| G | [4U48](https://www.rcsb.org/structure/4U48) | G | G |
| O | [2WCD](https://www.rcsb.org/structure/2WCD) | | O, o |
| S | [2OT8](https://www.rcsb.org/structure/2OT8) | S | |
| U | [2VWE](https://www.rcsb.org/structure/2VWE) | | U, u |
| W | [4CJ9](https://www.rcsb.org/structure/4CJ9) | M, W | w |
| X | [1W3B](https://www.rcsb.org/structure/1W3B) | N, X | X, x |
| Y | [1IGT](https://www.rcsb.org/structure/1IGT) | b, d, p, q | Y |

Six all-chain capitals use Howarth's PDB entry for the same letter (**A**, **F**, **G**,
**S**, **W**, **X**). Seven of his entries supply 12 all-chain letters in total.
[examples/alphabet_found.csv](../examples/alphabet_found.csv)

Seven selected-chain capitals use his entry for the same letter (**A**, **F**, **G**,
**O**, **U**, **X**, **Y**). Four lowercase letters also use his entries (**o**, **u**,
**w**, **x**), bringing the total to 11 letters from eight entries.
[examples/alphabet.csv](../examples/alphabet.csv)

The all-chain lowercase **o** and Howarth's **O** both show a 12-subunit cytolysin A pore
from separate PDB entries.
[All-chain o (6MRT)](https://www.rcsb.org/structure/6MRT)
[Howarth's O (2WCD)](https://www.rcsb.org/structure/2WCD)

### The earlier Wow

In the selected-chain edition, the opening **W** came from chains in a light-harvesting
phycobilisome. The **o** used the cytolysin A ring from Howarth's **O**, and the closing **w**
used the BurrH protein from his **W**.
[Phycobilisome (6KGX)](https://www.rcsb.org/structure/6KGX)
[Cytolysin A (2WCD)](https://www.rcsb.org/structure/2WCD)
[BurrH (4CJ9)](https://www.rcsb.org/structure/4CJ9)

![The selected-chain edition spells Wow with three different PDB entries.](screenshots/protein_wow.webp)

## Ways to write words

- **NIH/NIGMS Protein Alphabet.** The 2020 launch invited readers to try a name or any two
  words in Howarth's letterforms.
  [NIH Protein Alphabet](https://nigms.nih.gov/education/Pages/Protein-Alphabet)
  [2020 launch post](https://nigms.nih.gov/biobeat/2020/10/see-your-name-with-our-interactive-protein-alphabet)
- **pdbwords.** Kresten Lindorff-Larsen wrote the original program in 2015. The i-VRESSE web
  version adds digits to Howarth's letters. You can rotate words in 3D and export PNGs
  or MolViewSpec scenes.
  [pdbwords app](https://i-vresse.github.io/pdbwords/)
  [Project documentation](https://github.com/i-VRESSE/pdbwords#rendering-and-export)
- **Protein drop caps.** Matteo Ferla used Howarth's alphabet in a 2018 JavaScript and CSS project
  that starts a paragraph with a large illustrated initial.
  [August 2018 posts](https://blog.matteoferla.com/2018/08/)
  [Source code](https://github.com/matteoferla/protein_alphabet_dropcaps)
- **Soutick Saha's Wolfram functions.** Published in June 2024, `ProteinImageString` lays out
  words and `CharacterProteinPlot3D` plots individual letters. Both use Howarth's PDB entries
  and turn lowercase input into capitals.
  [ProteinImageString](https://resources.wolframcloud.com/FunctionRepository/resources/ProteinImageString/)
  [CharacterProteinPlot3D](https://resources.wolframcloud.com/FunctionRepository/resources/CharacterProteinPlot3D/)

## From letters to logos

Leonora Mart&iacute;nez-N&uacute;&ntilde;ez made 15 illustrations for the 36 Days of Type
challenge, starting from Howarth's list and swapping in a yeast SNARE complex (3B5N) for **I**.
Her VIZBI 2025 logo puts a protein assembly, DNA, RNA, a dividing cell, and a genome map into
one wordmark.
[Illustration gallery](https://leonoramartinez.com/musings-of-the-protein-alphabet)
[2025 article, sections 3 and 5](https://www.frontiersin.org/journals/bioinformatics/articles/10.3389/fbinf.2025.1589122/full)

## Two other alphabet projects

- **Generate:Biomedicines' helical alphabet** illustrates computer-designed protein models
  shaped like A through Z and 0 through 9. The letter shapes were the design targets.
  [C&EN's 2023 feature](https://cen.acs.org/biological-chemistry/synthetic-biology/Chemistry-Pictures-Alpha-helical-alphabet/101/web/2023/11)
- **Chu Wai Liew's *My Little Alphabet Book of Proteins*** teaches readers about 26 protein
  structures through rhymes.
  [RCSB PDB's Education Corner](https://cdn.rcsb.org/rcsb-pdb/general_information/news_publications/newsletters/2015q4/corner.html)
