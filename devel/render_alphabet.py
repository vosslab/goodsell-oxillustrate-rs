#!/usr/bin/env python3
"""Render the 52 protein glyphs from examples/alphabet.csv. Run from the repository root."""

import re
import csv
import gzip
import json
import math
import time
import random
import string
import pathlib
import argparse
import tempfile
import colorsys
import functools
import subprocess
import concurrent.futures


MANIFEST = pathlib.Path('examples/alphabet.csv')
FOUND_MANIFEST = pathlib.Path('examples/alphabet_found.csv')
ASSEMBLIES = pathlib.Path('output/survey/structures')
OUTPUT = pathlib.Path('output/protein_type')
FOUND_OUTPUT = pathlib.Path('output/found_letters')
ILLUSTRATE = pathlib.Path('target/release/illustrate')
FIELDS = 'glyph pdb name selection chains x y z color'.split()
FOUND_FIELDS = 'glyph pdb name x y z color'.split()
ATOM_FIELDS = (
	'group_PDB', 'type_symbol', 'label_alt_id', 'label_comp_id', 'label_asym_id',
	'occupancy', 'pdbx_PDB_model_num',
)
AMINO_ACIDS = frozenset(
	'ALA ARG ASN ASP CYS GLN GLU GLY HIS ILE LEU LYS MET PHE PRO SER THR TRP TYR VAL SEC PYL'.split()
)
MIN_ATOMS = 5000
CANVAS = 1440


#============================================
def _read_glyph_manifest(path: pathlib.Path, fields: list[str]) -> list[dict[str, str]]:
	"""Read one complete alphabet with the declared input columns."""
	with path.open(newline='', encoding='utf-8') as source:
		reader = csv.DictReader(source, strict=True)
		if reader.fieldnames != fields:
			raise ValueError(f'{path}: expected columns {fields}')
		rows = []
		for row in reader:
			if None in row or any(value is None for value in row.values()):
				raise ValueError(f'{path}:{reader.line_num}: expected {len(fields)} values')
			rows.append(row)
	if sorted(row['glyph'] for row in rows) != sorted(string.ascii_letters):
		raise ValueError(f'{path}: expected every uppercase and lowercase glyph once')
	for row in rows:
		if not re.fullmatch(r'[A-Z0-9]{4}', row['pdb']):
			raise ValueError(f"{row['glyph']}: invalid PDB accession {row['pdb']}")
		if not re.fullmatch(r'[0-9a-fA-F]{6}', row['color']):
			raise ValueError(f"{row['glyph']}: expected a six-digit hex color")
		if not all(math.isfinite(float(row[axis])) for axis in 'xyz'):
			raise ValueError(f"{row['glyph']}: expected finite orientation angles")
	return rows


#============================================
def read_manifest() -> list[dict[str, str]]:
	"""Require an unambiguous selection for every classic letter."""
	rows = _read_glyph_manifest(MANIFEST, FIELDS)
	for row in rows:
		chains = row['chains'].split()
		if not chains or len(chains) != len(set(chains)):
			raise ValueError(f"{row['glyph']}: expected distinct label chain IDs")
		if row['selection'] not in ('all', 'selected'):
			raise ValueError(f"{row['glyph']}: selection must be 'all' or 'selected'")
	return rows


#============================================
def get_assembly(code: str) -> pathlib.Path:
	"""Cache the already expanded RCSB assembly 1 coordinates."""
	path = ASSEMBLIES / f'{code}.gz'
	if path.is_file():
		return path
	time.sleep(random.random())
	url = f'https://files.rcsb.org/download/{code}-assembly1.cif.gz'
	with tempfile.TemporaryDirectory(dir=ASSEMBLIES) as directory:
		download = pathlib.Path(directory) / path.name
		subprocess.run(['curl', '-fLsS', '--output', str(download), url], check=True)
		with gzip.open(download, 'rb') as source:
			if source.read(5).lower() != b'data_':
				raise ValueError(f'{url}: expected a gzip-compressed mmCIF data block')
			# Reading to EOF verifies the gzip trailer before publishing the download.
			while source.read(1024 * 1024):
				pass
		download.replace(path)
	return path


#============================================
def read_atoms(path: pathlib.Path, chains: set[str]) -> tuple[list[str], list[tuple[str, str]]]:
	"""Read eligible atom rows for the requested label chains."""
	headers, atoms, _ = read_atom_selection(path, chains)
	return headers, atoms


#============================================
def read_atom_selection(
	path: pathlib.Path, chains: set[str] | None,
) -> tuple[list[str], list[tuple[str, str]], set[str]]:
	"""Inventory eligible label chains and keep unchanged rows for the requested chains or all."""
	headers = []
	atoms = []
	eligible = set()
	with gzip.open(path, 'rt', encoding='utf-8') as source:
		for line in source:
			if line.startswith('_atom_site.'):
				headers.append(line.split()[0])
			elif headers:
				break
		columns = {field.removeprefix('_atom_site.'): index for index, field in enumerate(headers)}
		missing = set(ATOM_FIELDS) - columns.keys()
		if missing or len(columns) != len(headers):
			raise ValueError(f'{path}: invalid atom_site headers, missing {sorted(missing)}')
		group, element, alt, residue, chain, occupancy, model = (columns[key] for key in ATOM_FIELDS)
		while line and not line.startswith(('#', '_', 'loop_', 'data_')):
			fields = line.split()
			if len(fields) != len(headers):
				raise ValueError(f'{path}: invalid atom_site row width: {line.rstrip()}')
			label = fields[chain]
			if (fields[group] == 'ATOM' and fields[model] == '1'
					and fields[element] not in ('H', 'D', 'T') and fields[residue] in AMINO_ACIDS
					and fields[alt] in ('.', '?', 'A') and float(fields[occupancy]) > 0):
				eligible.add(label)
				if chains is None or label in chains:
					atoms.append((label, line))
			line = source.readline()
	return headers, atoms, eligible


#============================================
def scene_for(row: dict[str, str], chains: list[str]) -> dict:
	"""Tint adjacent chain rules while keeping each letter's dominant hue."""
	base_rgb = tuple(channel / 255 for channel in bytes.fromhex(row['color']))
	hue, saturation, value = colorsys.rgb_to_hsv(*base_rgb)
	variants = ((0, 1), (.012, .93), (-.015, .98), (.007, .88), (-.009, .94))
	rules = []
	for index, chain in enumerate(chains):
		turn, shade = variants[index % len(variants)]
		color = colorsys.hsv_to_rgb((hue + turn) % 1, saturation, value * shade)
		rules.append({
			'selector': {'chain': {'id': chain, 'namespace': 'label'}},
			'color': [round(channel, 6) for channel in color],
		})
	scene = {
		'width': CANVAS, 'height': CANVAS, 'model': 1,
		'orientation': [float(row[axis]) for axis in 'xyz'],
		'background': None,
		'atom_rules': rules,
	}
	return scene


#============================================
def render_glyph(
	row: dict[str, str], prefix: str, headers: list[str], atoms: list[str], staging: pathlib.Path,
) -> None:
	"""Write a coordinate, scene, and PNG set into the batch staging directory."""
	glyph = row['glyph']
	case = 'upper' if glyph.isupper() else 'lower'
	destination = staging / case
	coordinates = destination / f'{glyph}.cif.gz'
	scene = destination / f'{glyph}.json'
	image = destination / f'{glyph}.png'
	with coordinates.open('wb') as compressed:
		with gzip.GzipFile(filename='', fileobj=compressed, mode='wb', mtime=0) as out:
			out.write(f'data_{prefix}_{glyph}\n#\nloop_\n'.encode('ascii'))
			contents = '\n'.join(headers) + '\n' + ''.join(atoms) + '#\n'
			out.write(contents.encode('utf-8'))
	settings = scene_for(row, row['chains'].split())
	scene.write_text(json.dumps(settings, indent=2, allow_nan=False) + '\n', encoding='utf-8')
	subprocess.run([ILLUSTRATE, coordinates, '--scene', scene, '-o', image], check=True)
	print(f"{glyph} {prefix}: {len(atoms):,} atoms", flush=True)


#============================================
def render_assembly(rows: list[dict[str, str]], staging: pathlib.Path) -> dict[str, int]:
	"""Render the classic glyphs for one assembly and return atom counts by glyph."""
	rendered = _render_assembly(rows, staging, all_chains=False)
	counts = {glyph: count for glyph, (_, count) in rendered.items()}
	return counts


#============================================
def _render_assembly(
	rows: list[dict[str, str]], staging: pathlib.Path, *, all_chains: bool,
) -> dict[str, tuple[dict[str, str], int]]:
	"""Read one assembly for all its glyphs and return the rendered rows and atom counts."""
	code = rows[0]['pdb']
	requested = None if all_chains else {chain for row in rows for chain in row['chains'].split()}
	headers, retained, eligible = read_atom_selection(get_assembly(code), requested)
	if all_chains:
		# Dict insertion order preserves each chain's first appearance in the source.
		complete_chains = ' '.join(dict.fromkeys(label for label, _ in retained))
		complete_atoms = [line for _, line in retained]
	rendered = {}
	for row in rows:
		glyph = row['glyph']
		if all_chains:
			row = {**row, 'selection': 'all', 'chains': complete_chains}
			atoms = complete_atoms
		else:
			selected = set(row['chains'].split())
			missing = selected - eligible
			if missing:
				raise ValueError(f'{glyph} {code}: no eligible atoms in label chains {sorted(missing)}')
			omitted = eligible - selected
			expected = 'selected' if omitted else 'all'
			if row['selection'] != expected:
				raise ValueError(f'{glyph} {code}: expected selection {expected!r}, '
					f'{len(omitted)} eligible label chains omitted')
			atoms = [line for chain, line in retained if chain in selected]
		if len(atoms) < MIN_ATOMS:
			raise ValueError(f'{glyph} {code}: {len(atoms)} atoms, need at least {MIN_ATOMS}')
		render_glyph(row, code, headers, atoms, staging)
		rendered[glyph] = row, len(atoms)
	return rendered


#============================================
def _render_batch(rows: list[dict[str, str]], output: pathlib.Path, *, all_chains: bool) -> None:
	"""Render and index every row in manifest order."""
	if not ILLUSTRATE.is_file():
		raise FileNotFoundError(f'{ILLUSTRATE}: build the native release CLI first')
	ASSEMBLIES.mkdir(parents=True, exist_ok=True)
	output.mkdir(parents=True, exist_ok=True)

	by_assembly = {}
	for row in rows:
		by_assembly.setdefault(row['pdb'], []).append(row)

	with tempfile.TemporaryDirectory(dir=output) as directory:
		staging = pathlib.Path(directory)
		cases = ('upper', 'lower')
		for case in cases:
			(staging / case).mkdir()
		render = functools.partial(_render_assembly, staging=staging, all_chains=all_chains)
		rendered = {}
		with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
			for result in pool.map(render, by_assembly.values()):
				rendered.update(result)

		index = staging / 'index.csv'
		with index.open('w', newline='', encoding='utf-8') as out:
			writer = csv.DictWriter(out, fieldnames=[*FIELDS, 'atoms'], lineterminator='\n')
			writer.writeheader()
			for manifest_row in rows:
				row, count = rendered[manifest_row['glyph']]
				writer.writerow({**row, 'atoms': count})

		# Replace only the glyph products and publish their matching index last.
		for case in cases:
			(output / case).mkdir(exist_ok=True)
		for case in cases:
			for path in (staging / case).iterdir():
				path.replace(output / case / path.name)
		index.replace(output / index.name)


#============================================
def render_found() -> None:
	"""Render the found alphabet using every eligible chain in each assembly."""
	rows = _read_glyph_manifest(FOUND_MANIFEST, FOUND_FIELDS)
	upper_glyphs = {}
	lower_glyphs = {}
	for row in rows:
		glyph = row['glyph']
		if not row['name'].strip():
			raise ValueError(f'{glyph}: expected a structure name')
		by_pdb = upper_glyphs if glyph.isupper() else lower_glyphs
		by_pdb.setdefault(row['pdb'], []).append(glyph)
	shared_pdb_ids = sorted(upper_glyphs.keys() & lower_glyphs.keys())
	if shared_pdb_ids:
		conflicts = []
		for pdb in shared_pdb_ids:
			upper = ', '.join(sorted(upper_glyphs[pdb]))
			lower = ', '.join(sorted(lower_glyphs[pdb]))
			conflicts.append(f'{pdb} (uppercase {upper}, lowercase {lower})')
		details = ', '.join(conflicts)
		raise ValueError(
			f'{FOUND_MANIFEST}: PDB IDs shared by uppercase and lowercase glyphs: {details}'
		)
	_render_batch(rows, FOUND_OUTPUT, all_chains=True)


#============================================
def main() -> None:
	"""Render the classic alphabet."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.parse_args()
	_render_batch(read_manifest(), OUTPUT, all_chains=False)


if __name__ == '__main__':
	main()
