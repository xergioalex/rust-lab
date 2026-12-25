use std::thread;

fn main() {
    let words = vec!["rust", "is", "fun"];
    let worker = thread::spawn(|| {
        println!("{} words", words.len());
    });
    worker.join().unwrap();
}
