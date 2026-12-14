#!/usr/bin/env python3
"""Load and translate emitted Modelica using external OpenModelica and Buildings.

This is a compiler invocation adapter, not a Modelica parser or substitute checker.
It fails closed on missing dependencies, failed library/model loading, failed
checkModel, or failed translation, and retains the compiler's complete output.
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path
from modelica_libraries import load_pinned_modelica


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("model", type=Path)
    parser.add_argument("--class-name", default="GeneratedControl")
    parser.add_argument("--buildings-root", type=Path, required=True,
                        help="Directory containing Buildings/package.mo")
    parser.add_argument("--modelica-version", default="4.1.0")
    parser.add_argument("--modelica-root", type=Path,
                        help="Pinned library directory containing Modelica, Complex and ModelicaServices")
    parser.add_argument("--omc", default=shutil.which("omc"))
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if not args.omc:
        parser.error("OpenModelica omc is required; syntax-only validation is insufficient")
    if not re.fullmatch(r"[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*", args.class_name):
        parser.error("Expected a qualified Modelica class name")
    model = args.model.resolve(strict=True)
    library = (args.buildings_root / "Buildings/package.mo").resolve(strict=True)
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    # JSON quoting is used for Modelica string literals, never shell commands.
    quote = json.dumps
    script = output / "translate.mos"
    proof = output / "compiler-results.txt"
    search = ""
    modelica_load = f"loadModel(Modelica, {{{quote(args.modelica_version)}}})"
    if args.modelica_root:
        search = f"setModelicaPath({quote(str(args.modelica_root.resolve()) + os.pathsep)} + getModelicaPath());\n" + load_pinned_modelica(args.modelica_root, args.modelica_version)
        modelica_load = "(pinnedComplexLoaded and pinnedServicesLoaded and pinnedModelicaLoaded)"
    script.write_text(search + f'''writeFile({quote(str(proof))}, "modelica=" + String({modelica_load}) + "\\n");
writeFile({quote(str(proof))}, "buildings=" + String(loadFile({quote(str(library))})) + "\\n", true);
writeFile({quote(str(proof))}, "model=" + String(loadFile({quote(str(model))})) + "\\n", true);
writeFile({quote(str(proof))}, checkModel({args.class_name}) + "\\n", true);
writeFile({quote(str(proof))}, "translate=" + String(translateModel({args.class_name})) + "\\n", true);
getErrorString();
''')
    version = subprocess.run([args.omc, "--version"], check=True, capture_output=True, text=True)
    # Translation emits large generated C/XML auxiliaries. Keep those in an
    # ignored scratch directory; retain complete tool logs/results as evidence.
    scratch = Path(__file__).resolve().parents[1] / "target/followup-tools/translation-work"
    scratch.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="buildings-", dir=scratch) as work:
        process = subprocess.run([args.omc, str(script)], cwd=work,
                                 capture_output=True, text=True, timeout=300)
    log = process.stdout + process.stderr
    (output / "compiler.log").write_text(log)
    result = proof.read_text() if proof.exists() else ""
    success = process.returncode == 0 and all(token in result for token in (
        "modelica=true", "buildings=true", "model=true", "translate=true",
        "completed successfully"))
    summary = {"tool": "OpenModelica", "version": version.stdout.strip(),
        "modelSha256": hashlib.sha256(model.read_bytes()).hexdigest(),
        "buildingsPackageSha256": hashlib.sha256(library.read_bytes()).hexdigest(),
        "className": args.class_name, "modelicaVersion": args.modelica_version,
        "modelicaPackageSha256": hashlib.sha256((args.modelica_root / "Modelica/package.mo").read_bytes()).hexdigest() if args.modelica_root else None,
        "compilerExitCode": process.returncode, "translated": success,
        "compilerResults": result, "log": "compiler.log"}
    (output / "result.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps(summary, indent=2))
    if not success:
        raise SystemExit("Independent Buildings translation failed; see compiler.log")


if __name__ == "__main__":
    main()
