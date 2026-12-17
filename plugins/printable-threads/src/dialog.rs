//! Dialog hook (`dialog@0.1`): read-only field patches while the Printable thread dialog is open.
//!
//! The hook never edits the design. It reads the picked faces with `model.faces` and
//! `inspect.classify_points`, fills the size fields from them (Manual: editable suggestions,
//! Auto: the values Run will use), greys out fields that do not apply to the picked sides and
//! offers the user's remembered settings as defaults. Run still computes everything again from
//! the same rules, so a missing or late hook reply never changes a result.

use crate::coarse::{
    suggest_nominal_blank, user_calibrated_pla_horizontal, MetricSize, ISO_COARSE,
};
use crate::{Runner, Side};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

/// Settings remembered between runs (user-storage key [`SETTINGS_KEY`]). Diameter and sizing
/// mode are not remembered: they follow the picked faces. Pitch is remembered per diameter.
pub const REMEMBERED: &[&str] = &[
    "start",
    "external_start",
    "length",
    "clearance",
    "external_clearance",
    "lead_in",
    "lead_depth",
];
/// Fields that only make sense in Manual sizing; Auto computes them at Run.
pub const MANUAL_ONLY: &[&str] = &["clearance", "external_clearance"];
pub const SETTINGS_KEY: &str = "last_settings";
/// Inside the remembered settings: the last Manual pitch per nominal diameter, `{"60": "3"}`.
pub const PITCHES: &str = "pitch_by_diameter";
const MAX_PITCHES: usize = 64;
const STARTS: &[&str] = &["Top", "Bottom", "Picked end"];
const EXTERNAL_STARTS: &[&str] = &["Same as Start", "Top", "Bottom", "Picked end"];

/// A picked cylindrical face as the hook sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    pub diameter: f64,
    pub side: Side,
}

/// What Auto sizing will use for the current picks.
#[derive(Clone, Debug, PartialEq)]
pub enum AutoPreview {
    /// Every picked face gets this size and pitch.
    Uniform {
        size: MetricSize,
        internal_clearance: Option<f64>,
        capped: bool,
        mixed: bool,
    },
    /// Separate (non-mixed) faces of different sizes: each is sized on its own at Run.
    PerFace,
    /// Auto cannot size these picks; the text says why, in the user's words.
    Refused(String),
}

fn text_ok(value: &Value) -> bool {
    value.as_str().is_some_and(|s| {
        !s.trim().is_empty() && s.len() <= 4096 && !s.chars().any(char::is_control)
    })
}

/// Keep remembered values only if they still satisfy the current field schema.
pub fn valid_remembered(key: &str, value: &Value) -> bool {
    match key {
        "start" => value.as_str().is_some_and(|s| STARTS.contains(&s)),
        "external_start" => value.as_str().is_some_and(|s| EXTERNAL_STARTS.contains(&s)),
        "lead_in" => value.is_boolean(),
        "length" | "clearance" | "external_clearance" | "lead_depth" => text_ok(value),
        _ => false,
    }
}

/// The remembered settings after a successful run: the remembered fields of `params`
/// (clearances only from Manual runs, since Auto replaces them) and, from Manual runs, the
/// pitch used for each nominal diameter in `sizes`, merged into the `previous` pitch table.
pub fn settings_to_remember(
    params: &Value,
    sizes: &[MetricSize],
    previous: Option<&Value>,
) -> Option<Value> {
    let o = params.as_object()?;
    let manual = o.get("sizing").and_then(Value::as_str) != Some("Auto");
    let mut kept: Map<String, Value> = REMEMBERED
        .iter()
        .filter(|k| manual || !MANUAL_ONLY.contains(k))
        .filter_map(|k| {
            o.get(*k)
                .filter(|v| valid_remembered(k, v))
                .map(|v| ((*k).to_owned(), v.clone()))
        })
        .collect();
    let mut pitches: Map<String, Value> = previous
        .and_then(|p| p.get(PITCHES))
        .and_then(Value::as_object)
        .map(|m| {
            m.iter()
                .filter(|(_, v)| text_ok(v))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect()
        })
        .unwrap_or_default();
    let pitch_typed = o.get("pitch").is_some_and(|p| !crate::inputs::is_auto(p));
    if manual && pitch_typed {
        for size in sizes {
            let key = short(size.diameter);
            pitches.remove(&key);
            if pitches.len() >= MAX_PITCHES {
                if let Some(oldest) = pitches.keys().next().cloned() {
                    pitches.remove(&oldest);
                }
            }
            pitches.insert(key, json!(short(size.pitch)));
        }
    }
    if !pitches.is_empty() {
        kept.insert(PITCHES.into(), Value::Object(pitches));
    }
    (!kept.is_empty()).then_some(Value::Object(kept))
}

/// Whether a hole of `internal` mm can take the thread of a shaft of `external` mm: the hole is
/// the nominal blank or a tap-drill-like bore of the same size, never larger.
pub fn mates(internal: f64, external: f64) -> bool {
    internal <= external * 1.02 + 1e-6 && internal >= external * 0.75
}

/// A matching group's shared nominal diameter: holes and shafts picked together, all shafts of
/// one diameter and every hole able to take that thread. `None` when the picks are not such a
/// group (only one side, shafts of different sizes, or a hole that does not fit); then each face
/// is threaded on its own.
pub fn matching_diameter(picks: &[(f64, Side)]) -> Option<f64> {
    let ext: Vec<f64> = picks
        .iter()
        .filter(|(_, s)| *s == Side::External)
        .map(|(d, _)| *d)
        .collect();
    let first = *ext.first()?;
    let same = ext
        .iter()
        .all(|d| (d - first).abs() <= 1e-6 * first.max(1.0));
    let mut holes = picks
        .iter()
        .filter(|(_, s)| *s == Side::Internal)
        .peekable();
    holes.peek()?;
    (same && holes.all(|(d, _)| mates(*d, first))).then_some(first)
}

/// The one diameter the picks share: the external cylinders' in a matching group (as Run does).
#[derive(Clone, Debug, PartialEq)]
pub enum Reference {
    None,
    Uniform {
        diameter: f64,
        mixed: bool,
    },
    /// Separate faces of different sizes.
    Varied,
}

pub fn reference(picks: &[Pick]) -> Reference {
    if picks.is_empty() {
        return Reference::None;
    }
    let sides: Vec<(f64, Side)> = picks.iter().map(|p| (p.diameter, p.side)).collect();
    if let Some(diameter) = matching_diameter(&sides) {
        return Reference::Uniform {
            diameter,
            mixed: true,
        };
    }
    let first = picks[0].diameter;
    if picks
        .iter()
        .all(|p| (p.diameter - first).abs() <= 1e-6 * first.max(1.0))
    {
        Reference::Uniform {
            diameter: first,
            mixed: false,
        }
    } else {
        Reference::Varied
    }
}

/// Mirror the Run-time Auto rules of `unified` and `plan` without touching the design.
pub fn auto_preview(picks: &[Pick]) -> AutoPreview {
    let (diameter, mixed) = match reference(picks) {
        Reference::None => return AutoPreview::Refused("Pick cylindrical faces first.".into()),
        Reference::Varied => return AutoPreview::PerFace,
        Reference::Uniform { diameter, mixed } => (diameter, mixed),
    };
    let size = match suggest_nominal_blank(diameter, None) {
        Ok(size) => size,
        Err(_) => {
            return AutoPreview::Refused("The picked cylinder has no usable diameter.".into())
        }
    };
    // A mixed group keeps the exact external diameter, as Run does.
    let size = if mixed {
        MetricSize {
            diameter,
            pitch: size.pitch,
        }
    } else {
        size
    };
    let internal = picks.iter().any(|p| p.side == Side::Internal);
    let calibration = user_calibrated_pla_horizontal(size);
    AutoPreview::Uniform {
        size,
        internal_clearance: internal.then_some(calibration.radial_clearance_mm),
        capped: internal && calibration.capped_for_profile_depth,
        mixed,
    }
}

fn in_catalogue(d: f64) -> bool {
    ISO_COARSE
        .iter()
        .any(|(c, _)| (c - d).abs() <= 0.001_f64.max(d * 1e-6))
}

/// Where a Manual pitch suggestion comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum PitchSource {
    /// The user's last Manual pitch for this diameter.
    Remembered,
    /// The print-tested M60x3.
    Reference,
    /// The coarse rule, as Auto uses it.
    Coarse,
}

/// The pitch Manual suggests for a diameter: the user's last one for that size, else 3 mm for
/// 60 mm (the print-tested M60x3), else the coarse pitch Auto would use.
pub fn preferred_pitch(diameter: f64, remembered: Option<&Value>) -> (String, PitchSource) {
    if let Some(p) = remembered
        .and_then(|r| r.get(PITCHES))
        .and_then(|m| m.get(short(diameter)))
        .filter(|v| text_ok(v))
        .and_then(Value::as_str)
    {
        return (p.to_owned(), PitchSource::Remembered);
    }
    if (diameter - 60.0).abs() <= 1e-6 {
        return ("3".into(), PitchSource::Reference);
    }
    let pitch = suggest_nominal_blank(diameter, None).map_or(1.0, |s| s.pitch);
    (short(pitch), PitchSource::Coarse)
}

fn coarse_words(d: f64, pitch: f64) -> String {
    if in_catalogue(d) {
        format!("ISO coarse for M{} is {} mm", short(d), short(pitch))
    } else {
        format!(
            "M{} is no ISO coarse size; the next smaller size's coarse pitch is {} mm",
            short(d),
            short(pitch)
        )
    }
}

pub fn short(x: f64) -> String {
    let s = format!("{x:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.into()
    }
}

fn vec3(v: &Value) -> Option<[f64; 3]> {
    let a = v.as_array().filter(|a| a.len() == 3)?;
    let mut out = [0.0; 3];
    for (i, x) in a.iter().enumerate() {
        out[i] = x.as_f64().filter(|x| x.is_finite())?;
    }
    Some(out)
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// Internal or external, from two points just inside and just outside the exact cylinder,
/// at the pick's angle and the face's mid-height: material beyond the radius means a hole.
/// The pick itself can be a display-mesh point a little off the exact surface, so it is
/// only used for its direction.
fn side_of(
    host: &mut impl Runner,
    body: &str,
    face: &Value,
    pick: [f64; 3],
    origin: [f64; 3],
    axis: [f64; 3],
    radius: f64,
) -> Option<Side> {
    let len = dot3(axis, axis).sqrt();
    if len.is_nan() || len <= 1e-12 {
        return None;
    }
    let axis = axis.map(|x| x / len);
    let rel: [f64; 3] = std::array::from_fn(|i| pick[i] - origin[i]);
    let along = dot3(rel, axis);
    let radial: [f64; 3] = std::array::from_fn(|i| rel[i] - along * axis[i]);
    let rl = dot3(radial, radial).sqrt();
    if rl.is_nan() || rl <= 1e-9 {
        return None;
    }
    let radial = radial.map(|x| x / rl);
    let mid = vec3(&face["centroid"])
        .map(|c| dot3(std::array::from_fn(|i| c[i] - origin[i]), axis))
        .unwrap_or(along);
    let delta = (0.02 * radius).clamp(1e-3, 0.05);
    let at =
        |r: f64| -> [f64; 3] { std::array::from_fn(|i| origin[i] + mid * axis[i] + r * radial[i]) };
    let reply = host
        .run(
            "inspect.classify_points",
            json!({"body": body, "points": [at(radius - delta), at(radius + delta)]}),
        )
        .ok()?;
    let class = |i: usize| reply["results"][i]["class"].as_str().unwrap_or("");
    match (class(0), class(1)) {
        ("outside", "inside") => Some(Side::Internal),
        ("inside", "outside") => Some(Side::External),
        _ => None,
    }
}

/// Read the picked faces: exact cylinder radius from `model.faces`, and side from where the
/// material lies next to the exact cylinder.
pub fn read_picks(host: &mut impl Runner, faces: &Value) -> Result<Vec<Pick>, String> {
    let items = match faces.as_array() {
        Some(items) if !items.is_empty() => items,
        _ => return Ok(Vec::new()),
    };
    if items.len() > 32 {
        return Err("Pick at most 32 faces.".into());
    }
    let mut listed: BTreeMap<String, Value> = BTreeMap::new();
    let mut seen = Vec::new();
    let mut picks = Vec::new();
    for item in items {
        if item["type"] != "face" {
            return Err("Pick cylindrical faces only.".into());
        }
        let (Some(body), Some(index), Some(point)) = (
            item["body"].as_str(),
            item["index"].as_u64(),
            vec3(&item["point"]),
        ) else {
            return Err("A pick has no body, face index or point.".into());
        };
        if seen.contains(&(body.to_owned(), index)) {
            continue;
        }
        seen.push((body.to_owned(), index));
        if !listed.contains_key(body) {
            let reply = host
                .run("model.faces", json!({ "body": body }))
                .map_err(|e| e.reason)?;
            listed.insert(body.to_owned(), reply);
        }
        let face = listed[body]["faces"]
            .as_array()
            .and_then(|a| a.iter().find(|f| f["index"].as_u64() == Some(index)))
            .ok_or("A picked face is no longer in the design.")?;
        let cylinder = &face["cylinder"];
        let (Some(radius), Some(origin), Some(axis)) = (
            cylinder["radius"]
                .as_f64()
                .filter(|r| r.is_finite() && *r > 0.0),
            vec3(&cylinder["origin"]),
            vec3(&cylinder["axis"]),
        ) else {
            return Err("Every picked face must be cylindrical.".into());
        };
        let side = side_of(host, body, face, point, origin, axis, radius)
            .ok_or("SolidCraft could not tell which side of a picked face is material.")?;
        picks.push(Pick {
            diameter: 2.0 * radius,
            side,
        });
    }
    Ok(picks)
}

fn describe(picks: &[Pick]) -> String {
    let group = |side: Side, word: &str| {
        let ds: Vec<String> = picks
            .iter()
            .filter(|p| p.side == side)
            .map(|p| format!("Ø{}", short(p.diameter)))
            .collect();
        match ds.len() {
            0 => None,
            1 => Some(format!("1 {word} {} mm", ds[0])),
            n => Some(format!("{n} {word} ({} mm)", ds.join(", "))),
        }
    };
    [
        group(Side::Internal, "internal"),
        group(Side::External, "external"),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ")
}

/// The whole reply for one hook call. `remembered` is the stored settings object, if any.
pub fn patches(
    values: &Value,
    picks: Result<Vec<Pick>, String>,
    remembered: Option<&Value>,
) -> Value {
    let mut out: Map<String, Value> = Map::new();
    let mut set = |key: &str, patch: Value| {
        let entry = out
            .entry(key.to_owned())
            .or_insert_with(|| Value::Object(Map::new()));
        if let (Some(e), Some(p)) = (entry.as_object_mut(), patch.as_object()) {
            for (k, v) in p {
                e.insert(k.clone(), v.clone());
            }
        }
    };
    let auto = values.get("sizing").and_then(Value::as_str) == Some("Auto");

    if let Some(saved) = remembered.and_then(Value::as_object) {
        for key in REMEMBERED {
            if auto && MANUAL_ONLY.contains(key) {
                continue;
            }
            if let Some(v) = saved.get(*key).filter(|v| valid_remembered(key, v)) {
                set(key, json!({ "default": v }));
            }
        }
    }

    let picks = match picks {
        Ok(p) => p,
        Err(reason) => {
            set("faces", json!({ "hint": reason }));
            if auto {
                for key in ["diameter", "pitch", "clearance", "external_clearance"] {
                    set(key, json!({ "value": "auto" }));
                }
            }
            return Value::Object(out);
        }
    };
    let internal = picks.iter().any(|p| p.side == Side::Internal);
    let external = picks.iter().any(|p| p.side == Side::External);
    if !picks.is_empty() {
        set(
            "faces",
            json!({ "hint": format!("Picked: {}.", describe(&picks)) }),
        );
        if !internal {
            set(
                "clearance",
                json!({"enabled": false, "hint": "No internal cylinder picked."}),
            );
        }
        if !external {
            set(
                "external_clearance",
                json!({"enabled": false, "hint": "No external cylinder picked."}),
            );
            set("external_start", json!({"enabled": false}));
        }
    }

    if auto {
        match auto_preview(&picks) {
            AutoPreview::Uniform {
                size,
                internal_clearance,
                capped,
                mixed,
            } => {
                let d = short(size.diameter);
                let p = short(size.pitch);
                set(
                    "diameter",
                    json!({"value": d, "hint": if mixed {
                        format!("Auto: shared M{d} from the external cylinder.")
                    } else {
                        format!("Auto: M{d} from the picked cylinder.")
                    }}),
                );
                set(
                    "pitch",
                    json!({"value": p, "hint": format!("Auto: {}. For a fine pitch such as M60x3, use Manual.", coarse_words(size.diameter, size.pitch))}),
                );
                if let Some(c) = internal_clearance {
                    set(
                        "clearance",
                        json!({"value": short(c), "hint": if capped {
                            "Auto: 0.35 mm preset, capped at half the profile depth for this pitch."
                        } else if (size.diameter - 60.0).abs() < 1e-9 && (size.pitch - 3.0).abs() < 1e-9 {
                            "Auto: your print-tested 0.35 mm (M60x3, PLA)."
                        } else {
                            "Auto: 0.35 mm preset; print-tested only on M60x3."
                        }}),
                    );
                }
                if external {
                    set("external_clearance", json!({ "value": "0" }));
                }
            }
            AutoPreview::PerFace => {
                for key in ["diameter", "pitch", "clearance"] {
                    set(key, json!({ "value": "auto" }));
                }
                set(
                    "diameter",
                    json!({"hint": "Auto: the picked cylinders differ, so each gets its own size at Run."}),
                );
            }
            AutoPreview::Refused(reason) => {
                for key in ["diameter", "pitch", "clearance"] {
                    set(key, json!({ "value": "auto" }));
                }
                if !picks.is_empty() {
                    set("diameter", json!({ "hint": reason }));
                }
            }
        }
        return Value::Object(out);
    }

    // Manual: the picks set up the fields as editable suggestions; a field the user typed in keeps
    // its value. The diameter follows the face, so a 67 mm shaft is never asked to be M60.
    match reference(&picks) {
        Reference::Uniform { diameter, mixed } => {
            let d = short(diameter);
            set(
                "diameter",
                json!({"default": d, "hint": if mixed {
                    format!("From the external cylinder (Ø{d} mm), shared by all picks.")
                } else {
                    format!("From the picked cylinder (Ø{d} mm).")
                }}),
            );
            let coarse = suggest_nominal_blank(diameter, None).map_or(1.0, |s| s.pitch);
            let (pitch, source) = preferred_pitch(diameter, remembered);
            let hint = match source {
                PitchSource::Remembered => format!(
                    "Your last pitch for M{d}. {}.",
                    coarse_words(diameter, coarse)
                ),
                PitchSource::Reference => {
                    "Your print-tested M60x3. ISO coarse for M60 is 5.5 mm.".to_owned()
                }
                PitchSource::Coarse => format!("{}.", coarse_words(diameter, coarse)),
            };
            set("pitch", json!({"default": pitch, "hint": hint}));
            if internal {
                // Keep the internal clearance inside half the profile depth of this pitch.
                let p = pitch
                    .parse::<f64>()
                    .ok()
                    .filter(|p| p.is_finite() && *p > 0.0);
                let wanted = remembered
                    .and_then(|r| r.get("clearance"))
                    .filter(|v| valid_remembered("clearance", v))
                    .and_then(Value::as_str)
                    .unwrap_or("0.35");
                if let (Some(p), Ok(c)) = (p, wanted.trim().parse::<f64>()) {
                    let cap = 5.0 * 3.0_f64.sqrt() / 32.0 * p;
                    if c > cap {
                        set(
                            "clearance",
                            json!({"default": short(cap), "hint": format!("Capped at half the profile depth of a {} mm pitch.", short(p))}),
                        );
                    }
                }
            }
        }
        Reference::Varied => {
            set(
                "diameter",
                json!({"default": "auto", "hint": "The picked cylinders differ, so each gets its own size at Run."}),
            );
            set("pitch", json!({ "default": "auto" }));
        }
        Reference::None => {}
    }
    Value::Object(out)
}

/// Entry point of the hook: read the picks, then build the patches. Never fails for bad picks:
/// those become a hint under the faces field, so the dialog keeps working.
pub fn update_fields(host: &mut impl Runner, entry: &str, values: &Value) -> Value {
    if entry != "thread" {
        return json!({});
    }
    let picks = read_picks(host, values.get("faces").unwrap_or(&Value::Null));
    let remembered = host.recall();
    patches(values, picks, remembered.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(d: f64, side: Side) -> Pick {
        Pick { diameter: d, side }
    }

    #[test]
    fn auto_preview_sizes_every_diameter() {
        assert_eq!(
            auto_preview(&[pick(20.0, Side::External)]),
            AutoPreview::Uniform {
                size: MetricSize {
                    diameter: 20.0,
                    pitch: 2.5
                },
                internal_clearance: None,
                capped: false,
                mixed: false
            }
        );
        // M60 auto is coarse 5.5, never the user's fine 3 mm pitch.
        match auto_preview(&[pick(60.0, Side::Internal)]) {
            AutoPreview::Uniform {
                size,
                internal_clearance,
                ..
            } => {
                assert_eq!(size.pitch, 5.5);
                assert_eq!(internal_clearance, Some(0.35));
            }
            other => panic!("{other:?}"),
        }
        // Sizes outside the ISO table keep their diameter and take the coarse rule.
        for (d, p) in [(35.0, 3.5), (67.0, 6.0)] {
            match auto_preview(&[pick(d, Side::External)]) {
                AutoPreview::Uniform { size, .. } => assert_eq!(
                    size,
                    MetricSize {
                        diameter: d,
                        pitch: p
                    }
                ),
                other => panic!("{other:?}"),
            }
        }
        assert_eq!(
            auto_preview(&[pick(20.0, Side::External), pick(10.0, Side::External)]),
            AutoPreview::PerFace
        );
        // Shafts of different sizes with a hole: no matching group, each face on its own.
        assert_eq!(
            auto_preview(&[
                pick(20.0, Side::External),
                pick(24.0, Side::External),
                pick(20.0, Side::Internal)
            ]),
            AutoPreview::PerFace
        );
        // A 35 mm hole cannot take a 67 mm shaft's thread: separate parts, sized separately.
        assert_eq!(
            auto_preview(&[pick(67.0, Side::External), pick(35.0, Side::Internal)]),
            AutoPreview::PerFace
        );
        let group = |i: f64| matching_diameter(&[(60.0, Side::External), (i, Side::Internal)]);
        assert_eq!(group(57.0), Some(60.0));
        assert_eq!(group(61.0), Some(60.0));
        assert_eq!(group(62.0), None);
        match auto_preview(&[pick(3.0, Side::Internal)]) {
            AutoPreview::Uniform {
                internal_clearance: Some(c),
                capped,
                ..
            } => {
                assert!(capped);
                assert!(c < 0.35);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn manual_follows_the_picked_face() {
        let values = json!({"sizing": "Manual"});
        let reply = patches(&values, Ok(vec![pick(67.0, Side::External)]), None);
        assert_eq!(reply["diameter"]["default"], "67");
        assert_eq!(reply["pitch"]["default"], "6");
        assert!(reply["diameter"].get("value").is_none());
        assert_eq!(reply["clearance"]["enabled"], false);
        // 60 mm keeps the print-tested M60x3.
        let m60 = patches(&values, Ok(vec![pick(60.0, Side::Internal)]), None);
        assert_eq!(m60["diameter"]["default"], "60");
        assert_eq!(m60["pitch"]["default"], "3");
        assert!(m60["pitch"]["hint"].as_str().unwrap().contains("5.5"));
        assert_eq!(m60["external_clearance"]["enabled"], false);
        assert!(m60["clearance"].get("default").is_none());
        // Mixed group: the external diameter is the shared nominal.
        let mixed = patches(
            &values,
            Ok(vec![pick(33.0, Side::Internal), pick(35.0, Side::External)]),
            None,
        );
        assert_eq!(mixed["diameter"]["default"], "35");
        assert_eq!(mixed["pitch"]["default"], "3.5");
        let separate = patches(
            &values,
            Ok(vec![pick(35.0, Side::Internal), pick(67.0, Side::External)]),
            None,
        );
        assert_eq!(separate["diameter"]["default"], "auto");
        // Different separate sizes: each sized at Run.
        let varied = patches(
            &values,
            Ok(vec![pick(10.0, Side::External), pick(20.0, Side::External)]),
            None,
        );
        assert_eq!(varied["diameter"]["default"], "auto");
        assert_eq!(varied["pitch"]["default"], "auto");
    }

    #[test]
    fn manual_caps_clearance_for_small_pitches() {
        let reply = patches(
            &json!({"sizing": "Manual"}),
            Ok(vec![pick(4.0, Side::Internal)]),
            None,
        );
        assert_eq!(reply["pitch"]["default"], "0.7");
        let c: f64 = reply["clearance"]["default"]
            .as_str()
            .unwrap()
            .parse()
            .unwrap();
        assert!(c < 0.35 && c > 0.18);
    }

    #[test]
    fn remembered_pitch_per_diameter_wins_in_manual() {
        let saved = json!({PITCHES: {"35": "1.5", "60": "2"}});
        let reply = patches(
            &json!({"sizing": "Manual"}),
            Ok(vec![pick(35.0, Side::External)]),
            Some(&saved),
        );
        assert_eq!(reply["pitch"]["default"], "1.5");
        assert_eq!(preferred_pitch(60.0, Some(&saved)).0, "2");
        assert_eq!(
            preferred_pitch(60.0, None),
            ("3".to_owned(), PitchSource::Reference)
        );
    }

    #[test]
    fn auto_fills_the_open_dialog() {
        let values = json!({"sizing": "Auto"});
        let reply = patches(
            &values,
            Ok(vec![pick(20.0, Side::Internal), pick(20.0, Side::External)]),
            None,
        );
        assert_eq!(reply["diameter"]["value"], "20");
        assert_eq!(reply["pitch"]["value"], "2.5");
        assert_eq!(reply["clearance"]["value"], "0.35");
        assert_eq!(reply["external_clearance"]["value"], "0");
        let odd = patches(&values, Ok(vec![pick(35.0, Side::Internal)]), None);
        assert_eq!(odd["diameter"]["value"], "35");
        assert_eq!(odd["pitch"]["value"], "3.5");
    }

    #[test]
    fn remembered_settings_become_defaults_after_validation() {
        let saved = json!({"start": "Bottom", "clearance": "0.3", "lead_in": true, "external_start": "Sideways", "length": ""});
        let reply = patches(&json!({"sizing": "Manual"}), Ok(vec![]), Some(&saved));
        assert_eq!(reply["start"]["default"], "Bottom");
        assert_eq!(reply["clearance"]["default"], "0.3");
        assert_eq!(reply["lead_in"]["default"], true);
        assert!(reply.get("external_start").is_none());
        assert!(reply.get("length").is_none());
        let auto = patches(&json!({"sizing": "Auto"}), Ok(vec![]), Some(&saved));
        assert!(auto["clearance"].get("default").is_none());
    }

    #[test]
    fn manual_runs_remember_clearances_and_pitch_per_diameter() {
        let m35 = MetricSize {
            diameter: 35.0,
            pitch: 1.5,
        };
        let manual = settings_to_remember(
            &json!({"sizing": "Manual", "start": "Top", "clearance": "0.35", "diameter": "35", "pitch": "1.5"}),
            &[m35],
            Some(&json!({PITCHES: {"60": "3"}})),
        )
        .unwrap();
        assert_eq!(
            manual,
            json!({"start": "Top", "clearance": "0.35", PITCHES: {"35": "1.5", "60": "3"}})
        );
        let auto = settings_to_remember(
            &json!({"sizing": "Auto", "start": "Top", "clearance": "0.2706", "pitch": "2.5"}),
            &[m35],
            None,
        )
        .unwrap();
        assert_eq!(auto, json!({"start": "Top"}));
    }

    #[test]
    fn short_numbers() {
        assert_eq!(short(60.0), "60");
        assert_eq!(short(5.5), "5.5");
        assert_eq!(short(0.270_632_938), "0.2706");
    }
}
