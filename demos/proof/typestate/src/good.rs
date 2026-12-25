use std::marker::PhantomData;

struct Open;
struct Closed;

/// The state is part of the type, and takes no memory.
struct Door<State> {
    name: &'static str,
    state: PhantomData<State>,
}

impl Door<Closed> {
    fn new(name: &'static str) -> Self {
        Door { name, state: PhantomData }
    }
    /// Takes the closed door and returns an open one.
    fn open(self) -> Door<Open> {
        println!("{} opens", self.name);
        Door { name: self.name, state: PhantomData }
    }
}

impl Door<Open> {
    fn close(self) -> Door<Closed> {
        println!("{} closes", self.name);
        Door { name: self.name, state: PhantomData }
    }
}

fn main() {
    let door = Door::new("The vault").open().close();
    println!("{} takes {} extra bytes to remember its state", door.name, size_of::<PhantomData<Closed>>());
}
