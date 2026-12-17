# Project: chat

A multiprocess chat over TCP with zero dependencies: a broadcast server and
an interactive client, both built from `std::net` + `std::thread` + `mpsc`.

## What it teaches

- TCP servers: `TcpListener::incoming`, one thread per client, graceful disconnect.
- Concurrency patterns from lesson 13 in the wild: `Arc<Mutex<HashMap>>` registry,
  mpsc channels fanning messages out to every connected client.
- Two-thread client: reader thread prints, main thread sends; why you never
  `join` a thread whose job is to block forever.
- Line-based wire protocol with a one-line handshake (the name), the simplest
  possible framing, easy to debug with `nc`.

## Run it

Open three terminals:

```sh
# terminal 1
cargo run -p chat --bin chat-server -- 7878

# terminal 2
cargo run -p chat --bin chat-client -- 127.0.0.1 7878 alice

# terminal 3
cargo run -p chat --bin chat-client -- 127.0.0.1 7878 bob
```

Type in any client; everyone else sees `name: message`. `/quit` leaves the room.
The server assigns names (`user1`, `user2`, ...) when you do not pass one.

The protocol is plain text, so `nc 127.0.0.1 7878` works as a client too: the
first line you type is your name (press Enter on an empty line for a generated
one), and every line after that is a message.

## What to notice

- The server never trusts a client: a dead sender is pruned on the next broadcast.
- `try_clone` on a `TcpStream` is how you get an independent read half and
  write half without splitting the type.
- Exercise: add private messages (`/msg user3 hi`) — the room registry already
  knows every name.

## Next

You have finished the lab. Extend it: add a `projects/` entry of your own,
or port lesson 15's executor idea to real I/O.