#!/usr/bin/env python3
"""Build an offline protein word writer and sample PNG from rendered alphabet images."""

# Standard library
import io
import re
import csv
import json
import base64
import string
import argparse
import pathlib

# Development dependencies
import PIL.Image
import PIL.ImageFont
import PIL.PngImagePlugin


ALPHABET = string.ascii_uppercase + string.ascii_lowercase
CAP_HEIGHT = 360
EMBED_EDGE = 600
SAMPLE = 'vosslab'
CREDIT = 'Molecular illustrations by Neil R. Voss, CC BY 4.0'


#============================================
def parse_args() -> argparse.Namespace:
	"""Accept the local font used to measure the glyphs."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument('font', type=pathlib.Path, help='Atkinson Hyperlegible Next font file')
	args = parser.parse_args()
	return args


#============================================
def layout_font(path: pathlib.Path) -> PIL.ImageFont.FreeTypeFont:
	"""Load the reference font at a size that minimizes metric rounding."""
	font = PIL.ImageFont.truetype(path, 1024)
	family, style = font.getname()
	if family != 'Atkinson Hyperlegible Next':
		raise ValueError(f'Expected Atkinson Hyperlegible Next, got {family}')
	if style != 'Bold':
		font.set_variation_by_name('Bold')
	return font


#============================================
def glyph_asset(folder: pathlib.Path, glyph: str) -> tuple[str, PIL.Image.Image]:
	"""Trim transparent padding and encode an aspect-preserving WebP."""
	case = 'upper' if glyph.isupper() else 'lower'
	path = folder / case / f'{glyph}.png'
	with PIL.Image.open(path) as source:
		if 'A' not in source.getbands():
			raise ValueError(f'Expected transparency in {path}')
		image = source.convert('RGBA')
	alpha = image.getchannel('A')
	bounds = alpha.getbbox()
	if bounds is None or alpha.getextrema()[0] != 0:
		raise ValueError(f'Expected both transparent background and visible atoms in {path}')
	image = image.crop(bounds)
	image.thumbnail((EMBED_EDGE, EMBED_EDGE), PIL.Image.Resampling.LANCZOS)
	buffer = io.BytesIO()
	image.save(buffer, format='WebP', quality=90)
	encoded = base64.b64encode(buffer.getvalue()).decode('ascii')
	# The sample uses the same compressed source images as Canvas.
	with PIL.Image.open(buffer) as webp:
		decoded = webp.convert('RGBA')
	return encoded, decoded


#============================================
def protein_details(path: pathlib.Path) -> dict[str, dict[str, str | int]]:
	"""Read the rendered structures, keeping the chain scope of each view."""
	with path.open(newline='', encoding='utf-8') as source:
		rows = list(csv.DictReader(source))
	if sorted(row['glyph'] for row in rows) != sorted(ALPHABET):
		raise ValueError(f'{path}: expected one structure for every uppercase and lowercase letter')
	proteins = {}
	for row in rows:
		pdb = row['pdb']
		selection = row['selection']
		if not re.fullmatch(r'[A-Z0-9]{4}', pdb) or selection not in ('all', 'selected'):
			raise ValueError(f'{path}: invalid accession or chain selection for {row["glyph"]}')
		proteins[row['glyph']] = {
			'pdb': pdb,
			'name': row['name'],
			'atoms': int(row['atoms']),
			'selection': selection,
			'chainCount': len(row['chains'].split()),
		}
	return proteins


#============================================
def write_sample(
	path: pathlib.Path,
	settings: dict[str, int],
	metrics: dict[str, tuple[int, int, int]],
	images: dict[str, PIL.Image.Image],
) -> None:
	"""Compose the default text with the same metrics and spacing as the writer."""
	positions = []
	x = settings['padding']
	for glyph in SAMPLE:
		if glyph == ' ':
			x += settings['space']
			continue
		width, height, top = metrics[glyph]
		image = images[glyph].resize((width, height), PIL.Image.Resampling.LANCZOS)
		positions.append((image, (x, settings['baseline'] + top)))
		x += width + settings['tracking']
	width = x - settings['tracking'] + settings['padding']
	sample = PIL.Image.new('RGBA', (width, settings['height']))
	for image, position in positions:
		sample.alpha_composite(image, position)
	metadata = PIL.PngImagePlugin.PngInfo()
	metadata.add_text('Title', SAMPLE)
	metadata.add_text('Credit', CREDIT)
	sample.save(path, pnginfo=metadata)


#============================================
def build_writer(folder: pathlib.Path, font_path: pathlib.Path) -> None:
	"""From the repo root, build write.html and sample.png beside the rendered atlas."""
	template = pathlib.Path('examples/alphabet_words.html').read_text(encoding='utf-8')
	proteins = protein_details(folder / 'index.csv')
	font = layout_font(font_path)
	_, cap_top, _, cap_bottom = font.getbbox('H', anchor='ls')
	scale = CAP_HEIGHT / (cap_bottom - cap_top)
	metrics = {}
	assets = {}
	images = {}
	for glyph in ALPHABET:
		_, top, _, bottom = font.getbbox(glyph, anchor='ls')
		encoded, image = glyph_asset(folder, glyph)
		top, bottom = round(top * scale), round(bottom * scale)
		height = bottom - top
		width = max(1, round(image.width * height / image.height))
		metrics[glyph] = (width, height, top)
		images[glyph] = image
		assets[glyph] = encoded

	padding = round(CAP_HEIGHT * 0.10)
	baseline = padding - min(top for _, _, top in metrics.values())
	descent = max(top + height for _, height, top in metrics.values())
	settings = {
		'padding': padding,
		'baseline': baseline,
		'height': baseline + descent + padding,
		'tracking': round(CAP_HEIGHT * 0.065),
		'space': round(font.getlength(' ') * scale),
	}
	data = {
		'sample': SAMPLE, 'layout': settings, 'metrics': metrics, 'assets': assets, 'proteins': proteins,
	}
	# Prevent CSV text containing HTML tags from ending the raw-text script element.
	embedded = json.dumps(data, separators=(',', ':')).replace('<', r'\u003c')
	html = template.replace('<!-- alphabet data -->', embedded)
	(folder / 'write.html').write_text(html, encoding='utf-8')
	write_sample(folder / 'sample.png', settings, metrics, images)
	for name in ('write.html', 'sample.png'):
		path = folder / name
		print(f'{path} ({path.stat().st_size:,} bytes)')


#============================================
def main() -> None:
	"""Build the classic portable writer from the repository root."""
	args = parse_args()
	build_writer(pathlib.Path('output/protein_type'), args.font)


if __name__ == '__main__':
	main()
