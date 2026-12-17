//! 10_lifetimes — generic lifetimes, lifetime elision, struct lifetimes.
//!
//! Run me:  cargo run --bin 10_lifetimes

/// The canonical annotated signature: the returned &str lives as long as
/// the shorter of the two inputs. You rarely need this annotation — the
/// compiler elides it — but understanding it explains every error message
/// you will ever see.
///
/// `'a` reads as: "there exists a lifetime 'a for which this holds".
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

/// A struct holding a reference must declare where the reference lives:
/// `Ex<'a>` cannot outlive the data it points at.
struct Ex<'a> {
    part: &'a str,
}

impl<'a> Ex<'a> {
    fn level(&self) -> i32 {
        3 // silly, but shows the impl block carries the lifetime too
    }
}

/// Static lifetime: data that lives for the whole program (string literals).
fn uses_static(s: &'static str) {
    println!("static view: {s}");
}

fn main() {
    // --- Elision in action ----------------------------------------------------
    // These compile WITHOUT any lifetime annotation because the elision
    // rules cover them:
    //   1. Every elided input reference gets its own lifetime.
    //   2. If there is exactly one input lifetime, it is assigned to all
    //      output references.
    //   3. If there are self parameters, &self's lifetime is assigned to
    //      all output references.
    let string1 = String::from("long string");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
        println!("longest (elided): {result}");
    } // string2 dropped here; `result` would dangle if it pointed into it.
      // The compiler rejects that case — see the commented error below.

    // The annotated version makes the same promise explicitly:
    let a = "long";
    let b = "longer";
    println!("longest (annotated): {}", longest(a, b));

    // --- Why annotation is sometimes REQUIRED ------------------------------------
    // With two independent input lifetimes and no self, the compiler cannot
    // know which one the output borrows from, so it demands 'a:
    //
    // fn longest_bad(x: &str, y: &str) -> &str { ... } // ERROR without 'a

    // --- Struct lifetimes ------------------------------------------------------------
    let story = String::from("the quick brown fox");
    let ex = Ex { part: &story };
    println!("ex part: {} (level {})", ex.part, ex.level());
    // `ex` cannot outlive `story`: borrowing rules apply to structs too.

    // --- 'static and owned escapes ---------------------------------------------------
    // to_string() allocates: the result owns its data, no lifetime needed.
    let escaped: String = story.to_string();
    println!("owned escape: {escaped}");

    uses_static("literals are 'static");
}
