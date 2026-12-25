fn main() {
    let mut seats = [1, 2, 3, 4];
    let (left, right) = seats.split_at_mut(2);
    std::mem::swap(&mut left[0], &mut right[1]);
    println!("{seats:?}");
}
