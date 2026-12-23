use std::thread;

fn main() {
    let result = thread::scope(|s| {
        let worker = s.spawn(|| {
            let empty: Vec<u32> = Vec::new();
            empty[0]
        });
        worker.join()
    });
    match result {
        Ok(value) => println!("the worker says {value}"),
        Err(_) => println!("one worker fell, and the program goes on"),
    }
}
