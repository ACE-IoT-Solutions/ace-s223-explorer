//! Equipment-oriented operator display, independent of the engineering P&ID.
use super::{
    escape_svg, operator_equipment, operator_values, Diagnostic, FrameKind, OperatorOptions,
    OperatorReading, Scene,
};
use pid_model::editor::routing::{self, Rect, RouteRequest, Terminal, Track};
use std::collections::{BTreeMap, BTreeSet};

struct Card {
    id: String,
    label: String,
    kind: String,
    members: BTreeSet<String>,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}
fn members(scene: &Scene, id: &str) -> BTreeSet<String> {
    let mut ids = BTreeSet::from([id.to_owned()]);
    loop {
        let count = ids.len();
        for group in &scene.groups {
            if ids.contains(&group.id) {
                ids.extend(group.members.iter().cloned());
            }
        }
        if ids.len() == count {
            return ids;
        }
    }
}
fn words(value: &str, limit: usize) -> Vec<String> {
    crate::operator_text::wrap(
        value,
        if limit == 27 { 328. } else { 258. },
        if limit == 27 { 16. } else { 12. },
    )
}
fn reading_value(scene: &Scene, reading: &OperatorReading) -> String {
    let unit = reading.unit_label.as_deref().filter(|u| {
        !operator_equipment::unitless(scene, reading)
            && !matches!(*u, "UNITLESS" | "unitless" | "1")
    });
    format!(
        "{}{}",
        reading.formatted_value,
        unit.map(|u| format!(" {u}")).unwrap_or_default()
    )
}
fn reading_height(scene: &Scene, r: &OperatorReading) -> f64 {
    words(&r.label, 25).len() as f64 * 20.
        + crate::operator_text::wrap(&reading_value(scene, r), 148., 20.).len() as f64 * 26.
        + 24.
}
fn text(out: &mut String, x: f64, y: f64, value: &str, class: &str) {
    out.push_str(&format!(
        "<text x=\"{x}\" y=\"{y}\" class=\"{class}\">{}</text>",
        escape_svg(value)
    ));
}
fn owner<'a>(cards: &'a [Card], source: &str) -> Option<&'a Card> {
    cards.iter().find(|c| c.members.contains(source))
}
fn rect(card: &Card) -> Rect {
    Rect {
        x: card.x,
        y: card.y,
        width: card.width,
        height: card.height,
    }
}
pub(super) fn render(
    scene: &Scene,
    readings: &[OperatorReading],
    options: &OperatorOptions,
    diagnostics: &mut Vec<Diagnostic>,
) -> (String, f64, f64) {
    let physical: Vec<_> = scene
        .groups
        .iter()
        .filter(|g| g.kind == FrameKind::PhysicalAssembly)
        .collect();
    let mut cards = Vec::new();
    let mut covered = BTreeSet::new();
    for group in &physical {
        if physical
            .iter()
            .any(|parent| parent.id != group.id && members(scene, &parent.id).contains(&group.id))
        {
            continue;
        }
        let contents = members(scene, &group.id);
        covered.extend(contents.iter().cloned());
        cards.push(Card {
            id: group.id.clone(),
            label: group.label.clone(),
            kind: group
                .class_iri
                .rsplit('#')
                .next()
                .unwrap_or("Equipment")
                .into(),
            members: contents,
            x: 0.,
            y: 0.,
            width: 360.,
            height: 0.,
        });
    }
    for symbol in &scene.symbols {
        if covered.contains(&symbol.id) {
            continue;
        }
        covered.insert(symbol.id.clone());
        cards.push(Card {
            id: symbol.id.clone(),
            label: symbol.label.clone(),
            kind: symbol.kind.clone(),
            members: BTreeSet::from([symbol.id.clone()]),
            x: 0.,
            y: 0.,
            width: 360.,
            height: 0.,
        });
    }
    for reading in readings {
        if owner(&cards, &reading.symbol_id).is_some() {
            continue;
        }
        if let Some(group) = scene.groups.iter().find(|g| g.id == reading.symbol_id) {
            cards.push(Card {
                id: group.id.clone(),
                label: group.label.clone(),
                kind: group
                    .class_iri
                    .rsplit('#')
                    .next()
                    .unwrap_or("System")
                    .into(),
                members: BTreeSet::from([group.id.clone()]),
                x: 0.,
                y: 0.,
                width: 360.,
                height: 0.,
            });
        } else {
            diagnostics.push(operator_values::diag(
                "OperatorOwnerNotInScene",
                "Reading owner has no matching scene resource".into(),
                &reading.symbol_id,
            ));
        }
    }
    cards.sort_by(|a, b| a.label.cmp(&b.label).then_with(|| a.id.cmp(&b.id)));
    let mut degrees = BTreeMap::<String, usize>::new();
    let mut edges = BTreeSet::new();
    for line in &scene.lines {
        if let (Some(from), Some(to)) = (owner(&cards, &line.from), owner(&cards, &line.to)) {
            if from.id != to.id
                && edges.insert((from.id.clone(), to.id.clone(), line.line_class.clone()))
            {
                *degrees.entry(from.id.clone()).or_default() += 1;
                *degrees.entry(to.id.clone()).or_default() += 1;
            }
        }
    }
    // Keep isolated reading sources out of the physical service lanes.
    cards.sort_by(|a, b| {
        (!degrees.contains_key(&a.id))
            .cmp(&(!degrees.contains_key(&b.id)))
            .then_with(|| a.label.cmp(&b.label))
            .then_with(|| a.id.cmp(&b.id))
    });
    let columns = cards.len().clamp(1, 3);
    let mut column_bottoms = vec![48_f64; columns];
    for card in &mut cards {
        let values = operator_equipment::rows(scene, readings, &card.members);
        card.height = 120.
            + words(&card.label, 27).len().saturating_sub(1) as f64 * 23.
            + values.iter().map(|r| reading_height(scene, r)).sum::<f64>();
        let unbound = scene
            .symbols
            .iter()
            .filter(|symbol| {
                card.members.contains(&symbol.id)
                    && !values.iter().any(|r| r.symbol_id == symbol.id)
            })
            .map(|symbol| 44. + words(&symbol.label, 25).len() as f64 * 20.)
            .sum::<f64>();
        card.height += unbound;
        card.height = card.height.max(160.).max(
            96. + words(&card.label, 27).len() as f64 * 23.
                + degrees.get(&card.id).copied().unwrap_or(0) as f64 * 22.,
        );
        // A tall assembly must not hold every other column's next card below it.
        let column = (0..columns)
            .min_by(|&a, &b| column_bottoms[a].total_cmp(&column_bottoms[b]))
            .unwrap();
        card.x = 32. + column as f64 * 464.;
        card.y = column_bottoms[column];
        column_bottoms[column] += card.height + 96.;
    }
    let width = columns as f64 * 464. + 16.;
    let height = column_bottoms.into_iter().fold(240_f64, f64::max);
    let mut svg=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"operator-display\" viewBox=\"0 0 {width} {height}\" style=\"font-family:var(--ace-font-body,Montserrat,sans-serif)\"><style>.operator-heading{{font-size:16px;font-weight:600;fill:var(--ace-text,#2A2E3C)}}.operator-kind,.operator-label,.operator-quality{{font-size:12px;fill:var(--ace-text-muted,#4D5668)}}.operator-row-quality{{text-anchor:end;font-size:11px}}.operator-value{{font-size:20px;font-weight:600;fill:var(--ace-text,#2A2E3C)}}.quality-missing .operator-value,.quality-invalid .operator-value,.quality-stale .operator-value{{fill:var(--ace-text-subtle,#596174)}}.quality-stale .operator-value{{font-style:italic}}.quality-fault-injected .operator-value{{fill:var(--ace-danger-text,#AA3210)}}.operator-link{{fill:none;stroke:var(--ace-secondary,#1446A0);stroke-width:2}}.operator-link.duct-air{{stroke:var(--ace-graph-teal,#0B766E)}}.operator-link.pipe-hot-water{{stroke:var(--ace-warning-text,#815000);stroke-dasharray:10 3 2 3}}.operator-link.pipe-condenser-water{{stroke:var(--ace-graph-green,#157347);stroke-dasharray:12 4 4 4}}.operator-equipment{{color:var(--ace-secondary,#1446A0)}}.operator-equipment.state-running{{color:var(--ace-success-text,#157347)}}.operator-equipment.state-stopped{{color:var(--ace-text-muted,#4D5668)}}.operator-equipment.state-unknown{{color:var(--ace-text-subtle,#596174)}}.state-running .equipment-mark{{transform-box:fill-box;transform-origin:center;animation:operator-spin 2s linear infinite}}@keyframes operator-spin{{to{{transform:rotate(360deg)}}}}@media(prefers-reduced-motion:reduce){{.state-running .equipment-mark{{animation:none}}}}</style><defs><marker id=\"operator-flow\" viewBox=\"0 0 8 8\" refX=\"7\" refY=\"4\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto\"><path d=\"M0 0L8 4L0 8Z\" fill=\"context-stroke\"/></marker></defs>");
    text(
        &mut svg,
        32.,
        26.,
        "Equipment operating view",
        "operator-heading",
    );
    let mut tracks = Vec::new();
    let mut slots = BTreeMap::<String, usize>::new();
    let mut seen = BTreeSet::new();
    for line in &scene.lines {
        let (Some(from), Some(to)) = (owner(&cards, &line.from), owner(&cards, &line.to)) else {
            continue;
        };
        if from.id == to.id
            || !seen.insert((from.id.clone(), to.id.clone(), line.line_class.clone()))
        {
            continue;
        }
        let from_slot = *slots
            .entry(from.id.clone())
            .and_modify(|n| *n += 1)
            .or_insert(0);
        let to_slot = *slots
            .entry(to.id.clone())
            .and_modify(|n| *n += 1)
            .or_insert(0);
        let port_y = |card: &Card, slot: usize| {
            card.y
                + 72.
                + (words(&card.label, 27).len().saturating_sub(1) as f64 * 23.)
                + slot as f64 * 22.
        };
        let right = to.x >= from.x;
        let normal = if right { 1. } else { -1. };
        let source = from.id.clone() + &line.line_class;
        let request = RouteRequest {
            source: source.clone(),
            start: Terminal {
                point: pid_model::Point {
                    x: from.x + if right { from.width } else { 0. },
                    y: port_y(from, from_slot),
                },
                normal: pid_model::Point { x: normal, y: 0. },
                body: rect(from),
            },
            end: Terminal {
                point: pid_model::Point {
                    x: to.x + if right { 0. } else { to.width },
                    y: port_y(to, to_slot),
                },
                normal: pid_model::Point { x: -normal, y: 0. },
                body: rect(to),
            },
            obstacles: cards
                .iter()
                .filter(|c| c.id != from.id && c.id != to.id)
                .map(rect)
                .collect(),
            waypoints: vec![],
            tracks: tracks.clone(),
            scope: None,
        };
        let path = routing::route(&request);
        if !path.path.is_empty() {
            svg.push_str(&format!("<path class=\"operator-link {}\" d=\"{}\" {} data-source-id=\"{}\"><title>{} → {}</title></path>",escape_svg(&line.line_class),escape_svg(&path.path),if line.directed { "marker-end=\"url(#operator-flow)\"" } else { "" },escape_svg(&line.id),escape_svg(&from.label),escape_svg(&to.label)));
            tracks.push(Track {
                source,
                points: path.points,
            });
        }
    }
    svg.push_str("<g class=\"operator-values\">");
    for card in &cards {
        svg.push_str(&format!("<g class=\"operator-card\" data-owner-id=\"{}\" data-x=\"{}\" data-y=\"{}\" data-width=\"{}\" data-height=\"{}\"><title>{} · {}</title><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"var(--ace-card-bg,#FFFFFF)\" stroke=\"var(--ace-border-strong,#8993A4)\"/>",escape_svg(&card.id),card.x,card.y,card.width,card.height,escape_svg(&card.label),escape_svg(&card.id),card.x,card.y,card.width,card.height));
        let mut yy = card.y + 28.;
        for line in words(&card.label, 27) {
            text(&mut svg, card.x + 16., yy, &line, "operator-heading");
            yy += 23.;
        }
        text(&mut svg, card.x + 16., yy, &card.kind, "operator-kind");
        yy += 28.;
        let values = operator_equipment::rows(scene, readings, &card.members);
        let unbound: Vec<_> = scene
            .symbols
            .iter()
            .filter(|symbol| {
                card.members.contains(&symbol.id)
                    && !values.iter().any(|r| r.symbol_id == symbol.id)
            })
            .collect();
        if values.is_empty() && unbound.is_empty() {
            text(
                &mut svg,
                card.x + 16.,
                yy + 22.,
                "No bound point readings",
                "operator-label",
            );
        }
        for reading in values {
            svg.push_str(&format!("<g class=\"operator-reading quality-{}\" data-property-id=\"{}\" data-symbol-id=\"{}\" data-quality=\"{}\"><title>{}</title>",escape_svg(&reading.quality),escape_svg(&reading.property_id),escape_svg(&reading.symbol_id),escape_svg(&reading.quality),escape_svg(&reading.label)));
            svg.push_str(&operator_equipment::mark(
                scene,
                readings,
                &reading.symbol_id,
                card.x + 18.,
                yy,
            ));
            for line in words(&reading.label, 25) {
                text(&mut svg, card.x + 82., yy, &line, "operator-label");
                yy += 20.;
            }
            let value_y = yy + 6.;
            for line in crate::operator_text::wrap(&reading_value(scene, reading), 148., 20.) {
                text(&mut svg, card.x + 82., yy + 6., &line, "operator-value");
                yy += 26.;
            }
            if reading.quality != "good" {
                text(
                    &mut svg,
                    card.x + 344.,
                    value_y,
                    &reading.quality.replace('-', " "),
                    "operator-quality operator-row-quality",
                );
            }
            yy += 24.;
            svg.push_str("</g>");
        }
        for symbol in unbound {
            svg.push_str(&format!(
                "<g class=\"operator-unbound\" data-symbol-id=\"{}\">",
                escape_svg(&symbol.id)
            ));
            svg.push_str(&operator_equipment::mark(
                scene,
                readings,
                &symbol.id,
                card.x + 18.,
                yy,
            ));
            let mut label_y = yy + 14.;
            for line in words(&symbol.label, 25) {
                text(&mut svg, card.x + 82., label_y, &line, "operator-label");
                label_y += 20.;
            }
            text(
                &mut svg,
                card.x + 82.,
                label_y + 2.,
                if scene
                    .bindings
                    .iter()
                    .any(|b| b.symbol_id == symbol.id && b.static_value.is_none())
                {
                    "Reading shown at its sensor"
                } else if scene.bindings.iter().any(|b| b.symbol_id == symbol.id) {
                    "Design values only"
                } else {
                    "No bound measurement"
                },
                "operator-quality",
            );
            yy = label_y + 30.;
            svg.push_str("</g>");
        }
        svg.push_str("</g>");
    }
    let mut faults = BTreeMap::<&str, BTreeSet<Option<u8>>>::new();
    for alarm in options.alarms.iter().filter(|a| a.fault_state == "fault") {
        faults
            .entry(&alarm.handler_id)
            .or_default()
            .insert(alarm.rule_number);
    }
    for (handler, rules) in faults {
        if let Some(card) = owner(&cards, handler) {
            svg.push_str(&format!("<g class=\"operator-apar-fault\" data-handler-id=\"{}\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"none\" stroke=\"var(--ace-danger-text,#AA3210)\" stroke-width=\"4\"/>",escape_svg(handler),card.x,card.y,card.width,card.height));
            let labels = rules
                .iter()
                .map(|r| r.map(|n| n.to_string()).unwrap_or_else(|| "?".into()))
                .collect::<Vec<_>>()
                .join(", ");
            for rule in rules {
                svg.push_str(&format!(
                    "<g data-rule-number=\"{}\"><title>APAR rule {} fault</title></g>",
                    rule.map(|n| n.to_string()).unwrap_or_default(),
                    rule.map(|n| n.to_string()).unwrap_or_default()
                ));
            }
            text(
                &mut svg,
                card.x + 16.,
                card.y + card.height - 12.,
                &format!("APAR fault · rules {labels}"),
                "operator-quality",
            );
            svg.push_str("</g>");
        } else {
            diagnostics.push(operator_values::diag(
                "AparHandlerNotInScene",
                "APAR handler has no matching scene resource".into(),
                handler,
            ));
        }
    }
    svg.push_str("</g></svg>");
    (svg, width, height)
}
