use std::thread;

fn main() {
    let mut visits = 0;
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1_000_000 {
                    visits += 1;
                }
            });
        }
    });
    println!("expected 4000000, counted {visits}");
}
