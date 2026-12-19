//! Pure-geometry contracts; the host flow is covered by cli-tests/ on the real SolidCraft.
use serde_json::json;
use solidcraft_hole_plugs::{geom::Curve, *};

fn square(x0: f64, y0: f64, s: f64) -> Vec<Curve> {
    let p = [[x0, y0], [x0 + s, y0], [x0 + s, y0 + s], [x0, y0 + s]];
    (0..4)
        .map(|i| Curve::Line {
            a: p[i],
            b: p[(i + 1) % 4],
        })
        .collect()
}

fn lp(curves: Vec<Curve>) -> Loop {
    let circle = match curves.as_slice() {
        [Curve::Circle { c, r }] => Some((*c, *r)),
        _ => None,
    };
    Loop {
        ids: vec![],
        connected: true,
        polygon: chain_polygon(&curves),
        circle,
    }
}

#[test]
fn holes_are_loops_inside_an_odd_number_of_others() {
    let outer = lp(square(0.0, 0.0, 100.0));
    let hole = lp(square(10.0, 10.0, 30.0));
    let island = lp(vec![Curve::Circle {
        c: [25.0, 25.0],
        r: 5.0,
    }]);
    let round = lp(vec![Curve::Circle {
        c: [70.0, 70.0],
        r: 4.0,
    }]);
    let holes = hole_loops(&[outer, hole.clone(), island, round.clone()], [5.0, 5.0]);
    assert_eq!(holes, vec![hole, round]);
}

#[test]
fn outlines_count_as_holes_when_the_outer_outline_is_open() {
    // A frame whose outer outline does not close in the section: the two openings are the only
    // loops and the pick lies in neither.
    let a = lp(square(10.0, 10.0, 30.0));
    let b = lp(square(50.0, 10.0, 30.0));
    let holes = hole_loops(&[a.clone(), b.clone()], [45.0, 45.0]);
    assert_eq!(holes, vec![a, b]);
}

#[test]
fn chaining_handles_reversed_and_shuffled_curves() {
    let mut s = square(0.0, 0.0, 10.0);
    s.swap(1, 3);
    if let Curve::Line { a, b } = &mut s[2] {
        std::mem::swap(a, b);
    }
    let l = lp(s);
    assert!(l.contains([5.0, 5.0]));
    assert!(!l.contains([15.0, 5.0]));
    assert_eq!(l.polygon.first(), l.polygon.last());
}

#[test]
fn picks_choose_holes_by_inside_or_near_wall() {
    let a = lp(vec![Curve::Circle {
        c: [0.0, 0.0],
        r: 2.5,
    }]);
    let b = lp(vec![Curve::Circle {
        c: [10.0, 0.0],
        r: 2.5,
    }]);
    let holes = [a, b];
    assert_eq!(select_holes(&holes, &[[10.0, 2.6]]).unwrap(), vec![1]);
    assert_eq!(
        select_holes(&holes, &[[0.1, 0.0], [0.0, 0.0]]).unwrap(),
        vec![0]
    );
    assert!(select_holes(&holes, &[[5.0, 0.0]]).is_err());
}

#[test]
fn rows_group_staggered_holes() {
    let mut holes = Vec::new();
    for row in 0..3 {
        for col in 0..10 {
            let x = col as f64 * 6.0 + if row % 2 == 1 { 3.0 } else { 0.0 };
            holes.push(lp(vec![Curve::Circle {
                c: [x, row as f64 * 5.2],
                r: 2.5,
            }]));
        }
    }
    let which: Vec<usize> = (0..holes.len()).collect();
    let lines = depth_lines(&holes, &which);
    assert_eq!(lines.len(), 3);
    assert!(lines.iter().all(|l| l.0 == 1 && l.2.len() == 10));
}

#[test]
fn depth_reads_blind_floor_and_through_wall() {
    // Cross section of a plate 8 thick with a blind hole (u 7.5..12.5, 5 deep) and a through hole
    // (u 20..25); v = 0 is the side, material below.
    let pts = [
        [0.0, 0.0],
        [7.5, 0.0],
        [7.5, -5.0],
        [12.5, -5.0],
        [12.5, 0.0],
        [20.0, 0.0],
        [20.0, -8.0],
        [0.0, -8.0],
        [0.0, 0.0],
    ];
    let mut curves: Vec<Curve> = pts
        .windows(2)
        .map(|w| Curve::Line { a: w[0], b: w[1] })
        .collect();
    let right = [
        [25.0, 0.0],
        [40.0, 0.0],
        [40.0, -8.0],
        [25.0, -8.0],
        [25.0, 0.0],
    ];
    curves.extend(right.windows(2).map(|w| Curve::Line { a: w[0], b: w[1] }));
    let blind = depth_from_section(&curves, (7.5, 12.5)).unwrap();
    assert!((blind - 5.0).abs() < 1e-9);
    let through = depth_from_section(&curves, (20.0, 25.0)).unwrap();
    assert!((through - 8.0).abs() < 1e-9);
}

#[test]
fn through_depth_ignores_a_rounded_edge() {
    // Wall 0..10 beside a through opening 10..30, 50 deep, its top edge rounded (r 0.5).
    let mut curves = vec![
        Curve::Line {
            a: [0.0, 0.0],
            b: [9.5, 0.0],
        },
        Curve::Arc {
            c: [9.5, -0.5],
            r: 0.5,
            start: [10.0, -0.5],
            end: [9.5, 0.0],
        },
        Curve::Line {
            a: [10.0, -0.5],
            b: [10.0, -50.0],
        },
        Curve::Line {
            a: [10.0, -50.0],
            b: [0.0, -50.0],
        },
        Curve::Line {
            a: [0.0, -50.0],
            b: [0.0, 0.0],
        },
    ];
    curves.push(Curve::Line {
        a: [30.0, 0.0],
        b: [30.0, -50.0],
    });
    let d = depth_from_section(&curves, (10.0, 30.0)).unwrap();
    assert!((d - 50.0).abs() < 1e-9, "{d}");
}

#[test]
fn inputs_default_and_validate() {
    let face = json!([{"type": "face", "body": "B", "index": 0, "point": [1, 2, 3]}]);
    let i = parse_inputs(&json!({"face": face})).unwrap();
    assert_eq!(i.clearance, DEFAULT_CLEARANCE);
    assert_eq!(i.depth, None);
    assert!(i.holes.is_empty());
    let i = parse_inputs(&json!({"face": face, "depth": 4, "clearance": "0.3 mm"})).unwrap();
    assert_eq!(i.depth, Some(4.0));
    assert_eq!(i.clearance, 0.3);
    assert!(parse_inputs(&json!({"face": face, "clearance": -1})).is_err());
    let other = json!([{"type": "face", "body": "C", "index": 0, "point": [0, 0, 0]}]);
    assert!(parse_inputs(&json!({"face": face, "holes": other})).is_err());
    assert!(parse_inputs(&json!({})).is_err());
}

#[test]
fn free_names_count_up() {
    let taken = vec!["Hole plugs".to_string(), "Hole plugs 2".to_string()];
    assert_eq!(
        free_name("Hole plugs", &taken, " ").unwrap(),
        "Hole plugs 3"
    );
    assert_eq!(
        free_name("plug_clearance", &[], "_").unwrap(),
        "plug_clearance"
    );
}

#[test]
fn through_depth_from_open_walls() {
    // Two walls of a through opening that the section leaves open at the far end (no bottom line).
    let curves = vec![
        Curve::Line {
            a: [10.0, -0.5],
            b: [10.0, -196.0],
        },
        Curve::Line {
            a: [30.0, -196.0],
            b: [30.0, -0.5],
        },
    ];
    let d = depth_from_section(&curves, (10.0, 30.0)).unwrap();
    assert!((d - 196.0).abs() < 1e-9, "{d}");
}

#[test]
fn narrow_necks_are_found() {
    let wide = lp(square(0.0, 0.0, 10.0));
    assert!(wide.wider_than(0.3));
    let p = [[0.0, 0.0], [10.0, 0.0], [10.0, 0.5], [0.0, 0.5]];
    let slot: Vec<Curve> = (0..4)
        .map(|i| Curve::Line {
            a: p[i],
            b: p[(i + 1) % 4],
        })
        .collect();
    assert!(!lp(slot).wider_than(0.3));
}

#[test]
fn loops_are_connected_only_when_curves_share_end_points() {
    let line = |id: &str, a: &str, b: &str| IdCurve {
        id: id.into(),
        curve: Curve::Line {
            a: [0.0, 0.0],
            b: [1.0, 0.0],
        },
        ends: vec![a.into(), b.into()],
    };
    let shared = [
        line("l1", "p1", "p2"),
        line("l2", "p2", "p3"),
        line("l3", "p3", "p1"),
    ];
    assert!(ends_connected(&shared.iter().collect::<Vec<_>>()));
    // Deep sections give each curve its own end points: they touch but do not share ids.
    let loose = [
        line("l1", "p1", "p2"),
        line("l2", "p3", "p4"),
        line("l3", "p5", "p6"),
    ];
    assert!(!ends_connected(&loose.iter().collect::<Vec<_>>()));
}
