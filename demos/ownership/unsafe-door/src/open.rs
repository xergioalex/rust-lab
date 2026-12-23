fn main() {
    let numbers = [10, 20, 30];
    let first = numbers.as_ptr();
    // SAFETY: the array has three numbers, so position 2 is inside.
    println!("{}", unsafe { *first.add(2) });
}
