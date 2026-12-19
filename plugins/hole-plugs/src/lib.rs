//! Hole Plugs: bodies that fit the holes of a part in SolidCraft, with a radial clearance.
//!
//! The user picks the flat side the holes open into. The plugin finds that side's plane (with
//! the same probe sections STL2SKETCH uses, so STL meshes and solid bodies both work), cuts the
//! body just below it with SolidCraft's `sketch.fit_curves_to_section`, and keeps the loops that
//! bound holes. Each hole's depth is read from a section across the hole. The hole outlines go
//! into a sketch on the side, are offset inward by a design parameter (`plug_clearance`), and the
//! offset outlines are extruded into the holes as new bodies. One Undo removes everything.
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod geom;

use geom::{add, cross, dot, frame_for, norm, snap_axis, Curve, V2, V3};
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub field: String,
    pub reason: String,
}
fn invalid(field: &str, reason: impl Into<String>) -> Error {
    Error {
        field: field.into(),
        reason: reason.into(),
    }
}

/// The host's command surface; mocked in tests.
pub trait Runner {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Error>;
}

pub const ENTRY: &str = "plugs-for-holes";
pub const DEFAULT_CLEARANCE: f64 = 0.2;
pub const MAX_CLEARANCE: f64 = 5.0;
/// Depth (mm) below the side of the section that finds the holes.
pub const FIND_INSET: f64 = 0.05;
pub const MAX_INSET: f64 = 5.0;
pub const MAX_LENGTH: f64 = 10_000.0;
/// How far (mm) the section line through the pick may lie from the pick point.
const ON_SURFACE_TOL: f64 = 0.1;
/// |t3 · n| above this means the picked surface is not flat at the pick.
const FLATNESS_TOL: f64 = 0.02;
const AXIS_SNAP_TOL: f64 = 1e-4;
/// Section crossings closer than this (mm) to the picked side count as the side itself.
const SURFACE_TOL: f64 = 0.01;
/// The most cross sections the depth measurement may cost (5 host calls each).
const MAX_DEPTH_PROBES: usize = 30;
/// The most non-circular holes (one offset call each).
const MAX_SHAPED_HOLES: usize = 60;
/// The most holes one run makes plugs for.
const MAX_HOLES: usize = 2000;
/// A pick counts for a hole when it lies inside it or this close (mm) to its outline.
const PICK_TOL: f64 = 0.5;
/// A hole wall in a cross section lies this close (mm) to where the hole outline crosses it.
const WALL_TOL: f64 = 0.5;
/// Hole outlines smaller than this (mm²) are left out.
const MIN_HOLE_AREA: f64 = 1.0;
/// A plug must keep at least this half width (mm) after the clearance.
const MIN_PLUG_HALF: f64 = 0.1;

/// Generic probe plane normals: never parallel to the axis-aligned or 45° faces CAD parts
/// usually have, so each probe plane crosses the picked side in a line through the pick.
fn probe_normals() -> [V3; 3] {
    let n = |v: V3| norm(v).unwrap_or([0.0, 0.0, 1.0]);
    [n([1.0, 2.0, 3.0]), n([3.0, -1.0, 2.0]), n([-2.0, 3.0, 1.0])]
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    pub body: String,
    pub index: Option<u64>,
    pub point: V3,
}

fn vec3(v: &Value) -> Option<V3> {
    let a = v.as_array()?;
    if a.len() != 3 {
        return None;
    }
    let mut out = [0.0; 3];
    for (o, x) in out.iter_mut().zip(a) {
        *o = x.as_f64().filter(|f| f.is_finite() && f.abs() < 1e9)?;
    }
    Some(out)
}
fn vec2(v: Option<&Value>) -> Option<V2> {
    let a = v?.as_array()?;
    if a.len() != 2 {
        return None;
    }
    Some([a[0].as_f64()?, a[1].as_f64()?])
}

fn parse_face_item(field: &str, item: &Value) -> Result<Pick, Error> {
    if item.get("type").and_then(Value::as_str) != Some("face") {
        return Err(invalid(field, "Each pick must be a face."));
    }
    let body = item
        .get("body")
        .and_then(Value::as_str)
        .filter(|b| !b.is_empty() && b.len() <= 1024)
        .ok_or_else(|| invalid(field, "A pick names no body."))?
        .to_string();
    let point = item
        .get("point")
        .and_then(vec3)
        .ok_or_else(|| invalid(field, "A pick has no point on the face."))?;
    Ok(Pick {
        body,
        index: item.get("index").and_then(Value::as_u64),
        point,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Inputs {
    pub side: Pick,
    pub holes: Vec<V3>,
    pub clearance: f64,
    /// None: measure each hole.
    pub depth: Option<f64>,
    pub stick_out: f64,
    pub bottom_gap: f64,
    pub one_body: bool,
    /// None: automatic (middle of the shallowest hole).
    pub inset: Option<f64>,
    pub name: Option<String>,
}

fn number(params: &Value, key: &str, default: f64) -> Result<Option<f64>, Error> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(Some(default)),
        Some(Value::String(s)) if s.trim().is_empty() => Ok(None),
        Some(Value::String(s)) => s
            .trim()
            .trim_end_matches("mm")
            .trim()
            .parse::<f64>()
            .map(Some)
            .map_err(|_| invalid(key, "Enter a number in mm.")),
        Some(v) => v
            .as_f64()
            .map(Some)
            .ok_or_else(|| invalid(key, "Enter a number in mm.")),
    }
}

fn ranged(params: &Value, key: &str, default: f64, lo: f64, hi: f64) -> Result<f64, Error> {
    let v = number(params, key, default)?.unwrap_or(default);
    if v.is_finite() && v >= lo && v <= hi {
        Ok(v)
    } else {
        Err(invalid(key, format!("Use a value from {lo} to {hi} mm.")))
    }
}

pub fn parse_inputs(params: &Value) -> Result<Inputs, Error> {
    let face = params
        .get("face")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("face", "Pick the flat side the holes open into."))?;
    let [item] = face.as_slice() else {
        return Err(invalid("face", "Pick exactly one flat side."));
    };
    let side = parse_face_item("face", item)?;
    let holes = match params.get("holes") {
        None | Some(Value::Null) => Vec::new(),
        Some(v) => {
            let list = v
                .as_array()
                .ok_or_else(|| invalid("holes", "Hole picks must be a list of faces."))?;
            if list.len() > MAX_HOLES {
                return Err(invalid("holes", "Too many hole picks."));
            }
            let mut out = Vec::with_capacity(list.len());
            for item in list {
                let p = parse_face_item("holes", item)?;
                if p.body != side.body {
                    return Err(invalid(
                        "holes",
                        "Pick holes of the same body as the flat side.",
                    ));
                }
                out.push(p.point);
            }
            out
        }
    };
    let clearance = ranged(params, "clearance", DEFAULT_CLEARANCE, 0.0, MAX_CLEARANCE)?;
    let depth = match number(params, "depth", 0.0)? {
        None => None,
        Some(0.0) => None,
        Some(d) if d.is_finite() && d > 0.0 && d <= MAX_LENGTH => Some(d),
        Some(_) => {
            return Err(invalid(
                "depth",
                format!("Use 0 (measure each hole) or a depth up to {MAX_LENGTH} mm."),
            ))
        }
    };
    let stick_out = ranged(params, "stick_out", 0.0, 0.0, MAX_LENGTH)?;
    let bottom_gap = ranged(params, "bottom_gap", 0.0, 0.0, MAX_LENGTH)?;
    let inset = match number(params, "inset", 0.0)? {
        None | Some(0.0) => None,
        Some(v) if v.is_finite() && v > 0.0 && v <= MAX_INSET => Some(v),
        Some(_) => {
            return Err(invalid(
                "inset",
                format!("Section depth must be 0 (automatic) or up to {MAX_INSET} mm."),
            ))
        }
    };
    let one_body = params
        .get("one_body")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let given = params
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    if given.chars().count() > 120 || given.contains('\n') {
        return Err(invalid("name", "Use one line of at most 120 characters."));
    }
    Ok(Inputs {
        side,
        holes,
        clearance,
        depth,
        stick_out,
        bottom_gap,
        one_body,
        inset,
        name: (!given.is_empty()).then(|| given.to_string()),
    })
}

/// A body name SolidCraft has not used: `Plug`, then `Plug (2)`, `Plug (3)`, ...
pub fn free_body_name(taken: &[String]) -> String {
    let is_taken = |n: &str| taken.iter().any(|t| t == n);
    if !is_taken("Plug") {
        return "Plug".into();
    }
    (2..100_000)
        .map(|i| format!("Plug ({i})"))
        .find(|n| !is_taken(n))
        .unwrap_or_else(|| "Plug".into())
}

/// `base`, or `base 2`, `base 3`, ... whichever is free.
pub fn free_name(base: &str, taken: &[String], sep: &str) -> Result<String, Error> {
    let is_taken = |n: &str| taken.iter().any(|t| t == n);
    if !is_taken(base) {
        return Ok(base.to_string());
    }
    (2..10_000)
        .map(|i| format!("{base}{sep}{i}"))
        .find(|n| !is_taken(n))
        .ok_or_else(|| invalid("name", "No free name; type one."))
}

struct DocNames {
    features: Vec<String>,
    params: Vec<String>,
    bodies: Vec<String>,
}

fn doc_names<R: Runner>(r: &mut R) -> Result<DocNames, Error> {
    let doc = r.run(
        "document.inspect",
        json!({"timeline": "summary", "bodies": true, "measure": false}),
    )?;
    let names = |key: &str| -> Vec<String> {
        doc.get(key)
            .and_then(Value::as_array)
            .map(|t| {
                t.iter()
                    .filter_map(|f| f.get("name").and_then(Value::as_str).map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    Ok(DocNames {
        features: names("timeline"),
        params: names("params"),
        bodies: names("bodies"),
    })
}

/// A sketch curve with its id.
#[derive(Debug, Clone, PartialEq)]
pub struct IdCurve {
    pub id: String,
    pub curve: Curve,
    /// Ids of the start and end points (empty for circles).
    pub ends: Vec<String>,
}

/// The non-construction curves of a `sketch.inspect` reply.
pub fn parse_curves(inspect: &Value) -> Result<Vec<IdCurve>, Error> {
    let list = inspect
        .get("curves")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("face", "The section sketch lists no curves."))?;
    let mut out = Vec::with_capacity(list.len());
    for c in list {
        if c.get("construction").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let kind = c.get("type").and_then(Value::as_str).unwrap_or("");
        let bad = || invalid("face", format!("Unreadable `{kind}` curve in the section."));
        let curve = match kind {
            "line" => Curve::Line {
                a: vec2(c.get("start_at")).ok_or_else(bad)?,
                b: vec2(c.get("end_at")).ok_or_else(bad)?,
            },
            "circle" => Curve::Circle {
                c: vec2(c.get("center_at")).ok_or_else(bad)?,
                r: c.get("radius").and_then(Value::as_f64).ok_or_else(bad)?,
            },
            "arc" => Curve::Arc {
                c: vec2(c.get("center_at")).ok_or_else(bad)?,
                r: c.get("radius").and_then(Value::as_f64).ok_or_else(bad)?,
                start: vec2(c.get("start_at")).ok_or_else(bad)?,
                end: vec2(c.get("end_at")).ok_or_else(bad)?,
            },
            other => {
                return Err(invalid(
                    "face",
                    format!("The section holds a `{other}` curve, which Hole Plugs cannot read."),
                ))
            }
        };
        let id = c
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(bad)?
            .to_string();
        let ends = ["start", "end"]
            .iter()
            .filter_map(|k| c.get(*k).and_then(Value::as_str).map(str::to_string))
            .collect();
        out.push(IdCurve { id, curve, ends });
    }
    Ok(out)
}

fn plain(curves: &[IdCurve]) -> Vec<Curve> {
    curves.iter().map(|c| c.curve.clone()).collect()
}

fn sketch_id(reply: &Value) -> Result<u64, Error> {
    reply
        .get("sketch")
        .and_then(Value::as_u64)
        .ok_or_else(|| invalid("face", "SolidCraft returned no sketch id."))
}

fn plane(origin: V3, x: V3, y: V3) -> Value {
    json!({"origin": origin, "x_dir": x, "y_dir": y})
}

fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// One section of `body` in the plane through `origin` spanned by `x` and `y`, read back and
/// deleted.
fn section<R: Runner>(
    r: &mut R,
    body: &str,
    origin: V3,
    x: V3,
    y: V3,
) -> Result<Vec<IdCurve>, Error> {
    let made = r.run(
        "sketch.create",
        json!({"plane": plane(origin, x, y), "project_edges": false}),
    )?;
    let id = sketch_id(&made)?;
    r.run("sketch.fit_curves_to_section", json!({ "body": body }))?;
    let inspect = r.run("sketch.inspect", json!({ "sketch": id }))?;
    r.run("sketch.finish", json!({}))?;
    r.run("timeline.delete", json!({ "feature": id }))?;
    parse_curves(&inspect)
}

/// The section curve through the probe origin and its tangent, in world coordinates.
/// Also the length of that curve, which says how far the flat stretch through the pick reaches.
fn tangent_at_origin(u: V3, v: V3, curves: &[Curve]) -> Option<(f64, V3, f64)> {
    let best = curves
        .iter()
        .filter_map(|c| c.closest([0.0, 0.0]).map(|(d, t)| (d, t, c.length())))
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    let t = best.1;
    Some((best.0, add(scale(u, t[0]), v, t[1]), best.2))
}

/// Plane of the picked flat side: unit normal pointing out of the material, and its offset
/// along that normal (`dot(n, point_on_plane)`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidePlane {
    pub normal: V3,
    pub offset: f64,
}

const NOT_FLAT: &str = "The picked spot is not on a flat side (or too close to an edge or a \
hole). Pick the flat side between the holes, away from their edges.";

pub fn find_side_plane<R: Runner>(r: &mut R, body: &str, p: V3) -> Result<SidePlane, Error> {
    let mut tangents = Vec::with_capacity(3);
    let mut first: Option<(V3, V3, Vec<Curve>)> = None;
    for a in probe_normals() {
        let (u, v) = frame_for(a).ok_or_else(|| invalid("face", "Degenerate probe plane."))?;
        let curves = plain(&section(r, body, p, u, v)?);
        let (dist, t, len) =
            tangent_at_origin(u, v, &curves).ok_or_else(|| invalid("face", NOT_FLAT))?;
        if dist > ON_SURFACE_TOL {
            return Err(invalid("face", NOT_FLAT));
        }
        tangents.push((len, t));
        if first.is_none() {
            first = Some((u, v, curves));
        }
    }
    // Between dense holes the flat stretches are short and a short fitted line can tilt a
    // little: take the normal from the two longest stretches, the shortest only checks it.
    tangents.sort_by(|a, b| b.0.total_cmp(&a.0));
    let n = norm(cross(tangents[0].1, tangents[1].1)).ok_or_else(|| invalid("face", NOT_FLAT))?;
    if dot(n, tangents[2].1).abs() > FLATNESS_TOL {
        return Err(invalid("face", NOT_FLAT));
    }
    let n = snap_axis(n, AXIS_SNAP_TOL);
    let (u, v, curves) = first.ok_or_else(|| invalid("face", NOT_FLAT))?;
    let n = orient_outward(n, u, v, &curves)?;
    Ok(SidePlane {
        normal: n,
        offset: dot(n, p),
    })
}

/// The plane of a flat face of a solid (B-rep) body, straight from `model.faces`: its outward
/// normal and a point exactly on it. A click on a solid's face can land a little off the exact
/// surface, so the probe sections are only used for mesh bodies. `None` for mesh faces.
fn exact_plane<R: Runner>(r: &mut R, pick: &Pick) -> Result<Option<SidePlane>, Error> {
    let Some(index) = pick.index else {
        return Ok(None);
    };
    let faces = r.run("model.faces", json!({ "body": pick.body }))?;
    let Some(face) = faces.get("faces").and_then(Value::as_array).and_then(|l| {
        l.iter()
            .find(|f| f.get("index").and_then(Value::as_u64) == Some(index))
    }) else {
        return Ok(None);
    };
    if face.get("exact").and_then(Value::as_bool) != Some(true) {
        return Ok(None);
    }
    let normal = face
        .get("plane_normal")
        .and_then(vec3)
        .and_then(norm)
        .ok_or_else(|| invalid("face", "Pick a flat face: this face is curved."))?;
    let on = face.get("point").and_then(vec3).unwrap_or(pick.point);
    let n = snap_axis(normal, AXIS_SNAP_TOL);
    Ok(Some(SidePlane {
        normal: n,
        offset: dot(n, on),
    }))
}

/// Flip `n` so it points out of the material: in the first probe's section, a step along the
/// normal's in-plane direction from the pick must leave the material and the opposite step
/// must enter it.
pub fn orient_outward(n: V3, u: V3, v: V3, curves: &[Curve]) -> Result<V3, Error> {
    let m = [dot(n, u), dot(n, v)];
    let l = (m[0] * m[0] + m[1] * m[1]).sqrt();
    if l < 1e-6 {
        return Err(invalid("face", NOT_FLAT));
    }
    let m = [m[0] / l, m[1] / l];
    for step in [0.05, 0.01, 0.2] {
        let ahead = geom::inside(curves, [m[0] * step, m[1] * step]);
        let behind = geom::inside(curves, [-m[0] * step, -m[1] * step]);
        match (ahead, behind) {
            (false, true) => return Ok(n),
            (true, false) => return Ok(scale(n, -1.0)),
            _ => continue,
        }
    }
    Err(invalid(
        "face",
        "Could not tell which side of the picked face is material (very thin wall or an open \
         mesh?). Pick a flat side of a closed body.",
    ))
}

/// A closed loop of the section.
#[derive(Debug, Clone, PartialEq)]
pub struct Loop {
    pub ids: Vec<String>,
    pub polygon: Vec<V2>,
    /// Center and radius when the loop is one circle.
    pub circle: Option<(V2, f64)>,
    /// True when the loop's curves share their end points (a circle, or every end point id used
    /// exactly twice). Only connected loops offset as one closed outline.
    pub connected: bool,
}

impl Loop {
    fn bbox(&self) -> (V2, V2) {
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for p in &self.polygon {
            for i in 0..2 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        (lo, hi)
    }
    fn center(&self) -> V2 {
        if let Some((c, _)) = self.circle {
            return c;
        }
        let (lo, hi) = self.bbox();
        [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0]
    }
    /// Half of the loop's smaller extent.
    /// Enclosed area (mm²).
    pub fn area(&self) -> f64 {
        (self
            .polygon
            .windows(2)
            .map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1])
            .sum::<f64>()
            / 2.0)
            .abs()
    }
    /// Whether every part of the outline is wider than `2 * half`: no point of it comes closer
    /// than that to a stretch of the outline more than a little way along from it. An inward
    /// offset by `half` cannot pass a narrower neck.
    pub fn wider_than(&self, half: f64) -> bool {
        if self.polygon.len() < 4 {
            return false;
        }
        // Points no further apart than `half`, so long straight sides are checked along their
        // length, not only at their ends (bounded for huge outlines).
        let perimeter: f64 = self
            .polygon
            .windows(2)
            .map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt())
            .sum();
        let step = half.max(perimeter / 3000.0).max(1e-3);
        let mut dense: Vec<V2> = Vec::new();
        for w in self.polygon.windows(2) {
            let l = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
            let k = ((l / step).ceil() as usize).max(1);
            for t in 0..k {
                let f = t as f64 / k as f64;
                dense.push([
                    w[0][0] + f * (w[1][0] - w[0][0]),
                    w[0][1] + f * (w[1][1] - w[0][1]),
                ]);
            }
        }
        if let Some(&last) = self.polygon.last() {
            dense.push(last);
        }
        let pts = &dense;
        // Arc length at every vertex.
        let mut along = Vec::with_capacity(pts.len());
        let mut acc = 0.0;
        along.push(0.0);
        for w in pts.windows(2) {
            acc += ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
            along.push(acc);
        }
        let total = acc;
        let skip = (4.0 * half).max(1e-3);
        let gap = |a: f64, b: f64| {
            let d = (a - b).abs();
            d.min(total - d)
        };
        // The last point repeats the first.
        for (i, p) in pts.iter().enumerate().take(pts.len() - 1) {
            for (j, w) in pts.windows(2).enumerate() {
                let d_along = gap(along[j], along[i]).min(gap(along[j + 1], along[i]));
                if d_along <= skip {
                    continue;
                }
                if segment_distance(w[0], w[1], *p) < 2.0 * half {
                    return false;
                }
            }
        }
        true
    }

    /// Rough inner radius, 2·area/perimeter: exact for a circle, near zero for a sliver.
    pub fn inner_radius(&self) -> f64 {
        let perimeter: f64 = self
            .polygon
            .windows(2)
            .map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt())
            .sum();
        if perimeter <= 0.0 {
            0.0
        } else {
            2.0 * self.area() / perimeter
        }
    }
    fn half_size(&self) -> f64 {
        let (lo, hi) = self.bbox();
        ((hi[0] - lo[0]).min(hi[1] - lo[1]) / 2.0).max(0.0)
    }
    pub fn contains(&self, p: V2) -> bool {
        point_in_polygon(&self.polygon, p)
    }
    fn distance(&self, p: V2) -> f64 {
        self.polygon
            .windows(2)
            .map(|w| segment_distance(w[0], w[1], p))
            .fold(f64::INFINITY, f64::min)
    }
    /// A point well inside the loop: its center when that is inside, otherwise the middle of the
    /// widest stretch of a horizontal line through its center.
    pub fn interior_point(&self) -> Option<V2> {
        let c = self.center();
        if self.contains(c) {
            return Some(c);
        }
        let xs = crossings_along(&self.polygon, 1, c[1]);
        xs.chunks(2)
            .filter(|w| w.len() == 2)
            .max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])))
            .map(|w| [(w[0] + w[1]) / 2.0, c[1]])
    }
}

fn segment_distance(a: V2, b: V2, p: V2) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = d[0] * d[0] + d[1] * d[1];
    let t = if l2 <= 1e-24 {
        0.0
    } else {
        (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0)
    };
    let q = [a[0] + t * d[0], a[1] + t * d[1]];
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt()
}

pub fn point_in_polygon(poly: &[V2], p: V2) -> bool {
    let mut inside = false;
    for w in poly.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
            if x > p[0] {
                inside = !inside;
            }
        }
    }
    inside
}

/// Where the line `coord[axis] == at` crosses the polyline, as sorted values of the other
/// coordinate.
fn crossings_along(poly: &[V2], axis: usize, at: f64) -> Vec<f64> {
    let other = 1 - axis;
    let mut out: Vec<f64> = poly
        .windows(2)
        .filter_map(|w| {
            let (a, b) = (w[0], w[1]);
            if (a[axis] > at) != (b[axis] > at) {
                Some(a[other] + (at - a[axis]) * (b[other] - a[other]) / (b[axis] - a[axis]))
            } else {
                None
            }
        })
        .collect();
    out.sort_by(f64::total_cmp);
    out
}

/// The loops of a section sketch from its `sketch.inspect` reply: every profile's outer loop and
/// every hole of a profile, once each.
pub fn loops_from_inspect(inspect: &Value, curves: &[IdCurve]) -> Result<Vec<Loop>, Error> {
    let profiles = inspect
        .get("profiles")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("face", "The section has no closed outlines."))?;
    // Loops in the profile's own curve order (the order `sketch.offset` chains them in), each once.
    let mut keys: Vec<Vec<String>> = Vec::new();
    let mut seen: Vec<Vec<String>> = Vec::new();
    let ids_of = |v: &Value| -> Vec<String> {
        v.as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|s| s.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    for p in profiles {
        let mut add_key = |ids: Vec<String>| {
            let mut sorted = ids.clone();
            sorted.sort();
            if !ids.is_empty() && !seen.contains(&sorted) {
                seen.push(sorted);
                keys.push(ids);
            }
        };
        if let Some(c) = p.get("curves") {
            add_key(ids_of(c));
        }
        if let Some(hs) = p.get("holes").and_then(Value::as_array) {
            for h in hs {
                add_key(ids_of(h));
            }
        }
    }
    let mut out = Vec::with_capacity(keys.len());
    for ids in keys {
        let members: Vec<&IdCurve> = ids
            .iter()
            .filter_map(|id| curves.iter().find(|c| &c.id == id))
            .collect();
        if members.len() != ids.len() {
            return Err(invalid("face", "A section outline names an unknown curve."));
        }
        let circle = match members.as_slice() {
            [one] => match one.curve {
                Curve::Circle { c, r } => Some((c, r)),
                _ => None,
            },
            _ => None,
        };
        let polygon = chain_polygon(&members.iter().map(|m| m.curve.clone()).collect::<Vec<_>>());
        let connected = circle.is_some() || ends_connected(&members);
        out.push(Loop {
            ids,
            polygon,
            circle,
            connected,
        });
    }
    Ok(out)
}

/// True when every end point id of the curves appears exactly twice (the curves meet end to end).
pub fn ends_connected(members: &[&IdCurve]) -> bool {
    let mut ids: Vec<&String> = Vec::new();
    for m in members {
        if m.ends.len() != 2 {
            return false;
        }
        ids.extend(m.ends.iter());
    }
    ids.sort();
    ids.chunks(2).all(|c| c.len() == 2 && c[0] == c[1])
        && ids.windows(3).all(|w| !(w[0] == w[1] && w[1] == w[2]))
}

/// The curves of one loop as a closed polygon, chained end to end (curves may come in any order
/// and direction).
pub fn chain_polygon(curves: &[Curve]) -> Vec<V2> {
    let mut pieces: Vec<Vec<V2>> = curves.iter().map(Curve::polyline).collect();
    let Some(first) = pieces.first().cloned() else {
        return Vec::new();
    };
    pieces.remove(0);
    let mut poly = first;
    let close = |a: V2, b: V2| (a[0] - b[0]).abs() + (a[1] - b[1]).abs();
    while !pieces.is_empty() {
        let Some(&end) = poly.last() else { break };
        let (best, rev) = pieces
            .iter()
            .enumerate()
            .flat_map(|(i, p)| {
                let s = p.first().map_or(f64::INFINITY, |&q| close(q, end));
                let e = p.last().map_or(f64::INFINITY, |&q| close(q, end));
                [(i, false, s), (i, true, e)]
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(i, rev, _)| (i, rev))
            .unwrap_or((0, false));
        let mut piece = pieces.remove(best);
        if rev {
            piece.reverse();
        }
        poly.extend(piece.into_iter().skip(1));
    }
    if let (Some(&a), Some(&b)) = (poly.first(), poly.last()) {
        if close(a, b) > 1e-9 {
            poly.push(a);
        }
    }
    poly
}

/// The loops that bound holes. `pick` is a point of the picked side (material) in sketch
/// coordinates. Inside a loop the even-odd parity of the loops around flips; a loop is a hole
/// when the parity just inside it differs from the parity at the pick. This also works when the
/// part's outer outline does not close in the section (a frame open to one side, a fit gap):
/// then the pick is inside no loop and every outermost loop is a hole.
pub fn hole_loops(loops: &[Loop], pick: V2) -> Vec<Loop> {
    let pick_parity = loops.iter().filter(|o| o.contains(pick)).count() % 2;
    loops
        .iter()
        .enumerate()
        .filter(|(i, l)| {
            let Some(&p) = l.polygon.first() else {
                return false;
            };
            let around = loops
                .iter()
                .enumerate()
                .filter(|(j, o)| j != i && o.contains(p))
                .count();
            (around + 1) % 2 != pick_parity
        })
        .map(|(_, l)| l.clone())
        .collect()
}

/// The holes the picks point at (sketch coordinates). Each pick must hit one hole.
pub fn select_holes(holes: &[Loop], picks: &[V2]) -> Result<Vec<usize>, Error> {
    let mut chosen: Vec<usize> = Vec::new();
    for p in picks {
        let hit = holes
            .iter()
            .enumerate()
            .filter(|(_, h)| h.contains(*p) || h.distance(*p) <= PICK_TOL)
            .min_by(|a, b| a.1.distance(*p).total_cmp(&b.1.distance(*p)))
            .map(|(i, _)| i)
            .ok_or_else(|| {
                invalid(
                    "holes",
                    format!(
                        "A hole pick at ({:.2}, {:.2}) on the side hits no hole that opens into the picked side.",
                        p[0], p[1]
                    ),
                )
            })?;
        if !chosen.contains(&hit) {
            chosen.push(hit);
        }
    }
    chosen.sort_unstable();
    Ok(chosen)
}

/// Lines across the side for depth measurement: holes grouped into rows along sketch x (or
/// columns along y, whichever needs fewer sections). Returns (axis, coordinate, members): the
/// line is `coord[axis] == coordinate`.
pub fn depth_lines(holes: &[Loop], which: &[usize]) -> Vec<(usize, f64, Vec<usize>)> {
    let group = |axis: usize| -> Vec<(usize, f64, Vec<usize>)> {
        let mut order: Vec<usize> = which.to_vec();
        order.sort_by(|&a, &b| holes[a].center()[axis].total_cmp(&holes[b].center()[axis]));
        let mut rows: Vec<(usize, f64, Vec<usize>)> = Vec::new();
        for i in order {
            let c = holes[i].center()[axis];
            let tol = 0.3 * holes[i].half_size();
            match rows.last_mut() {
                Some(row) if (c - row.1).abs() <= tol => row.2.push(i),
                _ => rows.push((axis, c, vec![i])),
            }
        }
        rows
    };
    let along_x = group(1);
    let along_y = group(0);
    if along_y.len() < along_x.len() {
        along_y
    } else {
        along_x
    }
}

/// Crossings of the vertical line `u == at` with the section curves, as v values.
fn vertical_crossings(curves: &[Curve], at: f64) -> Vec<f64> {
    let mut out = Vec::new();
    for c in curves {
        out.extend(crossings_along(&c.polyline(), 0, at));
    }
    out.sort_by(f64::total_cmp);
    out
}

/// The first section crossing below the side along `u == at` (positive mm below the side).
fn first_below(curves: &[Curve], at: f64) -> Option<f64> {
    vertical_crossings(curves, at)
        .into_iter()
        .filter(|v| *v < -SURFACE_TOL)
        .map(|v| -v)
        .min_by(f64::total_cmp)
}

/// Depth of a hole from a cross section (u along the line, v along the side normal, 0 on the
/// side). `span` is where the hole's outline crosses the line, in u. Blind holes: the shallowest
/// floor of three lines down the hole (a drill point does not count as depth). Through holes:
/// the wall thickness beside the hole.
pub fn depth_from_section(curves: &[Curve], span: (f64, f64)) -> Option<f64> {
    let (a, b) = span;
    let w = b - a;
    if w <= 0.0 {
        return None;
    }
    let floors: Vec<f64> = [0.5, 0.2, 0.8]
        .iter()
        .filter_map(|t| first_below(curves, a + w * t))
        .collect();
    if let Some(f) = floors.iter().copied().min_by(f64::total_cmp) {
        return Some(f);
    }
    // Through hole: material beside the hole runs from the side down to its far face. Read the
    // first stretch of material along a line just beside the hole (a rounded edge makes the line
    // enter the material a little below the side).
    for d in [0.1, 0.05, 0.3] {
        let runs: Vec<f64> = [a - d, b + d]
            .iter()
            .filter_map(|&u| first_material_bottom(curves, u))
            .collect();
        if let Some(t) = runs.into_iter().min_by(f64::total_cmp) {
            return Some(t);
        }
    }
    // The section does not close around the wall (SolidCraft can leave a long wall's far end
    // open): take how far both walls of the hole reach down.
    let reach = |at: f64| -> Option<f64> {
        curves
            .iter()
            .flat_map(Curve::polyline)
            .filter(|p| (p[0] - at).abs() < WALL_TOL && p[1] < -SURFACE_TOL)
            .map(|p| -p[1])
            .max_by(f64::total_cmp)
    };
    match (reach(a), reach(b)) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    }
}

/// Along `u == at`, coming down from above the side (air), the depth where the first stretch of
/// material ends.
fn first_material_bottom(curves: &[Curve], at: f64) -> Option<f64> {
    let mut xs = vertical_crossings(curves, at);
    xs.reverse(); // from the top down
    let mut inside = false;
    for v in xs {
        if inside && v < -SURFACE_TOL {
            return Some(-v);
        }
        inside = !inside;
    }
    None
}

/// Where the hole outline crosses the line `coord[axis] == at`: the stretch around its center.
fn hole_span(hole: &Loop, axis: usize, at: f64) -> Option<(f64, f64)> {
    let xs = crossings_along(&hole.polygon, axis, at);
    let c = hole.center()[1 - axis];
    let pairs: Vec<(f64, f64)> = xs
        .chunks(2)
        .filter(|w| w.len() == 2)
        .map(|w| (w[0], w[1]))
        .collect();
    pairs
        .iter()
        .copied()
        .find(|(a, b)| *a <= c && c <= *b)
        .or_else(|| {
            pairs
                .iter()
                .copied()
                .max_by(|p, q| (p.1 - p.0).total_cmp(&(q.1 - q.0)))
        })
}

fn round_mm(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

fn mm(v: f64) -> String {
    let s = format!("{:.4}", round_mm(v));
    let s = s.trim_end_matches('0').trim_end_matches('.');
    format!("{s} mm")
}

pub fn execute<R: Runner>(r: &mut R, entry: &str, params: &Value) -> Result<Value, Error> {
    if entry != ENTRY {
        return Err(invalid("entry", format!("Unknown entry `{entry}`.")));
    }
    let inp = parse_inputs(params)?;
    let body = inp.side.body.clone();

    // Validate names before changing anything.
    let names = doc_names(r)?;
    let feature = match &inp.name {
        Some(n) if names.features.iter().any(|t| t == n) => {
            return Err(invalid(
                "name",
                format!("A feature is already called `{n}`."),
            ))
        }
        Some(n) => n.clone(),
        None => free_name("Hole plugs", &names.features, " ")?,
    };

    let side = match exact_plane(r, &inp.side)? {
        Some(plane) => plane,
        None => find_side_plane(r, &body, inp.side.point)?,
    };
    let n = side.normal;
    let (x, y) = frame_for(n).ok_or_else(|| invalid("face", NOT_FLAT))?;
    let origin = scale(n, side.offset);
    let to_sketch = |p: V3| -> V2 {
        let d = add(p, origin, -1.0);
        [dot(d, x), dot(d, y)]
    };

    // The section just below the side: its hole outlines.
    let made = r.run(
        "sketch.create",
        json!({"plane": plane(add(origin, n, -inp.inset.unwrap_or(FIND_INSET)), x, y), "project_edges": false}),
    )?;
    let mut section_id = sketch_id(&made)?;
    r.run("sketch.fit_curves_to_section", json!({ "body": body }))?;
    let inspect = r.run("sketch.inspect", json!({ "sketch": section_id }))?;
    r.run("sketch.finish", json!({}))?;
    let mut curves = parse_curves(&inspect)?;
    if curves.is_empty() {
        return Err(invalid(
            "inset",
            "The section below the picked side is empty; try a smaller section depth.",
        ));
    }
    let loops = loops_from_inspect(&inspect, &curves)?;
    let all_holes = hole_loops(&loops, to_sketch(inp.side.point));
    let found = all_holes.len();
    // Slivers and tiny outlines (a fit artifact at a chamfer, a vent slot narrower than twice the
    // clearance) cannot take a plug: leave them out instead of failing the offset.
    let mut holes: Vec<Loop> = all_holes
        .into_iter()
        .filter(|h| {
            h.area() >= MIN_HOLE_AREA
                && h.inner_radius() > inp.clearance + MIN_PLUG_HALF
                && (h.circle.is_some() || h.wider_than(inp.clearance + MIN_PLUG_HALF / 2.0))
        })
        .collect();
    let too_small = found - holes.len();
    if holes.is_empty() && found > 0 {
        return Err(invalid(
            "clearance",
            format!(
                "The {found} hole outline(s) in the picked side are too small or too narrow for a plug \
                 with this clearance."
            ),
        ));
    }
    if holes.is_empty() {
        return Err(invalid(
            "face",
            "No holes open into the picked side (no closed hole outline in its section). Pick the \
             side the holes start from.",
        ));
    }
    let which: Vec<usize> = if inp.holes.is_empty() {
        (0..holes.len()).collect()
    } else {
        let picks: Vec<V2> = inp.holes.iter().map(|p| to_sketch(*p)).collect();
        select_holes(&holes, &picks)?
    };
    if which.len() > MAX_HOLES {
        return Err(invalid("holes", "Too many holes for one run; pick fewer."));
    }

    // Depth of each chosen hole.
    let mut depths: Vec<f64> = vec![0.0; holes.len()];
    if let Some(d) = inp.depth {
        for &i in &which {
            depths[i] = d;
        }
    } else {
        let lines = depth_lines(&holes, &which);
        if lines.len() > MAX_DEPTH_PROBES {
            return Err(invalid(
                "depth",
                format!(
                    "The holes lie on {} different rows; measuring them all would take too long. \
                     Enter the hole depth, or pick fewer holes.",
                    lines.len()
                ),
            ));
        }
        for (axis, at, members) in lines {
            // The cross section along the line, u along the line, v along the side normal.
            let (dir, start) = if axis == 1 {
                (x, add(origin, y, at))
            } else {
                (y, add(origin, x, at))
            };
            let cut = plain(&section(r, &body, start, dir, n)?);
            for i in members {
                let span = hole_span(&holes[i], axis, at).ok_or_else(|| {
                    invalid("depth", "Could not measure a hole; enter the hole depth.")
                })?;
                let d = depth_from_section(&cut, span).ok_or_else(|| {
                    invalid(
                        "depth",
                        "Could not find the bottom of a hole; enter the hole depth.",
                    )
                })?;
                depths[i] = d;
            }
        }
    }

    // Plug lengths, grouped so holes of one depth share one extrude.
    let mut groups: Vec<(f64, Vec<usize>)> = Vec::new();
    for &i in &which {
        let len = round_mm(depths[i] - inp.bottom_gap);
        if len < 0.01 {
            return Err(invalid(
                "bottom_gap",
                format!(
                    "A hole is only {} deep; the bottom gap leaves no plug.",
                    mm(depths[i])
                ),
            ));
        }
        match groups.iter_mut().find(|g| (g.0 - len).abs() < 1e-9) {
            Some(g) => g.1.push(i),
            None => groups.push((len, vec![i])),
        }
    }

    // The plug outlines: by default from a section through the middle of the shallowest hole, so
    // a chamfer, countersink or rounded edge at the mouths does not make the plugs too big.
    let candidates: Vec<f64> = match inp.inset {
        Some(_) => Vec::new(),
        None => {
            let shallowest = which
                .iter()
                .map(|&i| depths[i])
                .min_by(f64::total_cmp)
                .unwrap_or(0.0);
            // Middle first; SolidCraft's section fit can miss outlines deep in some bodies, so
            // step back toward the mouth until every hole shows.
            let mut c = vec![shallowest / 2.0, shallowest / 4.0];
            c.extend([2.0, 1.0, 0.6, 0.45, 0.3, 0.2, 0.1]);
            c.retain(|d| *d > FIND_INSET * 1.5 && *d < shallowest);
            c.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
            c
        }
    };
    let mut profile_depth = inp.inset.unwrap_or(FIND_INSET);
    for at in candidates {
        let made = r.run(
            "sketch.create",
            json!({"plane": plane(add(origin, n, -at), x, y), "project_edges": false}),
        )?;
        let mid_id = sketch_id(&made)?;
        r.run("sketch.fit_curves_to_section", json!({ "body": body }))?;
        let inspect = r.run("sketch.inspect", json!({ "sketch": mid_id }))?;
        r.run("sketch.finish", json!({}))?;
        let mid_curves = parse_curves(&inspect)?;
        let mid_loops = loops_from_inspect(&inspect, &mid_curves)?;
        let mid_holes = hole_loops(&mid_loops, to_sketch(inp.side.point));
        let fits = |h: &Loop| {
            h.inner_radius() > inp.clearance + MIN_PLUG_HALF
                && (h.circle.is_some() || h.connected)
                && (h.circle.is_some() || h.wider_than(inp.clearance + MIN_PLUG_HALF / 2.0))
        };
        let matched: Option<Vec<Loop>> = which
            .iter()
            .map(|&i| {
                let p = holes[i].interior_point()?;
                mid_holes
                    .iter()
                    .filter(|h| h.contains(p) && fits(h))
                    .min_by(|a, b| a.area().total_cmp(&b.area()))
                    .cloned()
            })
            .collect();
        match matched {
            Some(found) => {
                for (&i, h) in which.iter().zip(found) {
                    holes[i] = h;
                }
                r.run("timeline.delete", json!({ "feature": section_id }))?;
                section_id = mid_id;
                curves = mid_curves;
                profile_depth = at;
                break;
            }
            None => {
                r.run("timeline.delete", json!({ "feature": mid_id }))?;
            }
        }
    }
    let shaped = which.iter().filter(|&&i| holes[i].circle.is_none()).count();
    if inp.clearance > 0.0 && shaped > MAX_SHAPED_HOLES {
        return Err(invalid(
            "holes",
            format!(
                "{shaped} of the holes are not round; one run handles up to {MAX_SHAPED_HOLES}. \
                 Pick fewer holes."
            ),
        ));
    }
    // Two holes can share one outline deeper down; give each outline one plug.
    let mut seen: Vec<Vec<String>> = Vec::new();
    let which: Vec<usize> = which
        .into_iter()
        .filter(|&i| {
            let mut key = holes[i].ids.clone();
            key.sort();
            let fresh = !seen.contains(&key);
            if fresh {
                seen.push(key);
            }
            fresh
        })
        .collect();
    groups.retain_mut(|g| {
        g.1.retain(|i| which.contains(i));
        !g.1.is_empty()
    });

    // The plug sketch on the side, with the hole outlines from the section.
    let sketch_name = free_name(&format!("{feature} sketch"), &names.features, " ")?;
    let made = r.run(
        "sketch.create",
        json!({"plane": plane(origin, x, y), "project_edges": false, "name": sketch_name}),
    )?;
    let sketch = sketch_id(&made)?;
    let replaced = r.run(
        "sketch.replace",
        json!({"sketch": sketch, "from": section_id}),
    )?;
    let map = |id: &str| -> String {
        replaced
            .get("ids")
            .and_then(|m| m.get(id))
            .and_then(Value::as_str)
            .unwrap_or(id)
            .to_string()
    };
    let keep: Vec<String> = which
        .iter()
        .flat_map(|&i| holes[i].ids.iter().cloned())
        .collect();
    let drop: Vec<String> = curves
        .iter()
        .filter(|c| !keep.contains(&c.id))
        .map(|c| map(&c.id))
        .collect();
    if !drop.is_empty() {
        r.run("sketch.delete", json!({"sketch": sketch, "entities": drop}))?;
    }

    // Offset each outline inward by the clearance parameter.
    let mut param: Option<String> = None;
    let mut plug_curves: Vec<Vec<String>> = vec![Vec::new(); holes.len()];
    if inp.clearance > 0.0 {
        let pname = free_name("plug_clearance", &names.params, "_")?;
        r.run(
            "parameters.add",
            json!({"name": pname, "expression": mm(inp.clearance),
                   "comment": format!("Radial clearance of `{feature}`")}),
        )?;
        let circles: Vec<usize> = which
            .iter()
            .copied()
            .filter(|&i| holes[i].circle.is_some())
            .collect();
        if !circles.is_empty() {
            let ids: Vec<String> = circles.iter().map(|&i| map(&holes[i].ids[0])).collect();
            r.run(
                "sketch.offset",
                json!({"sketch": sketch, "curves": ids, "distance": pname}),
            )
            .map_err(|e| {
                invalid(
                    "clearance",
                    format!("Offsetting the round holes: {}", e.reason),
                )
            })?;
        }
        for &i in which.iter().filter(|&&i| holes[i].circle.is_none()) {
            let side_pt = holes[i]
                .interior_point()
                .ok_or_else(|| invalid("holes", "A hole outline has no inside."))?;
            let made = r
                .run(
                    "sketch.offset",
                    json!({"sketch": sketch, "curves": holes[i].ids.iter().map(|id| map(id)).collect::<Vec<_>>(), "distance": pname,
                       "side": side_pt, "chain": true}),
                )
                .map_err(|e| {
                    let c = holes[i].center();
                    invalid(
                        "clearance",
                        format!(
                            "Offsetting the hole outline around ({:.2}, {:.2}) on the side: {}",
                            c[0], c[1], e.reason
                        ),
                    )
                })?;
            let ids: Vec<String> = made
                .get("curves")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|s| s.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            if ids.is_empty() {
                return Err(invalid("clearance", "SolidCraft made no offset outline."));
            }
            plug_curves[i] = ids;
        }
        // Find each circle's offset by its center and check it went inward; find each other
        // outline's offset as the smallest closed region inside it, so the extrude never names
        // curves that do not bound a profile.
        let shaped_holes: Vec<usize> = which
            .iter()
            .copied()
            .filter(|&i| holes[i].circle.is_none())
            .collect();
        if !circles.is_empty() || !shaped_holes.is_empty() {
            let after_inspect = r.run("sketch.inspect", json!({ "sketch": sketch }))?;
            let after = parse_curves(&after_inspect)?;
            let regions: Vec<(Vec<String>, Loop)> = after_inspect
                .get("profiles")
                .and_then(Value::as_array)
                .map(|ps| {
                    ps.iter()
                        .filter(|p| {
                            p.get("holes")
                                .and_then(Value::as_array)
                                .is_none_or(|h| h.is_empty())
                        })
                        .filter_map(|p| {
                            let ids: Vec<String> = p
                                .get("curves")?
                                .as_array()?
                                .iter()
                                .filter_map(|v| v.as_str().map(str::to_string))
                                .collect();
                            let members: Vec<Curve> = ids
                                .iter()
                                .filter_map(|id| after.iter().find(|c| &c.id == id))
                                .map(|c| c.curve.clone())
                                .collect();
                            (members.len() == ids.len() && !ids.is_empty()).then(|| {
                                let polygon = chain_polygon(&members);
                                (
                                    ids.clone(),
                                    Loop {
                                        ids,
                                        polygon,
                                        circle: None,
                                        connected: true,
                                    },
                                )
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            for &i in &shaped_holes {
                let inside = holes[i].interior_point();
                let limit = holes[i].area() * 0.9999;
                let found = regions
                    .iter()
                    .filter(|(_, l)| inside.is_some_and(|p| l.contains(p)) && l.area() < limit)
                    .min_by(|a, b| a.1.area().total_cmp(&b.1.area()));
                match found {
                    Some((ids, _)) => plug_curves[i] = ids.clone(),
                    None => {
                        let c = holes[i].center();
                        return Err(invalid(
                            "clearance",
                            format!(
                                "SolidCraft could not offset the hole outline around ({:.2}, \
                                 {:.2}) into a closed shape. Try a smaller clearance, or pick \
                                 the other holes only.",
                                c[0], c[1]
                            ),
                        ));
                    }
                }
            }
            for &i in &circles {
                let Some((c0, r0)) = holes[i].circle else {
                    continue;
                };
                let found = after.iter().find(|k| match k.curve {
                    Curve::Circle { c, r } => {
                        (c[0] - c0[0]).abs() < 1e-6
                            && (c[1] - c0[1]).abs() < 1e-6
                            && (r - (r0 - inp.clearance)).abs() < 1e-4
                    }
                    _ => false,
                });
                match found {
                    Some(k) => plug_curves[i] = vec![k.id.clone()],
                    None => {
                        return Err(invalid(
                            "clearance",
                            format!(
                                "The clearance does not fit a hole of {} diameter.",
                                mm(2.0 * r0)
                            ),
                        ))
                    }
                }
            }
        }
        param = Some(pname);
    } else {
        for &i in &which {
            plug_curves[i] = holes[i].ids.iter().map(|id| map(id)).collect();
        }
    }
    r.run("sketch.finish", json!({}))?;
    r.run("timeline.delete", json!({ "feature": section_id }))?;

    // One extrude per plug length, into the material, as new bodies.
    let mut taken = names.features.clone();
    taken.push(sketch_name.clone());
    let mut features = Vec::new();
    let mut bodies: Vec<Value> = Vec::new();
    let mut body_names = names.bodies.clone();
    for (k, (len, members)) in groups.iter().enumerate() {
        let fname = if k == 0 {
            feature.clone()
        } else {
            free_name(&feature, &taken, " ")?
        };
        taken.push(fname.clone());
        let profiles: Vec<Value> = members
            .iter()
            .map(|&i| json!({"curves": plug_curves[i]}))
            .collect();
        let mut args = json!({
            "sketch": sketch,
            "profiles": profiles,
            "direction": "negative",
            "distance": mm(*len),
            "operation": "new",
            "touching": if inp.one_body { "one_body" } else { "separate" },
            "body_name": free_body_name(&body_names),
            "name": fname,
        });
        if inp.stick_out > 0.0 {
            args["distance2"] = json!(mm(inp.stick_out));
        }
        let made = r.run("solid.extrude", args)?;
        if let Some(b) = made.get("created_bodies").and_then(Value::as_array) {
            bodies.extend(b.iter().cloned());
            body_names.extend(b.iter().filter_map(|v| v.as_str().map(str::to_string)));
        }
        features.push(json!({"name": fname, "length_mm": len, "plugs": members.len()}));
    }

    Ok(json!({
        "body": body,
        "sketch": sketch_name,
        "features": features,
        "plugs": which.len(),
        "holes_found": found,
        "holes_too_small": too_small,
        "created_bodies": bodies,
        "clearance_mm": inp.clearance,
        "clearance_parameter": param,
        "depths_mm": which.iter().map(|&i| round_mm(depths[i])).collect::<Vec<_>>(),
        "stick_out_mm": inp.stick_out,
        "outline_depth_mm": round_mm(profile_depth),
        "normal": n,
        "notes": [
            "Each plug is the hole's outline at outline_depth_mm below the picked side, moved inward by the clearance. Change the clearance parameter to resize every plug.",
            "Plugs are plain new bodies; they do not follow the original if it is replaced."
        ]
    }))
}

#[cfg(target_arch = "wasm32")]
mod guest {
    wit_bindgen::generate!({path:"wit",world:"command-plugin"});
    use super::*;
    use craft::plugin::{
        commands,
        types::{FieldFailure, PluginError},
    };
    struct Host;
    impl Runner for Host {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Error> {
            let reply = commands::run(command, &args.to_string())
                .map_err(|e| invalid(command, format!("{e:?}")))?;
            serde_json::from_str(&reply)
                .map_err(|e| invalid(command, format!("Invalid host JSON: {e}")))
        }
    }
    struct HolePlugs;
    impl exports::craft::plugin::entry::Guest for HolePlugs {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            let v = serde_json::from_str(&params).map_err(|e| {
                PluginError::InvalidInput(FieldFailure {
                    field: "params".into(),
                    reason: e.to_string(),
                })
            })?;
            super::execute(&mut Host, &entry, &v)
                .map(|v| v.to_string())
                .map_err(|e| {
                    PluginError::InvalidInput(FieldFailure {
                        field: e.field,
                        reason: e.reason,
                    })
                })
        }
    }
    export!(HolePlugs);
}
