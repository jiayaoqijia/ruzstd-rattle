// Copyright 2026 The ruzstd-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes the cases that tests/vector_test checks: compressed texts, made by the reference `zstd` at several levels
//! and by the crate's own encoder, and damaged copies of them, each with what the crate and the reference `zstd`
//! decode it to.
//!
//! The file named on the command line gets, for each case:
//!
//! - its name: one byte of length, then the name;
//! - the input: four bytes of length, little-endian, then the bytes;
//! - the crate's answer, then the reference's: one byte, 1 if it decoded and 0 if not, four bytes of the output's
//!   length and eight of its XXH64 with seed 0, all 0 on an error.
//!
//! Both decode into at most 4 MiB, as `vector_test` does. `zstd` has to be on the PATH.

use std::io::Write;
use std::process::{Command, Stdio};

const LIMIT: usize = 4 << 20;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x = self.0;
        (x ^ (x >> 29)).wrapping_mul(0xbf58476d1ce4e5b9) ^ (x >> 32)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn hash(data: &[u8]) -> u64 {
    twox_hash::XxHash64::oneshot(0, data)
}

/// What the crate decodes the input to: every frame, as `FrameDecoder::decode_all` does into 4 MiB.
fn by_crate(input: &[u8]) -> Option<Vec<u8>> {
    let mut out = vec![0u8; LIMIT];
    let mut d = ruzstd::decoding::FrameDecoder::new();
    match d.decode_all(input, &mut out) {
        Ok(n) => {
            out.truncate(n);
            Some(out)
        }
        Err(_) => None,
    }
}

/// What the reference `zstd` decodes it to, or nothing if it refuses it or would give more than 4 MiB.
fn by_reference(input: &[u8]) -> Option<Vec<u8>> {
    let mut child = Command::new("zstd")
        .args(["-d", "-q", "-c", "--no-progress"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("zstd");
    let mut stdin = child.stdin.take().unwrap();
    let data = input.to_vec();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&data);
    });
    let out = child.wait_with_output().expect("zstd");
    let _ = writer.join();
    if out.status.success() && out.stdout.len() <= LIMIT { Some(out.stdout) } else { None }
}

fn compress(data: &[u8], args: &[&str]) -> Vec<u8> {
    let mut child = Command::new("zstd")
        .args(["-q", "-c", "--no-progress"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("zstd");
    let mut stdin = child.stdin.take().unwrap();
    let input = data.to_vec();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let out = child.wait_with_output().expect("zstd");
    let _ = writer.join();
    assert!(out.status.success(), "zstd {:?}", args);
    out.stdout
}

const WORDS: [&str; 24] = [
    "the", "frame", "block", "of", "literals", "and", "sequences", "with", "a", "window", "offset", "match",
    "Huffman", "table", "state", "zstd", "decoder", "in", "Rattle", "proof", "is", "to", "be", "checked",
];

fn data(kind: u64, n: usize, r: &mut Rng) -> Vec<u8> {
    let mut v = Vec::with_capacity(n);
    match kind {
        0 => v.resize(n, 0),
        1 => (0..n).for_each(|_| v.push(r.next() as u8)),
        2 => {
            while v.len() < n {
                let w = WORDS[r.below(WORDS.len() as u64) as usize];
                v.extend_from_slice(w.as_bytes());
                v.push(if r.below(12) == 0 { b'\n' } else { b' ' });
                if r.below(40) == 0 {
                    v.extend_from_slice(format!("{}", r.below(100000)).as_bytes());
                }
            }
            v.truncate(n);
        }
        3 => {
            let p = 1 + r.below(40) as usize;
            let pat: Vec<u8> = (0..p).map(|_| r.next() as u8).collect();
            (0..n).for_each(|i| v.push(pat[i % p]));
        }
        4 => {
            let k = 2 + r.below(14);
            (0..n).for_each(|_| v.push(b'a' + r.below(k) as u8));
        }
        5 => {
            let mut x: u32 = r.next() as u32;
            while v.len() < n {
                x = x.wrapping_add(1 + r.below(3) as u32);
                v.extend_from_slice(&x.to_le_bytes());
            }
            v.truncate(n);
        }
        _ => {
            // Pieces of the other kinds, and copies of earlier pieces.
            while v.len() < n {
                let m = 1 + r.below(2000) as usize;
                if !v.is_empty() && r.below(3) == 0 {
                    let from = r.below(v.len() as u64) as usize;
                    let len = m.min(v.len() - from);
                    let piece = v[from..from + len].to_vec();
                    v.extend_from_slice(&piece);
                } else {
                    let piece = data(r.below(6), m, r);
                    v.extend_from_slice(&piece);
                }
            }
            v.truncate(n);
        }
    }
    v
}

fn put(file: &mut Vec<u8>, name: &str, input: &[u8]) {
    let name = name.as_bytes();
    file.push(name.len().min(255) as u8);
    file.extend_from_slice(&name[..name.len().min(255)]);
    file.extend_from_slice(&(input.len() as u32).to_le_bytes());
    file.extend_from_slice(input);
    for answer in [by_crate(input), by_reference(input)] {
        match answer {
            Some(out) => {
                file.push(1);
                file.extend_from_slice(&(out.len() as u32).to_le_bytes());
                file.extend_from_slice(&hash(&out).to_le_bytes());
            }
            None => file.extend_from_slice(&[0; 13]),
        }
    }
}

fn damage(input: &[u8], r: &mut Rng) -> Vec<u8> {
    let mut v = input.to_vec();
    match r.below(6) {
        0 if !v.is_empty() => {
            let i = r.below(v.len() as u64) as usize;
            v[i] ^= 1 << r.below(8);
        }
        1 if !v.is_empty() => {
            let i = r.below(v.len() as u64) as usize;
            v[i] = r.next() as u8;
        }
        2 => {
            let k = r.below(v.len() as u64 + 1) as usize;
            v.truncate(k);
        }
        3 => {
            for _ in 0..1 + r.below(4) {
                v.push(r.next() as u8);
            }
        }
        4 if v.len() > 12 => {
            // Damage the start, where the headers are.
            let i = r.below(12.min(v.len() as u64)) as usize;
            v[i] ^= 1 << r.below(8);
        }
        _ => {
            for _ in 0..1 + r.below(8) {
                if v.is_empty() {
                    break;
                }
                let i = r.below(v.len() as u64) as usize;
                v[i] ^= r.next() as u8;
            }
        }
    }
    v
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).expect("folder");
    }
    let rounds: usize = std::env::args().nth(2).map(|s| s.parse().unwrap()).unwrap_or(400);
    let mut r = Rng(0x2b992ddfa23249d6);
    let mut file = Vec::new();
    let mut good: Vec<Vec<u8>> = Vec::new();
    let sizes = [0usize, 1, 2, 3, 7, 16, 100, 255, 1000, 4096, 20000, 70000, 131072, 140000, 300000];
    let levels: [&[&str]; 10] = [
        &["-1"],
        &["-3"],
        &["-9"],
        &["-19"],
        &["--fast=5"],
        &["-3", "--no-check"],
        &["-6", "--zstd=wlog=10"],
        &["-12", "--zstd=wlog=12,hlog=10"],
        &["--ultra", "-22"],
        &["-1", "--zstd=strat=1"],
    ];
    let mut count = 0usize;
    for round in 0..rounds {
        let kind = r.below(7);
        let n = if round < sizes.len() * 3 { sizes[round % sizes.len()] } else { sizes[r.below(sizes.len() as u64) as usize] };
        let n = if n > 1000 { n - r.below(n as u64 / 4) as usize } else { n };
        let d = data(kind, n, &mut r);
        let li = r.below(levels.len() as u64) as usize;
        let mut args: Vec<String> = levels[li].iter().map(|s| s.to_string()).collect();
        if r.below(2) == 0 {
            args.push(format!("--stream-size={}", d.len()));
        }
        let level = if li == 8 && n > 140000 { vec!["-19".to_string()] } else { args };
        let level_refs: Vec<&str> = level.iter().map(|s| s.as_str()).collect();
        let z = compress(&d, &level_refs);
        put(&mut file, &format!("zstd {} kind {} n {}", level.join(" "), kind, d.len()), &z);
        count += 1;
        good.push(z);
        if round % 4 == 0 {
            let level = match r.below(3) {
                0 => ruzstd::encoding::CompressionLevel::Uncompressed,
                _ => ruzstd::encoding::CompressionLevel::Fastest,
            };
            let z = ruzstd::encoding::compress_to_vec(&d[..], level);
            put(&mut file, &format!("ruzstd kind {} n {}", kind, d.len()), &z);
            count += 1;
            good.push(z);
        }
        if round % 5 == 0 && good.len() > 2 {
            // Two frames, with a skippable frame between them.
            let a = &good[r.below(good.len() as u64) as usize];
            let b = &good[r.below(good.len() as u64) as usize];
            let mut v = a.clone();
            let skip = r.below(20) as usize;
            v.extend_from_slice(&(0x184D2A50u32 + r.below(16) as u32).to_le_bytes());
            v.extend_from_slice(&(skip as u32).to_le_bytes());
            (0..skip).for_each(|_| v.push(r.next() as u8));
            v.extend_from_slice(b);
            put(&mut file, "two frames", &v);
            count += 1;
        }
    }
    // Damaged copies of the good texts.
    for k in 0..good.len() * 4 {
        let g = &good[k % good.len()];
        if g.len() > 400000 {
            continue;
        }
        let v = damage(g, &mut r);
        put(&mut file, &format!("damaged {}", k % good.len()), &v);
        count += 1;
    }
    // Random bytes after a frame header.
    for k in 0..rounds {
        let mut v = vec![0x28, 0xb5, 0x2f, 0xfd];
        let n = r.below(64) as usize;
        (0..n).for_each(|_| v.push(r.next() as u8));
        put(&mut file, &format!("noise {}", k), &v);
        count += 1;
    }
    std::fs::write(&path, &file).expect("write");
    eprintln!("{} cases", count);
}
