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

class DownloadRetryTests(unittest.TestCase):
    def test_maven_rate_limit_uses_same_digest_verified_mirror(self):
        import io
        import urllib.error
        from unittest.mock import patch
        from oracle_tools import pinned_download
        body = b'complete pinned bytes'
        pin = {'source': 'https://repo.maven.apache.org/maven2/example/tool.zip',
               'sha256': hashlib.sha256(body).hexdigest()}
        calls = []
        def fetch(url, **kwargs):
            calls.append(url)
            if len(calls) == 1:
                raise urllib.error.HTTPError(url, 429, 'Too Many Requests', {}, None)
            return io.BytesIO(body)
        with tempfile.TemporaryDirectory() as folder, patch('oracle_tools.urllib.request.urlopen', side_effect=fetch), patch('oracle_tools.time.sleep'):
            target = pinned_download(pin, Path(folder)/'tool.zip')
            self.assertEqual(target.read_bytes(), body)
            self.assertEqual(calls, [pin['source'], pin['source'].replace('repo.maven.apache.org', 'repo1.maven.org')])

    def test_checksum_mismatch_never_falls_back_or_publishes(self):
        import io
        from unittest.mock import patch
        from oracle_tools import pinned_download
        pin = {'source': 'https://repo.maven.apache.org/maven2/example/tool.zip',
               'sha256': hashlib.sha256(b'expected').hexdigest()}
        with tempfile.TemporaryDirectory() as folder, patch('oracle_tools.urllib.request.urlopen', return_value=io.BytesIO(b'tampered')) as fetch:
            target = Path(folder)/'tool.zip'
            with self.assertRaisesRegex(ValueError, 'checksum mismatch'):
                pinned_download(pin, target)
            self.assertFalse(target.exists())
            self.assertEqual(fetch.call_count, 1)

    def test_retry_count_is_bounded_and_partial_file_is_removed(self):
        import urllib.error
        from unittest.mock import patch
        from oracle_tools import pinned_download
        pin = {'source': 'https://repo.maven.apache.org/maven2/example/tool.zip',
               'sha256': hashlib.sha256(b'expected').hexdigest()}
        with tempfile.TemporaryDirectory() as folder, patch('oracle_tools.urllib.request.urlopen', side_effect=urllib.error.URLError('unavailable')) as fetch, patch('oracle_tools.time.sleep'):
            target = Path(folder)/'tool.zip'
            with self.assertRaises(urllib.error.URLError):
                pinned_download(pin, target)
            self.assertEqual(fetch.call_count, 6)
            self.assertFalse(target.exists())
            self.assertEqual([p.name for p in Path(folder).iterdir()], ['tool.zip.lock'])
