//! Reads an order such as "3 apples at 2.50" without a single null.

use std::fmt;

#[derive(Debug, PartialEq)]
pub struct Order {
    pub quantity: u32,
    pub product: String,
    pub price: f64,
    /// A note may be there or not, and the type says so.
    pub note: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    Empty,
    BadQuantity(String),
    NoProduct,
    NoPrice,
    BadPrice(String),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Problem::Empty => write!(f, "The order is empty"),
            Problem::BadQuantity(text) => write!(f, "\"{text}\" is not a quantity"),
            Problem::NoProduct => write!(f, "What do you want to buy?"),
            Problem::NoPrice => write!(f, "I need a price: write \"at 2.50\""),
            Problem::BadPrice(text) => write!(f, "\"{text}\" is not a price"),
        }
    }
}

/// Each `?` means: if this went wrong, stop here and return the problem.
pub fn read(input: &str) -> Result<Order, Problem> {
    let (order, note) = match input.split_once('#') {
        Some((order, note)) => (order, Some(note.trim().to_string())),
        None => (input, None),
    };
    let (first, rest) = match order.trim().split_once(' ') {
        Some(parts) => parts,
        None if order.trim().is_empty() => return Err(Problem::Empty),
        None => (order.trim(), ""),
    };
    let quantity = first
        .parse()
        .map_err(|_| Problem::BadQuantity(first.to_string()))?;
    let (product, price) = rest.split_once("at ").ok_or(Problem::NoPrice)?;
    let product = product.trim();
    if product.is_empty() {
        return Err(Problem::NoProduct);
    }
    let price = price
        .trim()
        .parse()
        .ok()
        .filter(|price: &f64| price.is_finite() && *price >= 0.0)
        .ok_or_else(|| Problem::BadPrice(price.trim().to_string()))?;
    Ok(Order {
        quantity,
        product: product.to_string(),
        price,
        note,
    })
}

pub fn answer(input: &str) -> String {
    match read(input) {
        Ok(order) => {
            let total = f64::from(order.quantity) * order.price;
            let note = order.note.unwrap_or_else(|| "none".to_string());
            format!(
                "ok\n{} × {}\n{total:.2}\n{note}",
                order.quantity, order.product
            )
        }
        Err(problem) => format!("problem\n{problem}\n{problem:?}"),
    }
}

labkit::text_demo!(answer);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_good_order() {
        assert_eq!(answer("3 apples at 2.50"), "ok\n3 × apples\n7.50\nnone");
        assert!(answer("1 cake at 9 # no nuts").ends_with("no nuts"));
    }

    #[test]
    fn names_every_problem() {
        assert_eq!(read(" "), Err(Problem::Empty));
        assert_eq!(
            read("three apples at 2"),
            Err(Problem::BadQuantity("three".into()))
        );
        assert_eq!(read("3 at 2"), Err(Problem::NoProduct));
        assert_eq!(read("3 apples"), Err(Problem::NoPrice));
        assert_eq!(
            read("3 apples at NaN"),
            Err(Problem::BadPrice("NaN".into()))
        );
    }
}
