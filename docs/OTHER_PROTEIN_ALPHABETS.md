# Other protein alphabets

Try **Wow** in the writer. The opening **W** comes from chains in a light-harvesting
phycobilisome ([6KGX](https://www.rcsb.org/structure/6KGX)). The **o** uses the cytolysin A
ring that Mark Howarth chose for **O** ([2WCD](https://www.rcsb.org/structure/2WCD)).
The closing **w** uses his **W**, the DNA-binding protein BurrH
([4CJ9](https://www.rcsb.org/structure/4CJ9)).

![Protein structures form W and w in Wow, with each letter coming from a different PDB structure.](screenshots/protein_wow.webp)

Our writer uses Atkinson Hyperlegible Next Bold as the visual target for 52
letterforms across both cases. [PROTEIN_ALPHABET.md](PROTEIN_ALPHABET.md)

## Start with Howarth's letters

In 2015, Mark Howarth searched the Protein Data Bank (PDB) by hand for structures that looked
like capital letters. His ribbon cartoons follow the paths of the protein chains. Look for the
hole that DNA gyrase encloses in **A** or the ring that cytolysin A makes in **O**.
[Howarth Lab's alphabet](https://www.howarthgroup.org/alphabet)

These seven capitals use the same PDB entries as Howarth's corresponding letters.

| Letter | PDB entry |
| --- | --- |
| A | [3IFZ](https://www.rcsb.org/structure/3IFZ) |
| F | [3J04](https://www.rcsb.org/structure/3J04) |
| G | [4U48](https://www.rcsb.org/structure/4U48) |
| O | [2WCD](https://www.rcsb.org/structure/2WCD) |
| U | [2VWE](https://www.rcsb.org/structure/2VWE) |
| X | [1W3B](https://www.rcsb.org/structure/1W3B) |
| Y | [1IGT](https://www.rcsb.org/structure/1IGT) |

Lowercase **u** and **x** also share entries with their capitals. In all, eight of
Howarth's PDB entries appear across eleven letters here. We render each letter afresh
from PDB assembly coordinates using our own selections and orientations.
[Howarth's supplementary table (PDF)](https://www.howarthgroup.org/publications_htm_files/AlphabetNSMBmerge.pdf#page=3)
[examples/alphabet.csv](../examples/alphabet.csv)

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
  [Project post](https://blog.matteoferla.com/2018/08/protein-dropcaps.html?m=1)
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
one wordmark. [Illustration gallery](https://leonoramartinez.com/musings-of-the-protein-alphabet)
[2025 article, sections 3 and 5](https://pmc.ncbi.nlm.nih.gov/articles/PMC12094914/)

## Two other alphabet projects

- **Generate:Biomedicines' helical alphabet** illustrates computer-designed protein models
  shaped like A through Z and 0 through 9. The letter shapes were the design targets.
  [C&EN's 2023 feature](https://cen.acs.org/biological-chemistry/synthetic-biology/Chemistry-Pictures-Alpha-helical-alphabet/101/web/2023/11)
- **Chu Wai Liew's *My Little Alphabet Book of Proteins*** teaches readers about 26 protein
  structures through rhymes.
  [RCSB PDB's Education Corner](https://cdn.rcsb.org/rcsb-pdb/general_information/news_publications/newsletters/2015q4/corner.html)
