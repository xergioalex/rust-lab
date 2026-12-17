//! Project: chat — interactive client.
//!
//! Run me:  cargo run -p chat --bin chat-client -- 127.0.0.1 7878 [name]
//!
//! Two threads: one reads the socket and prints, one reads stdin and sends.
//! The join handle of the reader thread is never joined — when stdin ends,
//! main exits and the process tears down. That is deliberate: it shows the
//! difference between "thread finished" and "process finished".

use std::io::{self, BufRead, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let host = args.next().unwrap_or_else(|| "127.0.0.1".to_string());
    let port = args.next().unwrap_or_else(|| "7878".to_string());
    // No name given -> send an empty line and let the server pick one.
    let name = args.next().unwrap_or_default();

    let addr = format!("{host}:{port}");
    let mut stream = TcpStream::connect(&addr)
        .map_err(|e| io::Error::new(e.kind(), format!("connect to {addr}: {e}")))?;
    // Handshake: the first line we send is our display name.
    writeln!(stream, "{name}")?;
    let shown = if name.is_empty() {
        "a server-assigned name"
    } else {
        &name
    };
    println!("connected to {addr} as {shown} (type /quit to leave)");

    // Shared flag so the reader thread can stop when we are done.
    let alive = Arc::new(AtomicBool::new(true));

    // Reader thread: print everything the server sends.
    let socket_read = stream.try_clone()?;
    let alive_for_reader = Arc::clone(&alive);
    let reader = thread::spawn(move || {
        let mut lines = io::BufReader::new(socket_read.try_clone().expect("clone"));
        while alive_for_reader.load(Ordering::Acquire) {
            match lines.next_line_or_block() {
                LineOutcome::Line(line) => println!("{line}"),
                LineOutcome::Closed => break,
            }
        }
    });

    // Main thread: send what the user types.
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let outgoing = if line.trim() == "/quit" {
            "/quit".to_string()
        } else {
            line
        };
        if stream.write_all(outgoing.as_bytes()).is_err() || stream.write_all(b"\n").is_err() {
            break; // server gone
        }
        if outgoing == "/quit" {
            break;
        }
    }

    alive.store(false, Ordering::Release);
    // Detach the reader: when main returns, the process exits anyway.
    drop(reader);
    Ok(())
}

/// Tiny helper so the reader thread can distinguish "line" from "EOF".
enum LineOutcome {
    Line(String),
    Closed,
}

trait NextLineOrBlock {
    fn next_line_or_block(&mut self) -> LineOutcome;
}

impl<R: BufRead> NextLineOrBlock for R {
    fn next_line_or_block(&mut self) -> LineOutcome {
        let mut buf = String::new();
        match self.read_line(&mut buf) {
            Ok(0) => LineOutcome::Closed,
            Ok(_) => LineOutcome::Line(buf.trim_end_matches(['\n', '\r']).to_string()),
            Err(_) => LineOutcome::Closed,
        }
    }
}
