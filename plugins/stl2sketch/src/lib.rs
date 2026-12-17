//! STL2SKETCH: a sketch from a flat side of an imported STL (mesh) body in SolidCraft.
//!
//! A mesh body has no exact faces, so SolidCraft cannot put a sketch on one of its triangles.
//! The plugin finds the plane of the picked flat side with temporary probe sections, then fits
//! the body's section just below that side with SolidCraft's own `sketch.fit_curves_to_section`
//! and moves the fitted lines and arcs into a sketch lying exactly on the side, its normal
//! pointing out of the material. Every probe is deleted again; one Undo removes the result.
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

/// Default depth (mm) below the picked side at which the body is cut.
pub const DEFAULT_INSET: f64 = 0.02;
/// Largest accepted depth (mm).
pub const MAX_INSET: f64 = 5.0;
/// How far (mm) the section line through the pick may lie from the pick point.
const ON_SURFACE_TOL: f64 = 0.05;
/// |t3 · n| above this means the picked surface is not flat at the pick.
const FLATNESS_TOL: f64 = 2e-3;
/// Normals within this of a world axis are snapped onto it.
const AXIS_SNAP_TOL: f64 = 1e-6;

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

pub fn parse_pick(params: &Value) -> Result<Pick, Error> {
    let items = params
        .get("face")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("face", "Pick one flat side of the STL body."))?;
    let [item] = items.as_slice() else {
        return Err(invalid("face", "Pick exactly one flat side."));
    };
    if item.get("type").and_then(Value::as_str) != Some("face") {
        return Err(invalid("face", "The pick must be a face."));
    }
    let body = item
        .get("body")
        .and_then(Value::as_str)
        .filter(|b| !b.is_empty() && b.len() <= 1024)
        .ok_or_else(|| invalid("face", "The pick names no body."))?
        .to_string();
    let point = item
        .get("point")
        .and_then(vec3)
        .ok_or_else(|| invalid("face", "The pick has no point on the face."))?;
    Ok(Pick {
        body,
        index: item.get("index").and_then(Value::as_u64),
        point,
    })
}

pub fn parse_inset(params: &Value) -> Result<f64, Error> {
    match params.get("inset") {
        None | Some(Value::Null) => Ok(DEFAULT_INSET),
        Some(v) => v
            .as_f64()
            .filter(|x| x.is_finite() && *x > 0.0 && *x <= MAX_INSET)
            .ok_or_else(|| {
                invalid(
                    "inset",
                    format!("Section depth must be above 0 and at most {MAX_INSET} mm."),
                )
            }),
    }
}

/// The name the user typed, if any (trimmed, one line).
pub fn parse_name(params: &Value) -> Result<Option<String>, Error> {
    let given = params
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    if given.chars().count() > 120 || given.contains('\n') {
        return Err(invalid("name", "Use one line of at most 120 characters."));
    }
    Ok((!given.is_empty()).then(|| given.to_string()))
}

/// Feature names must be unique in a design: a typed name that is taken is refused, the default
/// `STL2SKETCH <body>` gets the first free number (` 2`, ` 3`, ...).
pub fn choose_name(given: Option<String>, body: &str, taken: &[String]) -> Result<String, Error> {
    let is_taken = |n: &str| taken.iter().any(|t| t == n);
    if let Some(name) = given {
        if is_taken(&name) {
            return Err(invalid(
                "name",
                format!("A feature is already called `{name}`."),
            ));
        }
        return Ok(name);
    }
    let short: String = body.chars().take(80).collect();
    let base = format!("STL2SKETCH {short}");
    if !is_taken(&base) {
        return Ok(base);
    }
    (2..10_000)
        .map(|i| format!("{base} {i}"))
        .find(|n| !is_taken(n))
        .ok_or_else(|| invalid("name", "No free sketch name; type one."))
}

fn feature_names<R: Runner>(r: &mut R) -> Result<Vec<String>, Error> {
    let doc = r.run(
        "document.inspect",
        json!({"timeline": "summary", "bodies": false, "measure": false}),
    )?;
    Ok(doc
        .get("timeline")
        .and_then(Value::as_array)
        .map(|t| {
            t.iter()
                .filter_map(|f| f.get("name").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default())
}

/// The non-construction curves of a `sketch.inspect` reply. Unknown curve kinds are reported
/// so the caller can refuse rather than guess.
pub fn parse_curves(inspect: &Value) -> Result<Vec<Curve>, Error> {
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
                    format!("The section holds a `{other}` curve, which STL2SKETCH cannot read."),
                ))
            }
        };
        out.push(curve);
    }
    Ok(out)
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

/// One probe: the section of `body` in the plane through `p` with normal `a`, read back and
/// deleted. Returns the plane frame and the section's curves.
fn probe<R: Runner>(r: &mut R, body: &str, p: V3, a: V3) -> Result<(V3, V3, Vec<Curve>), Error> {
    let (u, v) = frame_for(a).ok_or_else(|| invalid("face", "Degenerate probe plane."))?;
    let made = r.run(
        "sketch.create",
        json!({"plane": plane(p, u, v), "project_edges": false}),
    )?;
    let id = sketch_id(&made)?;
    r.run("sketch.fit_curves_to_section", json!({ "body": body }))?;
    let inspect = r.run("sketch.inspect", json!({ "sketch": id }))?;
    r.run("sketch.finish", json!({}))?;
    r.run("timeline.delete", json!({ "feature": id }))?;
    Ok((u, v, parse_curves(&inspect)?))
}

/// The section curve through the probe origin and its tangent, in world coordinates.
fn tangent_at_origin(u: V3, v: V3, curves: &[Curve]) -> Option<(f64, V3)> {
    let best = curves
        .iter()
        .filter_map(|c| c.closest([0.0, 0.0]))
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    let t = best.1;
    Some((best.0, add(scale(u, t[0]), v, t[1])))
}
fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// Plane of the picked flat side: unit normal pointing out of the material, and its offset
/// along that normal (`dot(n, point_on_plane)`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidePlane {
    pub normal: V3,
    pub offset: f64,
}

const NOT_FLAT: &str = "The picked spot is not on a flat side of the mesh (or too close to an \
edge). Pick near the middle of a flat side.";

pub fn find_side_plane<R: Runner>(r: &mut R, body: &str, p: V3) -> Result<SidePlane, Error> {
    let mut tangents = Vec::with_capacity(3);
    let mut first: Option<(V3, V3, Vec<Curve>)> = None;
    for a in probe_normals() {
        let (u, v, curves) = probe(r, body, p, a)?;
        let (dist, t) =
            tangent_at_origin(u, v, &curves).ok_or_else(|| invalid("face", NOT_FLAT))?;
        if dist > ON_SURFACE_TOL {
            return Err(invalid("face", NOT_FLAT));
        }
        tangents.push(t);
        if first.is_none() {
            first = Some((u, v, curves));
        }
    }
    let n = norm(cross(tangents[0], tangents[1])).ok_or_else(|| invalid("face", NOT_FLAT))?;
    if dot(n, tangents[2]).abs() > FLATNESS_TOL {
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

fn face_info<R: Runner>(r: &mut R, pick: &Pick) -> Result<Option<Value>, Error> {
    let faces = r.run("model.faces", json!({ "body": pick.body }))?;
    let list = faces
        .get("faces")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("face", format!("No faces listed for `{}`.", pick.body)))?;
    let index = pick.index.unwrap_or(0);
    Ok(list
        .iter()
        .find(|f| f.get("index").and_then(Value::as_u64) == Some(index))
        .cloned())
}

pub fn execute<R: Runner>(r: &mut R, entry: &str, params: &Value) -> Result<Value, Error> {
    if entry != "sketch-from-face" {
        return Err(invalid("entry", format!("Unknown entry `{entry}`.")));
    }
    let pick = parse_pick(params)?;
    let inset = parse_inset(params)?;
    let given = parse_name(params)?;

    // Validate before changing anything.
    let face = face_info(r, &pick)?;
    let name = choose_name(given, &pick.body, &feature_names(r)?)?;
    let exact = face
        .as_ref()
        .and_then(|f| f.get("exact"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if exact {
        return brep_face(r, &pick, face.as_ref(), &name);
    }

    let side = find_side_plane(r, &pick.body, pick.point)?;
    let n = side.normal;
    let (x, y) = frame_for(n).ok_or_else(|| invalid("face", NOT_FLAT))?;
    // Sketch origin: the foot of the world origin on the plane, so sketch coordinates read like
    // world coordinates on axis-parallel sides.
    let origin = scale(n, side.offset);

    let section = r.run(
        "sketch.create",
        json!({"plane": plane(add(origin, n, -inset), x, y), "project_edges": false}),
    )?;
    let section_id = sketch_id(&section)?;
    let fitted = r.run("sketch.fit_curves_to_section", json!({ "body": pick.body }))?;
    r.run("sketch.finish", json!({}))?;
    let count = fitted
        .get("curves")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    if count == 0 {
        return Err(invalid(
            "inset",
            "The section below the picked side is empty; try a smaller section depth.",
        ));
    }

    let made = r.run(
        "sketch.create",
        json!({"plane": plane(origin, x, y), "project_edges": false, "name": name}),
    )?;
    let sketch = sketch_id(&made)?;
    r.run(
        "sketch.replace",
        json!({"sketch": sketch, "from": section_id}),
    )?;
    r.run("sketch.finish", json!({}))?;
    r.run("timeline.delete", json!({ "feature": section_id }))?;
    let inspect = r.run("sketch.inspect", json!({ "sketch": sketch }))?;
    let profiles = inspect
        .get("profiles")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);

    Ok(json!({
        "sketch": sketch,
        "name": name,
        "body": pick.body,
        "source": "mesh",
        "normal": n,
        "origin": origin,
        "x_dir": x,
        "y_dir": y,
        "section_depth_mm": inset,
        "curves": count,
        "profiles": profiles,
        "notes": [
            "The outline is the body's section just below the picked side, fitted with lines and arcs. It is plain sketch geometry, not linked to the STL.",
            "Everything of the body that lies in that plane appears, not only the picked side."
        ]
    }))
}

/// A flat face of an exact (B-rep) body: SolidCraft can sketch on it directly.
fn brep_face<R: Runner>(
    r: &mut R,
    pick: &Pick,
    face: Option<&Value>,
    name: &str,
) -> Result<Value, Error> {
    let flat = face
        .and_then(|f| f.get("plane_normal"))
        .is_some_and(|n| !n.is_null());
    if !flat {
        return Err(invalid("face", "Pick a flat face."));
    }
    let index = pick
        .index
        .ok_or_else(|| invalid("face", "The pick names no face index."))?;
    let made = r.run(
        "sketch.create",
        json!({"plane": {"face": pick.point, "body": pick.body, "index": index},
               "project_edges": true, "name": name}),
    )?;
    let sketch = sketch_id(&made)?;
    r.run("sketch.finish", json!({}))?;
    Ok(
        json!({"sketch": sketch, "name": name, "body": pick.body, "source": "solid",
              "notes": ["A solid body's flat face: the sketch sits on it with its edges projected."]}),
    )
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
    struct Stl2Sketch;
    impl exports::craft::plugin::entry::Guest for Stl2Sketch {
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
    export!(Stl2Sketch);
}
