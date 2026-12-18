import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
import verify_native_e2e as verifier


class NativeE2eEvidenceTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)

    def write(self, body):
        (self.root / 'result.xml').write_text('<testsuite>' + body + self.case(name=verifier.FILTER_METHOD) + self.case(name=verifier.WEIGHT_METHOD) + self.case(name=verifier.COMPUTE_METHOD) + self.case(name=verifier.RECODE_METHOD) + self.case(name=verifier.DUMMY_METHOD) + self.case(name=verifier.SORT_METHOD) + '</testsuite>')

    def case(self, inner='', name=verifier.METHOD, cls=verifier.CLASS):
        return f'<testcase classname="{cls}" name="{name}">{inner}</testcase>'

    def test_exact_executed_test_is_required(self):
        self.write(self.case())
        self.assertEqual(verifier.verify(self.root)[0]['state'], 'passed')
        self.write(self.case().replace('name="' + verifier.METHOD + '"', 'name="' + verifier.METHOD + '" status="notrun"'))
        with self.assertRaises(ValueError):
            verifier.verify(self.root)
        for content in ('', self.case(cls='Fake'), self.case(name='different'),
                        self.case('<skipped/>'), self.case('<failure/>'),
                        self.case('<error/>'), self.case() * 2,
                        self.case() + self.case('<skipped/>', name='another')):
            with self.subTest(content=content):
                self.write(content)
                with self.assertRaises(ValueError):
                    verifier.verify(self.root)

    def test_nonpassing_or_unknown_attribute_cannot_prove_execution(self):
        for attribute in ('result="failed"', 'status="error"', 'status="running"',
                          'result="suppressed"', 'result="unexpected"'):
            with self.subTest(attribute=attribute):
                self.write(self.case().replace('<testcase ', f'<testcase {attribute} '))
                with self.assertRaises(ValueError):
                    verifier.verify(self.root)
        self.write(self.case('<skipped/><failure message="failure"/>'))
        with self.assertRaises(ValueError):
            verifier.verify(self.root)

    def test_suite_level_failure_and_invalid_structure_are_rejected(self):
        for attribute in ('failures="1"', 'errors="1"', 'skipped="1"',
                          'disabled="1"', 'tests="0"', 'errors="-1"',
                          'errors="unknown"'):
            with self.subTest(attribute=attribute):
                (self.root / 'result.xml').write_text(f'<testsuite {attribute}>' + self.case() + self.case(name=verifier.FILTER_METHOD) + self.case(name=verifier.WEIGHT_METHOD) + self.case(name=verifier.COMPUTE_METHOD) + self.case(name=verifier.RECODE_METHOD) + self.case(name=verifier.DUMMY_METHOD) + self.case(name=verifier.SORT_METHOD) + '</testsuite>')
                with self.assertRaises(ValueError):
                    verifier.verify(self.root)
        (self.root / 'result.xml').write_text('<other>' + self.case() + '</other>')
        with self.assertRaises(ValueError):
            verifier.verify(self.root)
        (self.root / 'result.xml').write_text('<testsuites tests="7" failures="0"><testsuite tests="7" errors="0">' + self.case() + self.case(name=verifier.FILTER_METHOD) + self.case(name=verifier.WEIGHT_METHOD) + self.case(name=verifier.COMPUTE_METHOD) + self.case(name=verifier.RECODE_METHOD) + self.case(name=verifier.DUMMY_METHOD) + self.case(name=verifier.SORT_METHOD) + '</testsuite></testsuites>')
        self.assertEqual(verifier.verify(self.root)[0]['state'], 'passed')

    def test_suite_outcomes_and_mismatched_counts_are_rejected(self):
        cases = ''.join(self.case(name=method) for method in verifier.REQUIRED_METHODS)
        for outcome in ('<error message="initialization failed"/>',
                        '<failure/>', '<skipped/>'):
            with self.subTest(outcome=outcome):
                (self.root / 'result.xml').write_text('<testsuite>' + cases + outcome + '</testsuite>')
                with self.assertRaises(ValueError):
                    verifier.verify(self.root)
        for count in (1, 5, 6, 8, 99):
            with self.subTest(count=count):
                (self.root / 'result.xml').write_text(f'<testsuite tests="{count}">' + cases + '</testsuite>')
                with self.assertRaises(ValueError):
                    verifier.verify(self.root)
        (self.root / 'result.xml').write_text('<testsuites tests="8"><testsuite tests="7">' + cases + '</testsuite></testsuites>')
        with self.assertRaises(ValueError):
            verifier.verify(self.root)

    def test_filter_case_must_also_be_present_once_and_pass(self):
        for extra in ('', self.case('<skipped/>', name=verifier.FILTER_METHOD),
                      self.case(name=verifier.FILTER_METHOD) * 2):
            (self.root / 'result.xml').write_text('<testsuite>' + self.case() + extra + self.case(name=verifier.WEIGHT_METHOD) + self.case(name=verifier.COMPUTE_METHOD) + self.case(name=verifier.RECODE_METHOD) + self.case(name=verifier.DUMMY_METHOD) + self.case(name=verifier.SORT_METHOD) + '</testsuite>')
            with self.assertRaises(ValueError):
                verifier.verify(self.root)

    def test_weight_case_must_also_be_present_once_and_pass(self):
        for extra in ('', self.case('<failure/>', name=verifier.WEIGHT_METHOD),
                      self.case(name=verifier.WEIGHT_METHOD) * 2):
            (self.root / 'result.xml').write_text('<testsuite>' + self.case() + self.case(name=verifier.FILTER_METHOD) + extra + self.case(name=verifier.COMPUTE_METHOD) + self.case(name=verifier.RECODE_METHOD) + self.case(name=verifier.DUMMY_METHOD) + self.case(name=verifier.SORT_METHOD) + '</testsuite>')
            with self.assertRaises(ValueError):
                verifier.verify(self.root)

    def test_compute_case_must_also_be_present_once_and_pass(self):
        for extra in ('', self.case('<failure/>', name=verifier.COMPUTE_METHOD),
                      self.case(name=verifier.COMPUTE_METHOD) * 2):
            (self.root / 'result.xml').write_text('<testsuite>' + self.case() + self.case(name=verifier.FILTER_METHOD) + self.case(name=verifier.WEIGHT_METHOD) + extra + self.case(name=verifier.RECODE_METHOD) + self.case(name=verifier.DUMMY_METHOD) + self.case(name=verifier.SORT_METHOD) + '</testsuite>')
            with self.assertRaises(ValueError):
                verifier.verify(self.root)

    def test_recode_case_must_also_be_present_once_and_pass(self):
        for extra in ('', self.case('<failure/>', name=verifier.RECODE_METHOD),
                      self.case(name=verifier.RECODE_METHOD) * 2):
            (self.root / 'result.xml').write_text('<testsuite>' + self.case() + self.case(name=verifier.FILTER_METHOD) + self.case(name=verifier.WEIGHT_METHOD) + self.case(name=verifier.COMPUTE_METHOD) + extra + self.case(name=verifier.DUMMY_METHOD) + self.case(name=verifier.SORT_METHOD) + '</testsuite>')
            with self.assertRaises(ValueError):
                verifier.verify(self.root)

    def test_dummy_case_must_also_be_present_once_and_pass(self):
        for extra in ('', self.case('<failure/>', name=verifier.DUMMY_METHOD),
                      self.case(name=verifier.DUMMY_METHOD) * 2):
            (self.root / 'result.xml').write_text('<testsuite>' + self.case() + self.case(name=verifier.FILTER_METHOD) + self.case(name=verifier.WEIGHT_METHOD) + self.case(name=verifier.COMPUTE_METHOD) + self.case(name=verifier.RECODE_METHOD) + extra + self.case(name=verifier.SORT_METHOD) + '</testsuite>')
            with self.assertRaises(ValueError):
                verifier.verify(self.root)

    def test_sort_case_must_also_be_present_once_and_pass(self):
        base = ''.join(self.case(name=method) for method in verifier.REQUIRED_METHODS if method != verifier.SORT_METHOD)
        for extra in ('', self.case('<failure/>', name=verifier.SORT_METHOD),
                      self.case(name=verifier.SORT_METHOD) * 2):
            (self.root / 'result.xml').write_text('<testsuite>' + base + extra + '</testsuite>')
            with self.assertRaises(ValueError):
                verifier.verify(self.root)

    def test_missing_or_malformed_results_fail(self):
        with self.assertRaises(ValueError):
            verifier.verify(self.root)
        (self.root / 'bad.xml').write_text('<testsuite')
        with self.assertRaises(ValueError):
            verifier.verify(self.root)
