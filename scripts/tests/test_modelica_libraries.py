import sys
from pathlib import Path
import tempfile
import unittest
sys.path.insert(0, str(Path(__file__).parents[1]))
from modelica_libraries import load_pinned_modelica


class ModelicaLibraryTests(unittest.TestCase):
    def test_exact_dependency_files_precede_modelica(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for file in ['Complex.mo', 'ModelicaServices/package.mo', 'Modelica/package.mo']:
                p = root/file
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text('annotation(\nversion="4.1.0");\n')
            script = load_pinned_modelica(root)
            self.assertLess(script.index('Complex.mo'), script.index('ModelicaServices/package.mo'))
            self.assertLess(script.index('ModelicaServices/package.mo'), script.index('Modelica/package.mo'))
            self.assertNotIn('installPackage', script)
            with self.assertRaisesRegex(ValueError, 'version'):
                load_pinned_modelica(root, '3.2.3')
            (root/'Complex.mo').unlink()
            with self.assertRaises(FileNotFoundError):
                load_pinned_modelica(root)
