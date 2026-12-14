//! Generated-contract DTOs for the Rust-owned editor boundary.
use crate::{Endpoint, Point, ProjectDocument};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// Stable selectable/editable entity categories, independent of ontology classes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum EditorKind {
    /// Project metadata.
    Project,
    /// Catalog equipment or Connectable.
    Equipment,
    /// Equipment connection point.
    Port,
    /// Physical connection.
    Connection,
    /// Semantic property.
    Property,
    /// Observation descriptor.
    Sensor,
    /// Authored control implementation.
    Control,
    /// Authored informational wire between control blocks.
    ControlWire,
    /// PhysicalSpace record.
    Space,
    /// Logical System.
    System,
    /// Semantic Zone grouping DomainSpaces.
    SemanticZone,
    /// Legacy presentation association, pending lossless migration.
    BrickContainer,
    /// Flexible presentation-only Brick view group.
    BrickGroup,
}

/// An edit target. Port targets use the equipment id as owner.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EditorTarget {
    /// Entity category.
    pub kind: EditorKind,
    /// Local id, or local port id for a port target.
    pub id: String,
    /// Equipment owning a port target.
    #[serde(default)]
    pub owner: Option<String>,
}

/// Fields the Rust edit interpreter accepts; UI labels do not redefine their meaning.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum EditorField {
    /// Derived drawable frame/node horizontal position.
    LayoutX,
    /// Derived drawable frame/node vertical position.
    LayoutY,
    /// Human-readable name.
    Name,
    /// Port identifier; dependent endpoints are updated atomically.
    Identifier,
    /// Accepted physical medium key.
    Medium,
    /// DomainSpace membership of a semantic Zone.
    DomainSpaces,
    /// Inlet/outlet/bidirectional, persisted in the legacy role field.
    Direction,
    /// Official semantic role local name.
    SemanticRole,
    /// Explicit unconnected fragment boundary flag.
    Boundary,
    /// Physical containing equipment.
    ContainedIn,
    /// Explicit optional physical interface declaration.
    Optional,
    /// Paired same-owner connection point.
    PairedWith,
    /// Equipment role enumeration values.
    EquipmentRoles,
    /// Port mapsTo endpoint.
    Mapping,
    /// Property quantity kind.
    QuantityKind,
    /// Property unit.
    Unit,
    /// Property lexical value.
    Value,
    /// Property owner resource key.
    Owner,
    /// Setpoint property relation.
    Setpoint,
    /// Deadband property relation.
    Deadband,
    /// Observation source property.
    Observes,
    /// Observation output property.
    OutputProperty,
    /// Control implementation IRI from its registry.
    Implementation,
    /// Control host id.
    Host,
    /// One named control/property binding.
    Binding,
    /// Associated DomainSpace.
    AirSpace,
    /// Direct logical members.
    Members,
    /// Explicit logical boundary endpoints.
    Boundaries,
    /// Optional legacy physical assembly association.
    Assembly,
    /// Legacy Brick association.
    BrickContainer,
    /// Equipment domain supplied by the catalog.
    Domain,
    /// Actuator target resource key.
    Actuates,
    /// Enumerated property kind.
    EnumerationKind,
    /// Enumerated property value.
    EnumerationValue,
    /// Observable/actuatable behavior.
    Behavior,
    /// Property medium relation.
    OfMedium,
    /// Substance characterized by the measured property.
    OfSubstance,
    /// Typed external property references.
    ExternalReferences,
    /// Pinned property aspects such as operating status.
    Aspects,
    /// Pinned presentation class for a flexible Brick group.
    BrickClass,
    /// PhysicalSpace hosting the selected Equipment.
    PhysicalLocation,
    /// Sensor measurement location resource key.
    ObservationLocation,
    /// Differential measurement reference resource key.
    ReferenceLocation,
}

/// Creation inputs. Rust supplies omitted identities, defaults and bindings.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateOptions {
    /// Explicit heating/cooling service selected from the native composition recipe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub thermal_mode: Option<String>,
    /// Optional requested id; absent ids are allocated globally by Rust.
    #[serde(default)]
    pub id: Option<String>,
    /// Catalog template key.
    #[serde(default)]
    pub template: Option<String>,
    /// Host/owner/equipment key, depending on the created kind.
    #[serde(default)]
    pub owner: Option<String>,
    /// Optional human label.
    #[serde(default)]
    pub name: Option<String>,
    /// Pointer placement; absent placement uses Rust's default layout.
    #[serde(default)]
    pub point: Option<Point>,
    /// Source connection endpoint.
    #[serde(default)]
    pub from: Option<Endpoint>,
    /// Target connection endpoint.
    #[serde(default)]
    pub to: Option<Endpoint>,
    /// Explicit new sensor measurement location.
    #[serde(default)]
    pub location: Option<String>,
    /// Explicit new differential baseline.
    #[serde(default)]
    pub reference: Option<String>,
    /// Property observed by a new sensor descriptor.
    #[serde(default)]
    pub observes: Option<String>,
    /// Registry implementation selected for a control.
    #[serde(default)]
    pub implementation: Option<String>,
    /// Authored direct System members.
    #[serde(default)]
    pub members: Vec<String>,
    /// Authored logical boundary endpoints.
    #[serde(default)]
    pub boundaries: Vec<Endpoint>,
    /// Optional legacy assembly link.
    #[serde(default)]
    pub assembly: Option<String>,
}

/// Commands interpreted entirely in Rust. Draft and commit use the same command.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
#[ts(tag = "op", rename_all = "camelCase")]
pub enum EditorOperation {
    /// Create the required Sensor and, if absent, its typed Property at the exact location atomically.
    Observe {
        /// Explicit typed prerequisite recipe from the native recognizer.
        recipe: super::ObservationRecipe,
    },
    /// Create an Actuator and a new explicitly typed owned command atomically.
    Actuator {
        /// Existing physical Equipment acted upon.
        target: String,
        /// Explicit native command profile: modulating or binary.
        signal: String,
        /// Optional requested location; native placement is used when omitted.
        #[serde(default)]
        #[ts(optional = nullable)]
        point: Option<Point>,
    },
    /// Replace the document with a native empty project.
    New,
    /// Connect one typed output to an input, replacing only overlapping input drivers.
    Wire {
        /// Actual source connector, including optional subscripts.
        from: crate::ControlEndpoint,
        /// Actual destination connector.
        to: crate::ControlEndpoint,
        /// Optional explicit existing signal Property.
        #[serde(default)]
        property: Option<String>,
    },
    /// Create a native typed Property and bind it to an exact connector atomically.
    CreateBoundProperty {
        /// Actual Function connector, indexed for a scalar array element when needed.
        endpoint: crate::ControlEndpoint,
        /// Optional user-facing property label.
        #[serde(default)]
        #[ts(optional = nullable)]
        name: Option<String>,
    },
    /// Replace/remove one external Property binding on an actual connector.
    Bind {
        /// Exact Function connector.
        endpoint: crate::ControlEndpoint,
        /// Existing Property, or None to remove the binding.
        property: Option<String>,
    },
    /// Set only an authored parameter override; None restores the actual registry default.
    Parameter {
        /// Function instance identifier.
        #[serde(rename = "functionId")]
        #[ts(rename = "functionId")]
        function_id: String,
        /// Exact parameter name.
        name: String,
        /// Typed override or reset-to-default.
        value: Option<s223_model::ControlValue>,
    },
    /// Add, move or remove an authored waypoint without copying computed router points.
    Waypoint {
        /// Connection identity.
        id: String,
        /// Existing hint index; absent appends.
        index: Option<usize>,
        /// Explicit world point; absent removes an existing hint or selects a segment midpoint.
        point: Option<Point>,
    },
    /// Wrap actual selected sources in a presentation group without changing S223 relations.
    WrapBrick {
        /// Exact pinned Brick/REC class.
        class: String,
        /// Actual native editor targets selected by the author.
        members: Vec<EditorTarget>,
        /// Optional presentation label.
        #[serde(default)]
        #[ts(optional = nullable)]
        name: Option<String>,
    },
    /// Instantiate an actual semantic container using the source-checked Brick recipe.
    Preset {
        /// Required heating/cooling choice when the preset materializes a fan coil unit.
        #[serde(
            default,
            rename = "thermalMode",
            skip_serializing_if = "Option::is_none"
        )]
        #[ts(optional = nullable, rename = "thermalMode")]
        thermal_mode: Option<String>,
        /// Actual class from the recipe catalog.
        class: String,
        /// Pointer position of an empty authored frame.
        point: Option<Point>,
    },
    /// Paste one opaque native clipboard fragment as a single semantic edit.
    Paste {
        /// Clipboard returned by native copy; IDs are remapped on every paste.
        clipboard: super::clipboard::EditorClipboard,
        /// Requested top-left world anchor for the copied geometry.
        point: Point,
        /// Whether to align the anchor with the native editor grid.
        snap: bool,
    },
    /// Create an entity using authoritative catalog defaults.
    Create {
        /// Entity category.
        kind: EditorKind,
        /// Authored input fields.
        options: CreateOptions,
    },
    /// Set a field after Rust candidate/value checks.
    Set {
        /// Target entity.
        target: EditorTarget,
        /// Supported field.
        field: EditorField,
        /// Field value, validated according to its Rust field descriptor.
        #[ts(type = "unknown")]
        value: serde_json::Value,
    },
    /// Delete with explicit policy for dependent records.
    Delete {
        /// Target entity.
        target: EditorTarget,
        /// Whether referenced records may be removed; false returns a diagnostic.
        cascade: bool,
    },
    /// Move one target to a derived frame/node position.
    MoveTo {
        /// Equipment or System id.
        id: String,
        /// Requested derived top-left position.
        point: Point,
        /// Whether to snap movement to the Rust grid.
        snap: bool,
    },
    /// Translate selected roots and deduplicated transitive descendants once.
    Translate {
        /// Equipment/System root ids.
        ids: Vec<String>,
        /// Requested world-space movement.
        delta: Point,
        /// Whether to snap movement to the Rust grid.
        snap: bool,
    },
    /// Clear obstructed hints and, if needed, minimally separate obstructing bodies.
    RepairRoute {
        /// Connection whose route must become clear without blocking another.
        id: String,
    },
    /// Replace authored waypoint hints; the router preserves these exact points.
    Route {
        /// Connection id.
        id: String,
        /// Ordered mandatory hints.
        points: Vec<Point>,
    },
    /// Add/remove one physical contained component.
    Contain {
        /// Container equipment id.
        parent: String,
        /// Component id.
        child: String,
        /// True to contain; false to release this parent's component.
        included: bool,
    },
}

/// Complete command input.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EditorRequest {
    /// Current authored document.
    pub document: ProjectDocument,
    /// Authoritative operation.
    pub operation: EditorOperation,
}

/// Labelled native choice, used without class/IRI construction in the UI.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorChoice {
    /// Accepted serialized value.
    pub value: String,
    /// Learner-facing label.
    pub label: String,
    /// Actual source resource when applicable.
    pub source_id: Option<String>,
}

/// Pinned quantity-kind term and its compatible units.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuantityChoice {
    /// Quantity kind IRI.
    pub value: String,
    /// Pinned human-readable label.
    pub label: String,
    /// Actual applicable unit ids from pinned QUDT; labels live in the catalog unit table.
    pub units: Vec<String>,
}

/// Immutable field/catalog choices, initialized independently of SHACL.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorCatalog {
    /// All pinned classes permitted for a flexible Brick presentation container.
    pub brick_container_classes: Vec<EditorChoice>,
    /// Domain sections assigned from native class/media facts.
    pub equipment_categories: Vec<super::equipment_categories::EditorEquipmentCategory>,
    /// Actual movable roots; absent on older engines, not inferred by the browser.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub translation_kinds: Option<Vec<EditorKind>>,
    /// Atomic composition contexts; mode values and labels are native authoritative.
    pub equipment_recipes: Vec<super::equipment_recipes::EditorEquipmentRecipe>,
    /// Equipment/Connectable templates from the authoritative registry.
    pub equipment: Vec<s223_model::EquipmentTemplate>,
    /// Shared native SVG CSS using portal tokens and standalone fallbacks.
    pub styles: String,
    /// Safe native SVG symbols keyed by actual catalog template id.
    pub symbols: BTreeMap<String, String>,
    /// Source-checked Brick-class composition recipes.
    pub brick_presets: Vec<crate::brick_authoring::BrickPreset>,
    /// Supported implementation interfaces.
    pub controls: Vec<s223_model::ControlImplementation>,
    /// Authoritative families for block palette filtering.
    pub control_categories: Vec<EditorControlCategory>,
    /// Only accepted physical media.
    pub media: Vec<EditorChoice>,
    /// Accepted connection directions.
    pub directions: Vec<EditorChoice>,
    /// Accepted official semantic roles.
    pub roles: Vec<EditorChoice>,
    /// Pinned quantity-kind and unit relationships.
    pub quantities: Vec<QuantityChoice>,
    /// Deduplicated pinned units and human-readable symbols.
    pub units: Vec<EditorChoice>,
}

/// Source-derived published block family for palette filtering.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorControlCategory {
    /// Stable family identifier from the actual registry path.
    pub id: String,
    /// Human-readable family path.
    pub label: String,
    /// Exact registered implementation class IRIs in this family.
    pub class_iris: Vec<String>,
}

/// Per-target field candidates computed by native rules.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorCandidates {
    /// Target these choices apply to.
    pub target: EditorTarget,
    /// Field-keyed choices; endpoint choices use structured JSON as their value.
    pub fields: BTreeMap<String, Vec<EditorChoice>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn command_serialization_and_generated_union_share_the_discriminant() {
        let command = EditorOperation::Translate {
            ids: vec!["fan".into()],
            delta: Point { x: 10.0, y: 0.0 },
            snap: true,
        };
        assert_eq!(serde_json::to_value(command).unwrap()["op"], "translate");
        let declaration = EditorOperation::decl();
        assert!(declaration.contains("\"op\""));
        assert!(declaration.contains("\"translate\""));
    }
}
