//! Exact-plane check restricted to a face topologically adjacent to the selected cylinder.
//! model.edges contributes only opaque current adjacency labels; no edge points, lengths,
//! model.faces normals, centroids, areas or display coordinates are used.
use crate::{Error, Runner};
use serde_json::{json, Value};
use std::collections::BTreeSet;

// Blend names contain pipes themselves. Resolve complete current names at every
// possible separator and accept only one complete pair; never split fragments.
fn whole_pair(edge: &str, known: &BTreeSet<&str>) -> Result<Option<(String, String)>, ()> {
    let mut found: Option<(String, String)> = None;
    for (at, c) in edge.char_indices() {
        if c != '|' {
            continue;
        }
        let (Some(left), Some(right)) = (edge.get(..at), edge.get(at + 1..)) else {
            continue;
        };
        if !known.contains(left) || !known.contains(right) {
            continue;
        }
        let pair = if left <= right {
            (left.to_owned(), right.to_owned())
        } else {
            (right.to_owned(), left.to_owned())
        };
        if found.as_ref().is_some_and(|old| *old != pair) {
            return Err(());
        }
        found = Some(pair);
    }
    Ok(found)
}
fn current_pair(edge: &str, known: &BTreeSet<&str>) -> Result<Option<(String, String)>, ()> {
    // A complete raw match takes priority: a face's own name may end in ~digits.
    if let Some(pair) = whole_pair(edge, known)? {
        return Ok(Some(pair));
    }
    let Some((stem, number)) = edge.rsplit_once('~') else {
        return Ok(None);
    };
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(None);
    }
    whole_pair(stem, known)
}

pub fn require_open_planar_mouth(
    host: &mut impl Runner,
    body: &str,
    cylinder_point: [f64; 3],
    mouth: [f64; 3],
    axis: [f64; 3],
    high: bool,
) -> Result<(), Error> {
    let bad = |reason: &str| Error {
        field: "lead_in".into(),
        reason: reason.into(),
    };
    host.run(
        "select.set",
        json!({"items":[{"type":"face","body":body,"point":cylinder_point}]}),
    )?;
    let source = host.run("selection.get", json!({"detail":true}))?;
    let source = source["items"]
        .as_array()
        .and_then(|a| a.first())
        .ok_or_else(|| bad("The original cylindrical face could not be resolved."))?;
    if source["body"] != body || source["surface"]["type"] != "cylinder" {
        return Err(bad("The original cylindrical face could not be resolved."));
    }
    let cylinder_name = source["name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            bad("A stable cylinder boundary name is required for the internal lead-in.")
        })?;
    let faces = host.run("model.faces", json!({"body":body}))?;
    let faces = faces["faces"]
        .as_array()
        .ok_or_else(|| bad("The cylinder's adjacent faces could not be enumerated."))?;
    // name_exact describes stability across upstream edits. No name is retained
    // across an edit here. Current unique names are just labels for current
    // topological incidence; geometric plane values come from the exact surface.
    let unique = |name: &str| {
        faces
            .iter()
            .filter(|f| f["name"].as_str() == Some(name))
            .count()
            == 1
    };
    if !unique(cylinder_name) {
        return Err(bad(
            "The cylinder boundary labels are ambiguous in this body; no lead-in was cut.",
        ));
    }
    let known: BTreeSet<&str> = faces
        .iter()
        .filter_map(|f| f["name"].as_str())
        .filter(|name| !name.is_empty())
        .collect();
    let edges = host.run("model.edges", json!({"body":body}))?;
    let mut adjacent = BTreeSet::new();
    for edge in edges["edges"].as_array().into_iter().flatten() {
        let Some(name) = edge["name"].as_str() else {
            continue;
        };
        let pair = current_pair(name, &known).map_err(|_| {
            bad("The complete edge labels have multiple valid face pairs; no lead-in was cut.")
        })?;
        if let Some((a, b)) = pair {
            if a == cylinder_name && b != cylinder_name {
                adjacent.insert(b);
            } else if b == cylinder_name && a != cylinder_name {
                adjacent.insert(a);
            }
        }
    }
    if adjacent.iter().any(|name| !unique(name)) {
        return Err(bad(
            "The cylinder boundary labels are ambiguous in this body; no lead-in was cut.",
        ));
    }
    let items: Vec<Value> = faces
        .iter()
        .filter(|f| {
            f["name"]
                .as_str()
                .is_some_and(|name| adjacent.contains(name))
        })
        .filter_map(|f| f["index"].as_u64())
        .map(|index| json!({"type":"face","body":body,"index":index}))
        .collect();
    if items.is_empty() || items.len() > 500 {
        return Err(bad(
            "The selected cylinder has no verifiable planar entry boundary.",
        ));
    }
    host.run("select.set", json!({"items":items}))?;
    let exact = host.run("selection.get", json!({"detail":true}))?;
    let outward = axis.map(|x| if high { x } else { -x });
    fn vec3(v: &Value) -> Option<[f64; 3]> {
        let a = v.as_array().filter(|a| a.len() == 3)?;
        let mut r = [0.; 3];
        for (i, x) in a.iter().enumerate() {
            r[i] = x.as_f64().filter(|x| x.is_finite())?;
        }
        Some(r)
    }
    let free = exact["items"].as_array().is_some_and(|faces| {
        faces.iter().any(|f| {
            let s = &f["surface"];
            if s["type"] != "plane" {
                return false;
            }
            let Some(n) = vec3(&s["normal"]) else {
                return false;
            };
            let Some(p) = vec3(&s["point"]) else {
                return false;
            };
            let facing: f64 = n.iter().zip(outward).map(|(a, b)| a * b).sum();
            let plane_offset: f64 = (0..3).map(|i| (p[i] - mouth[i]) * axis[i]).sum();
            facing > 0.99 && plane_offset.abs() < 1e-5
        })
    });
    if !free {
        return Err(bad("The selected cylinder end is not a verified adjacent planar free hole mouth. Pick its opening end."));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn labels<'a>(names: &[&'a str]) -> BTreeSet<&'a str> {
        names.iter().copied().collect()
    }
    #[test]
    fn full_current_names_preserve_nested_legacy_and_unicode_labels() {
        let source = "F2:side";
        for other in [
            "F1:top",
            "F3:blend(F1:bottom|F2:side)",
            "F4:blend(F1:top|F3:blend(F1:bottom|F2:side))",
            "F3:blend:F1:bottom|F2:side",
            "F3:blend(F1:底面|F2:side)",
        ] {
            let known = labels(&[source, other]);
            for edge in [
                format!("{source}|{other}"),
                format!("{other}|{source}"),
                format!("{source}|{other}~2"),
            ] {
                let pair = current_pair(&edge, &known).unwrap().unwrap();
                assert!(pair.0 == other || pair.1 == other);
                assert!(pair.0 == source || pair.1 == source);
            }
        }
    }
    #[test]
    fn pipe_inside_source_label_and_unrelated_substrings_are_not_split() {
        let source = "F3:blend(F1:bottom|F2:side)";
        let other = "F1:top";
        let known = labels(&[source, other]);
        assert!(current_pair(&format!("{source}|{other}"), &known)
            .unwrap()
            .is_some());
        for edge in [
            source.to_owned(),
            "F22:side|F1:top".into(),
            format!("prefix{source}|{other}"),
        ] {
            assert_eq!(current_pair(&edge, &known), Ok(None));
        }
    }
    #[test]
    fn complete_raw_face_suffix_precedes_repeated_edge_suffix() {
        let known = labels(&["Cylinder", "Plane", "Plane~2"]);
        assert_eq!(
            current_pair("Cylinder|Plane~2", &known),
            Ok(Some(("Cylinder".into(), "Plane~2".into())))
        );
        assert_eq!(
            current_pair("Cylinder|Plane~2~3", &known),
            Ok(Some(("Cylinder".into(), "Plane~2".into())))
        );
        assert_eq!(
            current_pair("Cylinder|Plane~7", &known),
            Ok(Some(("Cylinder".into(), "Plane".into())))
        );
        assert_eq!(current_pair("Cylinder|Plane~x", &known), Ok(None));
    }
    #[test]
    fn multiple_complete_pair_decompositions_are_still_refused() {
        let known = labels(&["a", "b|c", "a|b", "c"]);
        assert!(current_pair("a|b|c", &known).is_err());
    }
}
