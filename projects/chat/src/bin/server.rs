//! Project: chat — a multiprocess chat server over TCP, zero dependencies.
//!
//! Run me:  cargo run -p chat --bin chat-server -- 7878
//!          cargo run -p chat --bin chat-client -- 127.0.0.1 7878 alice
//!
//! Wire protocol: one line per message, `\n`-terminated. The first line a
//! client sends is its display name (an empty line means "pick one for me").
//! After that the server is intentionally dumb: it broadcasts every line to
//! every other connected client, prefixed with the sender's name. All the
//! interesting Rust is in the concurrency: one thread per client, one mpsc
//! channel per client for outbound lines, and an Arc<Mutex<HashMap<..>>>
//! registry guarded by a single lock.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

/// Shared state: who is connected, and how to reach them.
type Room = Arc<Mutex<HashMap<u32, Sender>>>;

/// A handle for pushing lines to one client.
struct Sender {
    tx: std::sync::mpsc::Sender<String>,
}

fn main() {
    let port: u16 = std::env::args()
        .nth(1)
        .and_then(|p| p.parse().ok())
        .unwrap_or(7878);

    let listener = TcpListener::bind(("127.0.0.1", port)).expect("bind failed");
    println!("chat-server listening on 127.0.0.1:{port}");

    let room: Room = Arc::new(Mutex::new(HashMap::new()));
    let next_id = Arc::new(std::sync::atomic::AtomicU32::new(1));

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let room = Arc::clone(&room);
                let next_id = Arc::clone(&next_id);
                thread::spawn(move || {
                    if let Err(e) = handle_client(stream, room, &next_id) {
                        eprintln!("chat-server: client error: {e}");
                    }
                });
            }
            Err(e) => eprintln!("chat-server: accept error: {e}"),
        }
    }
}

fn handle_client(
    stream: TcpStream,
    room: Room,
    next_id: &std::sync::atomic::AtomicU32,
) -> std::io::Result<()> {
    let id = next_id.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let mut lines = BufReader::new(stream.try_clone()?).lines();

    // Handshake: the first line is the client's chosen name. Fall back to a
    // generated one when it is blank (or the client hung up immediately).
    let name = match lines.next() {
        Some(Ok(first)) if !first.trim().is_empty() => first.trim().to_string(),
        _ => format!("user{id}"),
    };

    // Register this client with the room.
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    room.lock().unwrap().insert(id, Sender { tx });

    // Announce arrival to everyone else.
    broadcast(&room, id, &format!("* {name} joined"));

    // Writer thread: pump this client's outbound channel to its socket.
    // try_clone gives an independent handle; this thread keeps reading.
    let write_half = stream.try_clone()?;
    let writer = thread::spawn(move || -> std::io::Result<()> {
        let mut socket = write_half;
        for line in rx.iter() {
            if socket.write_all(line.as_bytes()).is_err() {
                break;
            }
            if socket.write_all(b"\n").is_err() {
                break;
            }
        }
        Ok(())
    });

    // This thread: read inbound lines and broadcast them.
    // The loop ends on `/quit`, on EOF (client closed the socket) or on a
    // read error; all three mean the same thing: this client has left.
    for line in lines {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        if line.is_empty() {
            continue;
        }
        if line == "/quit" {
            break;
        }
        broadcast(&room, id, &format!("{name}: {line}"));
    }
    broadcast(&room, id, &format!("* {name} left"));

    // Unregister: dropping our Sender closes `rx`, which ends the writer
    // thread's `for line in rx.iter()` loop so the join below returns.
    room.lock().unwrap().remove(&id);
    let _ = writer.join();
    Ok(())
}

/// Send `message` to every client except `skip_id`. Dead senders are
/// pruned opportunistically: send() fails when the reader thread is gone.
fn broadcast(room: &Room, skip_id: u32, message: &str) {
    let mut dead = Vec::new();
    {
        let mut room = room.lock().unwrap();
        for (id, sender) in room.iter() {
            if *id == skip_id {
                continue;
            }
            if sender.tx.send(message.to_string()).is_err() {
                dead.push(*id);
            }
        }
        for id in &dead {
            room.remove(id);
        }
    }
}
