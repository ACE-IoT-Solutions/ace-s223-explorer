import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import zipfile

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
from oracle_tools import pinned_distribution


class OracleCacheTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.archive = self.root / 'source.zip'

    def pin(self, members):
        with zipfile.ZipFile(self.archive, 'w') as bundle:
            for name, data in members.items():
                bundle.writestr(name, data)
        return {'source': self.archive.as_uri(),
                'sha256': hashlib.sha256(self.archive.read_bytes()).hexdigest()}

    def test_concurrent_installers_publish_identical_complete_immutable_files(self):
        pin = self.pin({'shacl-1.4.4/lib/library.jar': b'complete dependency' * 10000})
        code = ('import sys,json;sys.path.insert(0,sys.argv[1]);'
                'from oracle_tools import pinned_distribution;'
                'print(pinned_distribution(json.loads(sys.argv[2]),sys.argv[3]))')
        jobs = [subprocess.Popen([sys.executable, '-c', code, str(SCRIPTS),
                                 json.dumps(pin), str(self.root / 'cache')],
                                 stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
                for _ in range(6)]
        paths = []
        for job in jobs:
            stdout, stderr = job.communicate(timeout=30)
            self.assertEqual(job.returncode, 0, stderr)
            paths.append(stdout.strip())
        self.assertEqual(len(set(paths)), 1)
        dependency = Path(paths[0]) / 'shacl-1.4.4/lib/library.jar'
        before = dependency.stat().st_mtime_ns
        pinned_distribution(pin, self.root / 'cache')
        self.assertEqual(dependency.stat().st_mtime_ns, before)
        self.assertEqual(dependency.read_bytes(), b'complete dependency' * 10000)

    def test_changed_extracted_dependency_fails_closed(self):
        pin = self.pin({'lib/library.jar': b'original'})
        destination = pinned_distribution(pin, self.root / 'cache')
        (destination / 'lib/library.jar').write_bytes(b'tampered')
        with self.assertRaisesRegex(ValueError, 'dependency checksum mismatch'):
            pinned_distribution(pin, self.root / 'cache')

    def test_traversal_is_rejected_before_extraction(self):
        pin = self.pin({'../escaped.jar': b'bad'})
        with self.assertRaisesRegex(ValueError, 'Unsafe'):
            pinned_distribution(pin, self.root / 'cache')
        self.assertFalse((self.root / 'cache/escaped.jar').exists())

    def test_archive_pin_is_checked_before_install(self):
        pin = self.pin({'lib/library.jar': b'original'})
        pin['sha256'] = '0' * 64
        with self.assertRaisesRegex(ValueError, 'checksum mismatch'):
            pinned_distribution(pin, self.root / 'cache')
        self.assertFalse(list((self.root / 'cache').glob('topbraid-*')))
