//! Small vector maths and 2D sketch-curve helpers. No host access.

pub type V3 = [f64; 3];
pub type V2 = [f64; 2];

pub fn add(a: V3, b: V3, k: f64) -> V3 {
    [a[0] + k * b[0], a[1] + k * b[1], a[2] + k * b[2]]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn norm(a: V3) -> Option<V3> {
    let l = dot(a, a).sqrt();
    if l.is_finite() && l > 1e-12 {
        Some([a[0] / l, a[1] / l, a[2] / l])
    } else {
        None
    }
}

/// Snap a unit vector to the nearest world axis when it is within `tol` of it, so faces of a
/// CAD-made STL give exact XY/XZ/YZ-parallel sketches despite float noise.
pub fn snap_axis(n: V3, tol: f64) -> V3 {
    for i in 0..3 {
        if n[i].abs() >= 1.0 - tol {
            let mut s = [0.0; 3];
            s[i] = n[i].signum();
            return s;
        }
    }
    n
}

/// A right-handed sketch frame (x, y) whose normal x × y equals `n`. Horizontal faces get
/// x along world +X; other faces keep sketch y as "up" as far as possible.
pub fn frame_for(n: V3) -> Option<(V3, V3)> {
    let reference = if n[2].abs() > 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let x = norm(cross(reference, n))?;
    let y = cross(n, x);
    Some((x, y))
}

/// A sketch curve as `sketch.inspect` reports it, in sketch coordinates (mm).
#[derive(Debug, Clone, PartialEq)]
pub enum Curve {
    Line {
        a: V2,
        b: V2,
    },
    /// Counter-clockwise from `start` to `end`.
    Arc {
        c: V2,
        r: f64,
        start: V2,
        end: V2,
    },
    Circle {
        c: V2,
        r: f64,
    },
}

fn sub2(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn len2(a: V2) -> f64 {
    (a[0] * a[0] + a[1] * a[1]).sqrt()
}
fn angle_of(c: V2, p: V2) -> f64 {
    (p[1] - c[1]).atan2(p[0] - c[0])
}
/// CCW sweep from angle a0 to a1 in (0, 2π].
fn sweep(a0: f64, a1: f64) -> f64 {
    let tau = std::f64::consts::TAU;
    let mut s = (a1 - a0) % tau;
    if s <= 1e-12 {
        s += tau;
    }
    s
}
fn arc_contains(c: V2, start: V2, end: V2, p: V2) -> bool {
    let a0 = angle_of(c, start);
    sweep(a0, angle_of(c, p)) <= sweep(a0, angle_of(c, end)) + 1e-12
}

impl Curve {
    /// Distance from `p` to the curve, and the curve's unit tangent at the closest point.
    pub fn closest(&self, p: V2) -> Option<(f64, V2)> {
        match *self {
            Curve::Line { a, b } => {
                let d = sub2(b, a);
                let l2 = d[0] * d[0] + d[1] * d[1];
                if l2 <= 1e-24 {
                    return None;
                }
                let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0);
                let q = [a[0] + t * d[0], a[1] + t * d[1]];
                let l = l2.sqrt();
                Some((len2(sub2(p, q)), [d[0] / l, d[1] / l]))
            }
            Curve::Circle { c, r } => circle_closest(c, r, p),
            Curve::Arc { c, r, start, end } => {
                if arc_contains(c, start, end, p) {
                    circle_closest(c, r, p)
                } else {
                    // Nearest end point; the tangent there.
                    let (ds, de) = (len2(sub2(p, start)), len2(sub2(p, end)));
                    let q = if ds <= de { start } else { end };
                    let rv = sub2(q, c);
                    let l = len2(rv);
                    if l <= 1e-12 {
                        return None;
                    }
                    Some((ds.min(de), [-rv[1] / l, rv[0] / l]))
                }
            }
        }
    }

    /// Length of the curve (mm).
    pub fn length(&self) -> f64 {
        self.polyline()
            .windows(2)
            .map(|w| len2(sub2(w[1], w[0])))
            .sum()
    }

    /// The curve as a polyline (start to end, CCW for arcs and circles).
    pub fn polyline(&self) -> Vec<V2> {
        match *self {
            Curve::Line { a, b } => vec![a, b],
            Curve::Circle { c, r } => ring(c, r, 0.0, std::f64::consts::TAU),
            Curve::Arc { c, r, start, end } => {
                let a0 = angle_of(c, start);
                let mut pts = ring(c, r, a0, sweep(a0, angle_of(c, end)));
                if let Some(first) = pts.first_mut() {
                    *first = start;
                }
                if let Some(last) = pts.last_mut() {
                    *last = end;
                }
                pts
            }
        }
    }
}

fn circle_closest(c: V2, r: f64, p: V2) -> Option<(f64, V2)> {
    let rv = sub2(p, c);
    let l = len2(rv);
    if l <= 1e-12 || r <= 0.0 {
        return None;
    }
    Some(((l - r).abs(), [-rv[1] / l, rv[0] / l]))
}

fn ring(c: V2, r: f64, a0: f64, sweep: f64) -> Vec<V2> {
    let n = ((sweep / std::f64::consts::TAU) * 96.0).ceil().max(4.0) as usize;
    (0..=n)
        .map(|i| {
            let a = a0 + sweep * (i as f64) / (n as f64);
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

/// Even-odd test: is `p` inside the region bounded by these closed section loops? The loops of a
/// body's section bound material, holes included, so an odd crossing count means material.
pub fn inside(curves: &[Curve], p: V2) -> bool {
    let mut crossings = 0usize;
    for c in curves {
        let pts = c.polyline();
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            if (a[1] > p[1]) != (b[1] > p[1]) {
                let x = a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
                if x > p[0] {
                    crossings += 1;
                }
            }
        }
    }
    crossings % 2 == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(s: f64) -> Vec<Curve> {
        let p = [[0.0, 0.0], [s, 0.0], [s, s], [0.0, s]];
        (0..4)
            .map(|i| Curve::Line {
                a: p[i],
                b: p[(i + 1) % 4],
            })
            .collect()
    }

    #[test]
    fn frame_is_right_handed_and_matches_normal() {
        for n in [
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
            [0.0, -1.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.6, 0.0, 0.8],
        ] {
            let (x, y) = frame_for(n).unwrap();
            let z = cross(x, y);
            for i in 0..3 {
                assert!((z[i] - n[i]).abs() < 1e-12, "{n:?}");
            }
            assert!(dot(x, y).abs() < 1e-12);
        }
        let (x, y) = frame_for([0.0, -1.0, 0.0]).unwrap();
        assert_eq!((x, y), ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
    }

    #[test]
    fn snapping_only_near_axes() {
        assert_eq!(snap_axis([1e-9, -1.0, 2e-9], 1e-6), [0.0, -1.0, 0.0]);
        let tilted = norm([0.1, 0.0, 1.0]).unwrap();
        assert_eq!(snap_axis(tilted, 1e-6), tilted);
    }

    #[test]
    fn parity_handles_holes() {
        let mut c = square(10.0);
        c.push(Curve::Circle {
            c: [5.0, 5.0],
            r: 2.0,
        });
        assert!(inside(&c, [1.0, 1.0]));
        assert!(!inside(&c, [5.0, 5.0]));
        assert!(!inside(&c, [11.0, 5.0]));
    }

    #[test]
    fn closest_on_line_and_arc() {
        let l = Curve::Line {
            a: [-5.0, 0.0],
            b: [5.0, 0.0],
        };
        let (d, t) = l.closest([0.0, 0.0]).unwrap();
        assert!(d < 1e-12 && (t[0] - 1.0).abs() < 1e-12);
        let a = Curve::Arc {
            c: [0.0, 0.0],
            r: 5.0,
            start: [5.0, 0.0],
            end: [0.0, 5.0],
        };
        let (d, _) = a.closest([0.0, -5.0]).unwrap();
        assert!(
            (d - 50f64.sqrt()).abs() < 1e-9,
            "outside the arc's sweep: nearest end"
        );
        let (d, t) = a.closest([4.0, 3.0]).unwrap();
        assert!(d < 1e-12 && (t[0] + 0.6).abs() < 1e-12 && (t[1] - 0.8).abs() < 1e-12);
    }

    #[test]
    fn arc_polyline_runs_ccw_between_its_ends() {
        let a = Curve::Arc {
            c: [0.0, 0.0],
            r: 1.0,
            start: [0.0, 1.0],
            end: [1.0, 0.0],
        };
        let p = a.polyline();
        assert_eq!(p.first(), Some(&[0.0, 1.0]));
        assert_eq!(p.last(), Some(&[1.0, 0.0]));
        assert!(p.len() > 60, "three quarters of a turn");
    }
}
