fn main() {
    let mut seats = [1, 2, 3, 4];
    let left = &mut seats[0];
    let right = &mut seats[3];
    std::mem::swap(left, right);
    println!("{seats:?}");
}
