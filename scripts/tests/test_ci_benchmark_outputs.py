"""Cached target directories must never become new benchmark evidence."""
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class BenchmarkOutputIsolation(unittest.TestCase):
    def test_workflows_choose_fresh_paths_outside_restored_build_targets(self):
        for name in ['obc-benchmarks.yml', 'building-physics.yml']:
            workflow = (ROOT / '.github/workflows' / name).read_text()
            setup = next(line.strip()[5:] for line in workflow.splitlines()
                         if line.strip().startswith('run: echo "directory='))
            self.assertIn('steps.benchmark-output.outputs.directory', workflow)
            with tempfile.TemporaryDirectory() as folder:
                root = Path(folder)
                (root / 'target').mkdir()
                old = root / 'target' / 'cached-result.json'
                old.write_bytes(b'preserve cached evidence')
                output = root / 'outputs'
                env = {**os.environ, 'RUNNER_TEMP': str(root / 'runner-temp'),
                       'GITHUB_RUN_ID': '123', 'GITHUB_OUTPUT': str(output)}
                paths = []
                for attempt in ['1', '2']:
                    subprocess.run(['sh', '-eu', '-c', setup], check=True,
                                   env={**env, 'GITHUB_RUN_ATTEMPT': attempt})
                    path = Path(output.read_text().splitlines()[-1].split('=', 1)[1])
                    self.assertTrue(path.is_relative_to(root / 'runner-temp'))
                    self.assertFalse(path.exists())
                    path.mkdir(parents=True)
                    (path / 'retained-result').write_text(attempt)
                    paths.append(path)
                self.assertNotEqual(*paths)
                self.assertEqual((paths[0] / 'retained-result').read_text(), '1')
                self.assertEqual(old.read_bytes(), b'preserve cached evidence')

    def test_both_harnesses_still_reject_overwriting_existing_evidence(self):
        for script in ['run-obc-benchmarks.sh', 'run-building-validation.sh']:
            with tempfile.TemporaryDirectory() as folder:
                output = Path(folder) / 'existing'
                output.mkdir()
                receipt = output / 'receipt.json'
                receipt.write_bytes(b'original receipt')
                run = subprocess.run(['sh', str(ROOT / 'scripts' / script), str(output)],
                                     cwd=ROOT, capture_output=True, text=True)
                self.assertEqual(run.returncode, 1)
                self.assertIn('preserve', run.stderr)
                self.assertEqual(receipt.read_bytes(), b'original receipt')


if __name__ == '__main__':
    unittest.main()
