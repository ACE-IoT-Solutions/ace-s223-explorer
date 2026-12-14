"""A partial MAT file must not make a failed numerical solve acceptable."""
import importlib.util
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).parents[1]))
spec = importlib.util.spec_from_file_location(
    'independent_physics', Path(__file__).parents[1] / 'check-independent-physics.py')
physics = importlib.util.module_from_spec(spec)
spec.loader.exec_module(physics)


class ExecutionTests(unittest.TestCase):
    def test_failed_solver_with_partial_result_is_rejected_before_decoding(self):
        def failed_solver(command, **kwargs):
            (Path(kwargs['cwd']) / 'PhysicsHarness_res.mat').write_bytes(b'partial')
            return subprocess.CompletedProcess(command, 0,
                'Simulation execution failed: Integrator failed at time 0', '')

        with tempfile.TemporaryDirectory() as folder:
            with patch.object(physics, 'load_pinned_modelica', return_value=''):
                with patch.object(physics.subprocess, 'run', side_effect=failed_solver):
                    with patch.object(physics, 'export_mat_csv') as decode:
                        with self.assertRaisesRegex(AssertionError, 'Actual Modelica execution failed'):
                            physics.execute_modelica(
                                {'modelicaRoot': folder, 'buildingsRoot': folder, 'omc': 'omc'},
                                {'command': 0}, Path(folder), 1e-9, 'fine', 1)
                        decode.assert_not_called()
