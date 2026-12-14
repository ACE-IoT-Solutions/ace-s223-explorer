import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "check-generated-conformance.py"
SPEC = importlib.util.spec_from_file_location("generated_conformance", SCRIPT)
CHECKER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECKER)


def sha(data):
    return hashlib.sha256(data).hexdigest()


class RuntimeProvenanceTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.cache = self.root / "target/followup-tools"
        self.cache.mkdir(parents=True)
        self.tool_paths = self.cache / "tool-paths.json"
        self.buildings_commit = "buildings-pin"
        self.msl_commit = "msl-pin"
        buildings = self.cache / f"modelica-buildings-{self.buildings_commit}"
        msl = self.cache / f"OpenModelica-ModelicaStandardLibrary-{self.msl_commit}"
        omc = self.cache / "openmodelica-mac/bin/omc"
        for relative in ("Buildings/package.mo",):
            path = buildings / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("Buildings")
        for relative in ("Modelica/package.mo", "Complex.mo", "ModelicaServices/package.mo"):
            path = msl / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(relative)
        omc.parent.mkdir(parents=True)
        omc.write_text("compiler")
        omc.chmod(0o755)
        self.tools = {"omc": str(omc), "buildingsRoot": str(buildings),
                      "modelicaRoot": str(msl), "checksumsVerified": True}
        self.tool_paths.write_text(json.dumps(self.tools))
        self.toolchain = {
            "buildings": {"commit": self.buildings_commit, "sha256": sha(b"buildings archive")},
            "modelicaStandardLibrary": {"commit": self.msl_commit, "sha256": sha(b"msl archive")},
            "openmodelica": {"archive": "omc.tar.gz", "sha256": sha(b"omc archive")},
        }
        for filename, payload in (("modelica-buildings-d3d8e6f.tar.gz", b"buildings archive"),
                                  ("modelica-standard-library-8df0769a.tar.gz", b"msl archive"),
                                  ("omc.tar.gz", b"omc archive")):
            (self.cache / filename).write_bytes(payload)
        (self.root / "scripts").mkdir()
        (self.root / "scripts/fetch-conformance-tools.py").write_text("fetcher")

    def test_records_actual_files_and_pin_checked_archives(self):
        evidence = CHECKER.runtime_provenance(self.tool_paths, self.tools, self.toolchain, self.root)
        self.assertEqual(evidence["actualFiles"]["openModelicaExecutable"]["sha256"], sha(b"compiler"))
        self.assertEqual(evidence["pinnedArchives"]["buildings"]["sha256"], sha(b"buildings archive"))
        self.assertTrue(evidence["pinnedArchives"]["openModelica"]["matchesToolchainPin"])
        self.assertEqual(evidence["toolPathsManifest"]["sha256"], sha(self.tool_paths.read_bytes()))

    def test_tampered_archive_fails_even_when_installer_boolean_is_true(self):
        (self.cache / "modelica-buildings-d3d8e6f.tar.gz").write_bytes(b"tampered")
        with self.assertRaisesRegex(ValueError, "Buildings archive checksum mismatch"):
            CHECKER.runtime_provenance(self.tool_paths, self.tools, self.toolchain, self.root)

    def test_changed_tool_paths_manifest_changes_freshness_digest(self):
        before = CHECKER.runtime_provenance(self.tool_paths, self.tools, self.toolchain, self.root)
        self.tools["operatorNote"] = "different manifest"
        self.tool_paths.write_text(json.dumps(self.tools))
        after = CHECKER.runtime_provenance(self.tool_paths, self.tools, self.toolchain, self.root)
        self.assertNotEqual(before["toolPathsManifest"]["sha256"], after["toolPathsManifest"]["sha256"])

    def test_missing_required_compiler_fails_closed(self):
        self.tools["omc"] = str(self.cache / "missing-omc")
        with self.assertRaises(FileNotFoundError):
            CHECKER.runtime_provenance(self.tool_paths, self.tools, self.toolchain, self.root)


if __name__ == "__main__":
    unittest.main()
