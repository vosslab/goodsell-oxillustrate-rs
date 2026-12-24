#!/usr/bin/env python3
"""Build the found protein alphabet, writer, sheets, and wordmark from the repository root."""

# Standard library
import argparse
import pathlib

# Local modules
import vosslab_logo
import alphabet_words
import render_alphabet
import alphabet_posters


#============================================
def parse_args() -> argparse.Namespace:
	"""Accept the local path to the Atkinson Hyperlegible Next variable font."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("font", type=pathlib.Path, help="Atkinson Hyperlegible Next variable TTF")
	args = parser.parse_args()
	return args


#============================================
def main() -> None:
	"""Render the found glyphs and build the products that use them."""
	args = parse_args()
	fonts = alphabet_posters.load_fonts(args.font)
	render_alphabet.render_found()
	data_dir = render_alphabet.FOUND_OUTPUT
	alphabet_words.build_writer(data_dir, args.font)
	previews = pathlib.Path("docs/screenshots")
	alphabet_posters.build_posters(data_dir, fonts, previews, found=True)
	vosslab_logo.build_found()


if __name__ == "__main__":
	main()
