//! Check once, at the border. Inside, the type is the proof.

/// A discount from 0 to 100. The field is private: the only way in is `new`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Percent(u8);

impl Percent {
    pub fn new(value: i64) -> Result<Self, String> {
        match u8::try_from(value) {
            Ok(value) if value <= 100 => Ok(Self(value)),
            _ => Err(format!("{value} is not a percentage")),
        }
    }
}

/// An amount of money in cents, never negative.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cents(u32);

impl Cents {
    pub fn new(value: i64) -> Result<Self, String> {
        u32::try_from(value)
            .map(Self)
            .map_err(|_| format!("{value} is not a price"))
    }
}

/// No checks and no way to fail: these types cannot hold a bad value.
pub fn discounted(price: Cents, discount: Percent) -> Cents {
    let kept = 100 - u64::from(discount.0);
    Cents((u64::from(price.0) * kept / 100) as u32)
}

/// What happens with plain numbers and no border.
pub fn careless(price: i64, discount: i64) -> i64 {
    price - price * discount / 100
}

/// Takes "2000 25": cents and discount.
pub fn checkout(input: &str) -> String {
    let numbers: Vec<i64> = input.split(' ').flat_map(str::parse).collect();
    let [price, discount] = numbers[..] else {
        return "I need a price and a discount".to_string();
    };
    let careful = Cents::new(price)
        .and_then(|price| Ok(discounted(price, Percent::new(discount)?)))
        .map_or_else(
            |problem| format!("refused {problem}"),
            |total| format!("ok {}", total.0),
        );
    format!("{}\n{careful}", careless(price, discount))
}

labkit::text_demo!(checkout);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_values_agree() {
        assert_eq!(checkout("2000 25"), "1500\nok 1500");
        assert_eq!(checkout("2000 100"), "0\nok 0");
    }

    #[test]
    fn a_bad_value_stops_at_the_border() {
        assert_eq!(
            checkout("2000 150"),
            "-1000\nrefused 150 is not a percentage"
        );
        assert!(Percent::new(-1).is_err());
        assert!(Cents::new(-1).is_err());
    }
}
