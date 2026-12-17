//! Independent metric thread command plugin for SolidCraft 0.67.0 and later.
//! Geometry and persistent length expressions stay ordinary native timeline features.
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod coarse;
pub mod dialog;
pub mod inputs;
mod mouth;

use coarse::{suggest_nominal_blank, user_calibrated_pla_horizontal, MetricSize};
use inputs::{is_auto, literal, resolve, Resolved};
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
pub trait Runner {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Error>;
    /// The user's remembered settings (`user-storage@0.1`), if any.
    fn recall(&mut self) -> Option<Value> {
        None
    }
    /// Remember settings for the next dialog. Best effort: a refused write keeps the old ones.
    fn remember(&mut self, _settings: &Value) {}
}

/// Version reported in replies; matches plugin.json and Cargo.toml.
pub const VERSION: &str = "0.4.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Internal,
    External,
}
impl Side {
    fn parse(entry: &str) -> Result<Self, Error> {
        match entry {
            "internal" => Ok(Self::Internal),
            "external" => Ok(Self::External),
            _ => Err(invalid("entry", "Choose internal or external.")),
        }
    }
    fn label(self) -> &'static str {
        if self == Self::Internal {
            "internal"
        } else {
            "external"
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Start {
    Top,
    Bottom,
    Picked,
}
impl Start {
    fn parse(value: &str) -> Result<Self, Error> {
        match value {
            "Top" => Ok(Self::Top),
            "Bottom" => Ok(Self::Bottom),
            "Picked end" => Ok(Self::Picked),
            _ => Err(invalid("start", "Choose Top, Bottom or Picked end.")),
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Top => "Top",
            Self::Bottom => "Bottom",
            Self::Picked => "Picked end",
        }
    }
    fn choose(self, axis: [f64; 3], at: f64, lo: f64, hi: f64) -> (bool, &'static str) {
        let reference = if axis[2].abs() > 1e-6 {
            2
        } else if axis[1].abs() > 1e-6 {
            1
        } else {
            0
        };
        let positive_axis_end = axis[reference] > 0.0;
        let high = match self {
            Self::Top => positive_axis_end,
            Self::Bottom => !positive_axis_end,
            Self::Picked => (hi - at).abs() < (at - lo).abs(),
        };
        (
            high,
            match reference {
                2 => "Z",
                1 => "Y",
                _ => "X",
            },
        )
    }
}

#[derive(Clone, Debug)]
struct Face {
    body: String,
    index: u64,
    point: [f64; 3],
    radial: [f64; 3],
    radius: f64,
}
fn vector(v: &Value, field: &str) -> Result<[f64; 3], Error> {
    let a = v
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or_else(|| invalid(field, "Expected a finite 3D vector from SolidCraft."))?;
    let mut out = [0.0; 3];
    for (i, x) in a.iter().enumerate() {
        out[i] = x
            .as_f64()
            .filter(|n| n.is_finite())
            .ok_or_else(|| invalid(field, "SolidCraft returned non-finite geometry."))?;
    }
    Ok(out)
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}
fn normalize(a: [f64; 3]) -> Result<[f64; 3], Error> {
    let l = dot(a, a).sqrt();
    if !l.is_finite() || l < 1e-12 {
        return Err(invalid(
            "selection",
            "Invalid cylinder axis or picked point.",
        ));
    }
    Ok(a.map(|x| x / l))
}
/// A metric thread designation the 0.67 thread catalogue reads: sizes rounded to 1 nm and
/// written without float noise (`M60x3`, `M60.7x3`, never `M60.00000000000001x3`).
pub fn designation(diameter: f64, pitch: f64) -> String {
    fn num(x: f64) -> String {
        let s = format!("{x:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
    format!("M{}x{}", num(diameter), num(pitch))
}
fn mm(n: f64) -> Value {
    json!(format!("{n} mm"))
}
fn positive(r: &Resolved, field: &str, zero: bool) -> Result<(), Error> {
    if !r.value_mm.is_finite()
        || if zero {
            r.value_mm < 0.0
        } else {
            r.value_mm <= 0.0
        }
    {
        Err(invalid(
            field,
            if zero {
                "Must be a finite length of at least zero."
            } else {
                "Must be a finite positive length."
            },
        ))
    } else {
        Ok(())
    }
}

fn selected(host: &mut impl Runner) -> Result<Vec<Face>, Error> {
    let selection = host.run("selection.get", json!({"detail":true}))?;
    let items=selection["items"].as_array().filter(|v|!v.is_empty()&&v.len()<=32).ok_or_else(||invalid("selection","Select 1 to 32 cylindrical faces. All targets are processed together as one Undo step."))?;
    let mut result: Vec<Face> = Vec::new();
    for item in items {
        if item["kind"] != "face" || item["surface"]["type"] != "cylinder" {
            return Err(invalid(
                "selection",
                "Every selected item must be a cylindrical face.",
            ));
        }
        if item["occurrence_path"]
            .as_array()
            .is_some_and(|p| !p.is_empty())
        {
            return Err(invalid(
                "selection",
                "Edit source parts rather than placed assembly occurrences.",
            ));
        }
        let body = item["body"]
            .as_str()
            .ok_or_else(|| invalid("selection", "A selected face has no owning body."))?
            .to_owned();
        let index = item["index"]
            .as_u64()
            .ok_or_else(|| invalid("selection", "A selected face has no exact face index."))?;
        if result.iter().any(|f| f.body == body && f.index == index) {
            continue;
        }
        let r = item["surface"]["radius"]
            .as_f64()
            .filter(|r| r.is_finite() && *r > 0.0)
            .ok_or_else(|| invalid("selection", "Cylinder radius must be finite and positive."))?;
        let p = vector(&item["point"], "selection.point")?;
        let origin = vector(&item["surface"]["origin"], "selection.origin")?;
        let axis = normalize(vector(&item["surface"]["axis"], "selection.axis")?)?;
        let relative = std::array::from_fn(|i| p[i] - origin[i]);
        let t = dot(relative, axis);
        let radial = normalize(std::array::from_fn(|i| relative[i] - t * axis[i]))?;
        let point = std::array::from_fn(|i| origin[i] + t * axis[i] + r * radial[i]);
        result.push(Face {
            body,
            index,
            point,
            radial,
            radius: r,
        });
    }
    Ok(result)
}

#[derive(Clone)]
struct Raw {
    diameter: Value,
    pitch: Value,
    length: Value,
    clearance: Value,
    lead_in: bool,
    lead_depth: Value,
    start: Start,
}
impl Raw {
    fn parse(side: Side, v: &Value) -> Result<Self, Error> {
        let o = v
            .as_object()
            .ok_or_else(|| invalid("params", "Expected an object."))?;
        for key in o.keys() {
            if ![
                "diameter",
                "pitch",
                "length",
                "clearance",
                "lead_in",
                "lead_depth",
                "start",
            ]
            .contains(&key.as_str())
            {
                return Err(invalid(key, "Unknown parameter."));
            }
        }
        let get = |key: &str, default: &str| o.get(key).cloned().unwrap_or_else(|| json!(default));
        let lead_in = match o.get("lead_in") {
            None => false,
            Some(Value::Bool(v)) => *v,
            _ => return Err(invalid("lead_in", "Use the lead-in checkbox.")),
        };
        Ok(Self {
            diameter: get("diameter", "60"),
            pitch: get("pitch", "3"),
            length: get("length", "20"),
            clearance: get(
                "clearance",
                if side == Side::Internal { "0.35" } else { "0" },
            ),
            lead_in,
            lead_depth: get("lead_depth", "auto"),
            start: Start::parse(
                o.get("start")
                    .and_then(Value::as_str)
                    .unwrap_or("Picked end"),
            )?,
        })
    }
}
#[derive(Clone)]
struct Plan {
    face: Face,
    diameter: Resolved,
    pitch: Resolved,
    length: Option<Resolved>,
    clearance: Resolved,
    lead: Option<Resolved>,
    notes: Vec<String>,
    start: Start,
}
fn plan(host: &mut impl Runner, face: Face, raw: &Raw, side: Side) -> Result<Plan, Error> {
    let mut notes = Vec::new();
    let mut diameter = if is_auto(&raw.diameter) {
        notes.push("Diameter uses the selected nominal blank, not a tap-drill or existing-thread recognition.".into());
        literal(2.0 * face.radius, "diameter")?
    } else {
        resolve(host, &raw.diameter, "diameter")?
    };
    positive(&diameter, "diameter", false)?;
    let pitch = if is_auto(&raw.pitch) {
        let size = suggest_nominal_blank(diameter.value_mm, None)
            .map_err(|_| invalid("pitch", "Diameter must be a finite positive length."))?;
        if is_auto(&raw.diameter) {
            diameter = literal(size.diameter, "diameter")?;
        }
        notes.push("Pitch auto proposes a coarse pitch (ISO 261 for catalogue sizes, the next smaller size's pitch otherwise); a smooth cylinder cannot reveal fine-thread pitch.".into());
        literal(size.pitch, "pitch")?
    } else {
        resolve(host, &raw.pitch, "pitch")?
    };
    positive(&pitch, "pitch", false)?;
    let length = if is_auto(&raw.length) {
        None
    } else {
        let l = resolve(host, &raw.length, "length")?;
        positive(&l, "length", false)?;
        Some(l)
    };
    let clearance = if is_auto(&raw.clearance) {
        let c = if side == Side::Internal {
            let calibration = user_calibrated_pla_horizontal(MetricSize {
                diameter: diameter.value_mm,
                pitch: pitch.value_mm,
            });
            notes.push(if calibration.verified_on_this_size{"Clearance uses your successful M60x3 PLA/horizontal calibration, 0.35 mm radial.".into()}else{"Clearance uses 0.35 mm radial as a transferred PLA/horizontal starting preset. Only M60x3 has been print-tested; size alone cannot predict a printer's clearance.".into()});
            if calibration.capped_for_profile_depth {
                notes.push("For this small pitch, automatic clearance is capped at half the native radial profile depth so thread engagement remains. This is a geometric cap, not a proven print-fit calculation.".into());
            }
            calibration.radial_clearance_mm
        } else {
            0.0
        };
        literal(c, "clearance")?
    } else {
        resolve(host, &raw.clearance, "clearance")?
    };
    positive(&clearance, "clearance", true)?;
    let effective = diameter.value_mm
        + if side == Side::Internal {
            2.0 * clearance.value_mm
        } else {
            -2.0 * clearance.value_mm
        };
    let minor = effective - 5.0 * 3.0_f64.sqrt() / 8.0 * pitch.value_mm;
    let working_depth = 5.0 * 3.0_f64.sqrt() / 16.0 * pitch.value_mm;
    if clearance.value_mm >= working_depth {
        return Err(invalid("clearance",format!("Radial clearance must be smaller than the native thread depth {working_depth} mm; otherwise the mating profiles have no radial engagement. Use a smaller value or auto.")));
    }
    if !effective.is_finite() || minor <= 0.002 {
        return Err(invalid(
            "diameter",
            "The effective metric profile must have a positive minor diameter.",
        ));
    }
    if side == Side::External
        && (2.0 * face.radius - diameter.value_mm).abs() > 1e-6 * diameter.value_mm.max(1.0)
    {
        return Err(invalid(
            "selection",
            format!(
                "Prepare each external cylinder to nominal {} mm diameter; {} has {} mm.",
                diameter.value_mm,
                face.body,
                2.0 * face.radius
            ),
        ));
    }
    let lead = if raw.lead_in {
        let d = if is_auto(&raw.lead_depth) {
            literal(17.0 * 3.0_f64.sqrt() / 48.0 * pitch.value_mm, "lead_depth")?
        } else {
            resolve(host, &raw.lead_depth, "lead_depth")?
        };
        positive(&d, "lead_depth", false)?;
        if d.value_mm >= effective / 2.0 {
            return Err(invalid(
                "lead_depth",
                "Lead-in depth must be smaller than the effective thread radius.",
            ));
        }
        Some(d)
    } else {
        None
    };
    if !diameter.references.is_empty()
        || !pitch.references.is_empty()
        || !clearance.references.is_empty()
    {
        notes.push("Diameter, pitch and clearance expressions are evaluated for this run. Their designation is fixed; rerun the plugin after changing these parameters.".into());
    }
    Ok(Plan {
        face,
        diameter,
        pitch,
        length,
        clearance,
        lead,
        notes,
        start: raw.start,
    })
}

#[allow(clippy::too_many_arguments)]
fn probe(
    host: &mut impl Runner,
    face: &Face,
    designation: &str,
    pitch: f64,
    side: Side,
    length: Option<&Resolved>,
    from: Option<[f64; 3]>,
    name: &str,
) -> Result<(u64, Value, Value), Error> {
    let mut params = json!({"face":face.point,"designation":designation,"modeled":false,"continuous_flanks":true,"starts":1,"hand":"right","name":name});
    if let Some(length) = length {
        params["length"] = length.native.clone();
    }
    if let Some(from) = from {
        params["from"] = json!(from);
    }
    let r = host.run("solid.thread", params.clone())?;
    let t = &r["thread"];
    if t["body"].as_str() != Some(face.body.as_str()) {
        return Err(invalid("selection","The native spatial pick resolved to another body. Separate coincident bodies; no changes were committed."));
    }
    if t["internal"].as_bool() != Some(side == Side::Internal) {
        return Err(invalid(
            "selection",
            format!(
                "This face is not {}. Choose the other entry; no changes were committed.",
                side.label()
            ),
        ));
    }
    if t["pitch"]
        .as_f64()
        .is_none_or(|p| (p - pitch).abs() > 1e-9 * pitch.max(1.0))
    {
        return Err(invalid(
            "pitch",
            "SolidCraft did not confirm the requested pitch.",
        ));
    }
    let id = r["feature"]
        .as_u64()
        .ok_or_else(|| invalid("thread", "SolidCraft did not return a native feature id."))?;
    Ok((id, t.clone(), params))
}

/// All selected faces form one host transaction. An error rolls back every target.
pub fn execute(host: &mut impl Runner, entry: &str, value: &Value) -> Result<Value, Error> {
    if entry == "thread" {
        return unified(host, value);
    }
    if entry == "suggest" {
        return suggestions(host, value);
    }
    let side = Side::parse(entry)?;
    let raw = Raw::parse(side, value)?;
    let faces = selected(host)?;
    let mut plans = Vec::new();
    for face in faces {
        plans.push(plan(host, face, &raw, side)?);
    }
    let mut outputs = Vec::new();
    for p in plans {
        outputs.push(make_thread(host, p, side)?);
    }
    host.run("select.clear", json!({}))?;
    Ok(
        json!({"version":VERSION,"count":outputs.len(),"threads":outputs,"parameter_links":{"diameter_pitch_clearance":"snapshot at Run; rerun after changes","length":"native expression link","lead_depth":"native expression link"}}),
    )
}
// Side detection uses a temporary cosmetic feature only. Its provisional metric
// size matches the actual cylinder and is discarded; it never cuts geometry.
fn detect_side(host: &mut impl Runner, face: &Face) -> Result<Side, Error> {
    let d = face.radius * 2.0;
    let pitch = d / 20.0;
    let reply=host.run("solid.thread",json!({"face":face.point,"designation":designation(d, pitch),"modeled":false,"starts":1,"hand":"right","name":"Printable side detection"}))?;
    if reply["thread"]["body"].as_str() != Some(face.body.as_str()) {
        return Err(invalid(
            "selection",
            "The spatial pick resolved to another body. Separate coincident bodies.",
        ));
    }
    let side = match reply["thread"]["internal"].as_bool() {
        Some(true) => Side::Internal,
        Some(false) => Side::External,
        None => {
            return Err(invalid(
                "selection",
                "SolidCraft did not identify the cylinder as internal or external.",
            ))
        }
    };
    let feature = reply["feature"]
        .as_u64()
        .ok_or_else(|| invalid("selection", "Missing side-detection feature id."))?;
    host.run("timeline.delete", json!({"feature":feature}))?;
    Ok(side)
}
fn unified(host: &mut impl Runner, value: &Value) -> Result<Value, Error> {
    let mut fields = value
        .as_object()
        .cloned()
        .ok_or_else(|| invalid("params", "Expected a parameter object."))?;
    for key in fields.keys() {
        if ![
            "faces",
            "sizing",
            "start",
            "external_start",
            "diameter",
            "pitch",
            "length",
            "clearance",
            "external_clearance",
            "lead_in",
            "lead_depth",
        ]
        .contains(&key.as_str())
        {
            return Err(invalid(key, "Unknown parameter."));
        }
    }
    let picks = fields.remove("faces");
    let sizing = fields.remove("sizing").unwrap_or_else(|| json!("Manual"));
    let auto = match sizing.as_str() {
        Some("Manual") => false,
        Some("Auto") => true,
        _ => return Err(invalid("sizing", "Choose Manual or Auto.")),
    };
    let outside_start = fields
        .remove("external_start")
        .unwrap_or_else(|| json!("Same as Start"));
    let outside_start = match outside_start.as_str() {
        Some("Same as Start") => None,
        Some(s) => Some(Start::parse(s)?),
        _ => {
            return Err(invalid(
                "external_start",
                "Choose Same as Start, Top, Bottom or Picked end.",
            ))
        }
    };
    let external_clearance = fields
        .remove("external_clearance")
        .unwrap_or_else(|| json!("0"));
    fields.entry("start").or_insert_with(|| json!("Top"));
    if auto {
        for key in ["diameter", "pitch", "clearance"] {
            fields.insert(key.into(), json!("auto"));
        }
    }
    let raw = Raw::parse(Side::Internal, &Value::Object(fields))?;
    if let Some(picks) = &picks {
        select_picks(host, picks)?;
    }
    let faces = selected(host)?;
    let mut detected = Vec::new();
    for face in faces {
        let side = detect_side(host, &face)?;
        detected.push((face, side));
    }
    let mixed = detected.iter().any(|(_, s)| *s == Side::Internal)
        && detected.iter().any(|(_, s)| *s == Side::External);
    let common_diameter = if mixed && is_auto(&raw.diameter) {
        let ds: Vec<f64> = detected
            .iter()
            .filter(|(_, s)| *s == Side::External)
            .map(|(f, _)| 2.0 * f.radius)
            .collect();
        let first = ds
            .first()
            .copied()
            .ok_or_else(|| invalid("diameter", "Mixed matching has no external reference."))?;
        if ds.iter().any(|d| (d - first).abs() > 1e-6 * first.max(1.0)) {
            return Err(invalid("diameter","Mixed Auto matching needs external cylinders of one nominal diameter. Select a matching group or enter a common nominal diameter."));
        }
        Some(first)
    } else {
        None
    };
    let mut plans = Vec::new();
    for (face, side) in detected {
        let mut input = raw.clone();
        if let Some(d) = common_diameter {
            input.diameter = mm(d);
        }
        if side == Side::External {
            input.clearance = if auto {
                json!("auto")
            } else {
                external_clearance.clone()
            };
            if let Some(start) = outside_start {
                input.start = start;
            }
        }
        let mut target = plan(host, face, &input, side)?;
        if mixed {
            target.notes.push("Mixed selection shares nominal diameter and pitch; internal and external clearance are applied separately.".into());
        }
        plans.push((target, side));
    }
    if mixed {
        let (first, _) = plans
            .first()
            .ok_or_else(|| invalid("selection", "No targets."))?;
        let d = first.diameter.value_mm;
        let pitch = first.pitch.value_mm;
        if plans.iter().any(|(p, _)| {
            (p.diameter.value_mm - d).abs() > 1e-6 * d.max(1.0)
                || (p.pitch.value_mm - pitch).abs() > 1e-9 * pitch.max(1.0)
        }) {
            return Err(invalid(
                "diameter",
                "A mixed matching group must share nominal diameter and pitch.",
            ));
        }
        let ci = plans
            .iter()
            .filter(|(_, s)| *s == Side::Internal)
            .map(|(p, _)| p.clearance.value_mm)
            .fold(0.0, f64::max);
        let ce = plans
            .iter()
            .filter(|(_, s)| *s == Side::External)
            .map(|(p, _)| p.clearance.value_mm)
            .fold(0.0, f64::max);
        if ci + ce >= 5.0 * 3.0_f64.sqrt() / 16.0 * pitch {
            return Err(invalid(
                "clearance",
                "Combined internal and external clearance would eliminate radial engagement.",
            ));
        }
    }
    let sizes: Vec<MetricSize> = plans
        .iter()
        .map(|(p, _)| MetricSize {
            diameter: p.diameter.value_mm,
            pitch: p.pitch.value_mm,
        })
        .collect();
    let mut outputs = Vec::new();
    for (target, side) in plans {
        outputs.push(make_thread(host, target, side)?);
    }
    host.run("select.clear", json!({}))?;
    let previous = host.recall();
    if let Some(settings) = dialog::settings_to_remember(value, &sizes, previous.as_ref()) {
        host.remember(&settings);
    }
    Ok(
        json!({"version":VERSION,"count":outputs.len(),"mixed_matching":mixed,"sizing":if auto{"Auto at Run"}else{"Manual / per-field auto"},"threads":outputs,"parameter_links":{"diameter_pitch_clearance":"snapshot at Run","length":"native expression link","lead_depth":"native expression link"}}),
    )
}

/// Faces picked in the dialog's selection field become the selection the run works on.
fn select_picks(host: &mut impl Runner, picks: &Value) -> Result<(), Error> {
    let items = picks
        .as_array()
        .filter(|a| !a.is_empty() && a.len() <= 32)
        .ok_or_else(|| invalid("faces", "Pick 1 to 32 cylindrical faces."))?;
    if items
        .iter()
        .any(|i| i["type"] != "face" || !i["body"].is_string())
    {
        return Err(invalid("faces", "Every pick must be a cylindrical face."));
    }
    host.run("select.set", json!({ "items": items }))?;
    Ok(())
}

fn make_thread(host: &mut impl Runner, mut p: Plan, side: Side) -> Result<Value, Error> {
    let original_point = p.face.point;
    let nominal = designation(p.diameter.value_mm, p.pitch.value_mm);
    // Probe the whole original cylinder before changing it, to get exact ends and side.
    let (temporary, whole, _) = probe(
        host,
        &p.face,
        &nominal,
        p.pitch.value_mm,
        side,
        None,
        Some(original_point),
        "Printable thread probe",
    )?;
    let axis = normalize(vector(&whole["axis"], "thread.axis")?)?;
    let origin = vector(&whole["axis_point"], "thread.axis_point")?;
    let start = whole["start"]
        .as_f64()
        .filter(|x| x.is_finite())
        .ok_or_else(|| invalid("thread", "Missing exact cylinder start."))?;
    let end = whole["end"]
        .as_f64()
        .filter(|x| x.is_finite() && *x > start)
        .ok_or_else(|| invalid("thread", "Missing exact cylinder end."))?;
    let axial = dot(std::array::from_fn(|i| original_point[i] - origin[i]), axis);
    if p.start == Start::Picked
        && p.lead.is_some()
        && ((axial - start).abs() - (end - axial).abs()).abs() < 1e-7 * (end - start).max(1.0)
    {
        return Err(invalid(
            "selection",
            "For a lead-in, pick close to the intended mouth or free shaft end.",
        ));
    }
    let (high, reference) = p.start.choose(axis, axial, start, end);
    let at = if high { end } else { start };
    let from = std::array::from_fn(|i| origin[i] + axis[i] * at);
    host.run("timeline.delete", json!({"feature":temporary}))?;
    if side == Side::Internal && p.lead.is_some() {
        mouth::require_open_planar_mouth(host, &p.face.body, p.face.point, from, axis, high)?;
    }
    let c = p.clearance.value_mm;
    let effective = p.diameter.value_mm
        + if side == Side::Internal {
            2.0 * c
        } else {
            -2.0 * c
        };
    let profile_depth = 5.0 * 3.0_f64.sqrt() / 16.0 * p.pitch.value_mm;
    let minor_radius = effective / 2.0 - profile_depth;
    let mut normalized = false;
    let target_radius = if side == Side::External {
        p.face.radius - c
    } else {
        let same_minor = (p.face.radius - minor_radius).abs() <= 1e-6 * effective.max(1.0);
        let native_narrows = effective / 2.0 - p.face.radius < profile_depth / 4.0;
        if same_minor || native_narrows {
            p.face.radius
        } else {
            minor_radius
        }
    };
    if (target_radius - p.face.radius).abs() > 1e-8 {
        let distance = if side == Side::Internal {
            p.face.radius - target_radius
        } else {
            target_radius - p.face.radius
        };
        host.run("solid.offset_face",json!({"body":p.face.body,"faces":[p.face.point],"distance":mm(distance),"name":"Printable thread blank preparation"}))?;
        for i in 0..3 {
            p.face.point[i] += (target_radius - p.face.radius) * p.face.radial[i];
        }
        p.face.radius = target_radius;
        normalized = true;
        if side == Side::Internal {
            p.notes.push("The complete selected bore face was prepared to the effective minor diameter before threading.".into());
        } else {
            p.notes.push("External clearance offsets the complete selected cylinder, including any unthreaded remainder.".into());
        }
    }
    let effective_designation = designation(effective, p.pitch.value_mm);
    // timeline.redefine keeps a feature's name, so the final name is given at creation.
    let name = format!(
        "Printable {} {} +{} radial",
        side.label(),
        designation(p.diameter.value_mm, p.pitch.value_mm),
        dialog::short(c)
    );
    let (feature, thread, mut params) = probe(
        host,
        &p.face,
        &effective_designation,
        p.pitch.value_mm,
        side,
        p.length.as_ref(),
        Some(from),
        &name,
    )?;
    let thread_start = thread["start"]
        .as_f64()
        .ok_or_else(|| invalid("thread", "Missing resolved thread start."))?;
    let thread_end = thread["end"]
        .as_f64()
        .ok_or_else(|| invalid("thread", "Missing resolved thread end."))?;
    let actual_length = thread_end - thread_start;
    if let Some(l) = &p.length {
        if l.value_mm > actual_length + 1e-6 {
            p.notes.push(format!(
                "Requested length {} mm is limited to the available {} mm cylinder.",
                l.value_mm, actual_length
            ));
        }
    }
    if let Some(lead) = &p.lead {
        if lead.value_mm >= actual_length / 2.0 {
            return Err(invalid(
                "lead_depth",
                "Lead-in depth must be less than half the resolved thread length.",
            ));
        }
    }
    params["modeled"] = json!(true);
    params["name"] = json!(name);
    if side == Side::External {
        if let Some(lead) = &p.lead {
            params["tip"] = json!("start");
            params["chamfer_depth"] = lead.native.clone();
            params["chamfer_angle"] = json!("45 deg");
        }
    }
    let native = host.run(
        "timeline.redefine",
        json!({"feature":feature,"command":"solid.thread","params":params}),
    )?;
    let lead_result = if side == Side::Internal {
        if let Some(lead) = &p.lead {
            Some(internal_lead(
                host,
                &p.face,
                from,
                axis,
                high,
                minor_radius,
                lead,
            )?)
        } else {
            None
        }
    } else {
        None
    };
    Ok(
        json!({"kind":side.label(),"start_mode":p.start.label(),"start_point":from,"start_reference_axis":reference,"body":p.face.body,"source_face_index":p.face.index,"nominal_diameter_mm":p.diameter.value_mm,"pitch_mm":p.pitch.value_mm,"actual_length_mm":actual_length,"radial_clearance_mm":c,"effective_designation":effective_designation,"effective_minor_diameter_mm":2.0*minor_radius,"blank_prepared":normalized,"native_thread_feature":feature,"resolved_thread":thread,"native":native,"lead_in":p.lead.is_some(),"lead_depth_mm":p.lead.as_ref().map(|l|l.value_mm),"internal_lead_feature":lead_result,"notes":p.notes}),
    )
}

fn internal_lead(
    host: &mut impl Runner,
    face: &Face,
    mouth: [f64; 3],
    axis: [f64; 3],
    high: bool,
    minor_radius: f64,
    depth: &Resolved,
) -> Result<Value, Error> {
    let outward = axis.map(|x| if high { x } else { -x });
    let inward = outward.map(|x| -x);
    let radius_expr = if depth.references.is_empty() {
        mm(minor_radius + depth.value_mm)
    } else {
        json!(format!(
            "({minor_radius} mm) + ({})",
            depth.native.as_str().unwrap_or_default()
        ))
    };
    host.run("solid.cone",json!({"radius":radius_expr,"top_radius":mm(minor_radius),"height":depth.native,"base":mouth,"axis":inward,"operation":"cut","targets":[face.body],"name":"Printable internal thread lead-in (45 deg)"}))
}
fn suggestions(host: &mut impl Runner, value: &Value) -> Result<Value, Error> {
    let side = match value
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("internal")
    {
        "internal" => Side::Internal,
        "external" => Side::External,
        _ => return Err(invalid("kind", "Choose internal or external.")),
    };
    // selection.get is classified as Edit by this target host. This Read entry
    // uses selection identities plus the exact analytic cylinder descriptor.
    let doc = host.run(
        "document.inspect",
        json!({"measure":false,"sketch_counts":false}),
    )?;
    let faces = doc["selection"]
        .as_array()
        .filter(|a| !a.is_empty() && a.len() <= 32)
        .ok_or_else(|| invalid("selection", "Select 1 to 32 cylindrical faces."))?;
    let mut result = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for f in faces {
        if f["type"] != "face" {
            return Err(invalid(
                "selection",
                "Every selected item must be a cylindrical face.",
            ));
        }
        let body = f["body"]
            .as_str()
            .ok_or_else(|| invalid("selection", "Missing selected body."))?;
        let index = f["index"]
            .as_u64()
            .ok_or_else(|| invalid("selection", "Missing selected face index."))?;
        if !seen.insert((body.to_owned(), index)) {
            continue;
        }
        let listed = host.run("model.faces", json!({"body":body}))?;
        let cylinder = listed["faces"]
            .as_array()
            .and_then(|a| a.iter().find(|f| f["index"].as_u64() == Some(index)))
            .ok_or_else(|| invalid("selection", "The selected face is no longer present."))?;
        let radius = cylinder["cylinder"]["radius"]
            .as_f64()
            .filter(|r| r.is_finite() && *r > 0.0)
            .ok_or_else(|| {
                invalid(
                    "selection",
                    "The selected face is not an analytic cylinder.",
                )
            })?;
        let guess = suggest_nominal_blank(2.0 * radius, None).ok();
        result.push(json!({"body":body,"cylinder_diameter_mm":2.0*radius,"nominal_blank_assumption":true,"coarse_pitch_suggestion_mm":guess.map(|s|s.pitch),"length":"auto (complete selected cylinder)","clearance_starting_preset_mm":if side==Side::Internal{guess.map(|size|user_calibrated_pla_horizontal(size).radial_clearance_mm)}else{Some(0.0)}}));
    }
    Ok(
        json!({"suggestions":result,"notes":["Smooth cylinders contain no pitch information. The pitch above is an ISO coarse suggestion, not detected thread pitch.","For M60x3 keep pitch 3 explicitly: auto coarse at M60 is 5.5.","A tap-drill hole does not reveal its intended nominal size. Enter it explicitly.","Clearance starts from the empirical 0.35 mm PLA/horizontal preset and is capped at half the native radial profile depth for small pitches. Only M60x3 at 0.35 mm radial has been print-tested."]}),
    )
}

#[cfg(target_arch = "wasm32")]
mod guest {
    wit_bindgen::generate!({path:"wit",world:"command-dialog-plugin"});
    use super::*;
    use craft::plugin::{
        commands,
        log::{log, Level},
        types::{FieldFailure, PluginError},
        user_storage,
    };
    struct Host;
    impl Runner for Host {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Error> {
            let reply = commands::run(command, &args.to_string())
                .map_err(|e| invalid(command, format!("{e:?}")))?;
            serde_json::from_str(&reply)
                .map_err(|e| invalid(command, format!("Invalid host JSON: {e}")))
        }
        fn recall(&mut self) -> Option<Value> {
            let text = user_storage::get(dialog::SETTINGS_KEY).ok()??;
            serde_json::from_str(&text).ok()
        }
        fn remember(&mut self, settings: &Value) {
            if let Err(e) = user_storage::set(dialog::SETTINGS_KEY, &settings.to_string()) {
                log(Level::Warn, &format!("Settings were not remembered: {e:?}"));
            }
        }
    }
    fn parse(params: &str) -> Result<Value, PluginError> {
        serde_json::from_str(params).map_err(|e| {
            PluginError::InvalidInput(FieldFailure {
                field: "params".into(),
                reason: e.to_string(),
            })
        })
    }
    struct PrintableThreads;
    impl exports::craft::plugin::entry::Guest for PrintableThreads {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            let v = parse(&params)?;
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
    impl exports::craft::plugin::dialog_provider::Guest for PrintableThreads {
        fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
            let v = parse(&values)?;
            Ok(dialog::update_fields(&mut Host, &entry, &v).to_string())
        }
    }
    export!(PrintableThreads);
}

#[cfg(test)]
mod start_tests {
    use super::*;
    #[test]
    fn top_and_bottom_use_world_coordinates_not_axis_sign_or_pick() {
        for axis in [
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
        ] {
            let component = if axis[2] != 0.0 {
                2
            } else if axis[1] != 0.0 {
                1
            } else {
                0
            };
            assert_eq!(
                Start::Top.choose(axis, 1.0, 0.0, 20.0).0,
                axis[component] > 0.0
            );
            assert_eq!(
                Start::Bottom.choose(axis, 19.0, 0.0, 20.0).0,
                axis[component] < 0.0
            );
        }
    }
    #[test]
    fn picked_end_retains_explicit_pick_behavior() {
        assert!(!Start::Picked.choose([0.0, 0.0, 1.0], 1.0, 0.0, 20.0).0);
        assert!(Start::Picked.choose([0.0, 0.0, 1.0], 19.0, 0.0, 20.0).0);
    }
}
