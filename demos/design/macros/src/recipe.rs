macro_rules! menu {
    ($($name:literal => $price:expr),+ $(,)?) => {{
        let mut list = Vec::new();
        $(list.push(($name, $price));)+
        list
    }};
}

fn main() {
    let menu = menu! {
        "arepa" => 3,
        "coffee" => 1 + 1,
    };
    println!("{menu:?}");
}
