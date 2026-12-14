#!/usr/bin/env python3
"""Reproduce the declared two-mixed-tank steady limit; not a simulation witness."""
import argparse
import hashlib
import json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
path=ROOT/'examples/simulation-request.json'; request=json.loads(path.read_text())
ca=request['airMassFlowKgS']*1006.0; cw=request['waterMassFlowKgS']*4182.0
minimum=min(ca,cw); maximum=max(ca,cw); ratio=request['coilConductanceRatio']; ua=ratio*minimum
inlet=request['outdoorAirFraction']*request['outdoorAirC']+(1-request['outdoorAirFraction'])*request['returnAirC']
water=request['chilledWaterC']
q=(inlet-water)/(1/ca+1/ua+1/cw)
outlet=inlet-q/ca; effectiveness=1/(1+minimum/maximum+1/ratio)
assert abs(q-effectiveness*minimum*(inlet-water))<1e-8
assert abs(ca*(inlet-outlet)-q)<1e-8
assert outlet>13 and outlet<21
result={
 'status':'declared-model-analytic-reproduction-not-runtime-regulation-proof',
 'requestPath':'examples/simulation-request.json','requestSha256':hashlib.sha256(path.read_bytes()).hexdigest(),
 'sourceWitnesses':['contracts/control-artifacts.md: two well-mixed tanks','crates/s223-plant-sim/src/network_runtime.rs: CP_AIR, CP_WATER and shared signed coil exchange'],
 'fullOpen':{'airCapacityWPerK':ca,'waterCapacityWPerK':cw,'uaWPerK':ua,'airInletC':inlet,'waterInletC':water,'heatW':q,'airOutletC':outlet,'effectiveness':effectiveness,'infiniteUaEffectivenessCeiling':1/(1+minimum/maximum)},
 'interpretation':'13C is outside this full-open steady capacity; 21C has headroom. Transient/controller/runtime acceptance remains separate.'}
parser=argparse.ArgumentParser(); parser.add_argument('--check',action='store_true'); args=parser.parse_args()
output=json.dumps(result,indent=2)+'\n'; target=ROOT/'verification/c8-coil-reachability.json'
if args.check:
    if target.read_text()!=output: raise ValueError('Stale analytic reachability record')
else: target.write_text(output)
print(f'Full-open mixed-tank outlet {outlet:.5f}C; epsilon {effectiveness:.6f}; infinite-UA ceiling {result["fullOpen"]["infiniteUaEffectivenessCeiling"]:.6f}.')
