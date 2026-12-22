use super::{
    diagnostic, Assignment, BlockClass, BlockKind, ClassId, Connection, Connector, DataType,
    Diagnostic, Direction, Endpoint, Instance, Meta, Units, TS,
};
pub(super) fn library() -> Result<cdl_model::Library, Vec<Diagnostic>> {
    let definition = s223_model::control_catalog()
        .into_iter()
        .find(|c| c.class_iri == s223_model::SUPPLY_AIR_CONTROL)
        .expect("app control interface");
    let mut library = cxf::core_library();
    let pid_id: ClassId = definition.cdl_class_iri.as_str().into();
    let registry = cdl_blocks::Registry::new(library.clone());
    if registry.get(&pid_id).is_none() {
        return Err(vec![diagnostic(
            "CdlCatalog",
            "Published standard PID implementation is required",
            vec![],
        )]);
    }
    let app_id: ClassId = definition.class_iri.as_str().into();
    let mut app_class = BlockClass::new(definition.class_iri.clone(), BlockKind::Composite);
    for spec in &definition.ports {
        let direction = match spec.direction {
            s223_model::ControlDirection::Input => Direction::Input,
            s223_model::ControlDirection::Output => Direction::Output,
        };
        let mut connector = Connector::new(&spec.name, direction, DataType::Real);
        connector.units = Units {
            unit: Some(spec.unit.clone()),
            quantity_kind: Some(spec.quantity_kind.clone()),
            ..Units::default()
        };
        if direction == Direction::Input {
            app_class.inputs.push(connector);
        } else {
            app_class.outputs.push(connector);
        }
    }
    let app_body = app_class.body.as_mut().expect("application composite body");
    let mut pid_instance = Instance::new("pid", pid_id.clone());
    pid_instance.assignments = s223_model::legacy_supply_control_parameters()
        .into_iter()
        .map(|(name, value)| Assignment {
            name,
            value: value.to_cdl(),
            meta: Meta::default(),
        })
        .collect();
    app_body.instances.push(pid_instance);
    for (port, input) in [("u_s", true), ("u_m", true), ("y", false)] {
        let endpoint = Endpoint::child("pid", port);
        let boundary = Endpoint::boundary(port);
        app_body.connections.push(Connection {
            a: if input {
                boundary.clone()
            } else {
                endpoint.clone()
            },
            b: if input { endpoint } else { boundary },
            meta: Meta::default(),
        });
    }
    library.classes.insert(app_id.clone(), app_class);
    Ok(library)
}
