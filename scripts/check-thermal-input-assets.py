#!/usr/bin/env python3
"""Keep downloadable thermal inputs identical to the actually exercised examples."""
import json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def main():
 pairs=[('examples/thermal-context.json','web/public/thermal-inputs/thermal-context.json'),('examples/thermal-coupled-request.json','web/public/thermal-inputs/simulation-request.json'),('verification/fixtures/building-thermal/project.json','web/public/thermal-inputs/model.json')]
 for source,destination in pairs:
  if (ROOT/source).read_bytes()!=(ROOT/destination).read_bytes():raise ValueError('Thermal download differs from exercised source: '+destination)
 context=json.loads((ROOT/pairs[0][0]).read_text());request=json.loads((ROOT/pairs[1][0]).read_text())
 assert all(request['network'][key]==value for key,value in context.items()),'Worked request and sidecar differ'
 assert context['thermalEnvelope']['network']['parameterSource'].startswith('Illustrative teaching model'),'Review the worked-example source claims'
 print('Thermal input downloads match their exercised model, context and full request')
if __name__=='__main__':main()
