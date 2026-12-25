//! Bakes, decorates and packs cakes in three threads joined by belts.
//! usage: factory <places on each belt>

use std::sync::Mutex;
use std::sync::mpsc::sync_channel;
use std::thread::{scope, sleep};
use std::time::{Duration, Instant};

const CAKES: u32 = 10;

fn main() {
    let places = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(2);
    let start = Instant::now();
    let diary = Mutex::new(Vec::new());
    let note = |who: &str, cake: u32, from: Duration| {
        let line = format!("{who} {cake} {} {}", from.as_millis(), start.elapsed().as_millis());
        diary.lock().unwrap().push(line);
    };
    let work = |who: &str, cake: u32, ms: u64| {
        let from = start.elapsed();
        sleep(Duration::from_millis(ms));
        note(who, cake, from);
    };

    let (baked, to_decorate) = sync_channel(places);
    let (decorated, to_pack) = sync_channel(places);
    scope(|s| {
        s.spawn(move || {
            for cake in 1..=CAKES {
                work("bake", cake, 10);
                let from = start.elapsed();
                baked.send(cake).unwrap(); // Waits here if the belt is full.
                note("wait", cake, from);
            }
        });
        s.spawn(move || {
            for cake in to_decorate {
                work("decorate", cake, 40);
                decorated.send(cake).unwrap();
            }
        });
        s.spawn(move || {
            for cake in to_pack {
                work("pack", cake, 15);
            }
        });
    });
    println!("{}", diary.into_inner().unwrap().join("\n"));
}
