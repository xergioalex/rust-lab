//! Finds every place of a word in a whole book, while you write it.
use common::Global;

struct Book {
    /// Small letters without accents, one byte for each letter of the page.
    plain: Vec<u8>,
    needle: Vec<u8>,
    hits: Vec<u32>,
}

static BOOK: Global<Book> = Global::new();

/// Looks for the first and the last letter in sixteen places at once. Only when
/// both are there does it compare the rest.
fn find(text: &[u8], needle: &[u8], hits: &mut Vec<u32>) {
    hits.clear();
    let (n, m) = (text.len(), needle.len());
    if m == 0 || n < m {
        return;
    }
    let mut at = 0;
    #[cfg(target_arch = "wasm32")]
    {
        use core::arch::wasm32::*;
        let (first, last) = (u8x16_splat(needle[0]), u8x16_splat(needle[m - 1]));
        while at + m + 15 <= n {
            // Both reads end inside `text`: at + m - 1 + 16 <= n.
            let (a, b) = unsafe {
                (
                    v128_load(text.as_ptr().add(at).cast()),
                    v128_load(text.as_ptr().add(at + m - 1).cast()),
                )
            };
            let mut found = u8x16_bitmask(v128_and(u8x16_eq(a, first), u8x16_eq(b, last)));
            while found != 0 {
                let k = at + found.trailing_zeros() as usize;
                if &text[k..k + m] == needle {
                    hits.push(k as u32);
                }
                found &= found - 1;
            }
            at += 16;
        }
    }
    while at + m <= n {
        if text[at] == needle[0] && &text[at..at + m] == needle {
            hits.push(at as u32);
        }
        at += 1;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn init(size: usize) -> *mut u8 {
    BOOK.set(Book {
        plain: vec![0; size],
        needle: vec![0; 64],
        hits: Vec::with_capacity(1 << 16),
    });
    BOOK.get().plain.as_mut_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn needle() -> *mut u8 {
    BOOK.get().needle.as_mut_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn search(length: usize) -> usize {
    let Book {
        plain,
        needle,
        hits,
    } = BOOK.get();
    find(plain, &needle[..length.min(64)], hits);
    hits.len()
}
#[unsafe(no_mangle)]
pub extern "C" fn hits() -> *const u32 {
    BOOK.get().hits.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_all_the_places_also_when_they_overlap() {
        let mut hits = vec![];
        find(b"sancho y sancho, sanchosancho", b"sancho", &mut hits);
        assert_eq!(hits, [0, 9, 17, 23]);
        find(b"aaaaa", b"aa", &mut hits);
        assert_eq!(hits, [0, 1, 2, 3]);
    }

    #[test]
    fn nothing_to_look_for_finds_nothing() {
        let mut hits = vec![7];
        find(b"quijote", b"", &mut hits);
        assert!(hits.is_empty());
        find(b"qui", b"quijote", &mut hits);
        assert!(hits.is_empty());
    }
}
