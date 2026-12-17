import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[2] / 'scripts/select_emulator_acceleration.sh'


def run(device, opt_in):
    return subprocess.run(['bash', str(SCRIPT), str(device), opt_in], text=True, capture_output=True)


class EmulatorAccelerationTest(unittest.TestCase):
    def test_missing_device_fails_closed_by_default(self):
        with tempfile.TemporaryDirectory() as tmp:
            result = run(Path(tmp) / 'missing', 'false')
            self.assertNotEqual(result.returncode, 0)
            self.assertNotIn('options=', result.stdout)
            self.assertNotIn('mode=', result.stdout)
            self.assertIn('KVM unavailable', result.stderr)

    def test_missing_device_software_must_be_explicit(self):
        with tempfile.TemporaryDirectory() as tmp:
            result = run(Path(tmp) / 'missing', 'true')
            self.assertEqual(result.returncode, 0)
            self.assertIn('-accel off', result.stdout)
            self.assertIn('mode=software', result.stdout)
            self.assertIn('warning', result.stderr)

    def test_accessible_device_uses_hardware_in_either_mode(self):
        with tempfile.TemporaryDirectory() as tmp:
            device = Path(tmp) / 'device'
            device.touch()
            for flag in ('true', 'false'):
                with self.subTest(flag=flag):
                    result = run(device, flag)
                    self.assertEqual(result.returncode, 0)
                    self.assertIn('options=', result.stdout)
                    self.assertIn('mode=hardware-kvm', result.stdout)
                    self.assertNotIn('-accel off', result.stdout)

    def test_invalid_input_fails(self):
        self.assertNotEqual(run('/missing', 'yes').returncode, 0)
        self.assertNotEqual(subprocess.run(['bash', str(SCRIPT)], capture_output=True).returncode, 0)


if __name__ == '__main__':
    unittest.main()
