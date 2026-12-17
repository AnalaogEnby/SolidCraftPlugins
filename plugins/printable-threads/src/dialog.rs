//! Dialog hook (`dialog@0.1`): read-only field patches while the Printable thread dialog is open.
//!
//! The hook never edits the design. It reads the picked faces with `model.faces` and
//! `inspect.classify_points`, shows what Auto sizing will use, greys out fields that do not apply
//! to the picked sides and offers the user's remembered settings as defaults. Run still computes
//! everything again from the same rules, so a missing or late hook reply never changes a result.

use crate::coarse::{suggest_nominal_blank, user_calibrated_pla_horizontal, MetricSize};
use crate::{Runner, Side};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

/// Settings remembered between runs (user-storage key [`SETTINGS_KEY`]). Diameter, pitch and
/// sizing mode are not remembered: they belong to the part, and Auto fills them from the picks.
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

/// Keep remembered values only if they still satisfy the current field schema.
pub fn valid_remembered(key: &str, value: &Value) -> bool {
    match key {
        "start" => value.as_str().is_some_and(|s| STARTS.contains(&s)),
        "external_start" => value.as_str().is_some_and(|s| EXTERNAL_STARTS.contains(&s)),
        "lead_in" => value.is_boolean(),
        "length" | "clearance" | "external_clearance" | "lead_depth" => {
            value.as_str().is_some_and(|s| {
                !s.trim().is_empty() && s.len() <= 4096 && !s.chars().any(char::is_control)
            })
        }
        _ => false,
    }
}

/// The remembered subset of a successful run's parameters. Clearances are only remembered from
/// Manual runs, since Auto replaces them with computed values.
pub fn settings_to_remember(params: &Value) -> Option<Value> {
    let o = params.as_object()?;
    let manual = o.get("sizing").and_then(Value::as_str) != Some("Auto");
    let kept: Map<String, Value> = REMEMBERED
        .iter()
        .filter(|k| manual || !MANUAL_ONLY.contains(k))
        .filter_map(|k| {
            o.get(*k)
                .filter(|v| valid_remembered(k, v))
                .map(|v| ((*k).to_owned(), v.clone()))
        })
        .collect();
    (!kept.is_empty()).then_some(Value::Object(kept))
}

/// Mirror the Run-time Auto rules of `unified` and `plan` without touching the design.
pub fn auto_preview(picks: &[Pick]) -> AutoPreview {
    if picks.is_empty() {
        return AutoPreview::Refused("Pick cylindrical faces first.".into());
    }
    let has = |s: Side| picks.iter().any(|p| p.side == s);
    let mixed = has(Side::Internal) && has(Side::External);
    let reference: Vec<f64> = if mixed {
        picks
            .iter()
            .filter(|p| p.side == Side::External)
            .map(|p| p.diameter)
            .collect()
    } else {
        picks.iter().map(|p| p.diameter).collect()
    };
    let first = reference[0];
    let same = reference
        .iter()
        .all(|d| (d - first).abs() <= 1e-6 * first.max(1.0));
    if !same {
        if mixed {
            return AutoPreview::Refused(
                "Mixed Auto matching needs external cylinders of one diameter. Pick a matching group or use Manual.".into(),
            );
        }
        // Each face is sized on its own; refuse early when one of them has no catalogue size.
        if let Some(d) = picks
            .iter()
            .map(|p| p.diameter)
            .find(|d| suggest_nominal_blank(*d, None).is_err())
        {
            return AutoPreview::Refused(no_coarse(d));
        }
        return AutoPreview::PerFace;
    }
    let size = match suggest_nominal_blank(first, None) {
        Ok(size) => size,
        Err(_) => return AutoPreview::Refused(no_coarse(first)),
    };
    // A mixed group keeps the exact external diameter, as Run does.
    let size = if mixed {
        MetricSize {
            diameter: first,
            pitch: size.pitch,
        }
    } else {
        size
    };
    let calibration = user_calibrated_pla_horizontal(size);
    AutoPreview::Uniform {
        size,
        internal_clearance: has(Side::Internal).then_some(calibration.radial_clearance_mm),
        capped: has(Side::Internal) && calibration.capped_for_profile_depth,
        mixed,
    }
}

fn no_coarse(d: f64) -> String {
    format!(
        "Ø{} mm is not an ISO coarse nominal size, so Auto cannot size it. Switch to Manual and enter diameter and pitch.",
        short(d)
    )
}

/// A compact number for hints and field values: at most four decimals, no trailing zeros.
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

/// Read the picked faces: exact cylinder radius from `model.faces`, and side from the surface
/// normal at the pick (a hole wall's normal points into the hole, a boss wall's away from it).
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
        let mut args = json!({"body": body, "points": [point]});
        if let Some(name) = face["name"].as_str().filter(|n| !n.is_empty()) {
            args["face"] = json!(name);
        }
        let classified = host
            .run("inspect.classify_points", args)
            .map_err(|e| e.reason)?;
        let normal = vec3(&classified["results"][0]["normal"])
            .ok_or("SolidCraft could not tell which side of a picked face is material.")?;
        let rel: [f64; 3] = std::array::from_fn(|i| point[i] - origin[i]);
        let along: f64 = rel.iter().zip(axis).map(|(a, b)| a * b).sum();
        let radial: [f64; 3] = std::array::from_fn(|i| rel[i] - along * axis[i]);
        let outward: f64 = radial.iter().zip(normal).map(|(a, b)| a * b).sum();
        if outward.abs() < 1e-9 {
            return Err(
                "SolidCraft could not tell which side of a picked face is material.".into(),
            );
        }
        picks.push(Pick {
            diameter: 2.0 * radius,
            side: if outward < 0.0 {
                Side::Internal
            } else {
                Side::External
            },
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
    if !picks.is_empty() {
        set(
            "faces",
            json!({ "hint": format!("Picked: {}.", describe(&picks)) }),
        );
        let has = |s: Side| picks.iter().any(|p| p.side == s);
        if !has(Side::Internal) {
            set(
                "clearance",
                json!({"enabled": false, "hint": "No internal cylinder picked."}),
            );
        }
        if !has(Side::External) {
            set(
                "external_clearance",
                json!({"enabled": false, "hint": "No external cylinder picked."}),
            );
            set("external_start", json!({"enabled": false}));
        }
    }

    let preview = auto_preview(&picks);
    if auto {
        match &preview {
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
                    json!({"value": d, "hint": if *mixed {
                        format!("Auto: shared M{d} from the external cylinder.")
                    } else {
                        format!("Auto: M{d} from the picked cylinder.")
                    }}),
                );
                set(
                    "pitch",
                    json!({"value": p, "hint": "Auto: ISO coarse pitch. For a fine pitch such as M60x3, use Manual."}),
                );
                if let Some(c) = internal_clearance {
                    set(
                        "clearance",
                        json!({"value": short(*c), "hint": if *capped {
                            "Auto: 0.35 mm preset, capped at half the profile depth for this pitch."
                        } else if (size.diameter - 60.0).abs() < 1e-9 && (size.pitch - 3.0).abs() < 1e-9 {
                            "Auto: your print-tested 0.35 mm (M60x3, PLA)."
                        } else {
                            "Auto: 0.35 mm preset; print-tested only on M60x3."
                        }}),
                    );
                }
                if picks.iter().any(|p| p.side == Side::External) {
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
                set("diameter", json!({ "hint": reason }));
            }
        }
    } else if let AutoPreview::Uniform { size, mixed, .. } = &preview {
        // Manual keeps the user's numbers; show what Auto would pick, for orientation only.
        if !mixed {
            set(
                "pitch",
                json!({"hint": format!("ISO coarse for M{} is {} mm (what Auto would use).", short(size.diameter), short(size.pitch))}),
            );
        }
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
    fn auto_preview_matches_run_rules() {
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
        assert_eq!(
            auto_preview(&[pick(20.0, Side::External), pick(10.0, Side::External)]),
            AutoPreview::PerFace
        );
        assert!(matches!(
            auto_preview(&[pick(23.4, Side::External)]),
            AutoPreview::Refused(_)
        ));
        assert!(matches!(
            auto_preview(&[
                pick(20.0, Side::External),
                pick(24.0, Side::External),
                pick(20.0, Side::Internal)
            ]),
            AutoPreview::Refused(_)
        ));
        // Small pitch: clearance capped at half the profile depth.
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
    fn manual_keeps_reference_values_and_only_hints() {
        let values = json!({"sizing": "Manual", "diameter": "60", "pitch": "3"});
        let reply = patches(&values, Ok(vec![pick(60.0, Side::Internal)]), None);
        assert!(reply["diameter"].get("value").is_none());
        assert!(reply["pitch"].get("value").is_none());
        assert!(reply["pitch"]["hint"].as_str().unwrap().contains("5.5"));
        assert_eq!(reply["external_clearance"]["enabled"], false);
        assert!(reply["clearance"].get("enabled").is_none());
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
        let refused = patches(&values, Ok(vec![pick(23.4, Side::External)]), None);
        assert_eq!(refused["diameter"]["value"], "auto");
        assert!(refused["diameter"]["hint"]
            .as_str()
            .unwrap()
            .contains("Manual"));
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
        // Auto computes clearances; remembered ones are not offered there.
        let auto = patches(&json!({"sizing": "Auto"}), Ok(vec![]), Some(&saved));
        assert!(auto["clearance"].get("default").is_none());
    }

    #[test]
    fn only_manual_runs_remember_clearances() {
        let manual = settings_to_remember(
            &json!({"sizing": "Manual", "start": "Top", "clearance": "0.35", "diameter": "60"}),
        )
        .unwrap();
        assert_eq!(manual, json!({"start": "Top", "clearance": "0.35"}));
        let auto =
            settings_to_remember(&json!({"sizing": "Auto", "start": "Top", "clearance": "0.2706"}))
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
