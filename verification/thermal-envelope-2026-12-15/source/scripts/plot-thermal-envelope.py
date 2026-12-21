#!/usr/bin/env python3
"""Plot captured VDI hourly means; expected curves are read only from Modelica."""
import argparse
import csv
import gzip
import json
from pathlib import Path
import matplotlib.pyplot as plt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path)
    args = parser.parse_args()
    plt.rcParams.update({'svg.hashsalt': 's223-thermal-envelope', 'font.size': 10})
    fig, axes = plt.subplots(2, 3, figsize=(13, 7), constrained_layout=True)
    for row, name in enumerate(['TestCase1', 'TestCase2']):
        folder = args.directory / name
        reference = {float(r['time']): r for r in csv.DictReader(gzip.decompress((folder / 'reference.csv.gz').read_bytes()).decode().splitlines())}
        native = json.loads(gzip.decompress((folder / 'dt60-native.json.gz').read_bytes()))['result']
        samples = {s['timeSeconds']: s for s in native['samples']}
        for column, day in enumerate([1, 10, 60]):
            ax = axes[row, column]
            times = [(day-1)*86400 + hour*3600 for hour in range(1, 25)]
            hours = list(range(1, 25))
            ax.plot(hours, [float(reference[t]['mean.y'])-273.15 for t in times], label='Unchanged Modelica hourly mean', linewidth=2)
            ax.plot(hours, [samples[t]['intervalMeanTemperaturesC']['air'] for t in times], '--', label='Rust envelope (60 s)', linewidth=1.5)
            ax.scatter(hours, [float(reference[t]['reference.y[1]'])-273.15 for t in times], marker='x', s=18, color='#555555', label='Published rounded table')
            ax.set_title(f'{"Convective" if row == 0 else "Radiative"} gains · day {day}')
            ax.set_xlabel('Hour of day'); ax.set_ylabel('Hourly mean air temperature (°C)'); ax.grid(alpha=.2)
    handles, labels = axes[0, 0].get_legend_handles_labels()
    fig.legend(handles, labels, loc='outside lower center', ncols=3)
    fig.suptitle('Selected VDI 6007 room-envelope checks — HVAC coupling not included')
    fig.savefig(args.directory/'hourly-means.svg', metadata={'Date': None})
    plt.close(fig)
    result = json.loads((args.directory/'result.json').read_text())
    fig, ax = plt.subplots(figsize=(7, 4), constrained_layout=True)
    for name, case in result['cases'].items():
        steps = sorted(map(int, case['cadences']))
        ax.loglog(steps, [case['cadences'][str(dt)]['maximumHourlyMeanErrorK'] for dt in steps], 'o-', label=name)
    ax.set_xlabel('Integration step (s)'); ax.set_ylabel('Maximum hourly-mean error vs Modelica (K)')
    ax.set_title('First-order convergence over all 1,440 hours'); ax.grid(alpha=.2); ax.legend()
    fig.savefig(args.directory/'convergence.svg', metadata={'Date': None})


if __name__ == '__main__':
    main()
