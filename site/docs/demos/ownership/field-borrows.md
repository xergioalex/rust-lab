## Smart, up to the signature

The borrow checker follows each field separately. Reading `player.name` while changing `player.score` is fine.

Hide the same read behind a method and it fails. Rust judges a call by the **signature** of the function, never by its body. `fn name(&self) -> &str` says that the whole player is borrowed.

## Is that a flaw?

It is a decision. If the body counted, a small change inside a method could break code in another file, or in someone else's project. The signature is the contract.

It is also a real annoyance, and people who write Rust every day complain about it. Correct programs get refused. The usual ways out are to use the fields directly, to ask for smaller pieces, or to split the data as in the last program.
