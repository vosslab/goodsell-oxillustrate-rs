#!/usr/bin/env python3
"""Benchmark native gallery exports with per-process peak RSS on macOS and Linux."""

import csv
import os
import pathlib
import statistics
import subprocess
import sys
import time

import PIL.Image

GALLERY = {
	'1lz1': 'lysozyme', '1gfl': 'gfp', '1igt': 'antibody', '1bl8': 'potassium_channel',
	'4tna': 'trna', '1aoi': 'nucleosome', '1aon': 'groel_groes', '4rhv': 'rhinovirus',
}
OUTPUT = pathlib.Path('target/styles')
BINARY = 'target/release/illustrate'


#============================================
def measure(entry: str, name: str, style: str, extension: str) -> list:
	"""Time one local CLI process, excluding coordinate download and build."""
	path = OUTPUT / f'{entry}-{style}.{extension}'
	args = [BINARY, str(OUTPUT / f'{entry}.cif'), '--scene', f'examples/gallery/{name}.json',
		'--style', style, '-o', str(path)]
	start = time.perf_counter()
	pid = os.posix_spawn(BINARY, args, os.environ)
	_, status, usage = os.wait4(pid, 0)
	seconds = time.perf_counter() - start
	if status:
		raise RuntimeError(f'Failed to render {path}, status {status}')
	memory = usage.ru_maxrss / (1048576 if sys.platform == 'darwin' else 1024)
	return [entry, name, style, extension, round(seconds, 3), round(memory, 1), path.stat().st_size]


#============================================
def main() -> None:
	"""Run from the repository root. Reuse local CIFs for every variant."""
	OUTPUT.mkdir(parents=True, exist_ok=True)
	subprocess.run(['cargo', 'build', '--locked', '--release', '--bin', 'illustrate'], check=True)
	with (OUTPUT / 'styles.csv').open('w', newline='') as stream:
		writer = csv.writer(stream, lineterminator='\n')
		writer.writerow(['entry', 'scene', 'style', 'format', 'median_s', 'peak_mib', 'bytes'])
		for entry, name in GALLERY.items():
			source = OUTPUT / f'{entry}.cif'
			if not source.is_file():
				tmp = source.with_suffix('.tmp')
				subprocess.run(['curl', '-fsSL', f'https://files.rcsb.org/download/{entry}.cif',
					'-o', str(tmp)], check=True)
				tmp.replace(source)
			cases = [('goodsell', 'png'), ('vector', 'png'), ('vector', 'svg'), ('vector', 'webp')]
			trials = {case: [] for case in cases}
			for order in (cases, reversed(cases), cases):
				for style, ext in order:
					trials[style, ext].append(measure(entry, name, style, ext))
			for runs in trials.values():
				median = statistics.median(row[4] for row in runs)
				peak = max(row[5] for row in runs)
				writer.writerow([*runs[0][:4], median, peak, runs[0][6]])
			stream.flush()
			png, webp = [PIL.Image.open(OUTPUT / f'{entry}-vector.{ext}').convert('RGBA')
				for ext in ('png', 'webp')]
			if png.size != webp.size or png.getchannel('A').tobytes() != webp.getchannel('A').tobytes():
				raise ValueError(f'PNG and WebP dimensions or alpha differ for {entry}')


if __name__ == '__main__':
	main()
