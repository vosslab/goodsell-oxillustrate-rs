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

# Local modules
import alphabet_words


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
def draw_case_pair(
	poster: PIL.Image.Image,
	box: tuple[int, int, int, int],
	pair: list[tuple[str, str, PIL.Image.Image, int]],
	fonts: dict[str, PIL.ImageFont.FreeTypeFont],
	baseline: int,
	tracking: int,
) -> None:
	"""Place both views on the writing baseline with their labels below."""
	draw = PIL.ImageDraw.Draw(poster)
	left, _, right, bottom = box
	draw.rounded_rectangle(box, radius=19, fill="white", outline=RULE, width=2)
	draw.line((left + 23, baseline, right - 23, baseline), fill="#a9bdb6", width=2)
	pair_width = sum(view.width for _, _, view, _ in pair) + tracking
	label_widths = []
	for glyph, pdb, _, _ in pair:
		glyph_width = fonts["case"].getlength(glyph)
		label_width = glyph_width + 10 + fonts["detail"].getlength(pdb)
		label_widths.append((glyph_width, label_width))
	center_distance = (pair_width + tracking) / 2
	minimum_label_distance = sum(width for _, width in label_widths) / 2 + 34
	label_outset = max(0, (minimum_label_distance - center_distance) / 2)
	x = left + (right - left - pair_width) // 2
	label_y = bottom - 22
	layout = zip(pair, label_widths, (-label_outset, label_outset), strict=True)
	for (glyph, pdb, view, offset), (glyph_width, label_width), outset in layout:
		poster.paste(view, (x, baseline + offset), view)
		label_x = x + (view.width - label_width) / 2 + outset
		accent = "#14635b" if glyph.isupper() else "#554781"
		draw.text((label_x, label_y), glyph, fill=accent, font=fonts["case"], anchor="ls")
		draw.text(
			(label_x + glyph_width + 10, label_y), pdb,
			fill=TEXT, font=fonts["detail"], anchor="ls",
		)
		x += view.width + tracking


#============================================
def draw_pair_key(
	poster: PIL.Image.Image,
	box: tuple[int, int, int, int],
	fonts: dict[str, PIL.ImageFont.FreeTypeFont],
	sample: PIL.Image.Image,
) -> None:
	"""Fill the last two spaces with a label key and a writing example."""
	draw = PIL.ImageDraw.Draw(poster)
	left, top, right, bottom = box
	middle = (left + right) // 2
	draw.rounded_rectangle(box, radius=19, fill="#e6f0eb")
	draw.text(
		(left + 42, top + 46), "Reading the pairs",
		fill="#14635b", font=fonts["key_title"], anchor="lt",
	)
	lines = (
		"Each label gives the letter and its",
		"Protein Data Bank (PDB) code.",
		"Uppercase and lowercase use",
		"separate sets of PDB entries.",
	)
	for y, line in zip((139, 194, 268, 323), lines, strict=True):
		draw.text((left + 42, top + y), line, fill=INK, font=fonts["key"], anchor="lt")
	draw.rounded_rectangle((middle, top + 23, right - 23, bottom - 23), radius=15, fill="white")
	center = (middle + right - 23) // 2
	sample = sample.crop(sample.getbbox())
	sample = PIL.ImageOps.contain(sample, (right - middle - 91, 258), PIL.Image.Resampling.LANCZOS)
	poster.paste(sample, (center - sample.width // 2, top + 180 - sample.height // 2), sample)
	draw.text(
		(center, bottom - 82), "Writer sample", fill=TEXT, font=fonts["detail"], anchor="mt",
	)


#============================================
def make_pair_poster(
	data_dir: pathlib.Path,
	entries: dict[str, dict[str, str]],
	fonts: dict[str, PIL.ImageFont.FreeTypeFont],
) -> PIL.Image.Image:
	"""Show all found case pairs at one scale using the writer's layout."""
	width, height = 3400, 3800
	margin, grid_top, gap = 128, 390, 28
	columns, card_height, row_gap = 4, 432, 26
	card_width = (width - 2 * margin - (columns - 1) * gap) // columns
	poster = PIL.Image.new("RGB", (width, height), PAPER)
	art = {glyph: alphabet_words.trimmed_glyph(data_dir, glyph) for glyph in alphabet_words.ALPHABET}
	asset_sizes = {glyph: alphabet_words.glyph_thumbnail(view).size for glyph, view in art.items()}
	reference_font = alphabet_words.layout_font(pathlib.Path(fonts["glyph"].path))
	settings, metrics = alphabet_words.writing_layout(reference_font, asset_sizes)
	tracking = settings["tracking"]
	max_width = max(metrics[glyph][0] + metrics[glyph.lower()][0] + tracking
		for glyph in string.ascii_uppercase)
	ascent = min(top for _, _, top in metrics.values())
	descent = max(top + height for _, height, top in metrics.values())
	# Each pair uses the same scale, including the widest pair and longest descender.
	scale = min((card_width - 54) / max_width, (card_height - 89) / (descent - ascent))
	baseline_offset = 24 - round(ascent * scale)
	views = {}
	for glyph, (glyph_width, glyph_height, top) in metrics.items():
		offset = round(top * scale)
		view_size = (round(glyph_width * scale), round((top + glyph_height) * scale) - offset)
		view = art[glyph].resize(view_size, PIL.Image.Resampling.LANCZOS)
		views[glyph] = (view, offset)

	for index, upper in enumerate(string.ascii_uppercase):
		row, column = divmod(index, columns)
		x = margin + column * (card_width + gap)
		y = grid_top + row * (card_height + row_gap)
		box = (x, y, x + card_width, y + card_height)
		pair = [(glyph, entries[glyph]["pdb"], *views[glyph]) for glyph in upper + upper.lower()]
		draw_case_pair(poster, box, pair, fonts, y + baseline_offset, round(tracking * scale))
	row, column = divmod(len(string.ascii_uppercase), columns)
	x = margin + column * (card_width + gap)
	y = grid_top + row * (card_height + row_gap)
	right = width - margin
	sample = alphabet_words.sample_image(settings, metrics, art)
	draw_pair_key(poster, (x, y, right, y + card_height), fonts, sample)

	draw = PIL.ImageDraw.Draw(poster)
	accent = "#14635b"
	title = fonts["title"].font_variant(size=147)
	title.set_variation_by_axes([700])
	draw.line((margin, 104, right, 104), fill=RULE, width=3)
	draw.line((margin, 104, margin + 496, 104), fill=accent, width=8)
	draw.text((margin, 151), "The found protein alphabet", fill=INK, font=title, anchor="lt")
	draw.text(
		(margin, 311), "Uppercase and lowercase at their writing heights on a shared baseline.",
		fill=TEXT, font=fonts["deck"], anchor="lt",
	)
	draw.text((right, 153), "Case pairs", fill=accent, font=fonts["case"], anchor="rt")
	draw.text((right, 213), "Aa\u2013Zz", fill=INK, font=fonts["range"], anchor="rt")
	draw.line((margin, 3643, right, 3643), fill=RULE, width=3)
	draw.text(
		(margin, 3686), "Illustrations by Neil R. Voss  \u00b7  CC BY 4.0",
		fill=TEXT, font=fonts["detail"], anchor="lt",
	)
	draw.text(
		(right, 3686), "Letter targets in Atkinson Hyperlegible Next Bold",
		fill=TEXT, font=fonts["detail"], anchor="rt",
	)
	return poster


#============================================
def save_poster(
	poster: PIL.Image.Image,
	print_path: pathlib.Path,
	preview_path: pathlib.Path,
) -> None:
	"""Save a 300 dpi print PNG and the matching web preview."""
	poster.save(print_path, dpi=(300, 300))
	preview_size = (PREVIEW_WIDTH, round(poster.height * PREVIEW_WIDTH / poster.width))
	preview = poster.resize(preview_size, PIL.Image.Resampling.LANCZOS)
	preview.save(preview_path, quality=90)


#============================================
def build_posters(
	data_dir: pathlib.Path,
	fonts: dict[str, PIL.ImageFont.FreeTypeFont],
	previews: pathlib.Path,
	*,
	found: bool = False,
) -> None:
	"""Save an alphabet's print sheets and matching web previews."""
	entries = load_index(data_dir / "index.csv")
	if found and any(entry["selection"] != "all" for entry in entries.values()):
		raise ValueError("The found alphabet sheets require all protein chains for every letter")
	if found:
		preview_names = ("found_uppercase.webp", "found_lowercase.webp")
	else:
		preview_names = ("protein_alphabet.webp", "protein_alphabet_lowercase.webp")
	previews.mkdir(parents=True, exist_ok=True)
	for letter_case, preview_name in zip(("uppercase", "lowercase"), preview_names, strict=True):
		poster = make_poster(data_dir, entries, fonts, letter_case, found=found)
		save_poster(poster, data_dir / f"{letter_case}.png", previews / preview_name)
	if found:
		poster = make_pair_poster(data_dir, entries, fonts)
		save_poster(poster, data_dir / "pairs.png", previews / "found_pairs.webp")


#============================================
def main() -> None:
	"""Build the original protein alphabet sheets from the repository root."""
	args = parse_args()
	fonts = load_fonts(args.font)
	build_posters(pathlib.Path("output/protein_type"), fonts, pathlib.Path("docs/screenshots"))


if __name__ == "__main__":
	main()
