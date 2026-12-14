#!/usr/bin/env python3
"""Independently execute declared educational balances with published Modelica components.

Expected temperatures/flows come from MSL components solved by OpenModelica DASSL,
not native outputs. The reference topology is manually stated in the fixture;
this script does not recreate or import the native network solver.
"""
import argparse
import csv
import gzip
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from modelica_libraries import load_pinned_modelica
from modelica_results import export_mat_csv

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT/'verification/fixtures/independent-physics'
REFERENCE = FIXTURE/'GraphReferenceBalances.mo'
AIR = ['outdoor-air-damper','return-air-damper','mixing-box','filter','coil','fan','vav-damper']
WATER = ['valve','coil']


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False)+'\n')


def capture_native(cli, project, request, folder, step):
    request = dict(request, timestepSeconds=step)
    path = folder/f'request-dt{step}.json'; write(path, request)
    result = subprocess.run([str(cli),'simulate-project',str(project),str(path)],
                            cwd=ROOT,capture_output=True,text=True)
    (folder/f'native-dt{step}.stderr.log').write_text(result.stderr)
    encoded = result.stdout.encode()
    (folder/f'native-dt{step}.json.gz').write_bytes(gzip.compress(encoded,mtime=0))
    result.check_returncode()
    response = json.loads(encoded)
    assert response['result'] is not None, response.get('diagnostics')
    assert response['semantic']['complete'] and response['semantic']['conforms']
    return response['result']


def execute_modelica(tools, case, folder, tolerance, suffix, duration):
    parameters = {'closedLoop':case.get('closedLoop',False),
                  'fixedCommand':case.get('command',1), 'targetC':case.get('targetC',21),
                  'waterBoundaryC':case.get('waterBoundaryC',6),
                  'initialWaterC':case.get('initialWaterC',6),
                  'ratio':case.get('ratio',0.8), 'ratedWaterFlow':case.get('ratedWaterFlow',0.2),
                  'gain':case.get('gain',0.5),'integralTime':case.get('integralTime',60),
                  'couplingScale':case.get('couplingScale',1), 'leak':case.get('leak',0),
                  'airVolume':case.get('airVolume',120), 'waterVolume':case.get('waterVolume',0.15)}
    def literal(value):
        return str(value).lower() if isinstance(value,bool) else repr(float(value))
    harness = folder/f'Harness-{suffix}.mo'
    harness.write_text('within;\nmodel PhysicsHarness\n  extends ReferenceBalances('+', '.join(f'{k}={literal(v)}' for k,v in parameters.items())+');\nend PhysicsHarness;\n')
    variables = ['time', 'supplyAirC', 'waterFlow', 'command', 'energyResidualJ', 'coilHeatW']
    variables += [f'air[{i}].T' for i in range(1, 8)] + [f'water[{i}].T' for i in range(1, 3)]
    script = folder/f'execute-{suffix}.mos'
    quote=json.dumps
    # Keep the physical linear system intact at exactly zero conductance.
    # Tearing can choose a division by valve.G on OpenModelica 1.27; adding
    # artificial leakage would change the closed-valve reference physics.
    script.write_text(f'''setCommandLineOptions("--tearingMethod=noTearing");
setModelicaPath({quote(str(Path(tools['modelicaRoot']).resolve())+os.pathsep)} + getModelicaPath());
{load_pinned_modelica(tools['modelicaRoot'])}
loadFile({quote(str(Path(tools['buildingsRoot'])/'Buildings/package.mo'))});
loadFile({quote(str(REFERENCE))});
loadFile({quote(str(harness))});
simulate(PhysicsHarness, startTime=0, stopTime={duration}, numberOfIntervals={int(duration)}, method="dassl", tolerance={tolerance}, outputFormat="mat", variableFilter=".*");
getErrorString();
''')
    scratch=ROOT/'target/followup-tools/physics-execution';scratch.mkdir(exist_ok=True,parents=True)
    with tempfile.TemporaryDirectory(dir=scratch) as work:
        process=subprocess.run([tools['omc'],str(script)],cwd=work,capture_output=True,text=True,timeout=300)
        (folder/f'compiler-{suffix}.log').write_text(process.stdout+process.stderr)
        result=Path(work)/'PhysicsHarness_res.csv'
        mat = Path(work)/'PhysicsHarness_res.mat'
        assert process.returncode==0 and mat.exists() and 'The simulation finished successfully.' in process.stdout, f'Actual Modelica execution failed: {folder}/compiler-{suffix}.log'
        # Preserve the executed result even if decoding detects invalid data.
        (folder/f'modelica-{suffix}.mat.gz').write_bytes(gzip.compress(mat.read_bytes(),mtime=0))
        export_mat_csv(mat, result, variables)
        data=result.read_bytes();(folder/f'modelica-{suffix}.csv.gz').write_bytes(gzip.compress(data,mtime=0))
    rows=list(csv.DictReader(data.decode().splitlines()))
    assert rows and set(variables) <= set(rows[0]), 'Independent result export omitted required variables'
    # Event duplicates retain the final value at each exact output instant.
    by_time={round(float(row['time']),7):{k:float(v) for k,v in row.items()} for row in rows}
    assert all(math.isfinite(v) for row in by_time.values() for v in row.values())
    return by_time


def compare_temperatures(native, reference, namespace):
    maximum=0.; worst=None
    for sample in native['samples']:
        t=round(sample['timeSeconds'],7);expected=reference[t]
        for medium,nodes in [('air',AIR),('water',WATER)]:
            for index,node in enumerate(nodes,1):
                actual=sample['nodeTemperaturesC'][f'{medium}:{namespace}{node}']
                error=abs(actual-(expected[f'{medium}[{index}].T']-273.15))
                if error>maximum:maximum=error;worst={'time':t,'node':f'{medium}:{node}'}
    return {'maximumAbsoluteTemperatureErrorC':maximum,'worst':worst}


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cli',type=Path,required=True)
    parser.add_argument('--tool-paths',type=Path,default=ROOT/'target/followup-tools/tool-paths.json')
    parser.add_argument('--output',type=Path,default=ROOT/'verification/followups/independent-physics')
    parser.add_argument('--cases',type=Path,default=FIXTURE/'current-reference-cases.json',help='Current reviewed physical design cases; original cases remain available explicitly')
    parser.add_argument('--case',action='append',help='Focused development selection; omitted runs every case')
    args=parser.parse_args();output=args.output.resolve();output.mkdir(exist_ok=True,parents=True)
    (output/'result.json').unlink(missing_ok=True)
    cli=args.cli.resolve(strict=True);tools=json.loads(args.tool_paths.read_text())
    case_file=args.cases.resolve(strict=True)
    cases=json.loads(case_file.read_text())
    if args.case:cases=[case for case in cases if case['id'] in args.case]
    assert cases
    base_project=json.loads((ROOT/'examples/single-duct-vav.json').read_text())
    base_request=json.loads((ROOT/'examples/simulation-request.json').read_text())
    default_duration=7200
    tools['omc']=str(Path(tools['omc']).resolve(strict=True))
    version=subprocess.run([tools['omc'],'--version'],check=True,capture_output=True,text=True).stdout.strip()
    provenance={'tool':'OpenModelica','version':version,'method':'DASSL','tearingMethod':'noTearing','library':'Modelica4.1.0; Buildings15.0.0 for published PID',
                'nativeCliSha256':sha(cli),'omcSha256':sha(Path(tools['omc'])),
                'toolPathsSha256':sha(args.tool_paths),'adapterSha256':sha(Path(__file__)),
                'fixtureSha256':sha(REFERENCE),'casesSha256':sha(case_file),
                'referenceProjectSha256':sha(ROOT/'examples/single-duct-vav.json'),
                'scope':'Independent continuous physical balances in published MSL components, manually specified reference topology. Native transient comparisons require timestep convergence. No measured-building calibration or arbitrary-network proof.'}
    library_files=['Modelica/Thermal/HeatTransfer/Components/HeatCapacitor.mo',
                   'Modelica/Thermal/HeatTransfer/Components/Convection.mo',
                   'Modelica/Thermal/HeatTransfer/Sources/PrescribedHeatFlow.mo',
                   'Modelica/Electrical/Analog/Basic/VariableConductor.mo',
                   'Modelica/Electrical/Analog/Basic/Conductor.mo',
                   'Modelica/Electrical/Analog/Sources/ConstantVoltage.mo']
    provenance['publishedComponentHashes']={name:sha(Path(tools['modelicaRoot'])/name) for name in library_files}
    provenance['publishedValveCharacteristicSha256']=sha(Path(tools['buildingsRoot'])/'Buildings/Fluid/Actuators/BaseClasses/equalPercentage.mo')
    provenance['publishedPidSha256']=sha(Path(tools['buildingsRoot'])/'Buildings/Controls/OBC/CDL/Reals/PID.mo')
    write(output/'provenance.json',provenance)
    shutil.copyfile(REFERENCE,output/'ReferenceBalances.mo')
    shutil.copyfile(case_file,output/'cases.json')
    shutil.copyfile(Path(__file__),output/'checker.py')
    results=[]
    for case in cases:
        folder=output/case['id'];folder.mkdir(exist_ok=True)
        duration=case.get('durationSeconds',default_duration)
        project=json.loads(json.dumps(base_project));request=dict(base_request,durationSeconds=duration)
        request.update(coilConductanceRatio=case.get('ratio',0.8),waterMassFlowKgS=case.get('ratedWaterFlow',0.2))
        request.update({field:case[key] for key,field in [('ratio','coilConductanceRatio'),('waterBoundaryC','chilledWaterC'),('initialWaterC','initialWaterC'),('airVolume','airVolumeM3'),('waterVolume','waterVolumeM3')] if key in case})
        if case.get('closedLoop'):
            next(p for p in project['properties'] if p['id']=='supply-temp-setpoint')['value']=str(case['targetC'])
            block=project['functionBlocks'][0]
            block['parameters']['k']={'type':'real','value':case.get('gain',0.5)}
            block['parameters']['Ti']={'type':'real','value':case.get('integralTime',60)}
        else:
            block=project['functionBlocks'][0]
            block['classIri']='http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.Sources.Constant'
            block['bindings']=[b for b in block['bindings'] if b['port']=='y']
            block['parameters']={'k':{'type':'real','value':case['command']}}
        project_path=folder/'project-input.json';write(project_path,project)
        fine=execute_modelica(tools,case,folder,1e-9,'fine',duration)
        coarse=execute_modelica(tools,case,folder,1e-7,'coarse',duration)
        convergence=max(abs(row['supplyAirC']-coarse[t]['supplyAirC']) for t,row in fine.items() if t in coarse)
        assert convergence<1e-4,('DASSL tolerance convergence',case['id'],convergence)
        max_residual=max(abs(row['energyResidualJ']) for row in fine.values())
        assert max_residual<0.05,('independent energy balance',case['id'],max_residual)
        native_runs={step:capture_native(cli,project_path,request,folder,step) for step in [60,30,15]}
        namespace=f"urn:pid:{project['project']['id']}:entity:"
        errors={step:compare_temperatures(run,fine,namespace) for step,run in native_runs.items()}
        assert all(abs(run['combinedEnergyBalanceResidualJ'])<1e-3 for run in native_runs.values())
        last=fine[float(duration)];native_last=native_runs[15]['samples'][-1]
        checks={'id':case['id'],'projectSha256':sha(project_path),'dasslSupplyToleranceConvergenceC':convergence,
                'maximumIndependentEnergyResidualJ':max_residual,'nativeTemperatureComparisons':errors,
                'independentFinalSupplyAirC':last['supplyAirC'],'nativeFinalSupplyAirC':native_last['supplyAirC'],
                'independentFinalWaterFlowKgS':last['waterFlow'],'independentFinalCommand':last['command']}
        if not case.get('closedLoop'):
            checks['nativeTransientAccuracyScope']='Measured discretization error against continuous independent solution; no product transient-accuracy threshold is asserted.'
            if case.get('requireConvergence'):
                assert errors[15]['maximumAbsoluteTemperatureErrorC']<0.65*errors[30]['maximumAbsoluteTemperatureErrorC'],checks
                assert errors[30]['maximumAbsoluteTemperatureErrorC']<0.65*errors[60]['maximumAbsoluteTemperatureErrorC'],checks
                checks['nativeStepHalvingConvergenceVerified']=True
            else:
                checks['nativeAdaptiveSubstepScope']='Public15–300s requests; internal passive substeps can make30s and15s identical. First-order convergence is tested separately with slow storage.'
            for sample in native_runs[15]['samples']:
                assert abs(sample['edgeMassFlowsKgS'][namespace+'c7']-last['waterFlow'])<1e-10
            q=last['waterFlow'];ca=1006.;cw=q*4182.;ua=case.get('ratio',0.8)*min(ca,cw)
            entering=0.2*30+0.8*24
            expected=entering if ua==0 else entering-(entering-case.get('waterBoundaryC',6))/(1/ca+1/ua+1/cw)/ca
            assert abs(last['supplyAirC']-expected)<1e-4,(checks,expected)
            checks['independentAnalyticSteadyAirC']=expected
            checks['steadyAnalyticVsDASSLErrorC']=abs(last['supplyAirC']-expected)
            checks['nativeSteadyVsIndependentErrorC']=abs(native_last['supplyAirC']-last['supplyAirC'])
            assert checks['nativeSteadyVsIndependentErrorC']<1e-4,checks
        else:
            tail=[row for t,row in fine.items() if t>=duration-600]
            native_tail=[s for s in native_runs[15]['samples'] if s['timeSeconds']>=duration-600]
            if case['id']=='regulated-reference':
                assert all(abs(row['supplyAirC']-case['targetC'])<0.05 and 0.01<row['command']<0.99 for row in tail),checks
                assert all(abs(s['supplyAirC']-case['targetC'])<0.05 and 0.01<s['coolingCommand']<0.99 for s in native_tail),checks
                checks['independentAndNativeRegulateWithoutSaturation']=True
            else:
                assert all(row['supplyAirC']>case['targetC']+.05 and row['command']>0.999 for row in tail),checks
                assert all(s['supplyAirC']>case['targetC']+.05 and s['coolingCommand']>0.999 for s in native_tail),checks
                checks['independentAndNativeReportUnreachableTargetBySaturation']=True
                checks['unreachableTargetC']=case['targetC']
            checks['closedLoopScope']='Steady regulation/reachability comparison; continuous published PID vs native sampled PID, not exact trajectory equivalence.'
        results.append(checks);write(output/'matrix.json',results)
        print(case['id']+': independent physical execution passes',flush=True)
    reference_case=next((case for case in cases if case['id']=='reference-full-open'),{})
    reference_duration=reference_case.get('durationSeconds',default_duration)
    # Independent broken-model control: deleting coil coupling must disagree with
    # the native full-open cooling trajectory. It is not used as expected data.
    if not args.case or 'reference-full-open' in args.case:
        folder=output/'negative-missing-coil';folder.mkdir(exist_ok=True)
        negative=execute_modelica(tools,dict(reference_case,couplingScale=0),folder,1e-9,'broken',reference_duration)
        correct=next(row for row in results if row['id']=='reference-full-open')
        difference=abs(negative[float(reference_duration)]['supplyAirC']-correct['nativeFinalSupplyAirC'])
        assert difference>1,('negative comparator failed to detect missing coil',difference)
        write(folder/'result.json',{'deliberatelyMissingCoilDetected':True,'steadyTemperatureDisagreementC':difference,'minimumDisagreementRequiredC':1.0})
    if not args.case:
        # The asymptotic ceiling is independently executed at very large UA;
        # no native result supplies this expectation or the limiting temperature.
        folder=output/'large-conductance-limit';folder.mkdir(exist_ok=True)
        high=execute_modelica(tools,dict(reference_case,ratio=1e6),folder,1e-9,'limit',reference_duration)
        ca,cw=1006.,reference_case.get('ratedWaterFlow',0.2)*4182.;delta=25.2-6
        epsilon=ca*(25.2-high[float(reference_duration)]['supplyAirC'])/(min(ca,cw)*delta)
        limit=1/(1+min(ca,cw)/max(ca,cw))
        assert 0<limit-epsilon<1e-6,(epsilon,limit)
        write(folder/'result.json',{'executedUaOverCmin':1e6,'executedEffectiveness':epsilon,
                                  'mixedTankLimitingEffectiveness':limit,'distanceBelowLimit':limit-epsilon,
                                  'scope':'Actual MSL/DASSL large-conductance limit; not a native high-UA support claim.'})
        folder=output/'negative-leaking-closed-valve';folder.mkdir(exist_ok=True)
        leaking=execute_modelica(tools,dict(reference_case,command=0,leak=0.001),folder,1e-9,'leak',reference_duration)
        leak_flow=leaking[float(reference_duration)]['waterFlow']
        assert leak_flow>1e-6
        write(folder/'result.json',{'deliberatelyLeakingClosedValveDetected':True,
                                  'nativeClosedValveFlowKgS':0.,'incorrectIndependentLeakFlowKgS':leak_flow,
                                  'correctClosureEvidence':'../closed-valve/modelica-fine.csv.gz'})
    write(output/'result.json',{'caseCount':len(results),'allIndependentModelicaBalanceAndSteadyChecksPass':True,
                              'nativeTransientAccuracyScope':'Allnode maximum errors and separate first-order convergence witness reported; no unsupported exact transient equivalence or installed calibration claim.',
                              'fullCaseSet':not bool(args.case),'nativeCliSha256':sha(cli),
                              'provenanceSha256':sha(output/'provenance.json'),
                              'scope':provenance['scope']})
    files=[{'path':str(path.relative_to(output)),'sha256':sha(path),'bytes':path.stat().st_size}
           for path in sorted(output.rglob('*')) if path.is_file() and path.name!='manifest.json']
    write(output/'manifest.json',{'files':files,'scope':'Exact captured numerical receipts, Modelica sources, native requests/results, adapter and provenance.'})


if __name__=='__main__':
    main()
