//! A search tool in 30 lines, to know how much of the speed comes for free.
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::{env, fs};

fn search(path: &Path, word: &str, out: &mut impl Write) -> io::Result<()> {
    if path.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            if !entry.file_type()?.is_symlink() {
                search(&entry.path(), word, out)?;
            }
        }
        return Ok(());
    }
    // A file that is not text is skipped.
    let Ok(text) = fs::read_to_string(path) else {
        return Ok(());
    };
    for line in text.lines().filter(|line| line.contains(word)) {
        writeln!(out, "{}:{line}", path.display())?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let (Some(word), Some(path)) = (args.next(), args.next()) else {
        eprintln!("Usage: mini <word> <path>");
        std::process::exit(2);
    };
    let mut out = BufWriter::new(io::stdout().lock());
    search(Path::new(&path), &word, &mut out)?;
    out.flush()
}
