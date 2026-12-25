use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

fn main() {
    let visits = AtomicU32::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1_000_000 {
                    visits.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("expected 4000000, counted {}", visits.into_inner());
}
