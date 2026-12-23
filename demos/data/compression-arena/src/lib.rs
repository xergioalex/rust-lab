//! Makes a text smaller with five formats, and checks that it comes back.

use ruzstd::encoding::{CompressionLevel, compress_to_vec};
use serde::Serialize;
use std::io::Read;

const LARGEST: usize = 1 << 20;

/// The simplest idea: "aaaa" becomes "4 times a". Good only for repetitions.
fn runs(text: &[u8]) -> Vec<u8> {
    text.chunk_by(|a, b| a == b)
        .flat_map(|run| run.chunks(255))
        .flat_map(|run| [run.len() as u8, run[0]])
        .collect()
}

fn from_runs(packed: &[u8]) -> Vec<u8> {
    packed
        .as_chunks::<2>()
        .0
        .iter()
        .flat_map(|&[times, byte]| std::iter::repeat_n(byte, times.into()))
        .collect()
}

fn brotli(text: &[u8]) -> Vec<u8> {
    let mut packed = Vec::new();
    brotli::CompressorReader::new(text, 4096, 9, 22)
        .read_to_end(&mut packed)
        .expect("reading from memory does not fail");
    packed
}

fn from_brotli(packed: &[u8]) -> Vec<u8> {
    let mut text = Vec::new();
    brotli::Decompressor::new(packed, 4096)
        .read_to_end(&mut text)
        .expect("our own file");
    text
}

fn from_zstd(packed: &[u8]) -> Vec<u8> {
    let mut text = Vec::new();
    ruzstd::decoding::StreamingDecoder::new(packed)
        .expect("our own file")
        .read_to_end(&mut text)
        .expect("our own file");
    text
}

#[derive(Serialize)]
struct Score {
    before: usize,
    after: usize,
    returned: bool,
}

/// The first line is the format, and the rest is the text.
pub fn compete(input: &[u8]) -> String {
    let cut = input
        .iter()
        .position(|&b| b == b'\n')
        .unwrap_or(input.len());
    let text = input.get(cut + 1..).unwrap_or_default();
    let text = &text[..text.len().min(LARGEST)];

    let (packed, back) = match &input[..cut] {
        b"runs" => {
            let packed = runs(text);
            (packed.len(), from_runs(&packed))
        }
        b"lz4" => {
            let packed = lz4_flex::compress_prepend_size(text);
            (
                packed.len(),
                lz4_flex::decompress_size_prepended(&packed).expect("our own file"),
            )
        }
        b"deflate" => {
            let packed = miniz_oxide::deflate::compress_to_vec(text, 9);
            let back = miniz_oxide::inflate::decompress_to_vec(&packed).expect("our own file");
            (packed.len(), back)
        }
        b"zstd" => {
            let packed = compress_to_vec(text, CompressionLevel::Fastest);
            (packed.len(), from_zstd(&packed))
        }
        _ => {
            let packed = brotli(text);
            (packed.len(), from_brotli(&packed))
        }
    };
    let score = Score {
        before: text.len(),
        after: packed,
        returned: back == text,
    };
    serde_json::to_string(&score).expect("valid JSON")
}

labkit::bytes_demo!(compete);

#[cfg(test)]
mod tests {
    use super::*;
    use labkit::SplitMix64;

    #[test]
    fn everything_comes_back() {
        let mut dice = SplitMix64::new(7);
        let noise: Vec<u8> = (0..5000).map(|_| dice.next_u64() as u8).collect();
        for text in [&b""[..], b"a", &b"rust ".repeat(900), &[b'z'; 1000], &noise] {
            for format in ["runs", "lz4", "deflate", "zstd", "brotli"] {
                let answer = compete(&[format.as_bytes(), b"\n", text].concat());
                assert!(answer.contains("\"returned\":true"), "{format} {answer}");
            }
        }
    }

    #[test]
    fn runs_double_an_ordinary_text() {
        assert!(compete(b"runs\nabcdef").contains("\"after\":12"));
    }
}
