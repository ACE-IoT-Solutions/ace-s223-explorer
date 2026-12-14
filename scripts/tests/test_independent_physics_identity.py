"""The numerical oracle must select the exact graph identity in native traces."""
import importlib.util
from pathlib import Path
import unittest
import sys
sys.path.insert(0, str(Path(__file__).parents[1]))

spec = importlib.util.spec_from_file_location('physics', Path(__file__).parents[1] / 'check-independent-physics.py')
physics = importlib.util.module_from_spec(spec)
spec.loader.exec_module(physics)


class IdentityTests(unittest.TestCase):
    def test_temperature_comparison_uses_exact_project_namespace(self):
        namespace = 'urn:pid:reference-vav:entity:'
        temperatures = {}
        reference = {}
        for medium, nodes in [('air', physics.AIR), ('water', physics.WATER)]:
            for index, node in enumerate(nodes, 1):
                temperatures[f'{medium}:{namespace}{node}'] = 25.0
                temperatures[f'{medium}:urn:pid:another:entity:{node}'] = 999.0
                reference[f'{medium}[{index}].T'] = 298.15
        native = {'samples': [{'timeSeconds': 0, 'nodeTemperaturesC': temperatures}]}
        result = physics.compare_temperatures(native, {0: reference}, namespace)
        self.assertLess(result['maximumAbsoluteTemperatureErrorC'], 1e-10)
        with self.assertRaises(KeyError):
            physics.compare_temperatures(native, {0: reference}, 'urn:pid:missing:entity:')


if __name__ == '__main__':
    unittest.main()
