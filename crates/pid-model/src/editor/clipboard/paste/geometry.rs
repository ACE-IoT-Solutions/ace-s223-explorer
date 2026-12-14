use crate::editor::{EditorKind, EditorTarget};
use crate::{Point, ProjectDocument};

fn target_origin(doc: &ProjectDocument, target: &EditorTarget) -> Option<Point> {
    let equipment = |id: &str| {
        doc.equipment
            .iter()
            .find(|x| x.id == id)
            .map(|x| x.layout.clone())
    };
    match target.kind {
        EditorKind::Equipment => equipment(&target.id),
        EditorKind::System => doc
            .systems
            .as_ref()?
            .iter()
            .find(|x| x.id == target.id)
            .and_then(|x| x.layout.clone())
            .or_else(|| {
                let system = doc.systems.as_ref()?.iter().find(|x| x.id == target.id)?;
                system
                    .members
                    .iter()
                    .filter_map(|id| equipment(id))
                    .min_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)))
            }),
        EditorKind::Space => doc
            .zones
            .iter()
            .find(|x| x.id == target.id)
            .and_then(|x| x.air_space.as_deref())
            .and_then(equipment),
        EditorKind::SemanticZone => doc
            .semantic_zones
            .as_ref()?
            .iter()
            .find(|x| x.id == target.id)
            .and_then(|x| x.layout.clone())
            .or_else(|| {
                let zone = doc
                    .semantic_zones
                    .as_ref()?
                    .iter()
                    .find(|x| x.id == target.id)?;
                zone.domain_spaces
                    .iter()
                    .filter_map(|id| equipment(id))
                    .min_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)))
            }),
        EditorKind::BrickContainer => doc
            .brick_containers
            .iter()
            .find(|x| x.id == target.id)
            .and_then(|x| {
                x.members
                    .iter()
                    .filter_map(|id| equipment(id))
                    .min_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)))
            }),
        EditorKind::Control => doc
            .function_blocks
            .iter()
            .find(|x| x.id == target.id)
            .and_then(|x| x.layout.clone())
            .or_else(|| {
                doc.function_blocks
                    .iter()
                    .find(|x| x.id == target.id)
                    .and_then(|x| equipment(&x.equipment))
            }),
        _ => None,
    }
}

pub(super) fn fragment_origin(doc: &ProjectDocument, roots: &[EditorTarget]) -> Point {
    roots
        .iter()
        .filter_map(|root| target_origin(doc, root))
        .fold(None, |acc: Option<Point>, point| {
            Some(match acc {
                None => point,
                Some(current) => Point {
                    x: current.x.min(point.x),
                    y: current.y.min(point.y),
                },
            })
        })
        .unwrap_or(Point { x: 0.0, y: 0.0 })
}
