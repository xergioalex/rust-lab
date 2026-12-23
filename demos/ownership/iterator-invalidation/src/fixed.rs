fn main() {
    let mut numbers = vec![1, 2, 3];
    let mut waiting = Vec::new();
    for n in &numbers {
        if *n == 1 {
            waiting.push(4);
        }
        println!("{n}");
    }
    numbers.append(&mut waiting);
    println!("{numbers:?}");
}
