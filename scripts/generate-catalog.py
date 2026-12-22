#!/usr/bin/env python3
"""Generate the bounded S223 authoring catalog from the pinned 223p ontology."""
import argparse
import difflib
import hashlib
import json
import re
import sys
import subprocess
import shutil
from pathlib import Path

from rdflib import Graph, Namespace, RDF, RDFS, SH

ROOT = Path(__file__).resolve().parents[1]
S223 = Namespace("http://data.ashrae.org/standard223#")
HINTS = ROOT / "ontology/catalog-hints.json"
TTL = ROOT / "ontology/223p.ttl"
RUST = ROOT / "crates/s223-model/src/catalog.rs"
JSON = ROOT / "ontology/catalog.json"
REPORT = ROOT / "verification/a13-catalog.json"
MEDIUM_KEYS = {"Fluid-Air": "air", "Fluid-Water": "water",
               "Water-ChilledWater": "chilled-water", "Water-HotWater": "hot-water",
               "Constituent-Electricity": "electricity", "Mix-Fluid": "mix-fluid"}


def local(term):
    return str(term).rsplit("#", 1)[-1]


def closure(graph, root):
    found, pending = set(), [root]
    while pending:
        parent = pending.pop()
        for child in graph.subjects(RDFS.subClassOf, parent):
            if child not in found:
                found.add(child)
                pending.append(child)
    return found


def ancestors(graph, cls):
    found, pending = set(), [cls]
    while pending:
        current = pending.pop()
        if current in found:
            continue
        found.add(current)
        pending.extend(graph.objects(current, RDFS.subClassOf))
    return found


def class_shapes(graph, cls):
    """Find node shapes targeting this class or a pinned superclass."""
    targets = ancestors(graph, cls)
    targeted = {shape for target in targets for shape in graph.subjects(SH.targetClass, target)}
    return sorted(targeted | {target for target in targets if (target, RDF.type, SH.NodeShape) in graph}, key=str)


def declared_s223_classes(graph):
    classes = {subject for kind in (S223.Class, S223.AbstractClass)
               for subject in graph.subjects(RDF.type, kind)
               if str(subject).startswith(str(S223))}
    classes.update(subject for subject in graph.subjects(RDFS.subClassOf, None)
                   if str(subject).startswith(str(S223)))
    return classes


def sensor_classes(graph):
    return {item for item in closure(graph, S223.Sensor)
            if str(item).startswith(str(S223))} | {S223.Sensor}


def role_requirements(graph, cls):
    requirements = []
    for shape in class_shapes(graph, cls):
        for prop in sorted(graph.objects(shape, SH.property), key=str):
            if graph.value(prop, SH.path) != S223.hasRole:
                continue
            minimum = graph.value(prop, SH.qualifiedMinCount) or graph.value(prop, SH.minCount)
            qualified = graph.value(prop, SH.qualifiedValueShape)
            roles = set(graph.objects(qualified, SH["class"])) if qualified else set()
            if qualified:
                for predicate in (SH["or"], SH.xone):
                    for head in graph.objects(qualified, predicate):
                        for alternative in graph.items(head):
                            roles.update(graph.objects(alternative, SH["class"]))
            if minimum:
                requirements.append({"minimum": int(minimum),
                                     "allowedRoles": sorted(local(role) for role in roles)})
    return sorted(requirements, key=lambda item: (item["minimum"], tuple(item["allowedRoles"])))


def contains_requirements(graph, cls):
    requirements = []
    for shape in class_shapes(graph, cls):
        for prop in sorted(graph.objects(shape, SH.property), key=str):
            if graph.value(prop, SH.path) != S223.contains:
                continue
            minimum = graph.value(prop, SH.qualifiedMinCount) or graph.value(prop, SH.minCount)
            qualified = graph.value(prop, SH.qualifiedValueShape)
            required_class = graph.value(qualified, SH["class"]) if qualified else None
            if minimum:
                requirements.append({"minimum": int(minimum),
                                     "class": local(required_class) if required_class else None})
    return sorted(requirements, key=lambda item: (item["class"] or "", item["minimum"]))


def alternative_requirements(graph, cls):
    """Record source `sh:or`/`sh:xone` alternatives for the template audit."""
    result = []
    for shape in class_shapes(graph, cls):
        for predicate, label in ((SH["or"], "or"), (SH.xone, "xone")):
            for head in graph.objects(shape, predicate):
                result.append({"operator": label, "branches": len(list(graph.items(head)))})
        for prop in sorted(graph.objects(shape, SH.property), key=str):
            for predicate, label in ((SH["or"], "or"), (SH.xone, "xone")):
                for head in graph.objects(prop, predicate):
                    result.append({"operator": label, "branches": len(list(graph.items(head)))})
    return sorted(result, key=lambda item: (item["operator"], item["branches"]))


def nested_properties(graph, node):
    pending, seen, properties = [node], set(), set()
    while pending:
        current = pending.pop()
        if current in seen:
            continue
        seen.add(current)
        properties.update(graph.objects(current, SH.property))
        for nested in graph.objects(current, SH.node):
            pending.append(nested)
        for predicate in (SH["or"], SH.xone):
            for head in graph.objects(current, predicate):
                pending.extend(graph.items(head))
    return properties


def shape_requirements(graph, cls):
    """Read plain/qualified connection-point minima, classes, media and pairing."""
    result = []
    for owner in ancestors(graph, cls):
      for prop in graph.objects(owner, SH.property):
        if graph.value(prop, SH.path) != S223.hasConnectionPoint:
            continue
        shape = graph.value(prop, SH.qualifiedValueShape)
        cp_class = graph.value(shape, SH["class"]) if shape else graph.value(prop, SH["class"])
        minimum = graph.value(prop, SH.qualifiedMinCount) or graph.value(prop, SH.minCount)
        maximum = graph.value(prop, SH.qualifiedMaxCount) or graph.value(prop, SH.maxCount)
        if cp_class is None and not minimum and not maximum:
            continue
        medium_classes, paired_classes = set(), set()
        for item in nested_properties(graph, shape) if shape else ():
            path = graph.value(item, SH.path)
            if path == S223.hasMedium:
                medium_classes.update(graph.objects(item, SH["class"]))
                for head in graph.objects(item, SH["or"]):
                    for alternative in graph.items(head):
                        medium_classes.update(graph.objects(alternative, SH["class"]))
            if path == S223.pairedConnectionPoint:
                paired_classes.update(graph.objects(item, SH["class"]))
        medium_names = sorted(local(item) for item in medium_classes)
        paired_names = sorted(local(item) for item in paired_classes)
        if not minimum and maximum is None and not medium_names and not paired_names:
            continue
        result.append({"pointClass": local(cp_class) if cp_class else "ConnectionPoint", "minimum": int(minimum or 0),
                       "maximum": int(maximum) if maximum is not None else None,
                       "pairedPointClass": paired_names[0] if len(paired_names) == 1 else None,
                       "mediumClass": medium_names[0] if len(medium_names) == 1 else None,
                       "mediumClasses": medium_names})
    combined = {}
    for item in result:
        key = (item["pointClass"], tuple(item["mediumClasses"]), item["pairedPointClass"], item["maximum"])
        if key not in combined or combined[key]["minimum"] < item["minimum"]:
            combined[key] = item
    return sorted(combined.values(), key=lambda item: (
        item["pointClass"], tuple(item["mediumClasses"]), item["maximum"] if item["maximum"] is not None else -1,
        item["minimum"], item["pairedPointClass"] or ""))


def template_availability(graph, hint, ports, requirements, roles, contains, sensor=False):
    """Conservatively reject templates that omit directly expressed shape obligations."""
    reasons = []
    if hint.get("availability_reason"):
        reasons.append(hint["availability_reason"])
    if sensor:
        reasons.append(
            "Requires an observed Property and explicit observation location"
            + (" and a reference location" if hint.get("requiresReferenceLocation") else "")
            + "; the standalone equipment Create operation does not author that measurement descriptor."
        )
    roles_set = set(hint.get("equipment_roles", []))
    for requirement in roles:
        allowed = set(requirement["allowedRoles"])
        if allowed and not (roles_set & allowed):
            reasons.append("Requires an equipment role from: " + ", ".join(sorted(allowed)) + ".")
    if contains:
        required = sorted({item["class"] or "Equipment" for item in contains})
        reasons.append("Requires contained equipment: " + ", ".join(required) + ".")

    point_classes = {"inlet": "InletConnectionPoint", "outlet": "OutletConnectionPoint",
                     "bidirectional": "BidirectionalConnectionPoint"}
    medium_classes = {value: key for key, value in MEDIUM_KEYS.items()}

    def matches(port, point_class, medium_class, allowed_media=()):
        point = point_classes.get(port["role"], "ConnectionPoint")
        point_ok = point_class == "ConnectionPoint" or point_class in {
            local(x) for x in ancestors(graph, S223[point])
        }
        medium_key = port["medium"]
        medium = medium_classes.get(medium_key)
        constraints = [medium_class] if medium_class else list(allowed_media)
        medium_ok = not constraints or (medium is not None and any(
            S223[required] in ancestors(graph, S223[medium]) for required in constraints))
        return point_ok and medium_ok

    for requirement in requirements:
        minimum = requirement["minimum"]
        point_class = requirement["pointClass"]
        medium_class = requirement["mediumClass"]
        allowed_media = requirement.get("mediumClasses", [])
        candidates = [port for port in ports if matches(port, point_class, medium_class, allowed_media)]
        if len(candidates) < minimum:
            reasons.append(f"Requires at least {minimum} {point_class} port(s) on {medium_class or 'an explicitly reviewed medium'}.")
        maximum = requirement.get("maximum")
        if maximum is not None and len(candidates) > maximum:
            reasons.append(f"Allows at most {maximum} {point_class} port(s) on {medium_class or 'the constrained medium'}.")
        paired_class = requirement.get("pairedPointClass")
        if paired_class:
            pairs = [tuple(pair) for pair in hint.get("paired_ports", [])]
            by_id = {port["id"]: port for port in ports}
            paired_candidates = []
            for port in candidates:
                for left, right in pairs:
                    if port["id"] not in (left, right):
                        continue
                    mate = right if port["id"] == left else left
                    if mate in by_id and matches(by_id[mate], paired_class, medium_class, allowed_media):
                        paired_candidates.append(port)
                        break
            if len(paired_candidates) < minimum:
                reasons.append(f"Requires pairedConnectionPoint links for {point_class} ports ({paired_class}).")
    return (not reasons, "; ".join(dict.fromkeys(reasons)) if reasons else None)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true", help="fail if generated files are stale")
    args = ap.parse_args()
    graph = Graph().parse(TTL, format="turtle")
    hints = json.loads(HINTS.read_text())
    classes = {local(s) for s in declared_s223_classes(graph)}
    equipment = {x for x in closure(graph, S223.Equipment) if str(x).startswith(str(S223))}
    sensors = sensor_classes(graph)
    connections = {x for x in closure(graph, S223.Connection) if str(x).startswith(str(S223))}
    # Domain classes are defined by their S223 local-name vocabulary in this pin.
    domains = sorted(n for n in classes if n.startswith("Domain-"))
    required = {t["class"] for t in hints["templates"]}
    missing = sorted(required - classes)
    if missing:
        raise SystemExit(f"catalog hint references absent ontology classes: {missing}")
    medium_keys = MEDIUM_KEYS
    hinted_classes = {t["class"] for t in hints["templates"]}
    automatically_derived = []
    unsupported_defaults = {}
    for cls in sorted(equipment, key=str):
        name = local(cls)
        if name in hinted_classes or (cls, RDF.type, S223.AbstractClass) in graph:
            continue
        reqs = shape_requirements(graph, cls)
        if any(r["mediumClass"] not in medium_keys for r in reqs if r["minimum"]):
            unsupported_defaults[name] = "Required port medium has no compiler-supported authoring key"
            continue
        ports = []
        for req in reqs:
            role = {"InletConnectionPoint": "inlet", "OutletConnectionPoint": "outlet", "BidirectionalConnectionPoint": "bidirectional", "ConnectionPoint": "bidirectional"}.get(req["pointClass"])
            if not role:
                continue
            medium = medium_keys.get(req["mediumClass"], "air")
            for index in range(req["minimum"]):
                ports.append([f"{medium}-{role}-{index+1}", medium, role])
        key = re.sub(r"([a-z0-9])([A-Z])", r"\1-\2", name).lower()
        automatically_derived.append({"id":key,"class":name,"ports":ports})
    templates = []
    for hint in hints["templates"] + automatically_derived:
        cls = S223[hint["class"]]
        ports = [{"id": p[0], "medium": p[1], "role": p[2],
                  "boundaryRole": hint.get("roles", {}).get(p[0])} for p in hint["ports"]]
        reqs = shape_requirements(graph, cls)
        quantity_constraints = []
        for owner in ancestors(graph, cls):
          for prop in graph.objects(owner, SH.property):
            if graph.value(prop, SH.path) != S223.observes:
                continue
            for node in graph.objects(prop, SH.node):
                for constraint in graph.objects(node, SH.property):
                    if str(graph.value(constraint, SH.path)) != "http://qudt.org/schema/qudt/hasQuantityKind":
                        continue
                    allowed = {str(q) for q in graph.objects(constraint, SH.hasValue)}
                    for head in graph.objects(constraint, SH["in"]):
                        allowed.update(str(q) for q in graph.items(head))
                    if allowed:
                        quantity_constraints.append(allowed)
        quantities = set.intersection(*quantity_constraints) if quantity_constraints else set()
        role_reqs = role_requirements(graph, cls)
        contains_reqs = contains_requirements(graph, cls)
        available, availability_reason = template_availability(
            graph, hint, ports, reqs, role_reqs, contains_reqs, sensor=cls in sensors)
        # These native atomic factories supply the composition/context which a
        # standalone ontology template cannot provide. Keep the published catalog
        # and actual editor availability identical.
        if hint["id"] in {"vav-terminal", "fan-powered-terminal", "fan-coil-unit", "zone-air-space"}:
            available, availability_reason = True, None
        entry = {"id": hint["id"], "s223_class": hint["class"], "ports": ports,
                 "sensor": cls in sensors, "quantityKinds": sorted(quantities),
                 "requiresReferenceLocation": bool(hint.get("requiresReferenceLocation")),
                 "authoringAvailable": available,
                 "availabilityReason": availability_reason,
                 "equipmentRoles": hint.get("equipment_roles", []),
                 "pairedPorts": hint.get("paired_ports", []),
                 "role_constraints": role_reqs,
                 "contains_constraints": contains_reqs,
                 "alternative_constraints": alternative_requirements(graph, cls),
                 "ontology_constraints": reqs}
        for key in ("measurement", "requiresReferenceLocation"):
            if key in hint:
                entry[key] = hint[key]
        templates.append(entry)
    payload = {"source": "ontology/223p.ttl", "templates": templates}
    # Render existing public structs; this generated module is committed for offline builds.
    lines = ["//! Generated by scripts/generate-catalog.py; do not edit by hand.",
             "use crate::{EquipmentTemplate, PortTemplate};", "", "/// Generated supported editor catalog from the pinned S223 ontology.", "pub fn equipment_catalog() -> &'static [EquipmentTemplate] {", "    static CATALOG: std::sync::OnceLock<Vec<EquipmentTemplate>> = std::sync::OnceLock::new();", "    CATALOG.get_or_init(|| vec!["]
    for item in templates:
        lines += ["        EquipmentTemplate {", f"            id: {item['id']!r}.into(),".replace("'", '"'),
                  f"            s223_class: {item['s223_class']!r}.into(),".replace("'", '"'),
                  f"            authoring_available: {str(item['authoringAvailable']).lower()},",
                  f"            availability_reason: {('Some(' + json.dumps(item['availabilityReason']) + '.into())') if item['availabilityReason'] else 'None'},",
                  "            equipment_roles: vec![" + ", ".join(json.dumps(role) + ".into()" for role in item["equipmentRoles"]) + "],",
                  "            paired_ports: vec![" + ", ".join("[" + json.dumps(pair[0]) + ".into(), " + json.dumps(pair[1]) + ".into()]" for pair in item["pairedPorts"]) + "],",
                  f"            sensor: {str(item['sensor']).lower()},",
                  f"            requires_reference_location: {str(item['requiresReferenceLocation']).lower()},",
                  "            quantity_kinds: vec![" + ", ".join(json.dumps(q) + ".into()" for q in item['quantityKinds']) + "],",
                  "            ports: vec!["]
        for p in item["ports"]:
            role = f"Some({json.dumps(p['boundaryRole'])}.into())" if p["boundaryRole"] else "None"
            lines += ["                PortTemplate {", f"                    id: {json.dumps(p['id'])}.into(),",
                      f"                    medium: {json.dumps(p['medium'])}.into(),",
                      f"                    role: {json.dumps(p['role'])}.into(),", f"                    boundary_role: {role},", "                },"]
        lines += ["            ],", "        },"]
    depth_cache = {}
    def depth(node, seen=frozenset()):
        if node in depth_cache:
            return depth_cache[node]
        parents = list(graph.objects(node, RDFS.subClassOf))
        parents = [p for p in parents if p != node and p not in seen]
        value = 0 if not parents else 1 + max(depth(p, seen | {node}) for p in parents)
        depth_cache[node] = value
        return value
    lines += ["    ])", "}", "", "/// Ontology subclass depth for deterministic most-specific class selection.",
              "#[must_use]", "pub fn class_priority(class: &str) -> Option<usize> {", "    match class {"]
    by_depth = {}
    for name in sorted(classes):
        by_depth.setdefault(depth(S223[name]), []).append(name)
    for value, names in sorted(by_depth.items()):
        lines.append("        " + " | ".join(json.dumps(name) for name in names) + f" => Some({value}),")
    lines += ["        _ => None", "    }", "}", ""]
    for function, direction in [("class_ancestors", "ancestors"), ("class_descendants", "descendants")]:
        lines += ["/// Pinned S223 subclass closure, including the class itself.", "#[must_use]", f"pub fn {function}(class: &str) -> &'static [&'static str] {{", "    match class {"]
        for name in sorted(classes):
            found = ancestors(graph, S223[name]) if direction == "ancestors" else closure(graph, S223[name]) | {S223[name]}
            names = sorted(local(c) for c in found if str(c).startswith(str(S223)))
            lines.append(f"        {json.dumps(name)} => &[" + ", ".join(json.dumps(c) for c in names) + "],")
        lines += ["        _ => &[]", "    }", "}", ""]
    lines += ["/// Whether the first pinned class is a subclass of the second.", "#[must_use]", "pub fn class_is_a(child: &str, parent: &str) -> bool { class_ancestors(child).contains(&parent) }", ""]
    lines += """#[cfg(test)]
mod tests {
    use super::{class_priority, equipment_catalog};
    #[test]
    fn required_authoring_classes_are_present() {
        let catalog = equipment_catalog();
        for class in ["HeatingCoil", "CoolingCoil", "ThreeWayValve", "Boiler", "Chiller", "CoolingTower", "AirHeatExchanger", "HydronicHeatExchanger", "Humidifier", "FanCoilUnit", "FanPoweredTerminal", "DualDuctTerminal", "VariableFrequencyDrive", "Actuator", "Controller", "Thermostat", "FlowSensor", "PressureSensor", "HumiditySensor", "OccupancySensor"] {
            assert!(catalog.iter().any(|item| item.s223_class == class), "missing {class}");
        }
    }
    #[test]
    fn existing_keys_and_ports_are_stable() {
        let catalog = equipment_catalog();
        for key in ["air-handling-unit", "damper", "air-filter", "water-coil", "control-valve", "fan", "pump", "vav-terminal", "temperature-sensor", "junction", "zone-air-space"] {
            assert!(catalog.iter().any(|item| item.id == key), "missing {key}");
        }
        let ahu = catalog.iter().find(|item| item.id == "air-handling-unit").unwrap();
        assert!(ahu.ports.iter().any(|port| port.id == "outdoor-air-in"));
    }
    #[test]
    fn ontology_depth_prefers_specific_classes() {
        assert!(class_priority("CoolingCoil") > class_priority("Coil"));
        assert!(class_priority("Coil") > class_priority("Equipment"));
    }
}
""".splitlines()
    counts = {"equipment_subclasses": len(equipment), "sensor_subclasses": len(sensors),
              "connection_subclasses": len(connections), "domain_classes": len(domains),
              "all_s223_classes": len(classes)}
    required_class_names = {item["s223_class"] for item in templates}
    report = {"ontology": "ontology/223p.ttl", "counts": counts,
              "catalog_template_count": len(templates),
              "supported_equipment_classes": sorted(required_class_names & {local(x) for x in equipment} - {local(x) for x in sensors}),
              "supported_sensor_classes": sorted(required_class_names & {local(x) for x in sensors}),
              "unsupported_equipment_classes": sorted(local(x) for x in equipment if local(x) not in required_class_names),
              "unsupported_sensor_classes": sorted(local(x) for x in sensors if local(x) not in required_class_names),
              "automatic_template_count": len(automatically_derived),
              "unsupported_template_defaults": unsupported_defaults,
              "connection_classes": sorted(local(x) for x in connections), "domain_classes": domains,
              "templates": templates,
              "simulation_support": "Catalog presence enables authoring only; simulation support is separate and reports unsupported equipment."}
    markdown = ["# A13 ontology catalog coverage", "", f"Ontology source: `{report['ontology']}`.", "",
                "Counts are computed from the pinned RDF graph at generation time (subclass closure for Equipment, Sensor, Connection; `Domain-*` vocabulary for domains). The equipment subclass count is the count in the currently pinned ontology; it differs from the historical 112-class planning baseline.",
                "", "| Ontology category | Classes in pinned file |", "|---|---:|",
                f"| Equipment subclasses | {counts['equipment_subclasses']} |",
                f"| Sensor subclasses | {counts['sensor_subclasses']} |",
                f"| Connection subclasses | {counts['connection_subclasses']} |",
                f"| Domain classes | {counts['domain_classes']} |",
                f"| All declared S223 classes | {counts['all_s223_classes']} |", "",
                f"The catalog contains {len(templates)} authoring templates covering {len(report['supported_equipment_classes'])} equipment classes, {len(report['supported_sensor_classes'])} sensor classes, and Connectable templates. `PressureSensor` appears twice to offer differential-pressure setup with a `hasReferenceLocation` requirement.", "",
                f"{len(automatically_derived)} additional templates are discovered automatically from concrete Equipment/Sensor subclasses and expressed supported-media port minima. Classes whose required medium cannot be authored are retained in the coverage report with the reason, rather than assigned an invented medium.", "",
                "Simple port minima, point kinds and constrained media are extracted through the classes' SHACL inheritance. Complex alternatives remain checked by the complete independent SHACL gate; they are not replaced by this template extractor. Template constraints are extracted and checked against the template hints during generation. Stable IDs, legacy port names, boundary role hints, and the UI's limited media key vocabulary remain reviewed metadata in `ontology/catalog-hints.json`.", "",
                "Catalog presence enables authoring only. It does not imply plant simulation support; simulation reports unsupported equipment explicitly. Differential-pressure measurement currently maps to `PressureSensor`, because the pinned ontology has no separate `DifferentialPressureSensor` class. The Rust catalog exposes `requiresReferenceLocation`, sensor classification and quantity-kind constraints extracted from the pinned shapes. The compiler supports electrical Conductor connections, explicit water services, DomainSpace/Zone/PhysicalSpace metadata, enumerated/quantitative properties and BACnet references. Other signal/energy media remain outside the accepted editor keys. Schema/native support is distinct from final browser and independent-oracle acceptance.", "",
                "Run `python scripts/generate-catalog.py --check` to detect drift. The generator checks required class IRIs and every expressed port minimum/media rule against the pinned `ontology/223p.ttl`.", ""]
    evidence_path = ROOT / "verification/a13-inputs.json"
    if evidence_path.exists():
        evidence = json.loads(evidence_path.read_text())
        if all("nativeAssertedTriples" in row for row in evidence):
            markdown += ["## Current authored fixture inputs", "",
                         "Exact source/project/module hashes and graph paths are in `verification/a13-inputs.json`. Historical inputs are archived in `verification/followups/historical-a13-inputs.json`; existing historical lesson excerpts retain their original source pins.", "",
                         "| Model | Asserted triples | Native AF additions | Findings | Independent evidence |", "| --- | ---: | ---: | ---: | --- |"]
            for row in evidence:
                oracle = row.get("independentOracle", {})
                status = "exact TopBraid graph/findings" if oracle.get("exactGraphAndFindingsEquivalent") else "native; independent replay pending"
                markdown.append(f"| {row['model']} | {row['nativeAssertedTriples']} | {row['nativeInferredTriples']} | {row['nativeFindings']} | {status} |")
            markdown.append("")
    formatter = subprocess.run(["rustup", "which", "--toolchain", "1.85.0", "rustfmt"], text=True, capture_output=True)
    formatter_path = formatter.stdout.strip() if formatter.returncode == 0 else shutil.which("rustfmt")
    if not formatter_path:
        raise SystemExit("Install Rust 1.85 rustfmt before regenerating the Rust catalog")
    rust_source = subprocess.run([formatter_path, "--edition", "2021", "--emit", "stdout"], input="\n".join(lines), text=True, capture_output=True, check=True).stdout
    outputs = {RUST: rust_source, JSON: json.dumps(payload, indent=2, sort_keys=True) + "\n",
               REPORT: json.dumps(report, indent=2, sort_keys=True) + "\n",
               ROOT / "verification/a13-catalog.md": "\n".join(markdown)}
    stale = []
    for path, content in outputs.items():
        if args.check:
            if not path.exists() or path.read_text() != content:
                stale.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
    if stale:
        details = [f"{path.relative_to(ROOT)} expected={hashlib.sha256(content.encode()).hexdigest()} actual={hashlib.sha256(path.read_bytes()).hexdigest() if path.exists() else 'missing'}"
                   for path, content in outputs.items() if str(path.relative_to(ROOT)) in stale]
        print("stale generated catalog artifacts: " + ", ".join(details), file=sys.stderr)
        for path, content in outputs.items():
            if str(path.relative_to(ROOT)) in stale:
                actual = path.read_text().splitlines() if path.exists() else []
                diff = list(difflib.unified_diff(actual, content.splitlines(), fromfile="current", tofile="generated", n=1))
                print("\n".join(diff[:80]), file=sys.stderr)
        return 1
    print(f"catalog generated: {len(templates)} templates; ontology class counts {counts}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
