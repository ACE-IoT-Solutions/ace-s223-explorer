"""Reference execution must work without an installed Modelica package cache."""
import importlib.util
from contextlib import redirect_stdout
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
spec = importlib.util.spec_from_file_location('g36_reference', SCRIPTS/'check-g36-buildings-reference.py')
reference = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reference)


class ReferenceExecutionTests(unittest.TestCase):
    def execute(self, root, solver):
        modelica, buildings = root/'msl', root/'buildings'
        for name in ['Complex.mo', 'ModelicaServices/package.mo', 'Modelica/package.mo']:
            path = modelica/name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text('annotation(\nversion="4.1.0");\n')
        source = buildings/'Buildings/Controls/OBC/ASHRAE/G36/Generic/Validation/TrimAndRespond.mo'
        source.parent.mkdir(parents=True, exist_ok=True)
        source.write_text('model TrimAndRespond end TrimAndRespond;')
        tools = root/'target/followup-tools/tool-paths.json'
        tools.parent.mkdir(parents=True, exist_ok=True)
        tools.write_text(json.dumps({'modelicaRoot': str(modelica), 'buildingsRoot': str(buildings), 'omc': 'fake-omc'}))
        with patch.object(reference, 'ROOT', root), patch.object(reference.subprocess, 'run', side_effect=solver):
            with patch.object(sys, 'argv', ['reference', 'trim-respond', '--output', str(root/'out'), '--scratch', str(root/'scratch')]):
                with redirect_stdout(io.StringIO()):reference.main()

    def test_clean_library_cache_uses_exact_pinned_dependencies(self):
        def solver(command, **kwargs):
            script = Path(command[1]).read_text()
            self.assertNotIn('loadModel(', script)
            self.assertLess(script.index('Complex.mo'), script.index('ModelicaServices/package.mo'))
            self.assertLess(script.index('ModelicaServices/package.mo'), script.index('Modelica/package.mo'))
            self.assertIn('getVersion(Modelica)', script)
            (Path(kwargs['cwd'])/'reference_res.csv').write_text('time,y\n0,0\n7200,1\n')
            return subprocess.CompletedProcess(command, 0, 'simulation finished', '')
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            self.execute(root, solver)
            self.assertTrue(json.loads((root/'out/execution.json').read_text())['actualExternalExecution'])

    def test_failed_process_cannot_pass_with_partial_csv(self):
        def solver(command, **kwargs):
            (Path(kwargs['cwd'])/'reference_res.csv').write_text('time,y\n7200,1\n')
            return subprocess.CompletedProcess(command, 1, '', 'compile failed')
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaisesRegex(AssertionError, 'Reference simulation failed'):
                self.execute(Path(folder), solver)
            self.assertFalse((Path(folder)/'out/execution.json').exists())

    def test_zero_exit_with_only_stale_csv_cannot_pass(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root/'scratch').mkdir()
            (root/'scratch/reference_res.csv').write_text('time,y\n7200,1\n')
            with self.assertRaisesRegex(AssertionError, 'Reference simulation failed'):
                self.execute(root, lambda command, **kwargs: subprocess.CompletedProcess(command, 0, '', ''))
            self.assertFalse((root/'out/execution.json').exists())


if __name__ == '__main__':
    unittest.main()
