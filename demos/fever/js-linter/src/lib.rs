//! A small linter for JavaScript on top of Oxc, the engine of Oxlint.
//!
//! Oxc reads the program and knows what each name means. The rules are ours,
//! and each one is a few lines.

use std::collections::HashSet;

use oxc_allocator::Allocator;
use oxc_ast::ast::{
    BinaryExpression, BlockStatement, DebuggerStatement, ExportDeclaration, Expression,
    ObjectExpression, ObjectPropertyKind,
};
use oxc_ast_visit::{Visit, walk};
use oxc_diagnostics::OxcDiagnostic;
use oxc_parser::Parser;
use oxc_semantic::{Scoping, SemanticBuilder};
use oxc_span::{GetSpan, SourceType, Span};

struct Problem {
    start: u32,
    rule: &'static str,
    message: String,
}

#[derive(Default)]
struct Rules<'a> {
    source: &'a str,
    problems: Vec<Problem>,
    /// What the file gives to others. Somebody may use it from there.
    exported: Vec<Span>,
}

impl Rules<'_> {
    fn report(&mut self, at: Span, rule: &'static str, message: impl Into<String>) {
        self.problems.push(Problem {
            start: at.start,
            rule,
            message: message.into(),
        });
    }

    fn text(&self, at: Span) -> &str {
        &self.source[at.start as usize..at.end as usize]
    }
}

fn is_nan(value: &Expression) -> bool {
    matches!(value, Expression::Identifier(name) if name.name == "NaN")
}

impl<'a> Visit<'a> for Rules<'a> {
    fn visit_debugger_statement(&mut self, it: &DebuggerStatement) {
        self.report(
            it.span,
            "no-debugger",
            "A `debugger` stops the page of every visitor",
        );
    }

    fn visit_export_declaration(&mut self, it: &ExportDeclaration<'a>) {
        self.exported.push(it.span);
        walk::walk_export_declaration(self, it);
    }

    fn visit_binary_expression(&mut self, it: &BinaryExpression<'a>) {
        let compares = it.operator.is_equality() || it.operator.is_compare();
        if compares && (is_nan(&it.left) || is_nan(&it.right)) {
            self.report(
                it.span,
                "use-isnan",
                "Nothing is equal to NaN, not even NaN. Use Number.isNaN",
            );
        } else if compares && self.text(it.left.span()) == self.text(it.right.span()) {
            self.report(it.span, "no-self-compare", "Both sides are the same");
        } else if matches!(it.operator.as_str(), "==" | "!=") && !it.right.is_null() {
            let better = format!(
                "`{0}` converts types before it compares. Use `{0}=`",
                it.operator.as_str()
            );
            self.report(it.span, "eqeqeq", better);
        }
        walk::walk_binary_expression(self, it);
    }

    fn visit_object_expression(&mut self, it: &ObjectExpression<'a>) {
        let mut seen = HashSet::new();
        for property in &it.properties {
            let ObjectPropertyKind::ObjectProperty(property) = property else {
                continue;
            };
            let Some(name) = property.key.static_name() else {
                continue;
            };
            let message = format!(
                "`{}` is written twice, and the last one wins",
                name.display()
            );
            if !seen.insert(name) {
                self.report(property.key.span(), "no-dupe-keys", message);
            }
        }
        walk::walk_object_expression(self, it);
    }

    fn visit_block_statement(&mut self, it: &BlockStatement<'a>) {
        // A comment inside says that somebody thought about it.
        if it.body.is_empty()
            && self
                .text(it.span)
                .trim_matches(['{', '}'])
                .trim()
                .is_empty()
        {
            self.report(it.span, "no-empty", "An empty block. Is something missing?");
        }
        walk::walk_block_statement(self, it);
    }
}

/// The rules that need to know who uses each name.
fn names(scoping: &Scoping, rules: &mut Rules) {
    for symbol in scoping.symbol_ids() {
        let (name, flags) = (scoping.symbol_name(symbol), scoping.symbol_flags(symbol));
        if name.starts_with('_')
            || !flags.is_variable() && !flags.is_function() && !flags.is_import()
        {
            continue;
        }
        let at = scoping.symbol_span(symbol);
        let mut uses = scoping.get_resolved_references(symbol).peekable();
        if uses.peek().is_none() {
            // What the first level exports, and its functions, may be for another file.
            let first_level = scoping.symbol_scope_id(symbol) == scoping.root_scope_id();
            let exported = rules
                .exported
                .iter()
                .any(|span| span.contains_inclusive(at));
            let public = first_level && (flags.is_function() || exported);
            if !public {
                rules.report(at, "no-unused-vars", format!("Nobody uses `{name}`"));
            }
        } else if flags.is_const_variable() && uses.any(|each| each.is_write()) {
            let message = format!("`{name}` is a const, and somebody changes it");
            rules.report(at, "no-const-assign", message);
        }
    }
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

/// One line per problem: line, column, rule and message.
pub fn lint(source: &str) -> String {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    let mut rules = Rules {
        source,
        ..Rules::default()
    };
    let own = |errors: Vec<OxcDiagnostic>, rule: &'static str, rules: &mut Rules| {
        for error in errors {
            let start = error.labels.first().map_or(0, |label| label.offset());
            rules.problems.push(Problem {
                start,
                rule,
                message: error.message.to_string(),
            });
        }
    };
    let broken = !parsed.diagnostics.is_empty();
    own(
        parsed.diagnostics.into_iter().collect(),
        "syntax",
        &mut rules,
    );
    // A broken program has no meaning to check.
    if !broken {
        let checked = SemanticBuilder::new_compiler().build(&parsed.program);
        own(
            checked.diagnostics.into_iter().collect(),
            "syntax",
            &mut rules,
        );
        rules.visit_program(&parsed.program);
        names(checked.semantic.scoping(), &mut rules);
    }
    rules.problems.sort_by_key(|problem| problem.start);
    let lines: Vec<String> = rules
        .problems
        .iter()
        .map(
            |Problem {
                 start,
                 rule,
                 message,
             }| {
                let (line, column) = place(source, *start as usize);
                format!(
                    "{line}\t{column}\t{rule}\t{}",
                    message.replace(['\n', '\t'], " ")
                )
            },
        )
        .collect();
    lines.join("\n")
}

labkit::text_demo!(lint);

#[cfg(test)]
mod tests {
    use super::*;

    /// The rules that complain about a program.
    fn rules(source: &str) -> Vec<String> {
        let answer = lint(source);
        answer
            .lines()
            .map(|line| line.split('\t').nth(2).unwrap().to_string())
            .collect()
    }

    #[test]
    fn each_rule_finds_its_mistake() {
        for (source, rule) in [
            ("debugger;", "no-debugger"),
            ("if (a == 1) b();", "eqeqeq"),
            ("if (a === NaN) b();", "use-isnan"),
            ("if (a.b === a.b) c();", "no-self-compare"),
            ("f({ a: 1, b: 2, a: 3 });", "no-dupe-keys"),
            ("try { a(); } catch { }", "no-empty"),
            ("function f() { let x = 1; }", "no-unused-vars"),
            ("const x = 1; x = 2;", "no-const-assign"),
            ("let a = ;", "syntax"),
            ("let a = 1; let a = 2; f(a);", "syntax"),
        ] {
            assert_eq!(rules(source), [rule], "{source}");
        }
    }

    #[test]
    fn good_code_is_left_in_peace() {
        for source in [
            "export function add(a: number, b: number) { return a + b; }",
            "export const ok = true;",
            "if (a == null) b();",
            "try { a(); } catch { /* it is optional */ }",
            "const ñandú = '¿qué?'; console.log(ñandú);",
            "",
        ] {
            assert_eq!(lint(source), "", "{source}");
        }
    }
}
