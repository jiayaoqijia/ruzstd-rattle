---
name: ruzstd-rattle
description: "Use ruzstd-rattle, a proved Zstandard decoder for Rattle with the interface of the Rust crate `ruzstd`: FrameDecoder::decode_all, decode_to_vec and StreamingDecoder over a slice, for frames of RFC 8878 with every block, literal and sequence type, repeat offsets, skippable frames and the XXH64 checksum. Use when Rattle code (.rt files) has to decompress .zst data from any source without panics or overflows, when porting Rust code that uses `ruzstd` to decode, or when a proof has to bound the output or rely on a piece of the format."
license: GPL-3.0-only
---

# ruzstd-rattle

The decoder of the Rust crate `ruzstd` 0.9.1, for Zstandard frames as RFC 8878 defines them. Every function is proved
to end and never to panic, for every input, and each piece of the format is proved against a definition of the RFC.
That the pieces together decode a whole frame is tested, not proved.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `ruzstd-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/ruzstd-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "ruzstd_rattle")
   local_path_override(module_name = "ruzstd_rattle", path = "../ruzstd-rattle")
   ```

3. Add `"@ruzstd_rattle//ruzstd"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proofs. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use ruzstd::{decode_to_vec, Error, FrameDecoder, StreamingDecoder};

// Every frame, into a new Vec of at most `limit` bytes; more is an error.
let data: Result<Vec<u8>, Error> = decode_to_vec(input, 1 << 20);

// Every frame, into the start of a buffer that you own.
let mut out = vec![0u8; 1 << 20];
let mut d = FrameDecoder::new();
d.set_max_window_size(8 << 20);             // the default is 128 MiB
let n: Result<usize, Error> = d.decode_all(input, &mut out);

// The first frame, read in pieces.
let mut s = StreamingDecoder::new(input, 1 << 20)?;
let got = s.read(&mut piece);               // 0 at the end
```

- **The output is yours**: `decode_all` writes only into `out`, from its start, and gives the number of bytes.
  `decode_to_vec` and `StreamingDecoder::new` allocate exactly their limit first.
- **Errors are values**, one of 26: `Truncated`, `BadMagicNumber`, `DictNotProvided`, `WindowTooBig`, `ReservedBit`,
  `BlockTooBig`, `ChecksumMismatch`, `ContentSizeMismatch`, `TargetTooSmall` and others for each damaged part.
- **Stricter than a lenient decoder**: a frame whose checksum, size in the header, reserved bit or bit streams are
  wrong is refused, as RFC 8878 says.
- No dictionaries, no encoder, and no `StreamingDecoder` over an `io::Read`.

## Prove with it

| Call | Contract |
|:--|:--|
| `decode_all(input, out)` | `length out.new ≡ length out.old`, and `result ≡ Ok n → n ≤ length out.old` |
| `decode_to_vec(input, limit)` | `result ≡ Ok v → length v ≤ limit` |
| `StreamingDecoder::read(buf)` | `result ≡ min (length buf.old) (left)`, and `buf.new ≡ take result (drop pos out) ++ drop result buf.old` |
| `block::copy_match(out, d, off, ml)` | needs `1 ≤ off ≤ d` and `d + ml ≤ length out`; `out.new ≡ grow (take d out.old) off ml ++ drop (d + ml) out.old` |
| `frame::header(input, at)` | `result ≡ header_of input.now at`, the whole `Result` |
| `block::lit_header(raw)` | `result ≡ lit_header_of raw.now` |

`grow`, `header_of`, `lit_header_of` and `cell_of` are in `Rattle.ruzstd.specs`; import them in a clause with
`ghost { from Rattle.ruzstd.specs use grow };`. `header_of` and `lit_header_of` are `unfoldable`: a proof that looks
inside needs `unfolding header_of`. `Rattle.ruzstd.specs.Lemmas` has `cell-covers` and `cell-once`, which say that the
cells of one symbol of an FSE table tile its states.

## Don't

- Don't assume the decoded content is proved to be the frame's: that is tested on 32,778 files, not proved.
- Don't pass a window limit you can't afford: the limit bounds what a frame may ask for, and `decode_all` refuses
  larger windows with `WindowTooBig`.
- Don't take the time of a call as independent of the data. It isn't proved.
