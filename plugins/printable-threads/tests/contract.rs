use serde_json::{json, Value};
use solidcraft_printable_threads::{execute, Error, Runner};

fn cylinder(body: &str, index: u64, origin_x: f64, radius: f64, z: f64) -> Value {
    json!({"kind":"face","body":body,"index":index,"point":[origin_x+radius,0,z],
        "name":format!("cylinder_{index}"),"name_exact":true,"surface":{"type":"cylinder","radius":radius,"origin":[origin_x,0,0],"axis":[0,0,1]}})
}

struct Host {
    selection: Value,
    internal: bool,
    calls: Vec<(String, Value)>,
    next_feature: u64,
    resolved_body: Option<String>,
    resolved_pitch: Option<f64>,
    free_mouth: bool,
    current_detail: Option<Value>,
    duplicate_name: Option<String>,
}
impl Host {
    fn new(internal: bool) -> Self {
        Self {
            selection: json!({"items":[cylinder("Part",1,0.0,30.0,2.0)]}),
            internal,
            calls: Vec::new(),
            next_feature: 10,
            resolved_body: None,
            resolved_pitch: None,
            free_mouth: true,
            current_detail: None,
            duplicate_name: None,
        }
    }
    fn calls_to(&self, command: &str) -> Vec<&Value> {
        self.calls
            .iter()
            .filter(|(id, _)| id == command)
            .map(|(_, args)| args)
            .collect()
    }
    fn edits(&self) -> Vec<&str> {
        self.calls
            .iter()
            .filter(|(id, _)| {
                matches!(
                    id.as_str(),
                    "solid.thread"
                        | "solid.offset_face"
                        | "solid.cone"
                        | "timeline.delete"
                        | "timeline.redefine"
                )
            })
            .map(|(id, _)| id.as_str())
            .collect()
    }
    fn point_face(&self, point: &Value) -> Value {
        let p = point.as_array().expect("mock point is a vector");
        let x = p[0].as_f64().expect("mock x");
        self.selection["items"]
            .as_array()
            .expect("mock selection")
            .iter()
            .filter(|item| item["surface"]["type"] == "cylinder")
            .min_by(|a, b| {
                let ax = a["point"][0].as_f64().expect("mock source x");
                let bx = b["point"][0].as_f64().expect("mock source x");
                (ax - x).abs().total_cmp(&(bx - x).abs())
            })
            .expect("mock cylindrical source")
            .clone()
    }
    fn evaluated(expression: &str) -> Value {
        match expression {
            "ThreadLength / 2" => json!({"ok":true,"value":12.0,"references":["ThreadLength"]}),
            "LeadDepth" => json!({"ok":true,"value":0.8,"references":["LeadDepth"]}),
            "Diameter" => json!({"ok":true,"value":60.0,"references":["Diameter"]}),
            "Pitch" => json!({"ok":true,"value":3.0,"references":["Pitch"]}),
            "Clearance" => json!({"ok":true,"value":0.35,"references":["Clearance"]}),
            _ => json!({"ok":false,"error":format!("unknown parameter `{expression}`")}),
        }
    }
    fn native_mm(value: &Value) -> f64 {
        if let Some(n) = value.as_f64() {
            return n;
        }
        let text = value.as_str().expect("mock native expression");
        if let Ok(n) = text.trim().trim_end_matches("mm").trim().parse::<f64>() {
            return n;
        }
        Self::evaluated(text)["value"]
            .as_f64()
            .expect("known mock expression")
    }
}
impl Runner for Host {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Error> {
        self.calls.push((command.into(), args.clone()));
        Ok(match command {
            "selection.get" => self
                .current_detail
                .clone()
                .unwrap_or_else(|| self.selection.clone()),
            "document.inspect" => {
                let identities:Vec<Value>=self.selection["items"].as_array().expect("mock selection")
                    .iter().map(|item|json!({"type":item["kind"],"body":item["body"],"index":item["index"],"point":item["point"]})).collect();
                json!({"selection":identities})
            }
            "expr.evaluate" => {
                Self::evaluated(args["expression"].as_str().expect("expression string"))
            }
            "select.set" => {
                let selected = args["items"].as_array().expect("selected face list");
                let details: Vec<Value> = selected.iter().map(|item| {
                    if let Some(index) = item["index"].as_u64() {
                        if let Some(source) = self.selection["items"].as_array().expect("source list").iter().find(|source| source["index"] == index && source["body"] == item["body"]) { return source.clone(); }
                    }
                    if item["point"].is_array() {
                        return self.point_face(&item["point"]);
                    }
                    let index=item["index"].as_u64().expect("mock planar face index");
                    let p = json!([35,0,if index==100 {20} else {0}]);
                    let high = p[2].as_f64().unwrap_or(0.0) > 10.0;
                    // An unrelated plane is deliberately free-facing even when the
                    // adjacent cylinder bottom is blind. Adjacency must exclude it.
                    let facing = if self.free_mouth || index==101 {1.0} else {-1.0};
                    let normal_z = if high {1.0} else {-1.0} * facing;
                    json!({"kind":"face","body":item["body"],"index":index,"point":p,
                        "normal":[0,0,normal_z],"surface":{"type":"plane","normal":[0,0,normal_z],"point":p}})
                }).collect();
                self.current_detail = Some(json!({"count":details.len(),"items":details}));
                json!({"selected":selected.len()})
            }
            "solid.thread" => {
                assert_eq!(
                    args["modeled"], false,
                    "only final redefine models the thread"
                );
                assert!(
                    args.get("tip").is_none(),
                    "native cosmetic probes cannot receive a modelled lead-in"
                );
                assert!(args.get("chamfer_depth").is_none());
                let source = self.point_face(&args["face"]);
                let origin = source["surface"]["origin"].clone();
                let designation = args["designation"].as_str().expect("designation");
                let pitch = designation
                    .rsplit('x')
                    .next()
                    .expect("pitch part")
                    .parse::<f64>()
                    .expect("numeric pitch");
                let length = args
                    .get("length")
                    .map(Self::native_mm)
                    .unwrap_or(20.0)
                    .min(20.0);
                let from_high = args.get("from").and_then(|p| p[2].as_f64()).unwrap_or(0.0) > 10.0;
                let (start, end) = if from_high {
                    (20.0 - length, 20.0)
                } else {
                    (0.0, length)
                };
                let feature = self.next_feature;
                self.next_feature += 1;
                json!({"feature":feature,"thread":{"body":self.resolved_body.as_deref().unwrap_or(source["body"].as_str().expect("source body")),
                    "internal":self.internal,"pitch":self.resolved_pitch.unwrap_or(pitch),"axis":[0,0,1],"axis_point":origin,
                    "start":start,"end":end,"designation":designation}})
            }
            "timeline.redefine" => json!({"feature":args["feature"]}),
            "solid.cone" => {
                let feature = self.next_feature;
                self.next_feature += 1;
                json!({"feature":feature})
            }
            "model.edges" => {
                let edges: Vec<Value> = self.selection["items"]
                    .as_array()
                    .expect("mock sources")
                    .iter()
                    .filter_map(|source| source["name"].as_str())
                    .flat_map(|name| {
                        [
                            json!({"name":format!("{name}|plane_low")}),
                            json!({"name":format!("{name}|plane_high~2")}),
                        ]
                    })
                    .collect();
                json!({"edges":edges})
            }
            "model.faces" => {
                let mut seen = std::collections::BTreeSet::new();
                let mut faces:Vec<Value>=self.selection["items"].as_array().expect("mock sources").iter()
                    .filter(|source|source["body"]==args["body"])
                    .filter(|source|seen.insert(source["index"].as_u64()))
                    .map(|source|json!({"index":source["index"],"name":source["name"],"exact":source["name_exact"],"cylinder":{"radius":source["surface"]["radius"]}})).collect();
                faces.extend([
                    json!({"index":99,"name":"plane_low","exact":true}),
                    json!({"index":100,"name":"plane_high","exact":true}),
                    json!({"index":101,"name":"unrelated_free_plane","exact":true}),
                ]);
                if let Some(name) = &self.duplicate_name {
                    faces.push(json!({"index":102,"name":name,"exact":false}));
                }
                json!({"faces":faces})
            }
            "select.clear" => {
                self.current_detail = Some(json!({"count":0,"items":[]}));
                json!({"selected":0})
            }
            _ => json!({}),
        })
    }
}

#[test]
fn missing_wrong_and_mixed_selection_are_rejected_before_edits() {
    for selection in [
        json!({"items":[]}),
        json!({"items":[{"kind":"edge"}]}),
        json!({"items":[{"kind":"face","surface":{"type":"plane"}}]}),
        json!({"items":[cylinder("Part",1,0.0,30.0,2.0),{"kind":"edge"}]}),
    ] {
        let mut h = Host::new(true);
        h.selection = selection;
        assert!(execute(&mut h, "internal", &json!({})).is_err());
        assert!(h.edits().is_empty());
    }
}

#[test]
fn default_internal_uses_successful_radial_print_calibration_and_models_one_feature() {
    let mut h = Host::new(true);
    let result = execute(&mut h, "internal", &json!({})).unwrap();
    assert_eq!(result["count"], 1);
    let result = &result["threads"][0];
    assert_eq!(result["radial_clearance_mm"], 0.35);
    assert_eq!(result["effective_designation"], "M60.7x3");
    assert_eq!(result["pitch_mm"], 3.0);
    assert_eq!(
        h.calls_to("solid.thread").len(),
        2,
        "original whole-face probe plus final native feature"
    );
    assert_eq!(
        h.calls_to("timeline.delete").len(),
        1,
        "remove temporary original probe"
    );
    let modeled = h.calls_to("timeline.redefine");
    assert_eq!(modeled.len(), 1);
    assert_eq!(modeled[0]["params"]["modeled"], true);
    assert_eq!(modeled[0]["params"]["designation"], "M60.7x3");
    assert_eq!(modeled[0]["params"]["length"], "20 mm");
}

#[test]
fn ordinary_external_default_keeps_nominal_diameter_and_has_no_offset() {
    let mut h = Host::new(false);
    let output = execute(&mut h, "external", &json!({})).unwrap();
    assert_eq!(output["threads"][0]["effective_designation"], "M60x3");
    assert_eq!(output["threads"][0]["radial_clearance_mm"], 0.0);
    assert!(h.calls_to("solid.offset_face").is_empty());
}

#[test]
fn external_clearance_offsets_only_selected_body_and_relocates_the_thread_pick() {
    let mut h = Host::new(false);
    execute(&mut h, "external", &json!({"clearance":"0.25"})).unwrap();
    let offsets = h.calls_to("solid.offset_face");
    assert_eq!(offsets.len(), 1);
    assert_eq!(offsets[0]["body"], "Part");
    assert_eq!(Host::native_mm(&offsets[0]["distance"]), -0.25);
    let probes = h.calls_to("solid.thread");
    assert_eq!(probes[1]["face"], json!([29.75, 0.0, 2.0]));
    assert_eq!(probes[1]["designation"], "M59.5x3");
}

#[test]
fn internal_small_size_prepares_the_whole_bore_to_shifted_minor_radius() {
    let mut h = Host::new(true);
    h.selection = json!({"items":[cylinder("Part",1,0.0,3.0,2.0)]});
    let result = execute(
        &mut h,
        "internal",
        &json!({"diameter":"6","pitch":"1","clearance":"0.35"}),
    )
    .unwrap();
    let target_radius = 6.7 / 2.0 - 5.0 * 3.0_f64.sqrt() / 16.0;
    let offsets = h.calls_to("solid.offset_face");
    assert_eq!(offsets.len(), 1);
    assert!((Host::native_mm(&offsets[0]["distance"]) - (3.0 - target_radius)).abs() < 1e-12);
    assert_eq!(result["threads"][0]["blank_prepared"], true);
    let probes = h.calls_to("solid.thread");
    assert!((probes[1]["face"][0].as_f64().unwrap() - target_radius).abs() < 1e-12);
    assert_eq!(probes[1]["designation"], "M6.7x1");
}

#[test]
fn exact_effective_minor_bore_does_not_need_preparation() {
    let mut h = Host::new(true);
    let radius = 60.7 / 2.0 - 5.0 * 3.0_f64.sqrt() / 16.0 * 3.0;
    h.selection = json!({"items":[cylinder("Part",1,0.0,radius,2.0)]});
    let output = execute(&mut h, "internal", &json!({})).unwrap();
    assert_eq!(output["threads"][0]["blank_prepared"], false);
    assert!(h.calls_to("solid.offset_face").is_empty());
}

#[test]
fn two_distinct_faces_are_processed_but_a_duplicate_pick_is_processed_once() {
    let first = cylinder("Part", 1, 0.0, 30.0, 2.0);
    let second = cylinder("Part", 2, 80.0, 30.0, 2.0);
    let mut h = Host::new(true);
    h.selection = json!({"items":[first.clone(),second,first]});
    let output = execute(&mut h, "internal", &json!({})).unwrap();
    assert_eq!(output["count"], 2);
    assert_eq!(h.calls_to("timeline.redefine").len(), 2);
    assert_eq!(h.calls_to("timeline.delete").len(), 2);
    assert_eq!(output["threads"][0]["source_face_index"], 1);
    assert_eq!(output["threads"][1]["source_face_index"], 2);
}

#[test]
fn expression_length_is_preserved_but_diameter_pitch_and_clearance_are_snapshots() {
    let mut h = Host::new(true);
    let output=execute(&mut h,"internal",&json!({"diameter":"Diameter","pitch":"Pitch","clearance":"Clearance","length":"ThreadLength / 2"})).unwrap();
    let modeled = h.calls_to("timeline.redefine");
    assert_eq!(modeled[0]["params"]["length"], "ThreadLength / 2");
    assert_eq!(modeled[0]["params"]["designation"], "M60.7x3");
    assert_eq!(output["threads"][0]["actual_length_mm"], 12.0);
    assert!(output["threads"][0]["notes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v.as_str().unwrap().contains("fixed")));
    assert_eq!(h.calls_to("expr.evaluate").len(), 4);
}

#[test]
fn automatic_nominal_diameter_and_coarse_pitch_are_explicit_suggestions() {
    let mut h = Host::new(true);
    let output = execute(
        &mut h,
        "internal",
        &json!({"diameter":"auto","pitch":"auto","length":"auto","clearance":"auto"}),
    )
    .unwrap();
    assert_eq!(output["threads"][0]["nominal_diameter_mm"], 60.0);
    assert_eq!(
        output["threads"][0]["pitch_mm"], 5.5,
        "coarse M60 differs from the user's M60x3 fine thread"
    );
    assert_eq!(output["threads"][0]["radial_clearance_mm"], 0.35);
    assert!(h
        .calls_to("solid.thread")
        .iter()
        .all(|p| p.get("length").is_none()));
    let notes = output["threads"][0]["notes"].as_array().unwrap();
    assert!(notes
        .iter()
        .any(|n| n.as_str().unwrap().contains("not a tap-drill")));
    assert!(notes.iter().any(|n| n
        .as_str()
        .unwrap()
        .contains("Only M60x3 has been print-tested")));
}

#[test]
fn custom_diameter_keeps_its_size_with_a_coarse_rule_pitch() {
    let mut h = Host::new(true);
    h.selection = json!({"items":[cylinder("Part",1,0.0,7.2,2.0)]});
    let auto = execute(
        &mut h,
        "internal",
        &json!({"diameter":"auto","pitch":"auto"}),
    )
    .unwrap();
    assert_eq!(auto["threads"][0]["nominal_diameter_mm"], 14.4);
    assert_eq!(auto["threads"][0]["pitch_mm"], 2.0);
    let mut h = Host::new(true);
    h.selection = json!({"items":[cylinder("Part",1,0.0,7.2,2.0)]});
    let output = execute(
        &mut h,
        "internal",
        &json!({"diameter":"auto","pitch":"2.2"}),
    )
    .unwrap();
    assert_eq!(output["threads"][0]["nominal_diameter_mm"], 14.4);
    assert_eq!(output["threads"][0]["pitch_mm"], 2.2);
}

#[test]
fn suggestions_are_read_only_and_do_not_claim_detected_pitch() {
    let mut h = Host::new(true);
    let output = execute(&mut h, "suggest", &json!({"kind":"internal"})).unwrap();
    assert_eq!(output["suggestions"][0]["coarse_pitch_suggestion_mm"], 5.5);
    assert!(h.edits().is_empty());
    assert!(
        h.calls
            .iter()
            .all(|(command, _)| matches!(command.as_str(), "document.inspect" | "model.faces")),
        "the read entry cannot invoke selection.get in this host"
    );
    assert!(output["notes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v.as_str().unwrap().contains("not detected thread pitch")));
}

#[test]
fn invalid_parameters_and_expression_errors_are_refused_before_any_edits() {
    for params in [
        json!({"diameter":-1}),
        json!({"pitch":0}),
        json!({"length":null}),
        json!({"clearance":-0.1}),
        json!({"length":"MissingParameter"}),
        json!({"diameter":2,"pitch":3}),
        json!({"clearance":31}),
        json!({"diameter":1e308,"clearance":1e308}),
        json!({"lead_in":true,"lead_depth":100}),
    ] {
        let mut h = Host::new(false);
        assert!(execute(&mut h, "external", &params).is_err(), "{params}");
        assert!(h.edits().is_empty(), "{params}");
    }
    let mut h = Host::new(true);
    assert!(execute(&mut h, "internal", &json!({"unknown":1})).is_err());
    assert!(h.calls.is_empty());
}

#[test]
fn wrong_side_body_or_unconfirmed_pitch_prevent_final_modelling() {
    for (internal, body, pitch) in [
        (false, None, None),
        (true, Some("OtherPart".into()), None),
        (true, None, Some(2.0)),
    ] {
        let mut h = Host::new(internal);
        h.resolved_body = body;
        h.resolved_pitch = pitch;
        assert!(execute(&mut h, "internal", &json!({})).is_err());
        assert_eq!(h.calls_to("solid.thread").len(), 1);
        assert!(h.calls_to("timeline.redefine").is_empty());
        assert!(h.calls_to("solid.offset_face").is_empty());
    }
}

#[test]
fn external_lead_parameters_are_added_only_to_modelled_redefinition() {
    let mut h = Host::new(false);
    let output = execute(
        &mut h,
        "external",
        &json!({"lead_in":true,"lead_depth":"LeadDepth"}),
    )
    .unwrap();
    assert_eq!(output["threads"][0]["lead_in"], true);
    let modeled = h.calls_to("timeline.redefine");
    assert_eq!(modeled[0]["params"]["tip"], "start");
    assert_eq!(modeled[0]["params"]["chamfer_depth"], "LeadDepth");
    assert_eq!(modeled[0]["params"]["chamfer_angle"], "45 deg");
    assert!(h.calls_to("solid.cone").is_empty());
}

#[test]
fn internal_lead_is_a_bounded_conical_cut_after_native_thread_modelling() {
    let mut h = Host::new(true);
    let output = execute(
        &mut h,
        "internal",
        &json!({"lead_in":true,"lead_depth":"LeadDepth"}),
    )
    .unwrap();
    assert_eq!(output["threads"][0]["lead_depth_mm"], 0.8);
    let cone = h.calls_to("solid.cone");
    assert_eq!(cone.len(), 1);
    assert_eq!(cone[0]["operation"], "cut");
    assert_eq!(cone[0]["targets"], json!(["Part"]));
    assert_eq!(cone[0]["height"], "LeadDepth");
    assert!(cone[0]["radius"].as_str().unwrap().contains("LeadDepth"));
    let modeled_index = h
        .calls
        .iter()
        .position(|(c, _)| c == "timeline.redefine")
        .unwrap();
    let cone_index = h.calls.iter().position(|(c, _)| c == "solid.cone").unwrap();
    assert!(modeled_index < cone_index);
}

#[test]
fn midpoint_lead_picks_and_nonfree_internal_mouths_are_refused() {
    let mut h = Host::new(true);
    h.selection = json!({"items":[cylinder("Part",1,0.0,30.0,10.0)]});
    assert!(execute(&mut h, "internal", &json!({"lead_in":true})).is_err());
    assert!(h.calls_to("timeline.redefine").is_empty());
    let mut h = Host::new(true);
    h.free_mouth = false;
    assert!(execute(&mut h, "internal", &json!({"lead_in":true})).is_err());
    assert!(h.calls_to("solid.cone").is_empty());
    assert!(
        h.calls_to("timeline.redefine").is_empty(),
        "reject blind mouths before modelling"
    );
    let planar_query = h
        .calls_to("select.set")
        .into_iter()
        .find(|args| args["items"][0]["index"].is_number())
        .expect("adjacent plane query");
    assert!(
        planar_query["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["index"] != 101),
        "an unrelated coplanar free face cannot establish an entry mouth"
    );
}

#[test]
fn internal_lead_accepts_unique_current_labels_after_upstream_naming_stability_is_lost() {
    let mut h = Host::new(true);
    h.selection["items"][0]["name_exact"] = json!(false);
    let output = execute(&mut h, "internal", &json!({"lead_in":true})).unwrap();
    assert_eq!(output["threads"][0]["lead_in"], true);
    assert_eq!(h.calls_to("timeline.redefine").len(), 1);
    assert_eq!(h.calls_to("solid.cone").len(), 1);
}

#[test]
fn internal_lead_refuses_duplicate_current_cylinder_or_adjacent_face_labels() {
    for name in ["cylinder_1", "plane_low"] {
        let mut h = Host::new(true);
        h.duplicate_name = Some(name.into());
        let error = execute(&mut h, "internal", &json!({"lead_in":true})).unwrap_err();
        assert!(error.reason.contains("ambiguous"));
        assert!(h.calls_to("timeline.redefine").is_empty());
        assert!(h.calls_to("solid.cone").is_empty());
    }
}

#[test]
fn assembly_occurrences_and_oversized_selections_are_refused_before_editing() {
    let mut h = Host::new(true);
    h.selection["items"][0]["occurrence_path"] = json!([1, 2]);
    assert!(execute(&mut h, "internal", &json!({})).is_err());
    assert!(h.edits().is_empty());
    let mut h = Host::new(true);
    h.selection = json!({"items":(0..33).map(|index|cylinder("Part",index,0.0,30.0,2.0)).collect::<Vec<_>>()});
    assert!(execute(&mut h, "internal", &json!({})).is_err());
    assert!(h.edits().is_empty());
}

#[test]
fn small_pitch_auto_keeps_engagement_and_excessive_manual_clearance_is_refused() {
    let mut h = Host::new(true);
    h.selection["items"][0]["surface"]["radius"] = json!(1.0);
    h.selection["items"][0]["point"] = json!([1.0, 0.0, 2.0]);
    let result = execute(
        &mut h,
        "internal",
        &json!({"diameter":"2","pitch":"0.4","clearance":"auto"}),
    )
    .unwrap();
    let c = result["threads"][0]["radial_clearance_mm"]
        .as_f64()
        .unwrap();
    assert!((c - 5.0 * 3.0_f64.sqrt() / 32.0 * 0.4).abs() < 1e-12);
    let mut h = Host::new(true);
    let error = execute(
        &mut h,
        "internal",
        &json!({"diameter":"2","pitch":"0.4","clearance":"0.35"}),
    )
    .unwrap_err();
    assert_eq!(error.field, "clearance");
    assert!(h.edits().is_empty());
}

#[test]
fn unified_entry_detects_side_and_uses_separate_clearance_defaults() {
    for internal in [true, false] {
        let mut h = Host::new(internal);
        let output = execute(&mut h, "thread", &json!({})).unwrap();
        assert_eq!(
            output["threads"][0]["kind"],
            if internal { "internal" } else { "external" }
        );
        assert_eq!(
            output["threads"][0]["radial_clearance_mm"],
            if internal { 0.35 } else { 0.0 }
        );
        assert_eq!(output["threads"][0]["start_mode"], "Top");
        assert_eq!(output["threads"][0]["start_point"], json!([0.0, 0.0, 20.0]));
        assert_eq!(h.calls_to("timeline.redefine").len(), 1);
        assert_eq!(h.calls_to("timeline.delete").len(), 2);
    }
}
#[test]
fn unified_external_override_is_independent_of_internal_start() {
    let mut h = Host::new(false);
    let output = execute(
        &mut h,
        "thread",
        &json!({"start":"Top","external_start":"Bottom"}),
    )
    .unwrap();
    assert_eq!(output["threads"][0]["start_mode"], "Bottom");
    assert_eq!(output["threads"][0]["start_point"], json!([0.0, 0.0, 0.0]));
}

#[test]
fn unified_auto_sizing_preserves_an_explicit_length_limit() {
    let mut h = Host::new(true);
    let output = execute(&mut h, "thread", &json!({"sizing":"Auto","length":"5"})).unwrap();
    assert_eq!(output["threads"][0]["pitch_mm"], 5.5);
    assert_eq!(
        h.calls_to("timeline.redefine")[0]["params"]["length"],
        "5 mm"
    );
}
