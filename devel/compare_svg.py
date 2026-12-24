#!/usr/bin/env python3
"""Compare SVG lighting and border treatments with both raster modes."""

import bisect
import csv
import itertools
import json
import pathlib
import subprocess
import time
import xml.etree.ElementTree

import PIL.Image
import PIL.ImageChops
import PIL.ImageStat

OUTPUT = pathlib.Path('target/outline_comparison')
BINARY = 'target/release/illustrate'
VARIANTS = {
	'contact': ['--lighting', 'contact', '--outlines', 'depth'],
	'ambient': ['--lighting', 'ambient', '--outlines', 'depth'],
	'hierarchy': ['--lighting', 'contact', '--outlines', 'hierarchical'],
	'combined': [],
	'complete': ['--keep-hidden'],
}
BASELINES = {
	'gradient': ['--lighting', 'gradient', '--outlines', 'depth'],
	'flat': ['--lighting', 'flat', '--outlines', 'depth'],
}


#============================================
def run(command: list[str], destination: pathlib.Path) -> float:
	"""Time a local release executable, excluding metrics and image decoding."""
	start = time.perf_counter()
	with destination.open('wb') as stream:
		subprocess.run(command, stdout=stream, check=True)
	return round(time.perf_counter() - start, 4)


#============================================
def coverage(image: PIL.Image.Image) -> tuple[float, float, int, int]:
	"""Return alpha-weighted ink coverage, brightness and opaque color percentiles."""
	red, green, blue, alpha = image.split()
	brightest = PIL.ImageChops.lighter(red, PIL.ImageChops.lighter(green, blue))
	ink = brightest.point([255] * 32 + [0] * 224)
	black = PIL.ImageStat.Stat(alpha, ink).sum[0]
	total = PIL.ImageStat.Stat(alpha).sum[0]
	color = PIL.ImageChops.invert(ink)
	gray = image.convert('L')
	light = PIL.ImageStat.Stat(PIL.ImageChops.multiply(gray, alpha), color)
	opaque = PIL.ImageChops.darker(color, alpha.point([0] * 255 + [255]))
	counts = list(itertools.accumulate(gray.histogram(opaque)))
	low = bisect.bisect_left(counts, counts[-1] * 0.10)
	high = bisect.bisect_left(counts, counts[-1] * 0.90)
	return round(100 * black / total, 2), round(light.sum[0] / (total - black), 3), low, high


#============================================
def check_svg(path: pathlib.Path) -> None:
	"""Validate generated vector elements, unique IDs and local paint references."""
	ids = set()
	refs = set()
	for _, node in xml.etree.ElementTree.iterparse(path):  # nosec B314: local SVG just emitted by illustrate.
		tag = node.tag.split('}')[-1]
		if tag not in ('svg', 'desc', 'defs', 'radialGradient', 'stop', 'g', 'rect', 'circle', 'path'):
			raise ValueError(f'Unexpected SVG element {tag} in {path}')
		key = node.get('id')
		if key is not None:
			if key in ids:
				raise ValueError(f'Duplicate id {key} in {path}')
			ids.add(key)
		fill = node.get('fill', '')
		if fill.startswith('url('):
			refs.add(fill.removeprefix('url(#').removesuffix(')'))
		node.clear()
	if refs - ids:
		raise ValueError(f'Unresolved paint in {path}')


#============================================
def compare_case(identifier: str, size: int, scene: pathlib.Path, writer: csv.DictWriter) -> None:
	"""Render one pose, checking exact RGBA equality with hidden disks retained."""
	source = str(OUTPUT / f'{identifier}.cif')
	base = OUTPUT / f'{identifier}-{size}'
	variants = {'adaptive': [], **VARIANTS}
	if size < 1600:
		variants.update({'reference': ['--reference-outlines'], **BASELINES})
	for name, options in variants.items():
		path = pathlib.Path(f'{base}-{name}.png')
		if name in ('adaptive', 'reference'):
			command = [BINARY, source, '--style', 'goodsell', '--scene', str(scene), '-o', str(path)]
			start = time.perf_counter()
			subprocess.run(command + options, check=True)
			export = round(time.perf_counter() - start, 4)
			preview = 0.0
			length = path.stat().st_size
		else:
			svg = path.with_suffix('.svg')
			command = [BINARY, source, '--scene', str(scene), '-o', str(svg)]
			start = time.perf_counter()
			subprocess.run(command + options, check=True)
			export = round(time.perf_counter() - start, 4)
			preview = run(['rsvg-convert', str(svg)], path)
			length = svg.stat().st_size
			check_svg(svg)
		image = PIL.Image.open(path).convert('RGBA')
		if name == 'complete':
			reduced = PIL.Image.open(f'{base}-combined.png').convert('RGBA')
			if reduced.size != image.size or reduced.tobytes() != image.tobytes():
				raise ValueError(f'Visibility changed the rendered image for {base}')
		black, brightness, low, high = coverage(image)
		writer.writerow(dict(entry=identifier, size=size, mode=name, black_pct=black,
			brightness=brightness, p10=low, p90=high, bytes=length, export_s=export, preview_s=preview))


#============================================
def main() -> None:
	"""Use cached coordinates supplied by compare_outlines.sh."""
	settings = json.loads(pathlib.Path('examples/outline_comparison.json').read_text())
	with (OUTPUT / 'metrics.csv').open('w', newline='') as stream:
		writer = csv.DictWriter(stream, lineterminator='\n', fieldnames=[
			'entry', 'size', 'mode', 'black_pct', 'brightness', 'p10', 'p90', 'bytes', 'export_s', 'preview_s'])
		writer.writeheader()
		for size in (320, 800, 1600):
			scene = OUTPUT / f'{size}.json'
			scene.write_text(json.dumps(dict(settings, width=size, height=size)))
			for identifier in ('2LYZ', '1JJ2'):
				compare_case(identifier, size, scene, writer)
				stream.flush()
				print(f'{identifier} at {size} px passed the visibility comparison')
			sheets = {'surface': ['adaptive', 'contact', 'ambient', 'hierarchy', 'combined']}
			if size < 1600:
				sheets.update(comparison=['reference', 'adaptive', 'flat'],
					gradient=['adaptive', 'flat', 'gradient'], contact=['adaptive', 'gradient', 'contact'])
			for label, modes in sheets.items():
				files = [str(OUTPUT / f'{code}-{size}-{mode}.png')
					for code in ('2LYZ', '1JJ2') for mode in modes]
				subprocess.run(['magick', 'montage', '-background', 'none', *files,
					'-tile', f'{len(modes)}x2', '-geometry', '+6+6', '-quality', '90',
					str(OUTPUT / f'{label}_{size}.webp')], check=True)


if __name__ == '__main__':
	main()
