import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('nist_source', ROOT / 'tools/oracle_r/nist/compare_longley.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
SOURCE = ROOT / 'tools/oracle_r/nist/Longley.dat'


class NistSourceTest(unittest.TestCase):
    def test_parse_and_detect_mutation(self):
        expected = module.parse(SOURCE)
        self.assertEqual(len(expected[0]), 7)
        self.assertEqual(len(expected[1]), 16)
        with tempfile.TemporaryDirectory() as tmp:
            altered = Path(tmp) / 'Longley.dat'
            altered.write_text(SOURCE.read_text().replace('60323    83.0', '60324    83.0'))
            self.assertNotEqual(module.parse(altered), expected)

    def test_truncated_file_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            altered = Path(tmp) / 'Longley.dat'
            altered.write_text('NIST/ITL StRD\n')
            with self.assertRaises(ValueError):
                module.parse(altered)

simple_spec = importlib.util.spec_from_file_location('nist_simple', ROOT / 'tools/oracle_r/nist/compare_simple.py')
simple = importlib.util.module_from_spec(simple_spec)
simple_spec.loader.exec_module(simple)


class NistSimpleSourceTest(unittest.TestCase):
    def test_counts_and_numerical_mutations(self):
        for name, count in [('Norris', 36), ('NoInt1', 11), ('Filip', 82), ('Wampler1', 21)]:
            with self.subTest(name=name), tempfile.TemporaryDirectory() as tmp:
                source = ROOT / 'tools/oracle_r/nist' / f'{name}.dat'
                parsed = simple.parse(source, name)
                self.assertEqual(len(parsed[1]), count)
                text = source.read_text()
                # Mutate a numeric data value regardless of original spacing.
                lines = text.splitlines()
                header = next(i for i, line in enumerate(lines) if line.split() == ['Data:', 'y', 'x'])
                lines[header + 1] = '99999 99999'
                altered = Path(tmp) / 'altered.dat'
                altered.write_text('\n'.join(lines))
                self.assertNotEqual(simple.parse(altered, name), parsed)

    def test_truncated_wrong_identity_nonfinite_and_duplicate_fail(self):
        source = ROOT / 'tools/oracle_r/nist/Norris.dat'
        with tempfile.TemporaryDirectory() as tmp:
            altered = Path(tmp) / 'altered.dat'
            for text in ('NIST/ITL StRD\n', source.read_text().replace('Norris (Norris.dat)', 'NoInt1 (NoInt1.dat)'),
                         source.read_text().replace('-0.262323073774029', 'NaN'),
                         source.read_text().replace('        B0 ', '        B0        0 1\n        B0 ', 1)):
                altered.write_text(text)
                with self.subTest(text=text[:80]), self.assertRaises(ValueError):
                    simple.parse(altered, 'Norris')

    def test_polynomial_certified_coefficient_mutation_and_truncation(self):
        for name in ('Filip', 'Wampler1'):
            source = ROOT / 'tools/oracle_r/nist' / f'{name}.dat'
            original = source.read_text()
            expected = simple.parse(source, name)
            with self.subTest(name=name), tempfile.TemporaryDirectory() as tmp:
                altered = Path(tmp) / 'data.dat'
                lines = original.splitlines()
                line = next(i for i, text in enumerate(lines) if text.split() and text.split()[0] == 'B0')
                parts = lines[line].split()
                lines[line] = ' '.join((parts[0], '12345', parts[2]))
                altered.write_text('\n'.join(lines))
                self.assertNotEqual(simple.parse(altered, name), expected)
                altered.write_text('\n'.join(lines[:-1]))
                with self.assertRaises(ValueError):
                    simple.parse(altered, name)
