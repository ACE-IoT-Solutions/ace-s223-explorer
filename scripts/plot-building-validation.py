#!/usr/bin/env python3
"""Export measured room convergence and published VDI references without fabricated native curves."""
import argparse,csv,gzip,json
from pathlib import Path
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--rooms',type=Path,required=True);p.add_argument('--vdi',type=Path,required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=True)
fig,axes=plt.subplots(2,2,figsize=(12,8),layout='constrained')
colors=['#146b8f','#cc651d']
case=a.rooms/'ventilation-cooling'
with (case/'reference_res.csv').open() as f:rows=list(csv.DictReader(f))
native=json.loads(gzip.decompress((case/'dt15-native.json.gz').read_bytes()))['result']['samples']
ax=axes[0,0]
for room,port,color in zip(['room-a','room-b'],['roomA.T','roomB.T'],colors):
 ax.plot([float(r['time'])/3600 for r in rows],[float(r[port])-273.15 for r in rows],color=color,label=room+' Modelica')
 ax.plot([r['timeSeconds']/3600 for r in native[::8]],[r['nodeTemperaturesC']['air:urn:pid:room-validation:entity:'+room] for r in native[::8]],'o',ms=3,mfc='none',color=color,label=room+' Rust, 15 s')
ax.set(title='Two-room ventilation cooling',xlabel='Hours',ylabel='Air temperature (°C)');ax.legend(fontsize=8)
ax=axes[0,1]
for case in ['ventilation-cooling','ventilated-gains','higher-flow-unequal-rooms']:
 r=json.loads((a.rooms/case/'result.json').read_text())
 ax.loglog([60,30,15,1],[r['checks'][k]['maxTemperatureErrorK'] for k in ['dt60','dt30','dt15','dt1']],'o-',label=case)
ax.set(title='Measured timestep convergence',xlabel='Internal physics interval (s)',ylabel='Maximum temperature error (K)');ax.legend(fontsize=8)
for number,ax in zip([1,2],axes[1]):
 with (a.vdi/('TestCase'+str(number))/'reference_res.csv').open() as f:rows=list(csv.DictReader(f))
 for day,color in zip([1,10,60],['#146b8f','#cc651d','#37833d']):
  chosen=[r for r in rows if (day-1)*86400<=float(r['time'])<=day*86400]
  ax.plot([(float(r['time'])-(day-1)*86400)/3600 for r in chosen],[float(r['thermalZoneTwoElements.TAir'])-273.15 for r in chosen],label=f'Published Modelica, day {day}',color=color)
 ax.set(title=f'VDI 6007 case {number}: native model unsupported',xlabel='Hour of day',ylabel='Air temperature (°C)');ax.legend(fontsize=8)
for ax in axes.flat:ax.grid(alpha=.2)
fig.suptitle('Building-physics validation: current room-air scope and envelope gaps',fontsize=14)
fig.savefig(a.output/'building-validation.svg');fig.savefig(a.output/'building-validation.png',dpi=160)
