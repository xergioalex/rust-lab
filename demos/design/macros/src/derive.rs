#[derive(Debug, PartialEq)]
struct Coffee {
    size: u8,
    sugar: bool,
}

fn main() {
    let mine = Coffee { size: 2, sugar: false };
    assert!(mine == Coffee { size: 2, sugar: false });
    println!("{mine:?}");
}
