#!/usr/bin/env python3
"""Summarize actual all-targets Clippy JSON without treating warnings as a clean pass."""
import argparse
import collections
import hashlib
import json
from pathlib import Path


def audit(path):
    findings = set()
    errors = []
    finished = False
    artifacts = 0
    for line in path.read_text().splitlines():
        if not line.strip():
            continue
        record = json.loads(line)
        if record.get('reason') == 'build-finished':
            finished = record.get('success') is True
        if record.get('reason') == 'compiler-artifact':
            artifacts += 1
        if record.get('reason') != 'compiler-message':
            continue
        message = record['message']
        for span in message.get('spans', []):
            if not span.get('is_primary') or not span['file_name'].startswith('crates/'):
                continue
            if message['level'] == 'error':
                errors.append(message['message'])
            if message['level'] == 'warning':
                findings.add((span['file_name'], span['line_start'], span['column_start'],
                              (message.get('code') or {}).get('code'), message['message']))
    if not finished or not artifacts:
        raise ValueError('Clippy audit requires a complete successful Cargo JSON stream with compiled targets')
    generated = sum(row[0] == 'crates/s223-model/src/catalog.rs' for row in findings)
    return {
        'scope': 'Unique primary source-location/code/message warnings, including tests. A successful Clippy process is not zero-warning acceptance.',
        'inputSha256': hashlib.sha256(path.read_bytes()).hexdigest(),
        'errors': errors,
        'uniqueWarnings': len(findings),
        'generatedCatalogWarnings': generated,
        'handwrittenWarnings': len(findings) - generated,
        'zeroAuthoredWarnings': len(findings) == generated and not errors,
        'byCrate': dict(sorted(collections.Counter(row[0].split('/')[1] for row in findings).items())),
        'byCode': dict(sorted(collections.Counter(row[3] or 'rustc' for row in findings).items())),
        'findings': [dict(zip(['path', 'line', 'column', 'code', 'message'], row)) for row in sorted(findings, key=str)],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('input', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    result = audit(args.input)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2) + '\n')
    print(f"Clippy audit: {result['handwrittenWarnings']} handwritten, {result['generatedCatalogWarnings']} generated warnings; zero-authored acceptance: {result['zeroAuthoredWarnings']}")
    if result['errors']:
        raise SystemExit(1)


if __name__ == '__main__':
    main()
