<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">ruzstd-rattle</h1>

<p align="center">
  <strong>A Zstandard decoder that is safe for any input, proved</strong>
  <br />
  The Rust crate <a href="https://github.com/KillingSpark/zstd-rs"><code>ruzstd</code></a>'s decoder, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/any%20input-no%20panic%2C%20no%20overflow-brightgreen" alt="any input: no panic, no overflow" />
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20ruzstd%200.9.1%20and%20zstd%201.5.5-32%2C778%20files-blue" alt="tested against ruzstd 0.9.1 and zstd 1.5.5: 32,778 files" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/KillingSpark/zstd-rs"><img src="https://img.shields.io/badge/port%20of-ruzstd-dea584?logo=rust&amp;logoColor=white" alt="port of: ruzstd" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved, for every input:** decoding ends, never panics or overflows, writes only into the output it was given, never
> reaches before the start of a frame for a match, and gives at most the limit it was given. **Proved exactly, piece by
> piece, against RFC 8878:** the backward bit reader; the cells of an FSE table and that they tile its states; a step of
> FSE decoding; the Huffman table from its weights, which is the canonical prefix code and fills the table exactly; the
> number of literals of each Huffman stream and that it is consumed exactly; the values of a sequence from its codes;
> the repeat offsets; a match, as a copy one byte at a time; and the headers of a frame, a block and the literals, with
> the error that each gives. **Only tested, not proved (Partial):** that `decode_all` puts these pieces together into
> the whole frame, which 32,778 files compare with the crate and with the reference `zstd`; how the symbols of an FSE
> table are spread over its states; and reading the counts of an FSE table and the weights of a Huffman table.
> **Missing:** dictionaries, the encoder, and reading from an `io::Read`: `StreamingDecoder` decodes a frame from a
> slice into memory first. **Limits:** a frame with a checksum is checked against it, and a frame whose header gives its
> size must have that size, so some damaged files that would decode are refused.

`ruzstd` is a Zstandard decoder in pure Rust. This port decodes the frames of RFC 8878 with all of their parts: raw, RLE
and compressed blocks; literals that are raw, RLE or Huffman-coded, with direct or FSE-coded weights, one or four
streams, and the table of the block before; sequences with predefined, RLE, compressed and repeated FSE tables; the
three repeat offsets; windows up to a limit that you choose; skippable frames; and the XXH64 checksum.

```rust
use ruzstd::{decode_to_vec, FrameDecoder, StreamingDecoder};

let data: Vec<u8> = decode_to_vec(&compressed, 1 << 20)?;  // at most 1 MiB, or an error

let mut out = vec![0u8; 1 << 20];
let mut d = FrameDecoder::new();
d.set_max_window_size(8 << 20);
let n = d.decode_all(&compressed, &mut out)?;            // every frame, into the start of `out`

let mut s = StreamingDecoder::new(&compressed, 1 << 20)?;  // the first frame, read in pieces
let mut piece = [0u8; 4096];
let got = s.read(&mut piece);
```

| Claim | Basis |
|:--|:--|
| For any input, it ends, nothing panics or overflows, and nothing is written outside the output | **Proved** |
| It gives no more bytes than the output's length or the limit, and no match reaches before the frame | **Proved** |
| The bit reader, the FSE cells and step, the Huffman table, the streams of literals, the sequences, the offsets, the matches and the headers do what RFC 8878 says | **Proved**, piece by piece |
| The cells of a symbol of an FSE table cover each state exactly once | **Proved**, and offered to callers as a lemma |
| `decode_all` gives the frame that the RFC defines, or an error | **Tested**, on 32,778 files against the crate and the reference `zstd` |
| 1.5 to 2.1 times as fast as the crate on compressed files, 11 times on random data | **Measured**, on one machine |

## Features

- **Every part of a frame but dictionaries**, as listed above, with windows up to 3.75 TiB if you allow them; the
  default is 128 MiB, as in the crate.
- **Checks on the data**: the XXH64 checksum of a frame, when it has one; the size in its header; the reserved bit; the
  size of a block, at most 128 KiB and the window; the counts and accuracy of FSE tables; the weights of a Huffman
  table; the number of literals of each stream; and the end of every bit stream.
- **One error for each fault**, from a list of 26, so that a program can tell a truncated file from a damaged one.
- **No `unsafe`**, and no dependencies but a copy of [twox-hash-rattle](https://github.com/jiayaoqijia/twox-hash-rattle)'s
  proved XXH64.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Rust](https://rustup.rs), [Bazelisk](https://bazel.build/install/bazelisk),
installed as `bazel`, and for the tests and benchmarks the reference `zstd` on your `PATH`. Rattle has no package
manager and no binary release, so build its compiler from source first. That takes four to six hours, needs 32 GiB of
memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

All of it, from Rattle to the benchmarks. Clone Rattle, build it, get this repository beside it, check every proof,
and run the tests:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/ruzstd-rattle.git
cd ruzstd-rattle
bazel build //...
bazel run //example

# Compress texts with zstd at several levels and with the crate, damage copies of them, and write what the crate
# and zstd decode them to; then replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/cases.bin 400)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.bin

# Compare the speed with the Rust crate
(cd bench/rust && cargo run --release -- --make ../data)
bazel run //bench -- $PWD/bench/data
(cd bench/rust && cargo run --release -- ../data)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release -- ../data)
```

The first build also checks the proofs of Rattle's standard library, which took about 10 minutes here. This
library's own proofs take about 10 minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "ruzstd_rattle")
local_path_override(module_name = "ruzstd_rattle", path = "../ruzstd-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@ruzstd_rattle//ruzstd",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The crate root has
`#![total]`, so every function is proved to end and never to panic, for every input, with every index in range and
every addition and shift within its type.

```mermaid
flowchart LR
    src["<b>ruzstd/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    hash["<b>twox_hash</b><br/>proved XXH64"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    specs["<b>ruzstd/specs</b><br/>RFC 8878, as definitions"] --> antt
    proofs["<b>ruzstd/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

The definitions are in [`ruzstd/specs/Lib.antt`](ruzstd/specs/Lib.antt), each with the section of RFC 8878 that it
follows.

| Function | Promise |
|:--|:--|
| `FrameDecoder::decode_all`, `decode_to_vec`, `StreamingDecoder::new` | End for every input, never panic, keep the output's length, and give at most its length or the limit |
| `StreamingDecoder::read`, `remaining` | Copy exactly the next bytes of the frame, `min` of the room and what is left, and move on by as many |
| `frame::header` | Exactly `header_of`: the window, the size, the checksum flag, the dictionary and the length of a frame header, or `Truncated`, `ReservedBit` or `WindowTooBig`, in that order |
| `frame::block_header` | The last flag, the type and the size of a block header |
| `frame::le` | The number in `n` bytes, little-endian |
| `block::lit_header` | Exactly `lit_header_of`: the kind, the sizes and the streams of a literals header, or `LiteralsHeader` |
| `bits::Back::get` | The next `n` bits read backward, `back src c n`: the highest bit of the last byte first, then zeros past the start |
| `fse::init`, `update`, `symbol` | A state is the first `log` bits; the next state is the baseline of its cell plus its number of bits; the symbol is that of the cell |
| `fse::baseline` | Exactly `cell_of`: the baseline and the number of bits of the `k`-th state of a symbol (section 4.1.1) |
| `huff::build_table` | A table of `2 ^ bits` cells that is `canon` of the code lengths of the weights: the canonical prefix code, longest codes first; weights that don't fill it are `HuffmanWeights` |
| `huff::decode_stream` | Exactly the number of literals of its stream, with the bits consumed exactly, or an error |
| `block::extra` | The offset, the match length and the literal length of a sequence: each its baseline plus its extra bits, read in the RFC's order |
| `block::history` | The offset of a sequence and the new repeat offsets, `repeat` and `shift` (section 3.1.1.5) |
| `block::copy_match` | `grow`: each byte of a match is the byte `off` before it, as if copied one at a time, so an overlapping match repeats |

[`ruzstd/specs/Lemmas.antt`](ruzstd/specs/Lemmas.antt) proves, for callers, that the cells of one symbol of an FSE
table tile its states: `cell-covers` gives each state a cell, and `cell-once` says it has only one. The
[example](example) uses the first.

### What is tested only

That `decode_all` joins the pieces into the frame of the RFC is left to the tests: the proof of each piece stops at its
contract, and no definition of a whole frame is written and proved. So are the spread of the symbols of an FSE table
over its states, and reading its counts and the weights of a Huffman table, whose contracts give only bounds.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions.** A proof shows that the code does what they say, not that they say what RFC 8878 means. They are
  the part to review, in [`ruzstd/specs`](ruzstd/specs), and the 32,778 files check them against two decoders.
- **`twox_hash`.** The checksum calls a copy of [twox-hash-rattle](https://github.com/jiayaoqijia/twox-hash-rattle)'s
  XXH64, whose contract the same build proves.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The time that a call takes depends on the data. A program can still end because it has no stack or heap left.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, of `ruzstd` alone:

| Code | Contracts | Definitions of RFC 8878 and lemmas for callers | Invariants and proofs |
|--:|--:|--:|--:|
| 1,319 | 177 | 190 | 786 |

Safety for any input came almost for free: the default tactic proved nearly every index, bound and loop measure once
the invariants carried the lengths. The work was in the exact pieces. The backward bit reader needed a model of a
stream read from its end, `back`, and eleven lemmas about how a refill and a take move along it. The Huffman table was
rewritten as one cursor over its cells, so that its invariant is `canon` of a prefix of the code lengths. The cells of an
FSE table became linear once a state is counted in units of `2 ^ (L - e)`. A frame header, a block and a sequence were
split into functions of their own, so that each goal stays small enough for the tactic.

## Design

The decoder follows the crate's structure: a frame header, then blocks, each with its literals and its sequences, then
the checksum. It decodes straight into the output that it is given, so the window is the output itself, and a match
copies within it. A match that overlaps itself copies `off` bytes at a time, which is the same as one at a time, and
the proof says so. The backward bit reader keeps up to 64 bits in a word and refills it a byte at a time. A block's
scratch, its tables and its literals live in a `Scratch` that the next block reuses, as the crate does, so the
Huffman table and the FSE tables can repeat.

The checks that the RFC asks for are made where the data is read: the reserved bit in the header, the size of each
block, the end of each bit stream, and each Huffman stream's own number of literals. The checksum and the size in the
header are compared at the end of the frame.

## API

| Part | Available |
|:--|:--|
| `FrameDecoder` | `new`, `set_max_window_size`, `max_window_size`, `decode_all` |
| `StreamingDecoder` | `new` over a slice, with a limit; `read`, `remaining`, `input_used` |
| Functions | `decode_to_vec`, and the pieces: `frame::header`, `frame::block_header`, `block::lit_header`, `block::copy_match`, `bits::Back` |
| `Error` | 26 variants, from `Truncated` and `BadMagicNumber` to `ChecksumMismatch` and `ContentSizeMismatch` |

### What is missing

- Dictionaries: a frame that needs one gives `DictNotProvided`.
- The encoder.
- `StreamingDecoder` over an `io::Read`, and the crate's step-by-step `FrameDecoder` (`init`, `decode_blocks`,
  `collect`): the port decodes a whole frame at a time.

## Use it with an AI model

[`skills/ruzstd-rattle`](skills/ruzstd-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/ruzstd-rattle
/plugin install ruzstd-rattle@ruzstd-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/ruzstd-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read the Zstandard frames that my service receives into a buffer of 1 MiB, and prove that a reply is never longer
> than that buffer.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`ruzstd/src`](ruzstd/src) | The code, with its contracts |
| [`ruzstd/specs`](ruzstd/specs) | RFC 8878 as definitions, and the lemmas for callers |
| [`ruzstd/proofs`](ruzstd/proofs) | The loop invariants and the proofs of the code |
| [`twox_hash`](twox_hash) | The copy of twox-hash-rattle's XXH64, with its proofs |
| [`example`](example) | A small program with contracts and their proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the crate and the reference `zstd` |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays files that [`tests/oracle`](tests/oracle) writes, and compares what it decodes with what the
Rust crate 0.9.1 and the reference `zstd` 1.5.5 decoded: whether each decodes, and the length and XXH64 of the output.
The oracle compresses zeros, random bytes, text, repeated patterns, small alphabets, counters and mixed data of 0 bytes to 300 KB with `zstd` at ten
settings, from `--fast=5` to `--ultra -22`, with and without checksums and sizes, with small windows and with other
strategies; a quarter also with the crate's own encoder. It joins frames with skippable frames between them, damages
four copies of every file (a bit flipped, in the headers or anywhere, a byte changed, up to eight bytes changed, cut
short, or bytes added at the end), and writes noise after a magic number.

| Set | Files | Passed |
|:--|--:|--:|
| The [quickstart](#quickstart)'s, 400 rounds | 2,979 | 2,979 |
| 4,000 rounds | 29,799 | 29,799 |

Four in five files are damaged on purpose, and decoders may judge such a file differently. A file passes when the port
gives what both others give, or, where those two differ, what one of them gives, or refuses a file that they decode to
two different outputs. In these cases the port follows RFC 8878. An empty input decodes to no bytes.

<details>
<summary><b>15 planted bugs that the build refused with a false goal</b></summary>

Each bug went into a copy of the code, one at a time, and the trial of its function was run on it. Here are those that
the build refused with an open goal of a contract, or with a proof that a value breaks:

| Bug | What refused it |
|:--|:--|
| `frame::header` always says `Truncated` | The proof of `result ≡ header_of`, over a valid header of 8 bytes |
| `frame::header` reads the checksum flag from bit 1 | The proof of `checksum ≡ eqb (desc / 4 % 2) 1` |
| `block::lit_header` gives one literal more in the 3-byte form | The proof of `result ≡ lit_header_of`, at the header byte 6 |
| `frame::block_header` takes the size from bit 4 | The goal `result.2 ≡ le_at input i 3 / 8` |
| `block::history` keeps the old second offset as the third | The goal `h.new ≡ shift of ll h.old result` |
| `fse::baseline` gives the doubled states no extra bit | The proof of `result ≡ cell_of L e p k`, at values 2 and 3 |
| `fse::update` reads the number of bits from 3 bits of the cell | The goal of the next state |
| `fse::symbol` keeps 7 bits of the cell | The goal `result ≡ get_or cells st 0 % 256` |
| `bits::Back::get` gives 1 for no bits | The goal `result ≡ back src c 0`, and `result < 2 ^ 0` |
| `huff::decode_stream` accepts a stream one literal short | The goal `result ≡ Ok n → n ≡ end` |
| `block::extra` reads the literal bits before the match bits | The goal of the values of a sequence |
| `StreamingDecoder::read` moves on one byte too far | The invariant `pos ≤ length out` |
| `FrameDecoder::decode_all` counts one byte more | The goal `result ≡ Ok n → n ≤ length out` |
| `decode_to_vec` adds a byte at the end | The goal `result ≡ Ok v → length v ≤ limit` |
| `block::copy_match` copies from one byte later | The proof of the chunks' invariant `from + off ≡ d`, at `d = 1`, `off = 1`, `ml = 2` |

Two harmless changes were accepted, as they should be: `pos = pos + len` for `pos += len` in `build_table`, and
`<=` for `<` in the size of a chunk of `copy_match`, which gives the same chunk. Three bugs were refused only because a
hand-written proof no longer fit the code, and aren't counted: in `Back::take`, in the cells of `build_table`, and a
`copy_match` that moves a match overlapping by one byte as one block. The log of each bug has no `has no field`.

</details>

## Benchmarks

Microseconds to decode each file with `decode_all` into a buffer that is already there, and the lower the better. The
files are 1 MiB, or 4 KiB, compressed by `zstd` 1.5.5 at the level in their name; `bench/rust -- --make` makes them.
`Rust` is `ruzstd` 0.9.1, compiled by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last
column lets rustc assume it too. Each figure is the best of five runs, each the best of nine, of the three taken in
turn on a machine that other jobs were using.

| File | Port | Rust | Rust, AVX2 | Port against the faster Rust |
|:--|--:|--:|--:|:--|
| text, level 3 | 3,806 | 6,482 | 6,564 | 1.7× faster |
| text, level 19 | 2,275 | 4,724 | 4,935 | 2.1× faster |
| mixed data, level 3 | 3,953 | 7,146 | 6,986 | 1.8× faster |
| binary, level 1 | 6,137 | 10,023 | 9,795 | 1.6× faster |
| random bytes, level 3 | 180 | 1,973 | 2,068 | 11× faster |
| text of 4 KiB, level 3 | 19.3 | 29.8 | 30.7 | 1.5× faster |

The port decodes straight into the output that it is given, which is its window, while the crate decodes into a
window of its own and copies out of it; random bytes are stored as raw blocks, so for them the copy is all there is.
The backward bit reader refills a byte at a time, and is not the bottleneck here. Under load the figures vary by up to
15% from run to run. Run it on your machine with the commands of the [quickstart](#quickstart).

## FAQ

**Why does it refuse some damaged files?** Because RFC 8878 says to: a frame whose checksum doesn't match, whose size
isn't the one in its header, or whose header has the reserved bit set isn't decoded, and neither are literals whose
streams aren't used up exactly.

**Can a file make it use much memory?** It writes only into the output that you give it, and `decode_to_vec` and
`StreamingDecoder::new` allocate exactly their limit. A block's scratch is at most 128 KiB of literals and a bounded
number of sequences.

**Which of the crate's advisories does this rule out?** RustSec lists two for `ruzstd`, both fixed by 0.9.1, the
version ported here: RUSTSEC-2024-0400, reads of uninitialised and out-of-bounds memory, and RUSTSEC-2026-0344, a
small input that exhausts memory. For the port, the first kind is ruled out by the proofs, which cover every read and
write; for the second, the output is bounded by the limit that the caller gives, and the scratch of a block by a fixed
amount, as a block holds at most 128 KiB of literals and a bounded number of sequences.

**Is it constant time?** No. Compression isn't secret-safe anyway: don't decode secrets next to an attacker's data.

## Security

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/ruzstd-rattle/security/advisories/new)
and not in a public issue. [SECURITY.md](SECURITY.md) says more.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and propose a change.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). The decoder follows the Rust crate
[`ruzstd`](https://github.com/KillingSpark/zstd-rs) by Moritz Borcherding, under MIT, whose notice is in
[`licenses/ruzstd`](licenses/ruzstd), and RFC 8878. The XXH64 is [twox-hash-rattle](https://github.com/jiayaoqijia/twox-hash-rattle)'s.
[THIRD_PARTY.md](THIRD_PARTY.md) has the details.
