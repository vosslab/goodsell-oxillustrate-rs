#!/usr/bin/env python3
"""Build printable and web protein alphabet sheets. Run from the repository root."""

# Standard library
import csv
import string
import argparse
import pathlib

# PIP3 modules
import PIL.Image
import PIL.ImageOps
import PIL.ImageDraw
import PIL.ImageFont


PAGE_SIZE = (4800, 3400)
PREVIEW_WIDTH = 1920
MARGIN = 187
GRID_TOP = 508
COLUMNS = 7
CARD_WIDTH = 598
CARD_HEIGHT = 638
COLUMN_GAP = 40
ROW_GAP = 33

PAPER = "#f4f1ea"
INK = "#182934"
TEXT = "#44545a"
RULE = "#d9dcd5"

CHAIN_LABELS = {
	"all": "All protein chains",
	"selected": "Selected chains",
}


#============================================
def parse_args() -> argparse.Namespace:
	"""Parse the local path to the Atkinson Hyperlegible Next variable font."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("font", type=pathlib.Path, help="Atkinson Hyperlegible Next variable TTF")
	args = parser.parse_args()
	return args


#============================================
def load_index(path: pathlib.Path) -> dict[str, dict[str, str]]:
	"""Read the renderer's manifest and verify it contains both complete alphabets."""
	with path.open(encoding="utf-8", newline="") as handle:
		rows = list(csv.DictReader(handle))
	entries = {row["glyph"]: row for row in rows}
	if len(rows) != len(string.ascii_letters) or set(entries) != set(string.ascii_letters):
		raise ValueError(f"{path} must have one row for each uppercase and lowercase letter")
	return entries


#============================================
def load_fonts(path: pathlib.Path) -> dict[str, PIL.ImageFont.FreeTypeFont]:
	"""Create the poster's text styles from the font's variable weight axis."""
	styles = {
		"title": (193, 700),
		"deck": (57, 400),
		"case": (50, 700),
		"range": (95, 700),
		"glyph": (80, 700),
		"name": (38, 700),
		"detail": (37, 400),
		"key_title": (68, 700),
		"key": (48, 400),
	}
	fonts = {}
	for name, (size, weight) in styles.items():
		font = PIL.ImageFont.truetype(str(path), size)
		if font.getname()[0] != "Atkinson Hyperlegible Next":
			raise ValueError(f"{path} must be the Atkinson Hyperlegible Next variable font")
		font.set_variation_by_axes([weight])
		fonts[name] = font
	return fonts


#============================================
def draw_molecular_card(
	poster: PIL.Image.Image,
	position: tuple[int, int],
	image_path: pathlib.Path,
) -> None:
	"""Fit an unchanged molecular rendering to the card's image area."""
	x, y = position
	draw = PIL.ImageDraw.Draw(poster)
	draw.rounded_rectangle(
		(x, y, x + CARD_WIDTH, y + CARD_HEIGHT),
		radius=19, fill="#ffffff", outline=RULE, width=2,
	)
	with PIL.Image.open(image_path) as image:
		if image.mode != "RGBA" or image.getbbox() is None:
			raise ValueError(f"{image_path} must be a visible RGBA rendering")
		view = PIL.ImageOps.contain(image, (CARD_WIDTH - 54, 425), PIL.Image.Resampling.LANCZOS)
	left = x + (CARD_WIDTH - view.width) // 2
	top = y + 24 + (425 - view.height) // 2
	poster.paste(view, (left, top), view)
	draw.line((x + 24, y + 472, x + CARD_WIDTH - 24, y + 472), fill=RULE, width=2)


#============================================
def draw_tile(
	poster: PIL.Image.Image,
	position: tuple[int, int],
	entry: dict[str, str],
	image_path: pathlib.Path,
	fonts: dict[str, PIL.ImageFont.FreeTypeFont],
	tint: str,
) -> None:
	"""Compose one molecular view with its printed letter and source data."""
	draw_molecular_card(poster, position, image_path)
	draw = PIL.ImageDraw.Draw(poster)
	x, y = position
	badge = (x + 24, y + 490, x + 112, y + 614)
	draw.rounded_rectangle(badge, radius=12, fill=tint)
	glyph = entry["glyph"]
	glyph_font = fonts["glyph"]
	glyph_left, glyph_top, glyph_right, glyph_bottom = glyph_font.getbbox(glyph)
	# Center the visible letter rather than its font advance or line box.
	glyph_x = (badge[0] + badge[2] - glyph_left - glyph_right) // 2
	glyph_y = (badge[1] + badge[3] - glyph_top - glyph_bottom) // 2
	draw.text((glyph_x, glyph_y), glyph, fill=INK, font=glyph_font)

	caption_x = x + 132
	name = entry["name"]
	name_font = fonts["name"]
	caption_width = x + CARD_WIDTH - 24 - caption_x
	while name_font.getbbox(name, anchor="lt")[2] > caption_width:
		name_font = name_font.font_variant(size=name_font.size - 1)
		name_font.set_variation_by_axes([700])
	draw.text((caption_x, y + 491), name, fill=INK, font=name_font, anchor="lt")
	atoms = int(entry["atoms"])
	details = f"{entry['pdb']}  \u00b7  {atoms:,} atoms"
	draw.text((caption_x, y + 537), details, fill=TEXT, font=fonts["detail"], anchor="lt")
	chains = CHAIN_LABELS[entry["selection"]]
	draw.text((caption_x, y + 583), chains, fill=TEXT, font=fonts["detail"], anchor="lt")


#============================================
def draw_key(
	draw: PIL.ImageDraw.ImageDraw,
	position: tuple[int, int],
	fonts: dict[str, PIL.ImageFont.FreeTypeFont],
	accent: str,
	tint: str,
	*,
	found: bool = False,
) -> None:
	"""Fill the two final grid spaces with a guide to the labels and scale."""
	x, y = position
	width = CARD_WIDTH * 2 + COLUMN_GAP
	draw.rounded_rectangle((x, y, x + width, y + CARD_HEIGHT), radius=19, fill=tint)
	x += 54
	draw.text((x, y + 62), "Reading the views", fill=accent, font=fonts["key_title"], anchor="lt")
	if found:
		lines = (
			(168, "PDB codes identify entries in the Protein"),
			(226, "Data Bank. Counts give the number of"),
			(284, "deposited protein heavy atoms in the view."),
			(399, "Every modeled protein chain is included."),
			(522, "Each letter is shown at its own scale."),
		)
	else:
		lines = (
			(168, "PDB codes identify entries in the Protein"),
			(226, "Data Bank. Counts give the number of"),
			(284, "protein atoms used to render each view."),
			(374, "Some views use all protein chains from the"),
			(432, "assembly. Others use a selection of chains."),
			(522, "Each letter is shown at its own scale."),
		)
	for offset, text in lines:
		draw.text((x, y + offset), text, fill=INK, font=fonts["key"], anchor="lt")


#============================================
def make_page(
	fonts: dict[str, PIL.ImageFont.FreeTypeFont],
	category: str,
	case_mark: str,
	accent: str,
	*,
	found: bool = False,
) -> PIL.Image.Image:
	"""Draw the shared poster heading and credits around the card area."""
	poster = PIL.Image.new("RGB", PAGE_SIZE, PAPER)
	draw = PIL.ImageDraw.Draw(poster)
	right = PAGE_SIZE[0] - MARGIN
	draw.line((MARGIN, 98, right, 98), fill=RULE, width=3)
	draw.line((MARGIN, 98, MARGIN + 630, 98), fill=accent, width=8)
	if found:
		title = "The found protein alphabet"
		deck = "Letter-shaped views of all modeled protein chains in PDB biological assembly 1."
	else:
		title = "The protein alphabet"
		deck = "Real protein structures in letter-shaped views."
	draw.text((MARGIN, 155), title, fill=INK, font=fonts["title"], anchor="lt")
	draw.text((MARGIN, 388), deck, fill=TEXT, font=fonts["deck"], anchor="lt")
	draw.text((right, 161), category, fill=accent, font=fonts["case"], anchor="rt")
	draw.text((right, 229), case_mark, fill=INK, font=fonts["range"], anchor="rt")

	draw.line((MARGIN, 3236, right, 3236), fill=RULE, width=3)
	draw.text(
		(MARGIN, 3280), "Illustrations by Neil R. Voss  \u00b7  CC BY 4.0",
		fill=TEXT, font=fonts["detail"], anchor="lt",
	)
	draw.text(
		(right, 3280), "Letter targets in Atkinson Hyperlegible Next Bold",
		fill=TEXT, font=fonts["detail"], anchor="rt",
	)
	return poster


#============================================
def card_position(index: int) -> tuple[int, int]:
	"""Find the top left corner of a card in reading order."""
	row, column = divmod(index, COLUMNS)
	x = MARGIN + column * (CARD_WIDTH + COLUMN_GAP)
	y = GRID_TOP + row * (CARD_HEIGHT + ROW_GAP)
	return x, y


#============================================
def molecular_image(data_dir: pathlib.Path, letter: str) -> pathlib.Path:
	"""Locate a rendered letter in the directory for its case."""
	directory = "upper" if letter.isupper() else "lower"
	path = data_dir / directory / f"{letter}.png"
	return path


#============================================
def make_poster(
	data_dir: pathlib.Path,
	entries: dict[str, dict[str, str]],
	fonts: dict[str, PIL.ImageFont.FreeTypeFont],
	letter_case: str,
	*,
	found: bool = False,
) -> PIL.Image.Image:
	"""Draw a seven-column comparison sheet for one case of the alphabet."""
	if letter_case == "uppercase":
		letters = string.ascii_uppercase
		accent, tint = "#14635b", "#e6f0eb"
	else:
		letters = string.ascii_lowercase
		accent, tint = "#554781", "#ede9f5"
	letter_range = f"{letters[0]}\u2013{letters[-1]}"
	poster = make_page(fonts, letter_case.capitalize(), letter_range, accent, found=found)
	for index, letter in enumerate(letters):
		image_path = molecular_image(data_dir, letter)
		draw_tile(poster, card_position(index), entries[letter], image_path, fonts, tint)
	draw = PIL.ImageDraw.Draw(poster)
	draw_key(draw, card_position(len(letters)), fonts, accent, tint, found=found)
	return poster


#============================================
def build_posters(
	data_dir: pathlib.Path,
	fonts: dict[str, PIL.ImageFont.FreeTypeFont],
	previews: pathlib.Path,
	*,
	found: bool = False,
) -> None:
	"""Save both print sheets and their web previews for one alphabet."""
	entries = load_index(data_dir / "index.csv")
	if found and any(entry["selection"] != "all" for entry in entries.values()):
		raise ValueError("The found alphabet sheets require all protein chains for every letter")
	if found:
		preview_names = ("found_uppercase.webp", "found_lowercase.webp")
	else:
		preview_names = ("protein_alphabet.webp", "protein_alphabet_lowercase.webp")
	previews.mkdir(parents=True, exist_ok=True)
	preview_size = (PREVIEW_WIDTH, round(PAGE_SIZE[1] * PREVIEW_WIDTH / PAGE_SIZE[0]))
	for letter_case, preview_name in zip(("uppercase", "lowercase"), preview_names, strict=True):
		poster = make_poster(data_dir, entries, fonts, letter_case, found=found)
		poster.save(data_dir / f"{letter_case}.png", dpi=(300, 300))
		preview = poster.resize(preview_size, PIL.Image.Resampling.LANCZOS)
		preview.save(previews / preview_name, quality=90)


#============================================
def main() -> None:
	"""Build the original protein alphabet sheets from the repository root."""
	args = parse_args()
	fonts = load_fonts(args.font)
	build_posters(pathlib.Path("output/protein_type"), fonts, pathlib.Path("docs/screenshots"))


if __name__ == "__main__":
	main()
