#!/usr/bin/env python3
"""Build the selected-chain and complete-protein vosslab wordmarks."""

# Standard library
import json
import pathlib
import colorsys
import tempfile
import subprocess

# Development dependency
import PIL.Image
import PIL.ImageChops
import PIL.PngImagePlugin

# Local modules
import render_alphabet


SOURCE = pathlib.Path('output/protein_type/lower')
ILLUSTRATE = pathlib.Path('target/release/illustrate')
LOGO = SOURCE.parent / 'logos' / 'vosslab_lower_matched.png'
PREVIEW = pathlib.Path('docs/screenshots/vosslab_selected.webp')
FOUND_SOURCE = pathlib.Path('output/found_letters/lower')
FOUND_LOGO = FOUND_SOURCE.parent / 'vosslab.png'
FOUND_PREVIEW = pathlib.Path('docs/screenshots/vosslab.webp')
CREDIT = 'Molecular illustrations by Neil R. Voss, CC BY 4.0'
PADDING = 68
PREVIEW_CONTENT_WIDTH = 1440
PREVIEW_PADDING = 80

# The settled optical placement of each glyph: letter, x, y, height, and base fill.
PLACEMENTS = (
	('v',   68, 354, 668, '438EE6'),
	('o',  701, 336, 702, '2AA3DA'),
	('s', 1412, 336, 703, '27B4B0'),
	('s', 1870, 336, 703, '27B4B0'),
	('l', 2405,  68, 954, 'F67365'),
	('a', 2717, 336, 702, 'FA886B'),
	('b', 3379,  68, 970, 'FC9D76'),
)

PALETTE = {glyph: color for glyph, _, _, _, color in PLACEMENTS}

# Optical placement from the approved complete-protein proof: letter, x, y, and height.
FOUND_PLACEMENTS = (
	('v',   68, 360, 668),
	('o',  815, 338, 702),
	('s', 1531, 337, 703),
	('s', 1968, 337, 703),
	('l', 2498,  76, 954),
	('a', 2873, 338, 702),
	('b', 3447,  70, 970),
)


#============================================
def recolor_selected(scene: dict, color: str) -> None:
	"""Apply the chain tints used in the historic selected-chain wordmark."""
	rgb = tuple(channel / 255 for channel in bytes.fromhex(color))
	hue, saturation, value = colorsys.rgb_to_hsv(*rgb)
	# Neighboring chains retain distinct tones within the glyph's color family.
	variants = ((0, 1), (.014, .91), (-.013, .97), (.006, .85), (-.009, .94))
	for index, rule in enumerate(scene['atom_rules']):
		turn, shade = variants[index % len(variants)]
		tone = colorsys.hsv_to_rgb((hue + turn) % 1, saturation, value * shade)
		rule['color'] = [round(channel, 6) for channel in tone]


#============================================
def render_glyph(
	source: pathlib.Path, glyph: str, color: str, height: int, staging: pathlib.Path,
	*, use_alphabet_tints: bool,
) -> PIL.Image.Image:
	"""Render the wordmark palette with the alphabet coordinates and orientation."""
	coordinates = source / f'{glyph}.cif.gz'
	scene = json.loads((source / f'{glyph}.json').read_text(encoding='utf-8'))
	if use_alphabet_tints:
		row = {'color': color}
		row.update({axis: str(angle) for axis, angle in zip('xyz', scene['orientation'], strict=True)})
		chains = [rule['selector']['chain']['id'] for rule in scene['atom_rules']]
		scene['atom_rules'] = render_alphabet.scene_for(row, chains)['atom_rules']
	else:
		recolor_selected(scene, color)
	scene.setdefault('shadows', {})['brightness_floor'] = .86

	scene_path = staging / f'{glyph}.json'
	image_path = staging / f'{glyph}.png'
	scene_path.write_text(json.dumps(scene, allow_nan=False), encoding='utf-8')
	subprocess.run(
		[ILLUSTRATE, coordinates, '--scene', scene_path, '-o', image_path],
		check=True, stdout=subprocess.DEVNULL,
	)
	with PIL.Image.open(image_path) as source:
		if source.mode != 'RGBA':
			raise ValueError(f'{glyph}: expected an RGBA molecular render')
		bounds = source.getchannel('A').getbbox()
		if bounds is None:
			raise ValueError(f'{glyph}: empty molecular render')
		left, top, right, bottom = bounds
		if left == 0 or top == 0 or right == source.width or bottom == source.height:
			raise ValueError(f'{glyph}: molecular render touches the frame edge')
		crop = source.crop(bounds)
		width = round(crop.width * (height / crop.height))
		image = crop.resize((width, height), PIL.Image.Resampling.LANCZOS)
	return image


#============================================
def save_preview(logo: PIL.Image.Image, preview_path: pathlib.Path) -> None:
	"""Fit the wordmark to the README preview with a transparent margin."""
	content = logo.crop(logo.getchannel('A').getbbox())
	height = round(content.height * PREVIEW_CONTENT_WIDTH / content.width)
	content = content.resize((PREVIEW_CONTENT_WIDTH, height), PIL.Image.Resampling.LANCZOS)
	preview = PIL.Image.new('RGBA', (
		content.width + 2 * PREVIEW_PADDING,
		content.height + 2 * PREVIEW_PADDING,
	))
	preview.alpha_composite(content, (PREVIEW_PADDING, PREVIEW_PADDING))
	preview_path.parent.mkdir(parents=True, exist_ok=True)
	preview.save(preview_path, quality=90)


#============================================
def build_logo(
	source: pathlib.Path, placements: tuple[tuple[str, int, int, int, str], ...],
	logo_path: pathlib.Path, preview_path: pathlib.Path, *, use_alphabet_tints: bool,
) -> None:
	"""Place the six distinct renders and save the transparent wordmark and preview."""
	logo_path.parent.mkdir(parents=True, exist_ok=True)
	with tempfile.TemporaryDirectory(dir=logo_path.parent) as directory:
		staging = pathlib.Path(directory)
		renders = {}
		placed = []
		for glyph, x, y, height, color in placements:
			key = (glyph, color, height)
			if key not in renders:
				renders[key] = render_glyph(
					source, glyph, color, height, staging, use_alphabet_tints=use_alphabet_tints,
				)
			placed.append((glyph, x, y, renders[key]))

		width = max(x + image.width for _, x, _, image in placed) + PADDING
		height = max(y + image.height for _, _, y, image in placed) + PADDING
		logo = PIL.Image.new('RGBA', (width, height))
		for glyph, x, y, image in placed:
			# The boxes can overlap where their molecular silhouettes are separated.
			underneath = logo.crop((x, y, x + image.width, y + image.height))
			overlap = PIL.ImageChops.darker(underneath.getchannel('A'), image.getchannel('A'))
			if overlap.getbbox() is not None:
				raise ValueError(f'{glyph} at x={x}: molecular silhouette overlaps another glyph')
			logo.alpha_composite(image, (x, y))

		metadata = PIL.PngImagePlugin.PngInfo()
		metadata.add_text('Title', 'vosslab')
		metadata.add_text('Credit', CREDIT)
		staged_logo = staging / logo_path.name
		logo.save(staged_logo, pnginfo=metadata, dpi=(300, 300))
		staged_logo.replace(logo_path)
	print(logo_path)
	save_preview(logo, preview_path)
	print(preview_path)


#============================================
def build_found() -> None:
	"""Build the complete-protein wordmark from the approved alphabet structures."""
	placements = tuple(
		(glyph, x, y, height, PALETTE[glyph]) for glyph, x, y, height in FOUND_PLACEMENTS
	)
	build_logo(FOUND_SOURCE, placements, FOUND_LOGO, FOUND_PREVIEW, use_alphabet_tints=True)


#============================================
def main() -> None:
	"""Rebuild the historic wordmark with its original palette and placement."""
	build_logo(SOURCE, PLACEMENTS, LOGO, PREVIEW, use_alphabet_tints=False)


if __name__ == '__main__':
	main()
