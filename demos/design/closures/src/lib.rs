//! A closure is a function with luggage: the values it took from around it.

/// Can be called many times, because it only looks at its luggage.
fn call_many(times: u32, say: impl Fn() -> String) -> Vec<String> {
    (0..times).map(|_| say()).collect()
}

/// Can be called many times too, but it changes its luggage each time.
fn call_mut(times: u32, mut count: impl FnMut() -> String) -> Vec<String> {
    (0..times).map(|_| count()).collect()
}

/// Can be called once: it gives its luggage away.
fn call_once(send: impl FnOnce() -> String) -> Vec<String> {
    vec![send()]
}

/// Takes "fn 3", "fnmut 3" or "fnonce 1". Answers the bytes of luggage, then
/// what the closure said on each call.
pub fn travel(input: &str) -> String {
    let (kind, times) = input.split_once(' ').unwrap_or((input, "1"));
    let times = times.parse::<u32>().unwrap_or(1).min(10);
    let name = String::from("Ana");
    let (weight, said) = match kind {
        "fn" => {
            let greet = || format!("Hello, {name}");
            (size_of_val(&greet), call_many(times, greet))
        }
        "fnmut" => {
            let mut visits = 0u32;
            let visit = move || {
                visits += 1;
                format!("Visit number {visits}")
            };
            (size_of_val(&visit), call_mut(times, visit))
        }
        _ => {
            let letter = move || name;
            (size_of_val(&letter), call_once(letter))
        }
    };
    format!("{weight}\n{}", said.join("\n"))
}

labkit::text_demo!(travel);

#[cfg(test)]
mod tests {
    use super::*;

    fn said(input: &str) -> Vec<String> {
        travel(input).lines().skip(1).map(String::from).collect()
    }

    #[test]
    fn each_kind_keeps_its_promise() {
        assert_eq!(said("fn 2"), ["Hello, Ana", "Hello, Ana"]);
        assert_eq!(said("fnmut 2"), ["Visit number 1", "Visit number 2"]);
        assert_eq!(said("fnonce 2"), ["Ana"]);
    }
}
