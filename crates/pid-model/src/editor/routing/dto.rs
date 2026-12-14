use crate::{Diagnostic, Point};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Axis-aligned rectangle used as a routing obstacle or scope.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Rect {
    /// Left coordinate.
    pub x: f64,
    /// Top coordinate.
    pub y: f64,
    /// Rectangle width.
    pub width: f64,
    /// Rectangle height.
    pub height: f64,
}

/// Endpoint geometry. The normal points outward from the terminal body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Terminal {
    /// Port location.
    pub point: Point,
    /// Outward direction; routing uses its dominant axis.
    pub normal: Point,
    /// Protected body rectangle for this endpoint.
    pub body: Rect,
}

/// Previously routed line used to discourage overlap and identify crossings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Track {
    /// Signal identity; tracks with matching source can join.
    pub source: String,
    /// Orthogonal track points.
    pub points: Vec<Point>,
}

/// Geometry-only route input.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RouteRequest {
    /// Signal identity for fanout joins.
    pub source: String,
    /// Starting terminal.
    pub start: Terminal,
    /// Ending terminal.
    pub end: Terminal,
    /// Authored points that must be visited in order and retained exactly.
    pub waypoints: Vec<Point>,
    /// Protected obstacle bodies.
    pub obstacles: Vec<Rect>,
    /// Existing routed tracks for spacing and crossing classification.
    pub tracks: Vec<Track>,
    /// Optional bounds for the route's internal portion.
    pub scope: Option<Rect>,
}

/// Bridge or same-signal join marker.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RouteMark {
    /// Marker position.
    pub point: Point,
    /// `bridge` for distinct signals or `join` for a same-signal junction.
    pub kind: String,
    /// Whether the crossing track is vertical.
    pub vertical: bool,
}

/// Routed geometry and any focusable failure diagnostics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RouteResult {
    /// Orthogonal route points, including authored waypoints.
    pub points: Vec<Point>,
    /// SVG path with rounded right-angle corners.
    pub path: String,
    /// Signal crossing/join markers.
    pub marks: Vec<RouteMark>,
    /// Failure diagnostics; an impossible route has no collision-unsafe path.
    pub diagnostics: Vec<Diagnostic>,
}
