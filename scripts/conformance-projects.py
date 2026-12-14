#!/usr/bin/env python3
"""List a deterministic partition of every shipped current-schema model."""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--shard', type=int, required=True)
    parser.add_argument('--shards', type=int, default=3)
    args = parser.parse_args()
    if not 1 <= args.shard <= args.shards:
        parser.error('Expected 1 <= shard <= shards')
    projects = [str(path.relative_to(ROOT)) for path in sorted((ROOT / 'examples').glob('*.json'))
                if json.loads(path.read_text()).get('schema') == 'pid-project-v1']
    if not projects:
        parser.error('No current-schema models found')
    print('\n'.join(projects[args.shard - 1::args.shards]))


if __name__ == '__main__':
    main()
