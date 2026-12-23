# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `ruzstd`

Copyright (c) 2019 Moritz Borcherding, and the authors of [KillingSpark/zstd-rs](https://github.com/KillingSpark/zstd-rs),
under the [MIT](licenses/ruzstd/LICENSE) license.

| Files | Follow |
|:--|:--|
| `ruzstd/src` | The decoder of version 0.9.1: the order in which it reads a frame, a block, the literals and the sequences; the names `FrameDecoder`, `StreamingDecoder`, `decode_all` and `set_max_window_size`, and the default window of 128 MiB; the tables of baselines and extra bits, and the predefined FSE counts, which are those of RFC 8878 |

The code inside is new, and so are the definitions in `ruzstd/specs`, which follow RFC 8878 rather than the crate.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## RFC 8878

[RFC 8878](https://www.rfc-editor.org/rfc/rfc8878), Zstandard Compression and the `application/zstd` Media Type, by
Y. Collet and M. Kucherawy. The definitions in `ruzstd/specs` and the comments name its sections. No text of it is
copied beyond the names of fields.

## `twox-hash-rattle`

The folder `twox_hash` is a copy of the `twox_hash` package of
[twox-hash-rattle](https://github.com/jiayaoqijia/twox-hash-rattle) at commit 5a97e59, with its proofs, unchanged. It
is under the same license and has the same authors. Its own sources are the Rust crate `twox-hash` (Copyright 2015
Jake Goulding, under [MIT](licenses/twox-hash/LICENSE.txt)), the xxHash specification by Yann Collet, and the ports
that its THIRD_PARTY.md names.

## Other Rattle ports

- `take-set-snoc` and `replicate-snoc` in `ruzstd/proofs/Huff.antt`, about writing one past a prefix, follow lemmas
  of [bitstream-io-rattle](https://github.com/jiayaoqijia/bitstream-io-rattle).
- The shape of `tests/vector_test`, `bench`, `example` and the documents, and the script of the planted bugs, are
  adapted from [smallstr-rattle](https://github.com/jiayaoqijia/smallstr-rattle) and
  [bitstream-io-rattle](https://github.com/jiayaoqijia/bitstream-io-rattle), under the same license and by the same
  authors.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the [Apache License
2.0](licenses/rattle/LICENSE). They aren't part of this repository, but a program that you build contains parts of
them.
