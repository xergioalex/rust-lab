//! Reads a recipe. The types say what a recipe is, and Serde does the rest.

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code, reason = "the demo shows the fields through Debug")]
struct Recipe {
    name: String,
    servings: u8,
    difficulty: Difficulty,
    ingredients: Vec<Ingredient>,
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Difficulty {
    Easy,
    Medium,
    Hard,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code, reason = "the demo shows the fields through Debug")]
struct Ingredient {
    name: String,
    grams: f32,
    #[serde(default)]
    optional: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Answer {
    Value(String),
    Error {
        line: usize,
        column: usize,
        message: String,
    },
}

pub fn read(text: &str) -> String {
    let answer = match serde_json::from_str::<Recipe>(text) {
        Ok(recipe) => Answer::Value(format!("{recipe:#?}")),
        Err(error) => Answer::Error {
            line: error.line(),
            column: error.column(),
            message: error.to_string(),
        },
    };
    serde_json::to_string(&answer).expect("an answer is always valid JSON")
}

labkit::text_demo!(read);

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"{"name":"Arepa","servings":4,"difficulty":"easy","ingredients":[{"name":"corn","grams":250}]}"#;

    #[test]
    fn what_is_missing_gets_a_known_value() {
        let answer = read(GOOD);
        assert!(answer.contains("optional: false") && answer.contains("notes: None"));
    }

    #[test]
    fn each_mistake_has_a_reason() {
        for (from, to, reason) in [
            ("4", "400", "expected u8"),
            ("4", "\"4\"", "invalid type: string"),
            ("easy", "deadly", "unknown variant `deadly`"),
            ("\"servings\":4,", "", "missing field `servings`"),
            ("servings", "portions", "unknown field `portions`"),
        ] {
            let answer = read(&GOOD.replace(from, to));
            assert!(answer.contains(reason), "{answer}");
        }
    }
}
