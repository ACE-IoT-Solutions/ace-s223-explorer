# Published OpenBuildingControl benchmark validation

Executed December 14, 2026. **All four selected control benchmark families pass locally.** Whole-building/BOPTEST and BESTEST validation remain open. The app and simulation equations were not changed for this comparison.

## Results

| Unmodified Buildings G36 validation family | Published signals | Published values | Largest error within one native step | Result |
| --- | ---: | ---: | --- | --- |
| Generic trim-and-respond, including hold and alternate instances | 11 | 913 | 0 | Pass |
| AHU supply-temperature setpoint | 6 | 606 | 0.00022849 K, `conTSupSet.TAirSupSet` | Pass |
| AHU supply fan, including all three validation instances | 18 | 1,818 | 0.00002438, `conSupFan.ySupFan` | Pass |
| VAV reheat controller | 28 | 2,531 | 0.00020836, `rehBoxCon.yDam` | Pass |
| **Total** | **63** | **5,868** | | **Pass** |

Every variable published in the corresponding Dymola reference file is checked: inputs, internal signals and outputs, with no variable or published sample removed. Each vector uses its own uniform grid between the published time endpoints; constant vectors retain their two-point representation. A separate fresh OpenModelica run of each original validation model supplies **117,903 additional comparisons** on the regular 30-second source grid. Those comparisons pass with **exact Boolean/integer values** and 0.001 absolute real tolerance, allowing at most one 1-second native step of event alignment.

[Machine-readable result](result.json), [source/tool provenance](provenance.json), [complete driver log](s223-obc-driver.log), [30 Python regression tests](s223-obc-python-tests.log). Per-case folders contain full comparisons, unchanged published vectors, compressed actual native outputs, raw Modelica CSVs, compiler logs and source-import evidence. `manifest.json` hashes the captured bundle.

## What was actually run

The sources are Buildings **15.0.0**, commit `d3d8e6f76514dfbc7d65574c6b5a777b686fe1b7`, and Modelica 4.1.0, already pinned by this project. These air-side implementations cite Guideline 36 May 2020; this does not imply coverage of every later addendum. Expected values are the upstream files under [`Buildings/Resources/ReferenceResults/Dymola`](https://github.com/lbl-srg/modelica-buildings/tree/d3d8e6f76514dfbc7d65574c6b5a777b686fe1b7/Buildings/Resources/ReferenceResults/Dymola), downloaded from immutable URLs recorded in each result. Expected files and every imported Modelica source file are checked against the checksum-pinned original archive.

The current importer reconstructs the **complete original validation graphs** from fresh OpenModelica typed ASTs. The current native adapter round-trips these graphs through the published CXF codec and executes them with our current CDL runtime, including its normal hierarchical scheduling adaptation. No rewritten controller, native-generated expected trajectory, or cherry-picked validation instance supplies the answer.

Fresh independent runs use OpenModelica `v1.28.0-dev.2226+g4870f778ea.rust`. Each output CSV is newly generated, the requested stop time is reached, and stale scratch results are deleted before execution. Complete compiler output and the source/executable hashes are retained. The independent reference is the original published Modelica model, not a translation of our native trace.

This follows OBC's [verification approach](https://obc.lbl.gov/specification/verification.html): common input and parameter trajectories with explicit value and event-time tolerances. The [OBC controls library description](https://obc.lbl.gov/specification/controlsLibrary.html) identifies the published Validation packages and separate closed-loop examples.

## Tolerances and the initial strict check

Our published-vector gate uses **0.001 absolute value tolerance in each signal's original units, no relative-value tolerance**, and at most **one native step (1 second)** of time alignment. These are declared project comparison criteria, not an OBC certification threshold. The checker records nearest-time error as well as error within the time window; all failing values remain visible. It does not claim to execute BuildingsPy or funnel.

Published regression files are resampled **floating-point** vectors even for discrete signals. The initial integer-exact check found one value of `3.030908857226677e-14` for `rehBoxCon.yZonPreResReq` at 30,240 seconds, versus native integer zero. The original vector and [initial strict comparison](initial-strict-reheat-comparison.json) are retained unchanged. The published-vector comparison accounts for that representation through its declared numeric tolerance; nothing is rounded away. Exact discrete verification is instead retained against the fresh **raw Modelica CSVs**, where all four families pass. Regression tests ensure that a wrong integer or Boolean value, real error, late event, omitted signal and nonfinite result still fail.

The general importer had a real reproduction defect: Modelica `cat` calls in the trim validation's table parameters were unsupported. `import-buildings-g36.py` now evaluates one-based array concatenation with rank/shape checks, for arbitrary compatible arrays. All four imports were recreated successfully. This changes source import capability, not controller equations or benchmark expected values.

## Scope and remaining physical validation

These results verify selected **control implementations, composition and parameter import**. They do not establish physical S223 topology/binding equivalence, arbitrary equipment-class combinations, calibrated plant behavior, annual energy savings, or whole-building envelope accuracy. Existing official semantic/AF and native/WASM artifact gates, independently integrated educational plant balances, and closed-loop fault/conservation evidence remain separate.

OBC distinguishes implementation verification from validation of the controlled building system. Its [published five-zone case study](https://obc.lbl.gov/specification/example.html) uses a richer envelope, weather, airflow and plant model. Its reported energy savings are not an acceptance threshold for our illustrative two-zone model.

The next suitable external control-performance benchmark is BOPTEST's [five-zone simple-air office](https://ibpsa.github.io/project1-boptest/testcases/ibpsa/testcases_ibpsa_multizone_office_simple_air/), evaluated with its published scenarios, embedded baseline and [framework KPIs](https://ibpsa.github.io/project1-boptest/docs-design/core_kpi.html). Our current sensible-storage educational plant and scalar boundary/load parameters do not reproduce all of that case's envelope, weather, latent loads, chiller/heat-pump and electrical-power behavior. Running our Rust controller against BOPTEST's external plant can benchmark controls; claiming our native plant matches it requires additional physical-model work and separate comparisons. No BOPTEST or BESTEST execution is claimed here.

[The implementation and acceptance plan](../../docs/plans/05-published-benchmark-validation.md) records the concrete S223 topology, stateful stepping, weather/warm-up, point/unit mapping, physical-model and KPI requirements without fabricating a passing whole-building score.

## Reproduction and automation

After installing the pinned tools with `scripts/fetch-conformance-tools.py` and selecting the repository Rust toolchain:

```sh
RUSTUP_TOOLCHAIN=1.85.0 S223_ORACLE_PYTHON=.venv/bin/python \
  sh scripts/run-obc-benchmarks.sh target/obc-benchmarks-new-run
```

The output directory must be new, preserving previous evidence. The driver rebuilds the adapter, runs the benchmark negative controls, recreates the source imports, independently executes all four original Modelica models, and compares every published signal plus fresh raw Modelica trajectories. A mismatch exits nonzero and is retained in the JSON reports.

The new [CI workflow](../../.github/workflows/obc-benchmarks.yml) is called by the main checks workflow and uploads the actual results. YAML/linkage and the complete local driver passed; **the new Linux/OpenModelica 1.27.1 CI job has not yet executed**. The app has not been republished for this work.
