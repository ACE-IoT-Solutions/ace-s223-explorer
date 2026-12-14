//! Mechanical leaf scheduling view of an imported composite, preserving all signal aliases.
use cdl_model::{Annotation, BlockKind, CompositeBody, Connection, Direction, Document, Endpoint};
use std::collections::BTreeMap;
fn find(parents: &mut BTreeMap<String, String>, key: &str) -> String {
    let parent = parents
        .entry(key.into())
        .or_insert_with(|| key.into())
        .clone();
    if parent == key {
        return parent;
    }
    let root = find(parents, &parent);
    parents.insert(key.into(), root.clone());
    root
}
fn key(path: &str, end: &Endpoint) -> String {
    end.instance
        .as_ref()
        .map(|i| format!("{path}.{i}.{}", end.connector))
        .unwrap_or_else(|| format!("{path}.{}", end.connector))
}
/// Create a leaf-only scheduling view without changing implementations or adding delays.
///
/// CDL0.2.0 treats every composite as one all-input/output dependency node. Source
/// composites with independent feedback channels can therefore be falsely cyclic.
/// This view resolves the original wires through their aliases before scheduling;
/// genuine elementary algebraic cycles remain errors in the authoritative executor.
pub fn execution_document(document: &Document) -> Result<Document, String> {
    let flat = document
        .instances()
        .map_err(|e| format!("Source instance traversal: {e:?}"))?;
    let mut elements = BTreeMap::<String, Vec<String>>::new();
    let mut parents = BTreeMap::new();
    let mut ends = Vec::new();
    let mut leaves = Vec::new();
    for item in &flat {
        let path = item.path.to_string();
        let root = path == document.root.name;
        let leaf = item.class.kind != BlockKind::Composite;
        let child_name = format!("leaf_{}", leaves.len());
        if leaf {
            let mut instance = item.instance.clone();
            instance.name = child_name.clone();
            instance.meta.annotations.insert(
                "urn:ace:g36:sourceInstancePath".into(),
                Annotation::String(path.clone()),
            );
            leaves.push(instance);
        }
        let configured = cdl_blocks::ConfiguredInstance::new(item.instance, item.class, &path);
        for port in item.class.inputs.iter().chain(&item.class.outputs) {
            let shape = configured.connector_shape(port)?;
            let base = format!("{path}.{}", port.name);
            let slots = cdl_blocks::element_names(&base, &shape);
            for slot in &slots {
                parents.insert(slot.clone(), slot.clone());
            }
            if root || leaf {
                for slot in &slots {
                    let connector = slot
                        .strip_prefix(&(path.clone() + "."))
                        .ok_or("Source connector prefix missing")?;
                    let endpoint = if root {
                        Endpoint::boundary(connector)
                    } else {
                        Endpoint::child(&child_name, connector)
                    };
                    let driver = if root {
                        port.direction == Direction::Input
                    } else {
                        port.direction == Direction::Output
                    };
                    ends.push((slot.clone(), endpoint, driver));
                }
            }
            elements.insert(base, slots);
        }
    }
    let slots = |end: &str| -> Result<Vec<String>, String> {
        if let Some(slots) = elements.get(end) {
            Ok(slots.clone())
        } else if elements
            .values()
            .any(|slots| slots.iter().any(|slot| slot == end))
        {
            Ok(vec![end.into()])
        } else {
            Err(format!("Source wire endpoint absent: {end}"))
        }
    };
    for item in &flat {
        if let Some(body) = &item.class.body {
            for wire in &body.connections {
                let a = slots(&key(&item.path.to_string(), &wire.a))?;
                let b = slots(&key(&item.path.to_string(), &wire.b))?;
                if a.len() != b.len() {
                    return Err("Source array alias shape mismatch".into());
                }
                for (a, b) in a.iter().zip(&b) {
                    let a = find(&mut parents, a);
                    let b = find(&mut parents, b);
                    parents.insert(b, a);
                }
            }
        }
    }
    let mut groups = BTreeMap::<String, Vec<(Endpoint, bool)>>::new();
    for (slot, end, driver) in ends {
        groups
            .entry(find(&mut parents, &slot))
            .or_default()
            .push((end, driver));
    }
    let mut connections = Vec::new();
    let mut drivers_by_group = BTreeMap::new();
    for (group, ports) in groups {
        let drivers = ports
            .iter()
            .filter(|(_, driver)| *driver)
            .map(|(end, _)| end)
            .collect::<Vec<_>>();
        let targets = ports
            .iter()
            .filter(|(_, driver)| !*driver)
            .map(|(end, _)| end)
            .collect::<Vec<_>>();
        if drivers.len() == 1 {
            drivers_by_group.insert(
                group.clone(),
                format!("{}.{}", document.root.name, drivers[0]),
            );
        }
        if targets.is_empty() {
            continue;
        }
        if drivers.len() != 1 {
            return Err(format!(
                "Source signal {group} requires exactly one driver, found {}",
                drivers.len()
            ));
        }
        for target in targets {
            connections.push(Connection {
                a: drivers[0].clone(),
                b: target.clone(),
                meta: Default::default(),
            });
        }
    }
    let mut aliases = cdl_model::IndexMap::new();
    for original in parents.clone().keys() {
        let group = find(&mut parents, original);
        if let Some(target) = drivers_by_group.get(&group) {
            aliases.insert(original.clone(), Annotation::String(target.clone()));
        }
    }
    let mut result = document.clone();
    let mut root = result.library.classes[&result.root.class].clone();
    root.id = cdl_model::ClassId(format!("{}:leaf-scheduling", root.id.0));
    root.parameters.clear();
    root.constants.clear();
    root.body = Some(CompositeBody {
        instances: leaves,
        connections,
    });
    root.meta.annotations.insert(
        "urn:ace:g36:sourceTraceAliases".into(),
        Annotation::Object(aliases),
    );
    root.meta.annotations.insert(
        "urn:ace:g36:schedulingViewOf".into(),
        Annotation::String(document.root.class.0.clone()),
    );
    result.root.class = root.id.clone();
    result.root.assignments.clear();
    let root_id = root.id.clone();
    result.library.classes.insert(root_id.clone(), root);
    result
        .library
        .classes
        .retain(|id, class| *id == root_id || class.kind != BlockKind::Composite);
    Ok(result)
}

/// Resolve an original imported source path in a leaf scheduling view.
/// Untouched source documents preserve the original path unchanged.
pub fn execution_trace(document: &Document, original: &str) -> String {
    if let Some(Annotation::Object(aliases)) = document.library.classes[&document.root.class]
        .meta
        .annotations
        .get("urn:ace:g36:sourceTraceAliases")
    {
        if let Some(Annotation::String(path)) = aliases.get(original) {
            return path.clone();
        }
    }
    original.into()
}
