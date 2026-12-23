// Copyright 2026 The ruzstd-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The call that the benchmark times, here with the Rust crate.

pub fn decode(input: &[u8], out: &mut [u8]) -> usize {
    let mut d = ruzstd::decoding::FrameDecoder::new();
    match d.decode_all(input, out) {
        Ok(n) => n,
        Err(_) => 0,
    }
}
