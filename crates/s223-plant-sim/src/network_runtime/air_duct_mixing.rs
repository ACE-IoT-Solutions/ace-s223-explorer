//! Explicit equal-conductance mixing section for the restricted parallel-duct plant.
use super::*;
pub(super) struct Mixing {
    outdoor: String,
    outdoor_command: String,
    returning: Option<(String, String)>,
}
impl Mixing {
    pub(super) fn prepare(
        project: &ProjectDocument,
        network: &Network,
    ) -> Result<Option<Self>, Vec<Diagnostic>> {
        let command = |id: &str| {
            project
                .properties
                .iter()
                .filter(|p| p.owner == id && p.behavior.as_deref() == Some("actuatable"))
                .filter(|p| {
                    project.function_blocks.iter().any(|f| {
                        f.bindings.iter().any(|b| {
                            b.property == p.id
                                && s223_model::resolved_control_port(
                                    &f.class_iri,
                                    f.parameters.as_ref(),
                                    &b.port,
                                )
                                .is_ok_and(|p| p.direction == s223_model::ControlDirection::Output)
                        })
                    })
                })
                .map(|p| p.id.clone())
                .collect::<Vec<_>>()
        };
        let intake = network.nodes.iter().find(|n| {
            n.medium == FlowMedium::Air
                && n.template == "damper"
                && n.boundary_roles.iter().any(|r| r == "outdoor-air")
        });
        let Some(intake) = intake else {
            return Ok(None);
        };
        let commands = command(&intake.id);
        if commands.is_empty() {
            return Ok(None);
        }
        if commands.len() != 1 {
            return Err(invalid(
                "Outdoor damper needs one executed opening command",
                commands,
            ));
        }
        let returns = network
            .nodes
            .iter()
            .filter(|n| {
                n.medium == FlowMedium::Air
                    && n.template == "damper"
                    && n.boundary_roles.iter().any(|r| r == "return-air")
            })
            .collect::<Vec<_>>();
        if returns.len() > 1 {
            return Err(invalid(
                "This mixing section supports one return damper",
                returns.iter().map(|n| n.id.clone()).collect(),
            ));
        }
        let returning = if let Some(node) = returns.first() {
            let commands = command(&node.id);
            if commands.len() > 1 {
                return Err(invalid(
                    "Return damper needs at most one executed opening command",
                    commands,
                ));
            }
            commands.first().map(|c| (node.id.clone(), c.clone()))
        } else {
            None
        };
        Ok(Some(Self {
            outdoor: intake.id.clone(),
            outdoor_command: commands[0].clone(),
            returning,
        }))
    }
    pub(super) fn apply(
        &self,
        values: &BTreeMap<String, ControlValue>,
        actual: &BTreeMap<String, f64>,
    ) -> Result<(f64, BTreeMap<String, f64>), Vec<Diagnostic>> {
        let position = |damper: &str, command: &str| {
            let value = actual
                .get(damper)
                .copied()
                .or_else(|| match values.get(command) {
                    Some(ControlValue::Real(v)) => Some(*v),
                    _ => None,
                });
            value
                .filter(|v| v.is_finite() && (0.0..=1.0).contains(v))
                .ok_or_else(|| {
                    invalid(
                        "Executed mixing-damper opening must be in [0,1]",
                        vec![damper.into(), command.into()],
                    )
                })
        };
        let outdoor = position(&self.outdoor, &self.outdoor_command)?;
        let mut openings = BTreeMap::from([(self.outdoor.clone(), outdoor)]);
        let returning = if let Some((damper, command)) = &self.returning {
            let value = position(damper, command)?;
            openings.insert(damper.clone(), value);
            value
        } else {
            1. - outdoor
        };
        let total = outdoor + returning;
        Ok((if total > 0. { outdoor / total } else { 0. }, openings))
    }
}
