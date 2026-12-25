//! Three servers answer at different speeds. usage: race-timeline <join|select|timeout>

use std::time::Duration;
use tokio::time::{Instant, sleep, timeout};

/// Tells when a request ends, also when nobody waits for it any more.
struct Request {
    name: &'static str,
    start: Instant,
    finished: bool,
}

impl Drop for Request {
    fn drop(&mut self) {
        let how = if self.finished {
            "answered"
        } else {
            "cancelled"
        };
        println!("{} {how} {}", self.name, self.start.elapsed().as_millis());
    }
}

async fn ask(name: &'static str, ms: u64, start: Instant) -> &'static str {
    let mut request = Request {
        name,
        start,
        finished: false,
    };
    sleep(Duration::from_millis(ms)).await;
    request.finished = true;
    name
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let start = Instant::now();
    let bogota = ask("bogota", 60, start);
    let madrid = ask("madrid", 140, start);
    let tokyo = ask("tokyo", 220, start);

    let result = match std::env::args().nth(1).as_deref() {
        Some("select") => tokio::select! {
            name = bogota => format!("{name} won"),
            name = madrid => format!("{name} won"),
            name = tokyo => format!("{name} won"),
        },
        Some("timeout") => {
            let all = async { tokio::join!(bogota, madrid, tokyo) };
            match timeout(Duration::from_millis(100), all).await {
                Ok(_) => "all arrived".to_string(),
                Err(_) => "time is up".to_string(),
            }
        }
        _ => {
            tokio::join!(bogota, madrid, tokyo);
            "all arrived".to_string()
        }
    };
    println!("end {} {result}", start.elapsed().as_millis());
}
