"""Install pinned oracle archives once, without modifying a live Java classpath."""
from contextlib import contextmanager
import fcntl
import hashlib
from pathlib import Path
import shutil
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
import zipfile


@contextmanager
def locked(path):
    with path.open('a') as stream:
        fcntl.flock(stream, fcntl.LOCK_EX)
        try:
            yield
        finally:
            fcntl.flock(stream, fcntl.LOCK_UN)


def pinned_download(pin, target):
    target = Path(target)
    target.parent.mkdir(parents=True, exist_ok=True)
    with locked(target.with_name(target.name + '.lock')):
        if not target.exists():
            with tempfile.NamedTemporaryFile(dir=target.parent, delete=False) as stream:
                temporary = Path(stream.name)
                try:
                    source = pin['source']
                    locations = [source]
                    parsed = urllib.parse.urlsplit(source)
                    mirrors = {'repo.maven.apache.org': 'repo1.maven.org',
                               'repo1.maven.org': 'repo.maven.apache.org'}
                    if parsed.scheme == 'https' and parsed.netloc in mirrors:
                        locations.append(urllib.parse.urlunsplit(parsed._replace(netloc=mirrors[parsed.netloc])))
                    for attempt in range(6):
                        stream.seek(0)
                        stream.truncate()
                        try:
                            with urllib.request.urlopen(locations[attempt % len(locations)], timeout=60) as response:
                                shutil.copyfileobj(response, stream)
                            break
                        except (urllib.error.URLError, TimeoutError) as error:
                            retryable = (not isinstance(error, urllib.error.HTTPError)
                                         or error.code in {408, 429, 500, 502, 503, 504}
                                         or (error.code == 404 and len(locations) > 1))
                            if not retryable or attempt == 5:
                                raise
                            time.sleep(min(2 ** attempt, 8))
                    stream.close()
                    if hashlib.sha256(temporary.read_bytes()).hexdigest() != pin['sha256']:
                        raise ValueError('External tool archive checksum mismatch')
                    temporary.replace(target)
                finally:
                    temporary.unlink(missing_ok=True)
        if hashlib.sha256(target.read_bytes()).hexdigest() != pin['sha256']:
            raise ValueError(f'External tool checksum mismatch: {target.name}')
    return target


def pinned_distribution(pin, cache):
    """Content-addressed, atomic extraction; existing files are only read/verified."""
    cache = Path(cache)
    archive = pinned_download(pin, cache / 'shacl-1.4.4-bin.zip')
    destination = cache / ('topbraid-' + pin['sha256'])
    with locked(cache / 'topbraid-install.lock'):
        with zipfile.ZipFile(archive) as bundle:
            for member in bundle.infolist():
                if not (destination / member.filename).resolve().is_relative_to(destination.resolve()):
                    raise ValueError('Unsafe pinned dependency archive path')
            if not destination.exists():
                staging = Path(tempfile.mkdtemp(prefix='oracle-install-', dir=cache))
                try:
                    bundle.extractall(staging)
                    staging.rename(destination)
                finally:
                    if staging.exists():
                        shutil.rmtree(staging)
            for member in bundle.infolist():
                if member.is_dir():
                    continue
                actual = destination / member.filename
                if (not actual.is_file() or hashlib.sha256(actual.read_bytes()).digest()
                        != hashlib.sha256(bundle.read(member)).digest()):
                    raise ValueError(f'Extracted oracle dependency checksum mismatch: {member.filename}')
    return destination
