//! Mocked host: a closed mesh box [0,40]×[0,20]×[0,10] whose sections are computed exactly.
use serde_json::{json, Value};
use solidcraft_stl2sketch::{execute, geom::*, Error, Runner};

const LO: V3 = [0.0, 0.0, 0.0];
const HI: V3 = [40.0, 20.0, 10.0];

#[derive(Default)]
struct BoxHost {
    next: u64,
    active: Option<u64>,
    sketches: Vec<(u64, V3, V3, V3, String, Vec<Value>)>,
    calls: Vec<String>,
    brep: bool,
    taken: Vec<String>,
}

fn section(o: V3, x: V3, y: V3) -> Vec<Value> {
    let n = cross(x, y);
    let mut pts: Vec<[f64; 2]> = Vec::new();
    let corners: Vec<V3> = (0..8)
        .map(|i| {
            [
                if i & 1 == 0 { LO[0] } else { HI[0] },
                if i & 2 == 0 { LO[1] } else { HI[1] },
                if i & 4 == 0 { LO[2] } else { HI[2] },
            ]
        })
        .collect();
    for i in 0..8 {
        for b in [1, 2, 4] {
            let j = i | b;
            if j == i {
                continue;
            }
            let (a, c) = (corners[i], corners[j]);
            let (da, dc) = (dot(n, a) - dot(n, o), dot(n, c) - dot(n, o));
            if (da > 0.0) != (dc > 0.0) {
                let t = da / (da - dc);
                let p = add(a, add(c, a, -1.0), t);
                let r = add(p, o, -1.0);
                pts.push([dot(r, x), dot(r, y)]);
            }
        }
    }
    let cx = pts.iter().map(|p| p[0]).sum::<f64>() / pts.len() as f64;
    let cy = pts.iter().map(|p| p[1]).sum::<f64>() / pts.len() as f64;
    pts.sort_by(|a, b| {
        (a[1] - cy)
            .atan2(a[0] - cx)
            .total_cmp(&(b[1] - cy).atan2(b[0] - cx))
    });
    (0..pts.len())
        .map(|i| {
            json!({"type": "line", "construction": false,
                   "start_at": pts[i], "end_at": pts[(i + 1) % pts.len()]})
        })
        .collect()
}

fn v3(v: &Value) -> V3 {
    let a = v.as_array().unwrap();
    [
        a[0].as_f64().unwrap(),
        a[1].as_f64().unwrap(),
        a[2].as_f64().unwrap(),
    ]
}

impl Runner for BoxHost {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Error> {
        self.calls.push(command.to_string());
        match command {
            "document.inspect" => Ok(
                json!({"timeline": self.taken.iter().map(|n| json!({"name": n})).collect::<Vec<_>>()}),
            ),
            "model.faces" => Ok(if self.brep {
                json!({"faces": [{"index": 4, "exact": true, "plane_normal": [0, 0, 1]}]})
            } else {
                json!({"faces": [{"index": 0, "exact": false, "plane_normal": null}]})
            }),
            "sketch.create" => {
                self.next += 1;
                let id = self.next;
                let pl = &args["plane"];
                if pl.get("face").is_some() {
                    self.sketches.push((id, LO, LO, LO, "face".into(), vec![]));
                } else {
                    self.sketches.push((
                        id,
                        v3(&pl["origin"]),
                        v3(&pl["x_dir"]),
                        v3(&pl["y_dir"]),
                        args["name"].as_str().unwrap_or("").into(),
                        vec![],
                    ));
                }
                self.active = Some(id);
                Ok(json!({"sketch": id}))
            }
            "sketch.fit_curves_to_section" => {
                let id = self.active.unwrap();
                let s = self.sketches.iter_mut().find(|s| s.0 == id).unwrap();
                s.5 = section(s.1, s.2, s.3);
                let n = s.5.len();
                Ok(json!({"curves": (0..n).map(|i| format!("l{i}")).collect::<Vec<_>>()}))
            }
            "sketch.inspect" => {
                let id = args["sketch"].as_u64().unwrap();
                let s = self.sketches.iter().find(|s| s.0 == id).unwrap();
                Ok(
                    json!({"curves": s.5, "profiles": if s.5.is_empty() { json!([]) } else { json!([{}]) }}),
                )
            }
            "sketch.replace" => {
                let from = args["from"].as_u64().unwrap();
                let curves = self
                    .sketches
                    .iter()
                    .find(|s| s.0 == from)
                    .unwrap()
                    .5
                    .clone();
                let to = args["sketch"].as_u64().unwrap();
                self.sketches.iter_mut().find(|s| s.0 == to).unwrap().5 = curves;
                Ok(json!({}))
            }
            "sketch.finish" => {
                self.active = None;
                Ok(json!({}))
            }
            "timeline.delete" => {
                let id = args["feature"].as_u64().unwrap();
                self.sketches.retain(|s| s.0 != id);
                Ok(json!({}))
            }
            other => panic!("unexpected command {other}"),
        }
    }
}

fn pick(p: V3) -> Value {
    json!({"face": [{"type": "face", "body": "server", "index": 0, "point": p}]})
}

#[test]
fn every_side_of_the_box_gives_an_outward_sketch_on_the_side() {
    let cases: [(V3, V3, f64); 6] = [
        ([30.0, 10.0, 10.0], [0.0, 0.0, 1.0], 10.0),
        ([30.0, 12.0, 0.0], [0.0, 0.0, -1.0], 0.0),
        ([30.0, 0.0, 5.0], [0.0, -1.0, 0.0], 0.0),
        ([30.0, 20.0, 5.0], [0.0, 1.0, 0.0], 20.0),
        ([0.0, 7.0, 3.0], [-1.0, 0.0, 0.0], 0.0),
        ([40.0, 7.0, 3.0], [1.0, 0.0, 0.0], 40.0),
    ];
    for (p, want, offset) in cases {
        let mut h = BoxHost::default();
        let out = execute(&mut h, "sketch-from-face", &pick(p)).unwrap();
        let n = v3(&out["normal"]);
        assert_eq!(n, want, "pick {p:?}");
        // Only the result survives: every probe and the section sketch are deleted.
        assert_eq!(h.sketches.len(), 1, "pick {p:?}");
        let (_, o, x, y, name, curves) = &h.sketches[0];
        assert_eq!(name, "STL2SKETCH server");
        assert_eq!(cross(*x, *y), want);
        assert!(
            (dot(*o, want) - offset).abs() < 1e-12,
            "sketch lies on the side"
        );
        assert_eq!(curves.len(), 4, "a rectangle");
        assert_eq!(out["curves"], 4);
    }
}

#[test]
fn sketch_name_and_depth_are_taken() {
    let mut h = BoxHost::default();
    let mut params = pick([30.0, 10.0, 10.0]);
    params["name"] = json!("Deckel");
    params["inset"] = json!(0.5);
    let out = execute(&mut h, "sketch-from-face", &params).unwrap();
    assert_eq!(out["name"], "Deckel");
    assert_eq!(out["section_depth_mm"], 0.5);
}

#[test]
fn bad_inputs_are_refused_before_any_command() {
    for params in [
        json!({}),
        json!({"face": []}),
        json!({"face": [{"type": "edge", "body": "b", "point": [0, 0, 0]}]}),
        json!({"face": [{"type": "face", "body": "b"}]}),
        {
            let mut p = pick([1.0, 1.0, 10.0]);
            p["inset"] = json!(0);
            p
        },
        {
            let mut p = pick([1.0, 1.0, 10.0]);
            p["inset"] = json!(50);
            p
        },
    ] {
        let mut h = BoxHost::default();
        assert!(
            execute(&mut h, "sketch-from-face", &params).is_err(),
            "{params}"
        );
        assert!(h.calls.is_empty(), "{params}");
    }
}

#[test]
fn solid_flat_face_uses_native_face_sketch() {
    let mut h = BoxHost {
        brep: true,
        ..Default::default()
    };
    let params =
        json!({"face": [{"type": "face", "body": "Body1", "index": 4, "point": [1, 1, 10]}]});
    let out = execute(&mut h, "sketch-from-face", &params).unwrap();
    assert_eq!(out["source"], "solid");
    assert_eq!(
        h.calls,
        [
            "model.faces",
            "document.inspect",
            "sketch.create",
            "sketch.finish"
        ]
    );
}

#[test]
fn unknown_entry_is_refused() {
    let mut h = BoxHost::default();
    assert!(execute(&mut h, "nope", &pick([1.0, 1.0, 10.0])).is_err());
}

#[test]
fn default_name_gets_a_free_number_and_taken_typed_name_is_refused() {
    let mut h = BoxHost {
        taken: vec!["STL2SKETCH server".into(), "STL2SKETCH server 2".into()],
        ..Default::default()
    };
    let out = execute(&mut h, "sketch-from-face", &pick([30.0, 10.0, 10.0])).unwrap();
    assert_eq!(out["name"], "STL2SKETCH server 3");
    let mut h = BoxHost {
        taken: vec!["Deckel".into()],
        ..Default::default()
    };
    let mut params = pick([30.0, 10.0, 10.0]);
    params["name"] = json!("Deckel");
    assert!(execute(&mut h, "sketch-from-face", &params).is_err());
    assert!(
        !h.calls.iter().any(|c| c == "sketch.create"),
        "refused before any change"
    );
}
