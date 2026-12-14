#!/usr/bin/env python3
"""Independently validate each actual native creation recipe in isolation."""
import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from rdflib import Graph, URIRef, SH
from compare_shacl_findings import findings
from oracle_tools import pinned_distribution

ROOT = Path(__file__).resolve().parents[1]


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exporter", type=Path, default=ROOT / "target/release/export-authoring-recipes")
    parser.add_argument("--cli", type=Path, default=ROOT / "target/release/s223-cli")
    parser.add_argument("--recipes", type=Path, help="Existing native export; otherwise invoke the actual exporter")
    parser.add_argument("--output", type=Path, default=ROOT / "target/authoring-conformance")
    parser.add_argument("--workers", type=int, default=2)
    args = parser.parse_args()
    if not 1 <= args.workers <= 4:
        parser.error("workers must be between 1 and 4")
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    recipes = args.recipes.resolve() if args.recipes else output / "recipes"
    if not args.recipes:
        with (output / "native-export.log").open("w") as log:
            subprocess.run([str(args.exporter.resolve()), str(recipes)], cwd=ROOT,
                           stdout=log, stderr=subprocess.STDOUT, check=True)
    manifest_path = recipes / "manifest.json"
    manifest = json.loads(manifest_path.read_text())
    accepted = [row for row in manifest if row["authoringAvailable"]]
    unavailable = [row for row in manifest if not row["authoringAvailable"]]
    if not accepted or len({r["id"] for r in manifest}) != len(manifest):
        raise ValueError("Native recipe manifest is empty or has duplicate identifiers")
    for row in unavailable:
        if not row.get("availabilityReason") or not any(
                d.get("code") == "EditorUnavailableTemplate" for d in row["createDiagnostics"]):
            raise ValueError(f"Unavailable recipe lacks native rejection evidence: {row['id']}")
    captured = output / "inputs"
    captured.mkdir(exist_ok=True)
    for row in accepted:
        if not row.get("assertedGraph"):
            raise ValueError(f"Accepted native recipe lacks its asserted graph: {row['id']}")
        # Isolate the bytes from subsequent editor/source work and never merge
        # instances: another recipe cannot satisfy this one's constraints.
        shutil.copyfile(recipes / row["assertedGraph"], captured / (row["id"] + ".ttl"))
    (output / "native-manifest.json").write_bytes(manifest_path.read_bytes())
    first = accepted[0]["id"]
    with (output / "oracle-setup.log").open("w") as log:
        subprocess.run([sys.executable, str(ROOT / "scripts/reference_topbraid.py"),
                        str(captured / (first + ".ttl")), "--output", str(output / first)],
                       cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, check=True)
    cache = ROOT / "target/reference-tools"
    java_home = Path("/opt/homebrew/opt/openjdk@17/bin")
    java = java_home / "java" if java_home.exists() else Path(shutil.which("java") or "java")
    pin = json.loads((ROOT / "verification/topbraid-toolchain.json").read_text())
    libraries = pinned_distribution(pin, cache) / "shacl-1.4.4/lib"
    archive = cache / "shacl-1.4.4-bin.zip"
    if digest(archive) != pin["sha256"]:
        raise ValueError("Oracle archive changed after pinned setup")
    java_version = subprocess.run([str(java), "-version"], capture_output=True, text=True, check=True)
    provenance = {
        "scope": "Each accepted actual native creation recipe is validated independently; compound/context operations and explicit unavailable rejections retain their native evidence.",
        "nativeExportInvoked": not bool(args.recipes),
        "nativeExporterSha256": digest(args.exporter) if not args.recipes else None,
        "nativeManifestSha256": digest(output / "native-manifest.json"),
        "existingNativeExportProvenanceSha256": digest(recipes / "provenance.json")
            if args.recipes and (recipes / "provenance.json").exists() else None,
        "oracleArchiveSha256": digest(archive),
        "oracleRunnerSha256": digest(ROOT / "verification/spikes/topbraid/ReferenceRunner.java"),
        "oracleAdapterSha256": digest(ROOT / "scripts/reference_topbraid.py"),
        "oracleCacheAdapterSha256": digest(ROOT / "scripts/oracle_tools.py"),
        "checkerSha256": digest(__file__),
        "ontologySha256": digest(ROOT / "ontology/223p.ttl"),
        "importsManifestSha256": digest(ROOT / "ontology/imports/manifest.json"),
        "javaVersion": (java_version.stdout + java_version.stderr).strip(),
        "nativeCliSha256": digest(args.cli.resolve()),
        "scope": "Isolated fresh authoring drafts: exact complete findings match native; Info/Warning remain explicit, structural Violations fail. Completed examples have a separate zero-findings gate.",
        "acceptedCount": len(accepted), "unavailableCount": len(unavailable),
    }
    (output / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    # Compile this invocation's source into its own class directory; never rely
    # on the removed mutable shared classpath or overwrite a live dependency.
    with tempfile.TemporaryDirectory(prefix="authoring-runner-", dir=cache) as classes:
        with (output / "runner-compile.log").open("w") as log:
            subprocess.run([str(java.parent / "javac"), "--release", "17", "-cp", str(libraries / "*"),
                            "-d", classes, str(ROOT / "verification/spikes/topbraid/ReferenceRunner.java")],
                           cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, check=True)
        provenance["oracleRunnerClassSha256"] = digest(Path(classes) / "ReferenceRunner.class")
        (output / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
        classpath = classes + os.pathsep + str(libraries / "*")

        def checked_result(name, source, result):
            case = output / name
            native = subprocess.run([str(args.cli.resolve()), "validate-turtle", str(source)],
                                    cwd=ROOT, capture_output=True, text=True, timeout=180)
            (case / "native.stderr.log").write_text(native.stderr)
            if native.returncode not in (0, 1):
                raise ValueError(f"Native validator failed: {name}: {native.stderr}")
            report = json.loads(native.stdout)
            if not report["complete"] or not report["applicable"]:
                raise ValueError(f"Incomplete native validation: {name}")
            (case / "native-report.json").write_text(native.stdout)
            native_path = case / "native-report.ttl"
            native_path.write_text(report["reportTurtle"])
            oracle_path = case / "report.ttl"
            if findings(native_path) != findings(oracle_path):
                raise ValueError(f"Native/external complete findings differ: {name}")
            graph = Graph().parse(oracle_path, format="turtle")
            severities = list(graph.objects(None, SH.resultSeverity))
            if any(value not in {SH.Info, SH.Warning, SH.Violation} for value in severities):
                raise ValueError(f"Unknown severity in oracle report: {name}")
            return {"id": name, "inputSha256": digest(source), "conforms": result["conforms"],
                    "reportResults": result["reportResults"], "evidence": name + "/result.json",
                    "violations": severities.count(SH.Violation), "warnings": severities.count(SH.Warning),
                    "information": severities.count(SH.Info), "nativeCompleteFindingsMatch": True,
                    "stage": "draft-creation"}

        def validate(name, source):
            case = output / name
            case.mkdir(exist_ok=True)
            with (case / "run.log").open("w") as log:
                subprocess.run([str(java), "-Xmx2g", "-cp", classpath, "ReferenceRunner",
                                str(source), str(case), "validate"], cwd=ROOT,
                               stdout=log, stderr=subprocess.STDOUT, check=True, timeout=180)
            result = json.loads((case / "result.json").read_text())
            if result["dataSha256"] != digest(source) or not result["validationRun"] or not result["globalSchedule"]:
                raise ValueError(f"Incomplete or stale oracle evidence: {name}")
            return checked_result(name, source, result)

        first_result = json.loads((output / first / "result.json").read_text())
        if first_result["dataSha256"] != digest(captured / (first + ".ttl")) or not first_result["validationRun"]:
            raise ValueError("Incomplete initial oracle setup evidence")
        rows = [checked_result(first, captured / (first + ".ttl"), first_result)]
        with ThreadPoolExecutor(max_workers=args.workers) as pool:
            jobs = [pool.submit(validate, row["id"], captured / (row["id"] + ".ttl")) for row in accepted[1:]]
            for job in as_completed(jobs):
                result = job.result()
                rows.append(result)
                rows.sort(key=lambda r: r["id"])
                (output / "matrix.json").write_text(json.dumps(rows, indent=2) + "\n")
                print(f"{result['id']}: conforms={result['conforms']} findings={result['reportResults']}", flush=True)
        # Prove the isolated port-boundary checks are active, rather than merely
        # accepting every native graph. Remove one actual declared boundary.
        for row in accepted:
            graph = Graph().parse(captured / (row["id"] + ".ttl"), format="turtle")
            boundaries = list(graph.triples((None, URIRef("http://data.ashrae.org/standard223#hasBoundaryConnectionPoint"), None)))
            if boundaries:
                graph.remove(boundaries[0])
                negative = captured / "invalid-missing-boundary.ttl"
                graph.serialize(negative, format="turtle")
                result = validate("invalid-missing-boundary", negative)
                if result["conforms"] or not result["reportResults"]:
                    raise ValueError("Oracle failed the missing-boundary negative control")
                break
        else:
            raise ValueError("No native boundary recipe available for mandatory negative control")
        # A missing medium is a structural violation, unlike a draft's open port.
        graph = Graph().parse(captured / (first + ".ttl"), format="turtle")
        medium = URIRef("http://data.ashrae.org/standard223#hasMedium")
        triple = next(graph.triples((None, medium, None)))
        graph.remove(triple)
        negative = captured / "invalid-missing-medium.ttl"
        graph.serialize(negative, format="turtle")
        invalid = validate("invalid-missing-medium", negative)
        if invalid["violations"] == 0:
            raise ValueError("Oracle/native validators failed the missing-medium structural negative")
        if any(row["violations"] for row in rows):
            raise ValueError("One or more authoring drafts have structural SHACL violations")
        (output / "result.json").write_text(json.dumps({
            "draftRecipes": len(rows), "draftRecipesFreeOfViolations": True,
            "allCompleteNativeFindingsMatch": True,
            "officialConformsCount": sum(row["conforms"] for row in rows),
            "informationFindings": sum(row["information"] for row in rows),
            "warningFindings": sum(row["warnings"] for row in rows),
            "missingMediumViolationRejected": True,
            "scope": provenance["scope"]}, indent=2) + "\n")
    print(f"Independently checked {len(rows)} isolated native recipes and {len(unavailable)} explicit unavailable rejections.")


if __name__ == "__main__":
    main()
