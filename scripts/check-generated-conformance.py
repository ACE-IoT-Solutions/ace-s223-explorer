#!/usr/bin/env python3
"""Check freshly generated S223/Brick/CXF/Modelica with pinned external tooling.

Native code generates artifacts; TopBraid/Jena validate Brick, the published
cdl-cxf reader checks CXF against its bundled S231 core, and OpenModelica actually
loads/translates the emitted control against the pinned Buildings library.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import xml.etree.ElementTree as ET
from rdflib import Graph, URIRef, RDF

ROOT = Path(__file__).resolve().parents[1]


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def run(command, log):
    with log.open("w") as stream:
        subprocess.run(list(map(str, command)), cwd=ROOT, stdout=stream,
                       stderr=subprocess.STDOUT, check=True)


def pinned_archive(path, pin, label):
    path = Path(path).resolve(strict=True)
    actual = digest(path)
    if actual != pin["sha256"]:
        raise ValueError(f"Pinned {label} archive checksum mismatch: {path}")
    return {"path": str(path), "sha256": actual, "matchesToolchainPin": True}


def runtime_provenance(tool_paths_path, tools, toolchain, root=ROOT):
    """Record the exact external files used, plus independently checked archives."""
    if tools.get("checksumsVerified") is not True:
        raise ValueError("External tool installer did not report checksum verification")
    tool_paths_path = Path(tool_paths_path).resolve(strict=True)
    omc = Path(tools["omc"]).resolve(strict=True)
    buildings_root = Path(tools["buildingsRoot"]).resolve(strict=True)
    modelica_root = Path(tools["modelicaRoot"]).resolve(strict=True)
    if buildings_root.name != "modelica-buildings-" + toolchain["buildings"]["commit"]:
        raise ValueError(f"Buildings path does not identify the pinned commit: {buildings_root}")
    if modelica_root.name != "OpenModelica-ModelicaStandardLibrary-" + toolchain["modelicaStandardLibrary"]["commit"]:
        raise ValueError(f"Modelica path does not identify the pinned commit: {modelica_root}")
    files = {
        "openModelicaExecutable": omc,
        "buildingsPackage": buildings_root / "Buildings/package.mo",
        "modelicaPackage": modelica_root / "Modelica/package.mo",
        "complexPackage": modelica_root / "Complex.mo",
        "modelicaServicesPackage": modelica_root / "ModelicaServices/package.mo",
    }
    actual_files = {}
    for name, path in files.items():
        path = path.resolve(strict=True)
        if not path.is_file():
            raise ValueError(f"Required external tool file is not a file: {path}")
        actual_files[name] = {"path": str(path), "sha256": digest(path)}

    cache = tool_paths_path.parent
    archives = {
        "buildings": pinned_archive(cache / "modelica-buildings-d3d8e6f.tar.gz",
                                    toolchain["buildings"], "Buildings"),
        "modelicaStandardLibrary": pinned_archive(cache / "modelica-standard-library-8df0769a.tar.gz",
                                                    toolchain["modelicaStandardLibrary"], "Modelica Standard Library"),
    }
    # The macOS fetcher installs this executable from the pinned archive. Linux
    # CI uses the separately pinned setup action, so record archive coverage only
    # when this tool path is from that extracted distribution.
    omc_distribution = (cache / "openmodelica-mac").resolve()
    if omc.is_relative_to(omc_distribution):
        archives["openModelica"] = pinned_archive(cache / toolchain["openmodelica"]["archive"],
                                                  toolchain["openmodelica"], "OpenModelica")
    else:
        archives["openModelica"] = {"path": None, "sha256": None,
                                    "verificationScope": "external CI/system installation; archive not captured"}
    return {
        "toolPathsManifest": {"path": str(tool_paths_path), "sha256": digest(tool_paths_path)},
        "actualFiles": actual_files,
        "pinnedArchives": archives,
        "scope": "Archive hashes match the toolchain manifest; hashes of the exact configured executable and package files are recorded separately, without claiming member-by-member extraction verification.",
        "installerSource": {"path": "scripts/fetch-conformance-tools.py",
                            "sha256": digest(root / "scripts/fetch-conformance-tools.py")},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("projects", nargs="*", type=Path)
    parser.add_argument("--cli", type=Path, default=ROOT / "target/release/s223-cli")
    parser.add_argument("--cxf-verifier", type=Path, default=ROOT / "target/release/verify-cxf")
    parser.add_argument("--tool-paths", type=Path, default=ROOT / "target/followup-tools/tool-paths.json")
    parser.add_argument("--class-name", default="S223Generated.GeneratedControl")
    parser.add_argument("--output", type=Path, default=ROOT / "target/generated-conformance")
    args = parser.parse_args()
    projects = args.projects or [path for path in sorted((ROOT / "examples").glob("*.json"))
                                if json.loads(path.read_text()).get("schema") == "pid-project-v1"]
    if not projects:
        raise ValueError("No current-schema authored project examples found")
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    tools = json.loads(args.tool_paths.read_text())
    # Keep the exact generator, reader, dependency lock and adapters attributable
    # even when this evidence is inspected after the working tree has changed.
    toolchain_path = ROOT / "verification/followups/toolchain.json"
    toolchain = json.loads(toolchain_path.read_text())
    provenance = {
        "generatorSha256": digest(args.cli.resolve()),
        "cxfVerifierSha256": digest(args.cxf_verifier.resolve()),
        "cargoLockSha256": digest(ROOT / "Cargo.lock"),
        "adapters": {name: digest(ROOT / "scripts" / name) for name in (
            "check-generated-conformance.py", "check-buildings-translation.py",
            "reference_topbraid.py", "reference_jena.py", "compare_rdf_graphs.py",
            "compare_shacl_findings.py", "rdf_terms.py", "oracle_tools.py")},
        "sourceManifests": {name: digest(ROOT / name) for name in (
            "ontology/223p.ttl", "ontology/imports/manifest.json", "ontology/brick/manifest.json",
            "verification/followups/toolchain.json")},
        "externalRuntime": runtime_provenance(args.tool_paths, tools, toolchain),
    }
    provenance_path = output / "provenance.json"
    provenance_path.write_text(json.dumps(provenance, indent=2) + "\n")
    provenance_sha256 = digest(provenance_path)
    matrix = []
    negative_checked = False
    for project in projects:
        project = project.resolve(strict=True)
        case = output / project.stem
        case.mkdir(exist_ok=True)
        # The working tree may keep advancing during this slow external gate.
        # Generate from the exact captured bytes that the evidence hashes.
        project_bytes = project.read_bytes()
        captured_project = case / "project-input.json"
        captured_project.write_bytes(project_bytes)
        process = subprocess.run([str(args.cli.resolve()), "generate-project", str(captured_project)],
                                 cwd=ROOT, capture_output=True, text=True)
        (case / "generation.log").write_text(process.stderr)
        (case / "artifacts.json").write_text(process.stdout)
        process.check_returncode()
        artifact = json.loads(process.stdout)
        if artifact.get("semanticConformance") != "official-shacl-conforms":
            raise ValueError(f"Incomplete/nonconforming generated graph: {project.name}")
        # Validate the actual S223 emission independently too, not only its Brick projection.
        semantic = artifact["semantic"]
        for field, name in [("assertedTurtle", "s223-asserted.ttl"),
                            ("inferredTurtle", "s223-inferred.ttl"),
                            ("reportTurtle", "s223-report.ttl")]:
            (case / name).write_text(semantic[field])
        s223_topbraid, s223_jena = case / "s223-topbraid", case / "s223-jena"
        run([sys.executable, ROOT / "scripts/reference_topbraid.py", case / "s223-asserted.ttl",
             "--output", s223_topbraid], case / "s223-topbraid.log")
        run([sys.executable, ROOT / "scripts/reference_jena.py", case / "s223-asserted.ttl",
             "--oracle", s223_topbraid, "--output", s223_jena], case / "s223-jena.log")
        for validator in [s223_topbraid, s223_jena]:
            result = json.loads((validator / "result.json").read_text())
            if not result["conforms"] or result["reportResults"]:
                raise ValueError(f"Independent S223 constraints rejected {project.name}: {validator.name}")
        run([sys.executable, ROOT / "scripts/compare_rdf_graphs.py", s223_topbraid / "inferred.ttl",
             case / "s223-inferred.ttl", "--output", case / "s223-inference-comparison.json"],
            case / "s223-inference-comparison.log")
        run([sys.executable, ROOT / "scripts/compare_shacl_findings.py", s223_topbraid / "report.ttl",
             case / "s223-report.ttl", "--output", case / "s223-findings-comparison.json"],
            case / "s223-findings-comparison.log")
        scene = artifact.get("scene")
        svg = artifact.get("svg")
        if not scene or not svg or ET.fromstring(svg).tag != "{http://www.w3.org/2000/svg}svg":
            raise ValueError(f"Missing or malformed generated system diagram: {project.name}")
        if any(d.get("severity") == "error" for d in scene.get("diagnostics", [])):
            raise ValueError(f"Generated system diagram contains errors: {project.name}")
        if any(len(line.get("path", [])) < 2 for line in scene.get("lines", [])):
            raise ValueError(f"Generated system diagram lost a connection route: {project.name}")
        brick = artifact.get("brick")
        if not brick or not brick.get("turtle"):
            raise ValueError(f"Missing actual Brick RDF export: {project.name}")
        ttl = case / "brick.ttl"
        ttl.write_text(brick["turtle"])
        topbraid = case / "brick-topbraid"
        jena = case / "brick-jena"
        run([sys.executable, ROOT / "scripts/reference_topbraid.py", ttl,
             "--profile", "brick", "--output", topbraid], case / "brick-topbraid.log")
        a = json.loads((topbraid / "result.json").read_text())
        if not a["conforms"]:
            raise ValueError(f"Independent Brick shapes rejected {project.name}")
        run([sys.executable, ROOT / "scripts/reference_jena.py", ttl, "--oracle", topbraid,
             "--profile", "brick", "--output", jena], case / "brick-jena.log")
        if not negative_checked:
            equipment = next((e for e in brick["entities"] if e["kind"] == "equipment"), None)
            if equipment:
                invalid = Graph().parse(ttl, format="turtle")
                point = URIRef("urn:ace:verification:invalid-brick-part")
                invalid.add((point, RDF.type, URIRef("https://brickschema.org/schema/Brick#Temperature_Sensor")))
                invalid.add((URIRef(equipment["sourceId"]), URIRef("https://brickschema.org/schema/Brick#hasPart"), point))
                control = case / "invalid-brick-part.ttl"
                invalid.serialize(control, format="turtle")
                bad_topbraid = case / "invalid-brick-part-topbraid"
                bad_jena = case / "invalid-brick-part-jena"
                run([sys.executable, ROOT / "scripts/reference_topbraid.py", control, "--profile", "brick", "--output", bad_topbraid], case / "invalid-brick-part-topbraid.log")
                run([sys.executable, ROOT / "scripts/reference_jena.py", control, "--oracle", bad_topbraid, "--profile", "brick", "--output", bad_jena, "--allow-nonconforming"], case / "invalid-brick-part-jena.log")
                for evidence in [bad_topbraid, bad_jena]:
                    result = json.loads((evidence / "result.json").read_text())
                    if result["conforms"] or result["reportResults"] == 0:
                        raise ValueError(f"External Brick validator failed its invalid Equipment-to-Point control: {evidence}")
                negative_checked = True
        cdl = artifact.get("cdl")
        expected_control = bool(json.loads(project_bytes).get("functionBlocks"))
        if expected_control and not cdl:
            raise ValueError(f"Authored controls produced no export: {project.name}")
        if cdl:
            cxf = case / "control.jsonld"
            modelica = case / "control.mo"
            cxf.write_text(cdl["cxfJson"])
            modelica.write_text(cdl["modelica"])
            run([args.cxf_verifier.resolve(), cxf], case / "cxf-validation.log")
            run([sys.executable, ROOT / "scripts/check-buildings-translation.py", modelica,
                 "--class-name", args.class_name, "--omc", tools["omc"],
                 "--buildings-root", tools["buildingsRoot"], "--modelica-root", tools["modelicaRoot"],
                 "--output", case / "buildings"], case / "buildings.log")
        matrix.append({"project": str(project.relative_to(ROOT)),
                       "provenanceSha256": provenance_sha256,
                       "projectSha256": digest(captured_project),
                       "generatedArtifactsSha256": digest(case / "artifacts.json"),
                       "brickSha256": digest(ttl),
                       "cxfSha256": digest(cxf) if cdl else None,
                       "modelicaSha256": digest(modelica) if cdl else None,
                       "s223IndependentConforms": True,
                       "completeS223InferenceEquivalent": True,
                       "s223AssertedSha256": digest(case / "s223-asserted.ttl"),
                       "s223InferredSha256": digest(case / "s223-inferred.ttl"),
                       "brickIndependentConforms": True, "controlChecked": bool(cdl),
                       "evidence": str(case.relative_to(output))})
        (output / "matrix.json").write_text(json.dumps(matrix, indent=2) + "\n")
        print(f"{project.name}: exact S223 inference/findings, both S223/Brick constraint engines passed; control checked={bool(cdl)}", flush=True)
    if not negative_checked:
        raise ValueError("No Equipment in supplied projects for the mandatory Brick constraint control")


if __name__ == "__main__":
    main()
