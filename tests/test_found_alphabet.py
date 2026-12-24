"""Protect the Found alphabet's complete-assembly and distinct-case contracts."""

# Standard Library
import csv
import gzip
import importlib.util
import pathlib
import unittest.mock

# PIP3 modules
import pytest


root = pathlib.Path(__file__).resolve().parents[1]
renderer_spec = importlib.util.spec_from_file_location(
	'render_alphabet_under_test', root / 'devel/render_alphabet.py',
)
render_alphabet = importlib.util.module_from_spec(renderer_spec)
renderer_spec.loader.exec_module(render_alphabet)


#============================================
def write_assembly(path: pathlib.Path, eligible_atoms: int) -> None:
	"""Write a minimal assembly with two protein chains and ignored atom rows."""
	headers = [f'_atom_site.{field}' for field in render_alphabet.ATOM_FIELDS]
	rows = []
	for index in range(eligible_atoms):
		chain = 'A' if index < eligible_atoms // 2 else 'B'
		rows.append(f'ATOM C . ALA {chain} 1 1\n')
	rows += [
		'ATOM H . ALA A 1 1\n',
		'HETATM O . HOH B 1 1\n',
		'ATOM C B ALA A 1 1\n',
		'ATOM C . ALA B 0 1\n',
	]
	contents = 'data_example\n#\nloop_\n' + '\n'.join(headers) + '\n' + ''.join(rows) + '#\n'
	with gzip.open(path, 'wt', encoding='utf-8') as output:
		output.write(contents)


#============================================
def found_row() -> dict[str, str]:
	"""Return one valid Found manifest row for direct assembly rendering."""
	return {
		'glyph': 'A', 'pdb': '1ABC', 'name': 'Example assembly',
		'x': '0', 'y': '0', 'z': '0', 'color': '112233',
	}


#============================================
def test_found_render_keeps_every_eligible_chain_at_atom_boundary(tmp_path: pathlib.Path) -> None:
	"""Prevent losing an eligible chain or counting ignored rows toward Found's minimum."""
	assembly = tmp_path / '1ABC.gz'
	write_assembly(assembly, 5000)
	with unittest.mock.patch.object(render_alphabet, 'get_assembly', return_value=assembly):
		with unittest.mock.patch.object(render_alphabet, 'render_glyph') as render_glyph:
			counts = render_alphabet._render_assembly([found_row()], tmp_path, all_chains=True)
	assert counts['A'][1] == 5000
	render_glyph.assert_called_once()
	assert render_glyph.call_args.args[0]['chains'] == 'A B'
	assert {atom.split()[4] for atom in render_glyph.call_args.args[3]} == {'A', 'B'}


#============================================
def test_found_render_rejects_assembly_below_eligible_atom_minimum(tmp_path: pathlib.Path) -> None:
	"""Keep Found's 5,000-eligible-atom boundary from accepting a smaller assembly."""
	assembly = tmp_path / '1ABC.gz'
	write_assembly(assembly, 4999)
	with unittest.mock.patch.object(render_alphabet, 'get_assembly', return_value=assembly):
		with unittest.mock.patch.object(render_alphabet, 'render_glyph') as render_glyph:
			with pytest.raises(ValueError):
				render_alphabet._render_assembly([found_row()], tmp_path, all_chains=True)
	render_glyph.assert_not_called()


#============================================
def test_found_manifest_rejects_cross_case_pdb_reuse(tmp_path: pathlib.Path) -> None:
	"""Prevent a distinct upper/lower glyph pair from sharing one PDB assembly."""
	with render_alphabet.FOUND_MANIFEST.open(newline='', encoding='utf-8') as source:
		rows = list(csv.DictReader(source))
	upper_pdb_ids = {row['pdb'] for row in rows if row['glyph'].isupper()}
	lower_pdb_ids = {row['pdb'] for row in rows if row['glyph'].islower()}
	assert upper_pdb_ids.isdisjoint(lower_pdb_ids)
	upper = next(row for row in rows if row['glyph'] == 'A')
	lower = next(row for row in rows if row['glyph'] == 'b')
	lower['pdb'] = upper['pdb']
	manifest = tmp_path / 'alphabet_found.csv'
	with manifest.open('w', newline='', encoding='utf-8') as output:
		writer = csv.DictWriter(output, fieldnames=render_alphabet.FOUND_FIELDS)
		writer.writeheader()
		writer.writerows(rows)
	with unittest.mock.patch.object(render_alphabet, 'FOUND_MANIFEST', manifest):
		with unittest.mock.patch.object(
			render_alphabet, '_render_batch', side_effect=AssertionError('rendering must stay offline'),
		):
			with pytest.raises(ValueError):
				render_alphabet.render_found()
