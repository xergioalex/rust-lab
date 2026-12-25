fn main() {
    let numbers = [10, 20, 30];
    let first = numbers.as_ptr();
    println!("{}", *first.add(2));
}
