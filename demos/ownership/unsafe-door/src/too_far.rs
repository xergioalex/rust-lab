fn main() {
    let numbers = [10, 20, 30];
    let first = numbers.as_ptr();
    // This comment promises something false: there is no position 3.
    println!("{}", unsafe { *first.add(3) });
}
