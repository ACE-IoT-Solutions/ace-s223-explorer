#!/usr/bin/env python3
"""Import model-selectable source configurations, separate from validation fixtures.

Numeric placeholder values instantiate design-dependent source equations only. Runtime
requires real model design Properties and reevaluates every primitive assignment.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
ROOT=Path(__file__).resolve().parents[1]
TYPES='Buildings.Controls.OBC.ASHRAE.G36.Types.'
TERMINAL='Buildings.Controls.OBC.ASHRAE.G36.TerminalUnits.Reheat.Controller'
AHU='Buildings.Controls.OBC.ASHRAE.G36.AHUs.MultiZone.VAV.Controller'
DESIGN='VAreBreZon_flow=0.006,VPopBreZon_flow=0.009,VMin_flow=0.12,VCooMax_flow=0.5,VHeaMin_flow=0,VHeaMax_flow=0.3'
def main():
    p=argparse.ArgumentParser();p.add_argument('--scratch',type=Path,default=ROOT/'target/g36-configurations');p.add_argument('--output',type=Path,default=ROOT/'data/g36');a=p.parse_args()
    tools=json.loads((ROOT/'target/followup-tools/tool-paths.json').read_text());pin=json.loads((ROOT/'data/g36/source-pin.json').read_text())
    archive=ROOT/'target/followup-tools/modelica-buildings-d3d8e6f.tar.gz';assert hashlib.sha256(archive.read_bytes()).hexdigest()==pin['sha256']
    a.scratch.mkdir(parents=True,exist_ok=True);core=ROOT/'target/g36-import-repro/core.json';assert core.is_file(),'Generate pinned core via build-g36-import.py first'
    cases=[]
    for flags in range(8):
        mods='venStd='+TYPES+'VentilationStandard.ASHRAE62_1,'+','.join('have_'+name+'='+str(bool(flags&(1<<bit))).lower() for bit,name in enumerate(['winSen','occSen','CO2Sen']))+','+DESIGN
        cases.append((f'vav-reheat-c{flags}',TERMINAL,mods))
    for heating in [False,True]:
        mods='eneStd='+TYPES+'EnergyStandard.ASHRAE90_1,venStd='+TYPES+'VentilationStandard.ASHRAE62_1,minOADes='+TYPES+'OutdoorAirSection.SingleDamper,buiPreCon='+TYPES+'PressureControl.BarometricRelief,have_frePro=false,heaCoi='+TYPES+'HeatingCoil.'+('WaterBased' if heating else 'None')
        cases.append(('ahu-controller'+('' if heating else '-no-heat'),AHU,mods))
    script=a.scratch/'instantiate.mos'
    lines=['loadFile('+json.dumps(tools['modelicaRoot']+'/Modelica/package.mo')+');','loadFile('+json.dumps(tools['buildingsRoot']+'/Buildings/package.mo')+');']
    for name,cls,mods in cases:lines.append('writeFile('+json.dumps(str((a.scratch/(name+'-instance.json')).resolve()))+',getModelInstance('+cls+',modifier='+json.dumps('('+mods+')')+'));')
    lines.append('getErrorString();');script.write_text('\n'.join(lines)+'\n')
    result=subprocess.run([tools['omc'],str(script.resolve())],capture_output=True,text=True,check=True);(a.scratch/'compiler.log').write_text(result.stdout+result.stderr)
    for name,cls,mods in cases:
        subprocess.run(['python3',str(ROOT/'scripts/import-buildings-g36.py'),'--instance',str(a.scratch/(name+'-instance.json')),'--output',str(a.output/name),'--name','vav-reheat' if name.startswith('vav-reheat') else 'ahu-controller','--core',str(core)],check=True)
        config={'sourceClass':cls,'structuralModifiers':mods,'numericDesignValues':'Instantiation placeholders are replaced by required model design Properties before generation.'}
        (a.output/name/'configuration.json').write_text(json.dumps(config,indent=2)+'\n')
if __name__=='__main__':main()
