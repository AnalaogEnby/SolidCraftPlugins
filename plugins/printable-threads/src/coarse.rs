//! Conservative metric suggestions from a smooth nominal blank, not thread recognition.
//! Table values match SolidCraft v0.42.0 thread_forms.rs ISO_COARSE + ISO_COARSE_MORE.
//! Dimensional/standard data are not a claim about a particular printer's fit.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MetricSize {
    pub diameter: f64,
    pub pitch: f64,
}

/// The whole host catalogue, including secondary and tertiary metric choices.
/// M60's coarse pitch is 5.5 mm; M60x3 remains a valid manually chosen fine pitch.
pub const ISO_COARSE: &[(f64, f64)] = &[
    (1.0, 0.25),
    (1.1, 0.25),
    (1.2, 0.25),
    (1.4, 0.3),
    (1.6, 0.35),
    (1.8, 0.35),
    (2.0, 0.4),
    (2.2, 0.45),
    (2.5, 0.45),
    (3.0, 0.5),
    (3.5, 0.6),
    (4.0, 0.7),
    (4.5, 0.75),
    (5.0, 0.8),
    (6.0, 1.0),
    (7.0, 1.0),
    (8.0, 1.25),
    (10.0, 1.5),
    (12.0, 1.75),
    (14.0, 2.0),
    (16.0, 2.0),
    (18.0, 2.5),
    (20.0, 2.5),
    (22.0, 2.5),
    (24.0, 3.0),
    (27.0, 3.0),
    (30.0, 3.5),
    (33.0, 3.5),
    (36.0, 4.0),
    (39.0, 4.0),
    (42.0, 4.5),
    (45.0, 4.5),
    (48.0, 5.0),
    (52.0, 5.0),
    (56.0, 5.5),
    (60.0, 5.5),
    (64.0, 6.0),
];

#[derive(Clone, Debug, PartialEq)]
pub enum SuggestionError {
    InvalidDiameter,
    InvalidPitch,
}

/// Coarse pitch for any diameter: the ISO coarse pitch of the largest catalogue size not above
/// it (M35 takes M33's 3.5 mm, M67 takes M64's 6 mm), 0.25 mm below M1, and past the table
/// the coarsest pitches ISO 261 lists for large sizes: 6 mm up to 150 mm, then 8 mm.
/// A rule for printable proportions, not a claim that the size is standardised.
pub fn coarse_pitch_for(diameter: f64) -> f64 {
    let tolerance = 0.001_f64.max(diameter * 1e-6);
    if diameter >= 150.0 - tolerance {
        return 8.0;
    }
    if diameter > 64.0 + tolerance {
        return 6.0;
    }
    ISO_COARSE
        .iter()
        .rev()
        .find(|(d, _)| *d <= diameter + tolerance)
        .map_or(0.25, |(_, pitch)| *pitch)
}

/// Use an exact analytic cylinder radius as the nominal blank's diameter. If a pitch is
/// explicitly supplied, preserve the measured diameter, including custom decimal sizes.
/// Without a pitch, snap only within CAD numerical tolerance to a known nominal size; any other
/// diameter keeps its measured value and takes [`coarse_pitch_for`].
/// This intentionally never interprets a tap-drill diameter as a larger thread's nominal.
/// The UI must label the nominal-blank assumption, since a 5-mm smooth hole might also be
/// the tap drill for an M6 thread; no surface property can resolve the user's intent.
pub fn suggest_nominal_blank(
    measured_diameter: f64,
    explicit_pitch: Option<f64>,
) -> Result<MetricSize, SuggestionError> {
    if !measured_diameter.is_finite() || measured_diameter <= 0.0 {
        return Err(SuggestionError::InvalidDiameter);
    }
    if let Some(pitch) = explicit_pitch {
        if !pitch.is_finite() || pitch <= 0.0 {
            return Err(SuggestionError::InvalidPitch);
        }
        return Ok(MetricSize {
            diameter: measured_diameter,
            pitch,
        });
    }
    let tolerance = 0.001_f64.max(measured_diameter * 1e-6);
    ISO_COARSE
        .iter()
        .find(|(d, _)| (*d - measured_diameter).abs() <= tolerance)
        .map(|(diameter, pitch)| MetricSize {
            diameter: *diameter,
            pitch: *pitch,
        })
        .map_or(
            Ok(MetricSize {
                diameter: measured_diameter,
                pitch: coarse_pitch_for(measured_diameter),
            }),
            Ok,
        )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalibrationSuggestion {
    pub radial_clearance_mm: f64,
    pub capped_for_profile_depth: bool,
    /// True only for the exact size/pitch on which the user reported a successful fit.
    pub verified_on_this_size: bool,
}

/// The user's PLA/horizontal-axis calibration is an absolute correction in millimetres.
/// Transferring it to another size is a starting preset, not an automatically proven fit.
/// In particular, proportional scaling with diameter would be unsupported by one print.
pub fn user_calibrated_pla_horizontal(size: MetricSize) -> CalibrationSuggestion {
    CalibrationSuggestion {
        radial_clearance_mm: 0.35_f64.min(5.0 * 3.0_f64.sqrt() / 32.0 * size.pitch),
        capped_for_profile_depth: 0.35 > 5.0 * 3.0_f64.sqrt() / 32.0 * size.pitch,
        verified_on_this_size: (size.diameter - 60.0).abs() < 1e-9
            && (size.pitch - 3.0).abs() < 1e-9,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn named_coarse_sizes_include_host_secondary_series() {
        for (d, p) in [(6.0, 1.0), (12.0, 1.75), (24.0, 3.0), (60.0, 5.5)] {
            assert_eq!(
                suggest_nominal_blank(d, None),
                Ok(MetricSize {
                    diameter: d,
                    pitch: p
                })
            );
        }
    }
    #[test]
    fn m60_fine_pitch_is_preserved_when_explicit() {
        assert_eq!(
            suggest_nominal_blank(60.0, Some(3.0)),
            Ok(MetricSize {
                diameter: 60.0,
                pitch: 3.0
            })
        );
    }
    #[test]
    fn custom_diameter_keeps_its_size_with_a_coarse_rule_pitch() {
        assert_eq!(
            suggest_nominal_blank(14.4, None),
            Ok(MetricSize {
                diameter: 14.4,
                pitch: 2.0
            })
        );
        for (d, p) in [
            (35.0, 3.5),
            (67.0, 6.0),
            (0.8, 0.25),
            (100.0, 6.0),
            (160.0, 8.0),
        ] {
            assert_eq!(
                suggest_nominal_blank(d, None),
                Ok(MetricSize {
                    diameter: d,
                    pitch: p
                })
            );
        }
        assert_eq!(
            suggest_nominal_blank(14.4, Some(2.2)),
            Ok(MetricSize {
                diameter: 14.4,
                pitch: 2.2
            })
        );
    }
    #[test]
    fn imported_numerical_noise_is_tolerated_without_broad_fifteen_percent_matching() {
        assert_eq!(
            suggest_nominal_blank(12.0001, None),
            Ok(MetricSize {
                diameter: 12.0,
                pitch: 1.75
            })
        );
        // Outside CAD tolerance the measured size is kept, never snapped to a neighbour.
        assert_eq!(
            suggest_nominal_blank(12.1, None),
            Ok(MetricSize {
                diameter: 12.1,
                pitch: 1.75
            })
        );
        assert_eq!(
            suggest_nominal_blank(5.2, None).map(|s| s.diameter),
            Ok(5.2)
        );
    }
    #[test]
    fn unknown_thread_intent_is_not_guessed_from_a_drill_hole() {
        assert_eq!(
            suggest_nominal_blank(5.0, None),
            Ok(MetricSize {
                diameter: 5.0,
                pitch: 0.8
            })
        );
    }
    #[test]
    fn hostile_numbers_are_errors() {
        for d in [0.0, -1.0, f64::INFINITY, f64::NAN] {
            assert_eq!(
                suggest_nominal_blank(d, None),
                Err(SuggestionError::InvalidDiameter)
            );
        }
        for p in [0.0, -1.0, f64::INFINITY, f64::NAN] {
            assert_eq!(
                suggest_nominal_blank(6.0, Some(p)),
                Err(SuggestionError::InvalidPitch)
            );
        }
    }
    #[test]
    fn calibration_is_never_reported_as_verified_for_another_size() {
        assert!(
            user_calibrated_pla_horizontal(MetricSize {
                diameter: 60.0,
                pitch: 3.0
            })
            .verified_on_this_size
        );
        let small = user_calibrated_pla_horizontal(MetricSize {
            diameter: 6.0,
            pitch: 1.0,
        });
        assert!((small.radial_clearance_mm - 5.0 * 3.0_f64.sqrt() / 32.0).abs() < 1e-12);
        assert!(small.capped_for_profile_depth);
        assert!(!small.verified_on_this_size);
        assert!(
            !user_calibrated_pla_horizontal(MetricSize {
                diameter: 60.0,
                pitch: 5.5
            })
            .verified_on_this_size
        );
    }
}
