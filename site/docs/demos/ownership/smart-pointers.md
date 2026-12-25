## Three kinds of box

- `Box<T>`: one owner, and the value lives on the heap. Each tenant's suitcase is one.
- `Rc<T>`: several owners. It counts them, and the last one to leave frees the value.
- `RefCell<T>`: moves the borrow rules from the compiler to the running program. Break them and it panics.

## The key and the note

Every tenant has a key to the flat, an `Rc`. If the flat also keeps a real key to each tenant, they hold each other. When everyone forgets about them, the counts are still above zero. That is a **reference cycle**, and the memory is lost.

The way out is `Weak`: a note that says "you live here" and does not keep you there.

## What Rust does not promise

People often say that Rust has no memory leaks. It is not true, and the official book says so. Rust promises that you will not use memory that was freed, or change it from two places at once. Forgetting to free it is allowed. A garbage collector would have cleaned this one.
