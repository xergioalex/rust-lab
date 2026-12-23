//! What happens when a number does not fit. A `u8` holds 0 to 255.

fn line(name: &str, value: Option<u8>) -> String {
    match value {
        Some(value) => format!("{name} {value}"),
        None => format!("{name} none"),
    }
}

/// Takes "200 + 100" and answers with every way Rust has to do the sum.
/// With "plain" at the end it uses the ordinary operators. Cargo.toml keeps their
/// overflow checks on for this crate; a release build turns them off by default.
pub fn calculate(input: &str) -> String {
    let parts: Vec<&str> = input.split(' ').collect();
    let &[a, op, b, ref rest @ ..] = &parts[..] else {
        return "problem".to_string();
    };
    let (Ok(a), Ok(b)) = (a.parse::<u8>(), b.parse::<u8>()) else {
        return "problem".to_string();
    };
    if rest == ["plain"] {
        return match op {
            "+" => (a + b).to_string(),
            "-" => (a - b).to_string(),
            "*" => (a * b).to_string(),
            _ => "problem".to_string(),
        };
    }
    let (checked, wrapping, saturating) = match op {
        "+" => (a.checked_add(b), a.wrapping_add(b), a.saturating_add(b)),
        "-" => (a.checked_sub(b), a.wrapping_sub(b), a.saturating_sub(b)),
        "*" => (a.checked_mul(b), a.wrapping_mul(b), a.saturating_mul(b)),
        _ => return "problem".to_string(),
    };
    [
        line("checked", checked),
        line("wrapping", Some(wrapping)),
        line("saturating", Some(saturating)),
    ]
    .join("\n")
}

labkit::text_demo!(calculate);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sum_that_fits_is_the_same_everywhere() {
        assert_eq!(calculate("2 + 3"), "checked 5\nwrapping 5\nsaturating 5");
    }

    #[test]
    fn a_sum_that_does_not_fit_shows_the_difference() {
        assert_eq!(
            calculate("200 + 100"),
            "checked none\nwrapping 44\nsaturating 255"
        );
        assert_eq!(
            calculate("3 - 5"),
            "checked none\nwrapping 254\nsaturating 0"
        );
    }

    #[test]
    #[should_panic(expected = "attempt to add with overflow")]
    fn the_plain_operator_refuses() {
        calculate("200 + 100 plain");
    }
}
