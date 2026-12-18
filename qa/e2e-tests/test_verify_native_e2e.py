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
        (self.root / 'result.xml').write_text(
            '<testsuite>' + body + self.cases(*verifier.REQUIRED_METHODS[1:]) + '</testsuite>'
        )

    def case(self, inner='', name=verifier.METHOD, cls=verifier.CLASS):
        return f'<testcase classname="{cls}" name="{name}">{inner}</testcase>'

    def cases(self, *methods):
        return ''.join(self.case(name=method) for method in methods)

    def document(self, methods=verifier.REQUIRED_METHODS, attrs='', extra=''):
        return f'<testsuite{attrs}>' + self.cases(*methods) + extra + '</testsuite>'

    def without(self, method):
        return tuple(item for item in verifier.REQUIRED_METHODS if item != method)

    def assert_required_case(self, method):
        for extra in ('', self.case('<failure/>', name=method),
                      self.case('<skipped/>', name=method), self.case(name=method) * 2):
            with self.subTest(method=method, extra=extra):
                (self.root / 'result.xml').write_text(
                    self.document(methods=self.without(method), extra=extra)
                )
                with self.assertRaises(ValueError):
                    verifier.verify(self.root)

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
                (self.root / 'result.xml').write_text(self.document(attrs=attribute))
                with self.assertRaises(ValueError):
                    verifier.verify(self.root)
        (self.root / 'result.xml').write_text('<other>' + self.case() + '</other>')
        with self.assertRaises(ValueError):
            verifier.verify(self.root)
        count = len(verifier.REQUIRED_METHODS)
        (self.root / 'result.xml').write_text(
            f'<testsuites tests="{count}" failures="0"><testsuite tests="{count}" errors="0">'
            + self.cases(*verifier.REQUIRED_METHODS) + '</testsuite></testsuites>'
        )
        self.assertEqual(verifier.verify(self.root)[0]['state'], 'passed')

    def test_suite_outcomes_and_mismatched_counts_are_rejected(self):
        cases = ''.join(self.case(name=method) for method in verifier.REQUIRED_METHODS)
        for outcome in ('<error message="initialization failed"/>',
                        '<failure/>', '<skipped/>'):
            with self.subTest(outcome=outcome):
                (self.root / 'result.xml').write_text('<testsuite>' + cases + outcome + '</testsuite>')
                with self.assertRaises(ValueError):
                    verifier.verify(self.root)
        actual = len(verifier.REQUIRED_METHODS)
        for count in (1, 5, actual + 2, 99):
            if count == actual:
                continue
            with self.subTest(count=count):
                (self.root / 'result.xml').write_text(f'<testsuite tests="{count}">' + cases + '</testsuite>')
                with self.assertRaises(ValueError):
                    verifier.verify(self.root)
        (self.root / 'result.xml').write_text(
            f'<testsuites tests="{actual}"><testsuite tests="{actual - 1}">'
            + cases + '</testsuite></testsuites>'
        )
        with self.assertRaises(ValueError):
            verifier.verify(self.root)

    def test_filter_case_must_also_be_present_once_and_pass(self):
        self.assert_required_case(verifier.FILTER_METHOD)

    def test_weight_case_must_also_be_present_once_and_pass(self):
        self.assert_required_case(verifier.WEIGHT_METHOD)

    def test_compute_case_must_also_be_present_once_and_pass(self):
        self.assert_required_case(verifier.COMPUTE_METHOD)

    def test_recode_case_must_also_be_present_once_and_pass(self):
        self.assert_required_case(verifier.RECODE_METHOD)

    def test_dummy_case_must_also_be_present_once_and_pass(self):
        self.assert_required_case(verifier.DUMMY_METHOD)

    def test_profile_case_must_also_be_present_once_and_pass(self):
        self.assert_required_case(verifier.PROFILE_METHOD)

    def test_sort_case_must_also_be_present_once_and_pass(self):
        self.assert_required_case(verifier.SORT_METHOD)

    def test_missing_or_malformed_results_fail(self):
        with self.assertRaises(ValueError):
            verifier.verify(self.root)
        (self.root / 'bad.xml').write_text('<testsuite')
        with self.assertRaises(ValueError):
            verifier.verify(self.root)
