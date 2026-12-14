//! Scalar plugin inputs: numeric millimetres or native SolidCraft expressions.
//!
//! Numeric JSON values and numeric text literals are explicit millimetres. Other
//! expressions follow the design's native expression defaults and retain their
//! source for native fields that support persistent Expr values.

use crate::{Error, Runner};
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    pub value_mm: f64,
    /// Pass this to native length-expression fields to preserve parameter links.
    pub native: Value,
    pub references: Vec<String>,
}

fn invalid(field: &str, reason: impl Into<String>) -> Error {
    Error {
        field: field.to_owned(),
        reason: reason.into(),
    }
}

/// Automatic values are resolved by the caller from the selected geometry.
pub fn is_auto(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| text.trim().eq_ignore_ascii_case("auto"))
}

/// Construct a computed or literal millimetre value without consulting the host.
/// The explicit unit also works when the design's display units are inches.
pub fn literal(value_mm: f64, field: &str) -> Result<Resolved, Error> {
    if !value_mm.is_finite() {
        return Err(invalid(
            field,
            "Enter a finite number or a SolidCraft length expression.",
        ));
    }
    Ok(Resolved {
        value_mm,
        native: json!(format!("{value_mm} mm")),
        references: Vec::new(),
    })
}

pub fn resolve(host: &mut impl Runner, value: &Value, field: &str) -> Result<Resolved, Error> {
    if let Some(number) = value.as_f64() {
        return literal(number, field);
    }
    let expression = value
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| {
            invalid(
                field,
                "Enter a number in millimetres, a parameter name or a length expression.",
            )
        })?;
    if expression.len() > 4096 {
        return Err(invalid(
            field,
            "The expression must be at most 4096 bytes long.",
        ));
    }
    if is_auto(value) {
        return Err(invalid(
            field,
            "Automatic values must be resolved from the selected face.",
        ));
    }
    if let Ok(number) = expression.parse::<f64>() {
        return literal(number, field);
    }
    // No forced unit here: native Expr fields must evaluate under exactly the
    // same defaults. Explicit units and parameter dimensions remain intact.
    let evaluated = host.run(
        "expr.evaluate",
        json!({ "expression": expression, "kind": "length" }),
    )?;
    if evaluated["ok"].as_bool() != Some(true) {
        let reason = evaluated["error"]
            .as_str()
            .unwrap_or("SolidCraft could not evaluate this length expression.");
        return Err(invalid(field, reason));
    }
    let value_mm = evaluated["value"]
        .as_f64()
        .filter(|number| number.is_finite())
        .ok_or_else(|| {
            invalid(
                field,
                "SolidCraft did not return a finite length in millimetres.",
            )
        })?;
    let references = evaluated["references"]
        .as_array()
        .map(|names| {
            names
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    Ok(Resolved {
        value_mm,
        native: json!(expression),
        references,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Host {
        response: Value,
        calls: Vec<(String, Value)>,
    }
    impl Runner for Host {
        fn run(&mut self, command: &str, params: Value) -> Result<Value, Error> {
            self.calls.push((command.to_owned(), params));
            Ok(self.response.clone())
        }
    }
    fn host(response: Value) -> Host {
        Host {
            response,
            calls: Vec::new(),
        }
    }

    #[test]
    fn numeric_values_are_explicit_mm_in_native_fields() {
        let mut h = host(Value::Null);
        for input in [json!(20), json!("20"), json!(" 2e1 ")] {
            let output = resolve(&mut h, &input, "length").unwrap();
            assert_eq!(output.value_mm, 20.0);
            assert_eq!(output.native, json!("20 mm"));
            assert!(output.references.is_empty());
        }
        assert!(h.calls.is_empty());
    }

    #[test]
    fn named_expression_preserves_source_and_native_unit_defaults() {
        let mut h = host(json!({"ok":true,"value":12.5,"references":["thread_length"]}));
        let output = resolve(&mut h, &json!("thread_length / 2"), "length").unwrap();
        assert_eq!(output.value_mm, 12.5);
        assert_eq!(output.native, json!("thread_length / 2"));
        assert_eq!(output.references, vec!["thread_length"]);
        assert_eq!(
            h.calls,
            vec![(
                "expr.evaluate".into(),
                json!({"expression":"thread_length / 2","kind":"length"})
            )]
        );
    }

    #[test]
    fn native_expression_error_retains_the_input_field() {
        let mut h = host(json!({"ok":false,"error":"unknown parameter `missing`"}));
        let error = resolve(&mut h, &json!("missing"), "pitch").unwrap_err();
        assert_eq!(error.field, "pitch");
        assert!(error.reason.contains("unknown parameter"));
    }

    #[test]
    fn auto_empty_nonfinite_and_malformed_responses_are_refused() {
        let mut h = host(json!({"ok":true,"value":null}));
        assert!(is_auto(&json!(" AUTO ")));
        for input in [
            json!("auto"),
            json!(""),
            json!("NaN"),
            json!("inf"),
            json!(true),
            Value::Null,
        ] {
            assert!(resolve(&mut h, &input, "diameter").is_err());
        }
        assert!(resolve(&mut h, &json!("missing"), "diameter").is_err());
    }
}
