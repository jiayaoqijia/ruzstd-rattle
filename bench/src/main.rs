// Copyright 2026 The ruzstd-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod api;
mod times;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or("bench/data".to_string());
    times::all(&dir);
}
