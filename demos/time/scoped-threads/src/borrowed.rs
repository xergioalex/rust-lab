use std::thread;

fn main() {
    let words = ["rust", "is", "fun", "with", "threads"];
    let (left, right) = words.split_at(2);

    let letters = thread::scope(|s| {
        let a = s.spawn(|| left.iter().map(|w| w.len()).sum::<usize>());
        let b = s.spawn(|| right.iter().map(|w| w.len()).sum::<usize>());
        a.join().unwrap() + b.join().unwrap()
    });
    // Both threads are home, so `words` was only lent.
    println!("{letters} letters in {words:?}");
}
