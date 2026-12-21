#!/usr/bin/env python3
"""The independent reference must reject omitted gains and wrong room storage."""
import argparse,copy,csv,importlib.util,json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
spec=importlib.util.spec_from_file_location('rooms',ROOT/'scripts/check-building-room-physics.py');rooms=importlib.util.module_from_spec(spec);spec.loader.exec_module(rooms)
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--rooms',type=Path,required=True);p.add_argument('--output',type=Path,required=True);p.add_argument('--cli',type=Path,default=ROOT/'target/release/s223-cli');a=p.parse_args();a.output=a.output.resolve();a.output.mkdir(parents=True,exist_ok=False)
 criteria=json.loads((rooms.FIXTURE/'cases.json').read_text())['criteria'];results={}
 for name,case in [('omitted-room-gain','ventilated-gains'),('wrong-room-storage','ventilation-cooling')]:
  folder=a.output/name;folder.mkdir();request=json.loads((a.rooms/case/'dt15-request.json').read_text())
  if name=='omitted-room-gain':request['network']['zoneHeatLoadsW']['room-b']=0
  else:request['network']['nodeVolumesM3']['room-a']*=3
  response=rooms.native_run(a.cli.resolve(),rooms.FIXTURE/'project.json',request,folder,'negative')
  with (a.rooms/case/'reference_res.csv').open() as stream:rows=list(csv.DictReader(stream))
  comparison=rooms.compare_room(response['result'],rows,criteria)
  if comparison['pass']:raise ValueError('Negative control falsely accepted: '+name)
  result={'detected':True,'maximumTemperatureDisagreementK':comparison['maxTemperatureErrorK'],'expectedToleranceK':comparison['valueToleranceK'],'maximumEnergyResidualJ':comparison['maximumEnergyResidualJ'],'meaning':'A conserving solve with deliberately incorrect physical input must not match the unchanged independent reference.'};rooms.write(folder/'result.json',result);results[name]=result;print(name,'detected',result['maximumTemperatureDisagreementK'],flush=True)
 rooms.write(a.output/'result.json',{'status':'pass','negativeControls':results,'nativeCliSha256':rooms.sha(a.cli),'checkerSha256':rooms.sha(__file__)})
if __name__=='__main__':main()
