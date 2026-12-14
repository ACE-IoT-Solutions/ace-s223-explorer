//! Native model context and exact source-wire aliases for the read-only source canvas.
use crate::*;
use cdl_model::{Document, Endpoint};
use std::collections::BTreeMap;
#[derive(Clone, Debug)]
pub(crate) struct PortBinding {
    pub label: String,
    pub iri: String,
}
fn group(parents: &mut BTreeMap<String, String>, key: &str) -> String {
    let p = parents
        .entry(key.into())
        .or_insert_with(|| key.into())
        .clone();
    if p == key {
        return p;
    }
    let r = group(parents, &p);
    parents.insert(key.into(), r.clone());
    r
}
fn endpoint(scope: &[String], e: &Endpoint) -> String {
    let mut path = scope.to_vec();
    if let Some(instance) = &e.instance {
        path.push(instance.clone());
    }
    path.push(e.connector.clone());
    serde_json::to_string(&path).unwrap()
}
pub(crate) fn aliases(
    document: &Document,
    root: &BTreeMap<String, PortBinding>,
) -> Vec<crate::G36SourceBinding> {
    let mut parents = BTreeMap::new();
    if let Ok(instances) = document.instances() {
        for item in instances {
            if let Some(body) = &item.class.body {
                for wire in &body.connections {
                    let a = group(&mut parents, &endpoint(&item.path.0, &wire.a));
                    let b = group(&mut parents, &endpoint(&item.path.0, &wire.b));
                    parents.insert(b, a);
                }
            }
        }
    }
    let roots = root
        .iter()
        .map(|(port, b)| {
            let id = serde_json::to_string(&[&document.root.name, port]).unwrap();
            (group(&mut parents, &id), b.clone())
        })
        .collect::<BTreeMap<_, _>>();
    parents
        .clone()
        .keys()
        .filter_map(|id| {
            let group_id = group(&mut parents, id);
            roots.get(&group_id).map(|binding| crate::G36SourceBinding {
                connector_id: id.clone(),
                property_iri: binding.iri.clone(),
                label: binding.label.clone(),
            })
        })
        .collect()
}
/// Render an attached generated instance using actual native point labels and persisted designer quantities.
pub fn source_instance_canvas(
    project: &pid_model::ProjectDocument,
    owner: &str,
    sequence: &str,
    class: &str,
) -> G36SourceCanvas {
    source_instance_canvas_at_path(project, owner, sequence, class, None)
}
/// Render one validated actual source instance, disambiguating reused elementary class declarations.
pub fn source_instance_canvas_at_path(
    project: &pid_model::ProjectDocument,
    owner: &str,
    sequence: &str,
    class: &str,
    source_path: Option<&str>,
) -> G36SourceCanvas {
    let inspection = match inspect_project(project) {
        Ok(v) => v,
        Err(message) => return crate::source_canvas::failure(class, message),
    };
    let configuration = inspection.configurations.iter().find(|c| {
        c.id == owner
            || project
                .equipment
                .iter()
                .any(|e| e.id == owner && pid_model::resource_iri(project, &e.id) == c.id)
    });
    let Some(configuration) = configuration else {
        return crate::source_canvas::failure(
            class,
            "Selected owner is not a recognised model configuration".into(),
        );
    };
    let attached = project.generated_controls.iter().flatten().find(|s| {
        s.owner == configuration.id && s.sequence_ids.iter().any(|s| s == sequence) && !s.detached
    });
    let Some(record) = attached else {
        return source_canvas(sequence, class);
    };
    let mut values = crate::source::source_declared_defaults(sequence).unwrap_or_default();
    let mut bindings = BTreeMap::new();
    let mut design = Vec::new();
    for parameter in &configuration.design_values {
        if let Some((_, name)) = parameter.key.rsplit_once('#') {
            if sequence_parameter_key(sequence, name).ok().as_ref() == Some(&parameter.key) {
                if let Some(value) = parameter.value {
                    values.insert(name.into(), value);
                    design.push(parameter.clone());
                }
            }
        }
    }
    for point in configuration
        .required_points
        .iter()
        .filter(|p| p.sequence_id == sequence)
    {
        if let Some(iri) = &point.property_iri {
            bindings.insert(
                point.port.clone(),
                PortBinding {
                    label: point.label.clone(),
                    iri: iri.clone(),
                },
            );
        }
    }
    for (key, iri) in &record.output_properties {
        if let Some(port) = key.strip_prefix(&(sequence.to_owned() + ".")) {
            if let Some(p) = project
                .properties
                .iter()
                .find(|p| pid_model::resource_iri(project, &p.id) == *iri)
            {
                bindings.entry(port.into()).or_insert_with(|| PortBinding {
                    label: p.name.clone(),
                    iri: iri.clone(),
                });
            }
        }
    }
    let graph = match crate::generation::physical(project) {
        Ok(graph) => graph,
        Err(message) => return crate::source_canvas::failure(class, message),
    };
    let document = match crate::configurations::document(&graph, configuration, sequence, &values) {
        Ok(v) => v,
        Err(message) => return crate::source_canvas::failure(class, message),
    };
    let key = project
        .equipment
        .iter()
        .map(|e| &e.id)
        .chain(project.systems.iter().flatten().map(|s| &s.id))
        .find(|id| pid_model::resource_iri(project, id) == configuration.id);
    let mut functions = BTreeMap::new();
    if let Some(key) = key {
        let prefix = format!("g36.{key}.{sequence}.");
        for id in &record.function_ids {
            if project.function_blocks.iter().any(|f| f.id == *id) {
                if let Some(path) = id.strip_prefix(&prefix) {
                    functions.insert(format!("root.{path}"), id.clone());
                }
            }
        }
    }
    let mut canvas =
        crate::source_canvas::render(&document, class, &bindings, &functions, source_path);
    canvas.mode = if document
        .library
        .classes
        .get(class)
        .is_some_and(|c| c.body.is_none())
        && source_path.is_none()
    {
        "elementary class definition"
    } else {
        "generated instance"
    }
    .into();
    canvas.designer_values = design;
    canvas
}
