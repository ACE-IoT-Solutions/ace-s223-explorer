use super::*;
const BRICK: &str = "https://brickschema.org/schema/Brick#";
fn reference() -> ProjectDocument {
    crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap()
}
fn add(doc: &ProjectDocument, class: &str, id: &str) -> ProjectDocument {
    instantiate(
        doc,
        &format!("{BRICK}{class}"),
        id,
        id,
        Point { x: 1.0, y: 2.0 },
    )
    .unwrap()
}
#[test]
fn ahu_recipe_creates_actual_equipment_and_physical_membership() {
    let doc = reference();
    let next = add(&doc, "AHU", "new-ahu");
    let ahu = next.equipment.iter().find(|e| e.id == "new-ahu").unwrap();
    assert_eq!(ahu.template, "air-handling-unit");
    assert_eq!(
        ahu.brick_class_iri.as_deref(),
        Some(format!("{BRICK}AHU").as_str())
    );
    assert_eq!(next.systems, doc.systems);
    assert!(next.brick_containers.is_empty());
    let next = set_members(&next, "new-ahu", &["chw-pump".into()]).unwrap();
    assert_eq!(
        next.equipment
            .iter()
            .find(|e| e.id == "chw-pump")
            .unwrap()
            .contained_in
            .as_deref(),
        Some("new-ahu")
    );
    // Existing child ownership is never silently stolen.
    assert!(set_members(&next, "new-ahu", &["fan".into()]).is_err());
}
#[test]
fn invalid_recipe_and_member_changes_leave_source_unchanged() {
    let doc = reference();
    let before = serde_json::to_value(&doc).unwrap();
    assert!(instantiate(
        &doc,
        &format!("{BRICK}InventedClass"),
        "new",
        "New",
        Point { x: 0.0, y: 0.0 }
    )
    .is_err());
    assert!(instantiate(
        &doc,
        &format!("{BRICK}AHU"),
        "ahu",
        "Duplicate",
        Point { x: 0.0, y: 0.0 }
    )
    .is_err());
    assert!(instantiate(
        &doc,
        &format!("{BRICK}AHU"),
        "new",
        "Invalid",
        Point {
            x: f64::NAN,
            y: 0.0
        }
    )
    .is_err());
    let next = add(&doc, "AHU", "new-ahu");
    assert!(set_members(&next, "new-ahu", &["zone-air-space".into()]).is_err());
    assert!(set_members(&next, "new-ahu", &["missing".into()]).is_err());
    let mut cyclic = next.clone();
    cyclic
        .equipment
        .iter_mut()
        .find(|e| e.id == "new-ahu")
        .unwrap()
        .contained_in = Some("fan".into());
    assert!(set_members(&cyclic, "new-ahu", &["ahu".into()])
        .unwrap_err()
        .iter()
        .any(|d| d.code == "BrickContainerCycle"));
    assert_eq!(serde_json::to_value(&doc).unwrap(), before);
}

#[test]
fn pinned_but_unsupported_classes_differ_from_unknown_classes() {
    let doc = reference();
    for (class, code) in [
        ("Motor", "UnsupportedBrickContainerClass"),
        ("InventedClass", "UnknownBrickClass"),
    ] {
        let errors = instantiate(
            &doc,
            &format!("{BRICK}{class}"),
            "new",
            "New",
            Point { x: 0.0, y: 0.0 },
        )
        .unwrap_err();
        assert_eq!(errors[0].code, code);
    }
    for (class, template) in [
        ("Boiler", "boiler"),
        ("Chiller", "chiller"),
        ("Cooling_Tower", "cooling-tower"),
    ] {
        let next = add(&doc, class, "new");
        assert_eq!(
            next.equipment
                .iter()
                .find(|e| e.id == "new")
                .unwrap()
                .template,
            template
        );
        assert!(validate_presets(&next).is_empty());
        assert!(next.equipment.len() > doc.equipment.len() + 1);
        assert!(next
            .equipment
            .iter()
            .any(|e| e.contained_in.as_deref() == Some("new")));
    }
}
#[test]
fn logical_membership_rejects_transitive_cycles_and_domain_spaces() {
    let doc = add(
        &add(&reference(), "Chilled_Water_System", "plant-a"),
        "Hot_Water_System",
        "plant-b",
    );
    let doc = set_members(&doc, "plant-a", &["plant-b".into()]).unwrap();
    assert!(set_members(&doc, "plant-b", &["plant-a".into()]).is_err());
    assert!(set_members(&doc, "plant-a", &["zone-air-space".into()]).is_err());
    assert!(set_members(&doc, "plant-a", &["plant-a".into()]).is_err());
}
#[test]
fn zone_recipe_accepts_only_same_domain_spaces() {
    let doc = instantiate(
        &reference(),
        "https://w3id.org/rec#HVACZone",
        "group",
        "Group",
        Point { x: 0.0, y: 0.0 },
    )
    .unwrap();
    let doc = set_members(&doc, "group", &["zone-air-space".into()]).unwrap();
    assert!(set_members(&doc, "group", &["fan".into()]).is_err());
    let mut wrong_domain = doc.clone();
    wrong_domain
        .equipment
        .iter_mut()
        .find(|e| e.id == "zone-air-space")
        .unwrap()
        .domain = Some("Domain-Lighting".into());
    assert!(set_members(&wrong_domain, "group", &["zone-air-space".into()]).is_err());
    assert!(validate_presets(&doc).is_empty());
    let mut wrong_preset = doc.clone();
    wrong_preset
        .semantic_zones
        .as_mut()
        .unwrap()
        .iter_mut()
        .find(|zone| zone.id == "group")
        .unwrap()
        .domain = "Domain-Lighting".into();
    assert!(validate_presets(&wrong_preset)
        .iter()
        .any(|d| d.code == "InvalidBrickPreset" && d.targets == vec!["group"]));
}
#[test]
fn legacy_group_adopts_real_ahu_and_archives_broad_membership_losslessly() {
    let original = crate::parse(include_str!(
        "../../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    let next = materialize_legacy(&original).unwrap();
    assert_eq!(next.equipment.len(), original.equipment.len());
    assert!(next.brick_containers.is_empty());
    for (before, after) in original.equipment.iter().zip(&next.equipment) {
        assert_eq!(before.id, after.id);
        assert_eq!(before.name, after.name);
        assert_eq!(before.contained_in, after.contained_in);
        assert!(after.brick_container.is_none());
    }
    let ahu = next.equipment.iter().find(|e| e.id == "ahu").unwrap();
    assert_eq!(
        ahu.brick_class_iri.as_deref(),
        Some(format!("{BRICK}AHU").as_str())
    );
    let archive = &next.legacy_brick_groups.as_ref().unwrap()[0];
    assert_eq!(archive.id, "system");
    for member in ["ahu", "chw-pump", "vav", "vav-damper", "sensor"] {
        assert!(archive.members.iter().any(|m| m == member));
    }
    assert_eq!(
        archive.brick_class_iri,
        original.brick_containers[0].brick_class_iri
    );
    assert_eq!(
        serde_json::to_value(&next).unwrap(),
        serde_json::to_value(materialize_legacy(&next).unwrap()).unwrap()
    );
}
#[test]
fn legacy_unknown_members_and_ambiguous_assets_fail_atomically() {
    let mut doc = crate::parse(include_str!(
        "../../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    doc.brick_containers[0].members.push("missing".into());
    assert!(materialize_legacy(&doc)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "InvalidBrickContainerMember"));
    doc.brick_containers[0].members.pop();
    let mut duplicate = doc
        .equipment
        .iter()
        .find(|e| e.id == "ahu")
        .unwrap()
        .clone();
    duplicate.id = "other-ahu".into();
    doc.equipment.push(duplicate);
    doc.brick_containers[0].members.push("other-ahu".into());
    assert!(materialize_legacy(&doc)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "AmbiguousLegacyBrickContainer"));
    doc.brick_containers.clear();
    assert!(materialize_legacy(&doc).is_err());
}
