use std::collections::BTreeSet;

use serde_json::Value;

use super::Domain;

/// Turns a downloaded or local list into domains.
#[derive(Clone, Copy, Debug, Default)]
pub struct ResponseParser;

impl ResponseParser {
    /// The valid domains in `input`, normalized, unique and sorted.
    ///
    /// A JSON array or object gives every string it holds, at any depth. Any other input is read
    /// as one value per line.
    #[must_use]
    pub fn parse(input: &str) -> Vec<String> {
        let values = match serde_json::from_str::<Value>(input) {
            Ok(decoded @ (Value::Array(_) | Value::Object(_))) => Self::flatten(&decoded),
            _ => Self::lines(input).map(str::to_owned).collect(),
        };

        let domains: BTreeSet<String> = values
            .iter()
            .map(|value| Domain::normalize(value))
            .filter(|domain| !domain.is_empty())
            .collect();

        domains.into_iter().collect()
    }

    /// Split on `\r\n`, `\r` or `\n`.
    pub(crate) fn lines(input: &str) -> impl Iterator<Item = &str> {
        input.split("\r\n").flat_map(|line| line.split(['\r', '\n']))
    }

    fn flatten(items: &Value) -> Vec<String> {
        let mut values = Vec::new();
        let children: Box<dyn Iterator<Item = &Value>> = match items {
            Value::Array(items) => Box::new(items.iter()),
            Value::Object(items) => Box::new(items.values()),
            _ => Box::new(std::iter::empty()),
        };

        for item in children {
            match item {
                Value::String(value) => values.push(value.clone()),
                Value::Array(_) | Value::Object(_) => values.extend(Self::flatten(item)),
                _ => {}
            }
        }

        values
    }
}
