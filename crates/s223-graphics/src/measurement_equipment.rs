//! Resolve equipment observations against visible bodies or their actual assembly frames.
use super::measurement::{rect_frame, rect_symbol, scope_for, Target};
use super::{Point, Scene};

pub(super) fn target(scene: &Scene, id: &str, source: &str) -> Option<Target> {
    if let Some(frame) = scene
        .groups
        .iter()
        .find(|g| g.assembly_symbol_id.as_deref() == Some(id) || g.id == id)
    {
        let sensor = scene.symbols.iter().find(|s| s.id == source)?;
        let (sx, sy) = (sensor.x + 24., sensor.y + 16.);
        let candidates = [
            (
                Point {
                    x: frame.x,
                    y: sy.clamp(frame.y + 48., frame.y + frame.height - 32.),
                },
                Point { x: -1., y: 0. },
            ),
            (
                Point {
                    x: frame.x + frame.width,
                    y: sy.clamp(frame.y + 48., frame.y + frame.height - 32.),
                },
                Point { x: 1., y: 0. },
            ),
            (
                Point {
                    x: sx.clamp(frame.x + 32., frame.x + frame.width - 32.),
                    y: frame.y + frame.height,
                },
                Point { x: 0., y: 1. },
            ),
        ];
        let (p, mut normal) = candidates.into_iter().min_by(|a, b| {
            ((a.0.x - sx).abs() + (a.0.y - sy).abs())
                .total_cmp(&((b.0.x - sx).abs() + (b.0.y - sy).abs()))
        })?;
        let inside = super::routes::contains(scene, frame, source);
        if inside {
            normal.x = -normal.x;
            normal.y = -normal.y;
        }
        return Some(Target {
            body: if inside {
                pid_model::editor::routing::Rect {
                    x: p.x,
                    y: p.y,
                    width: 0.,
                    height: 0.,
                }
            } else {
                rect_frame(frame)
            },
            point: p,
            normal,
            owner: id.into(),
            scope: scope_for(scene, source, id),
        });
    }
    let symbol = scene.symbols.iter().find(|s| s.id == id)?;
    // Attach at the nearest real body side; never infer a measurement port.
    let center = Point {
        x: symbol.x + 24.0,
        y: symbol.y + 16.0,
    };
    let sensor = scene.symbols.iter().find(|s| s.id == source)?;
    let sx = sensor.x + 24.0;
    let sy = sensor.y;
    let caption_above = super::glyphs::caption(symbol).y < symbol.y;
    let blocked_vertical = if sy < center.y {
        caption_above
    } else {
        !caption_above
    };
    let (p, normal) = if (sx - center.x).abs() > (sy - center.y).abs() || blocked_vertical {
        if sx < center.x {
            (
                Point {
                    x: symbol.x,
                    y: center.y,
                },
                Point { x: -1.0, y: 0.0 },
            )
        } else {
            (
                Point {
                    x: symbol.x + 48.0,
                    y: center.y,
                },
                Point { x: 1.0, y: 0.0 },
            )
        }
    } else if sy < center.y {
        (
            Point {
                x: center.x,
                y: symbol.y,
            },
            Point { x: 0.0, y: -1.0 },
        )
    } else {
        (
            Point {
                x: center.x,
                y: symbol.y + 32.0,
            },
            Point { x: 0.0, y: 1.0 },
        )
    };
    Some(Target {
        point: p,
        normal,
        body: rect_symbol(symbol),
        owner: id.into(),
        scope: scope_for(scene, source, id),
    })
}
