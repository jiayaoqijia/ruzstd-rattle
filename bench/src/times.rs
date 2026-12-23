// Copyright 2026 The ruzstd-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times `FrameDecoder::decode_all` on the files in bench/data, which rust/ makes with the reference zstd: see
// README.md. This file also compiles against the Rust crate `ruzstd`, with which it compares, through
// rust/src/api.rs.

use crate::api;
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 9;

const FILES: [&str; 6] = [
    "text-1m-l3", "text-1m-l19", "mixed-1m-l3", "binary-1m-l1", "random-1m-l3", "text-4k-l3",
];

pub fn all(dir: &str) {
    let mut out: Vec<u8> = vec![0; 2 << 20];
    for name in FILES {
        let path = format!("{}/{}.zst", dir, name);
        let input = match std::fs::read(&path) {
            Ok(d) => d,
            Err(_) => {
                println!("cannot read {}: make bench/data first", path);
                return;
            }
        };
        let n = api::decode(&input, &mut out);
        // Enough rounds for about 20 ms a run.
        let t = Instant::now();
        black_box(api::decode(black_box(&input), &mut out));
        let once = t.elapsed().as_nanos() as u64;
        let rounds = if once == 0 { 1000 } else { (20_000_000 / once).max(1).min(100000) };
        let mut best = u64::MAX;
        for _ in 0..RUNS {
            let t = Instant::now();
            for _ in 0..rounds {
                black_box(api::decode(black_box(&input), &mut out));
            }
            best = best.min(t.elapsed().as_nanos() as u64);
        }
        let ns = best / rounds;
        let mbs = if ns == 0 { 0 } else { n as u64 * 1000 / ns };
        println!("{:<14} {:>8} bytes {:>10}.{} µs {:>6} MB/s", name, n, ns / 1000, (ns % 1000) / 100, mbs);
    }
}
