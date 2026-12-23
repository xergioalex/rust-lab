//! Ruff, the real one, called as a library. This file only asks and tells.
//!
//! The first line of the input is `check` or `fix`, and the rest is Python.

#[cfg(target_arch = "wasm32")]
mod luck;

use std::path::Path;

use ruff_diagnostics::Applicability;
use ruff_linter::linter::{ParseSource, lint_fix, lint_only};
use ruff_linter::rule_selector::PreviewOptions;
use ruff_linter::settings::LinterSettings;
use ruff_linter::settings::flags::Noqa;
use ruff_linter::settings::types::{PreviewMode, UnsafeFixes};
use ruff_linter::source_kind::SourceKind;
use ruff_linter::{RuleSelector, UnresolvedRuleSelector};
use ruff_python_ast::PySourceType;

/// On top of the usual rules: likely bugs, old syntax and code that can be simpler.
const MORE_RULES: [&str; 3] = ["B", "UP", "SIM"];

fn settings() -> LinterSettings {
    let mut settings = LinterSettings::new(Path::new("."));
    for family in MORE_RULES {
        let selector: RuleSelector = UnresolvedRuleSelector::cli(family)
            .resolve(PreviewMode::Disabled)
            .expect("the family of rules exists");
        for rule in selector.rules(&PreviewOptions::default()) {
            settings.rules.enable(rule, true);
        }
    }
    settings
}

/// Line and column of a byte, both from 1.
fn place(source: &str, byte: usize) -> (usize, usize) {
    let before = &source[..byte];
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    (
        before.matches('\n').count() + 1,
        before[line_start..].chars().count() + 1,
    )
}

/// One line per problem: line, column, rule, `fix` when there is a safe one, message.
pub fn check(source: &str) -> String {
    let kind = SourceKind::Python {
        code: source.to_string(),
        is_stub: false,
    };
    let result = lint_only(
        Path::new("your_code.py"),
        None,
        &settings(),
        Noqa::Enabled,
        &kind,
        PySourceType::Python,
        ParseSource::None,
    );
    let mut problems: Vec<_> = result
        .diagnostics
        .iter()
        .map(|problem| {
            let (line, column) = place(source, problem.range().map_or(0, |r| r.start().into()));
            let fix = if problem.has_applicable_fix(Applicability::Safe) {
                "fix"
            } else {
                ""
            };
            let code = problem.secondary_code_or_id();
            let message = problem
                .concise_message()
                .to_string()
                .replace(['\t', '\n'], " ");
            (
                line,
                column,
                format!("{line}\t{column}\t{code}\t{fix}\t{message}"),
            )
        })
        .collect();
    problems.sort();
    problems
        .into_iter()
        .map(|(.., text)| text)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The same program after every safe fix.
pub fn fix(source: &str) -> String {
    let kind = SourceKind::Python {
        code: source.to_string(),
        is_stub: false,
    };
    let fixed = lint_fix(
        Path::new("your_code.py"),
        None,
        Noqa::Enabled,
        UnsafeFixes::Hint,
        &settings(),
        &kind,
        PySourceType::Python,
    );
    match fixed {
        Ok(fixed) => fixed.transformed.source_code().to_string(),
        Err(_) => source.to_string(),
    }
}

labkit::text_demo!(|input: &str| {
    let (order, source) = input.split_once('\n').unwrap_or((input, ""));
    if order == "fix" {
        fix(source)
    } else {
        check(source)
    }
});

#[cfg(test)]
mod tests {
    use super::*;

    const LAZY: &str =
        "import os\n\ndef add(item, items=[]):\n    items.append(item)\n    return items\n";

    #[test]
    fn it_finds_the_famous_mistake() {
        let answer = check(LAZY);
        assert!(answer.contains("1\t8\tF401\tfix"), "{answer}");
        // It has a fix for this one, and it is not safe.
        assert!(answer.contains("\tB006\t\t"), "{answer}");
    }

    #[test]
    fn it_fixes_what_is_safe_and_nothing_else() {
        let fixed = fix(LAZY);
        assert!(!fixed.contains("import os"));
        assert!(fixed.contains("items=[]"));
    }

    #[test]
    fn broken_python_is_an_answer_and_not_a_crash() {
        assert!(check("def (:\n  ñ = '").contains("invalid-syntax"));
        assert_eq!(check(""), "");
    }
}
