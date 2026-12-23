# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

> [!IMPORTANT]
> **Only tested, not proved (Partial):** that `decode_all` joins the proved pieces into the frame that RFC 8878
> defines, on 32,778 files against the crate and the reference `zstd`; how the symbols of an FSE table are spread over
> its states; and reading the counts of an FSE table and the weights of a Huffman table. **Missing:** dictionaries,
> the encoder, and reading from an `io::Read`. **Neither proved nor tested:** anything about time.

## What is proved

**Every function ends and never panics, for every input.** The crate root has `#![total]`, so this holds for each
function, the public ones and those inside. Every index, every subtraction, every shift and every cast is proved to be
in range, so a damaged or hostile file can't make the decoder read or write out of bounds, overflow, or loop forever.

**The output stays within what it was given.** `decode_all` keeps the output's length and gives at most that many
bytes; `decode_to_vec` gives at most its limit. A match is checked against the start of its frame before it is copied,
and `copy_match` asks for that in its contract.

**Each piece does what RFC 8878 says.** The definitions in [`ruzstd/specs/Lib.antt`](ruzstd/specs/Lib.antt) name
their sections:

- `header_of` (3.1.1.1) gives the whole `Result` of a frame header, in the order in which the code finds the errors:
  `Truncated`, `ReservedBit`, `Truncated` for the window byte, the dictionary or the size, then `WindowTooBig`. `frame::header` is
  proved equal to it.
- The block header (3.1.1.2) and `lit_header_of` (3.1.1.3.1.1), the whole `Result` of a literals header.
- `back` (4.1): the bits of a stream read backward, from the highest bit of the last byte, with zeros past the start.
  `Back::get` gives exactly the next `n` of them, and keeps the reader's state, `holds`, true.
- `cell_of` (4.1.1): the baseline and the number of bits of the `k`-th state of a symbol. `baseline` is proved equal
  to it. [`ruzstd/specs/Lemmas.antt`](ruzstd/specs/Lemmas.antt) proves that the cells of a symbol tile the states,
  each state in one cell only.
- A step of FSE decoding (4.1): `init` takes the first `log` bits, `symbol` the symbol of the cell, and `update` the
  baseline plus the cell's number of bits.
- `canon` (4.2.1): the canonical prefix code of a list of code lengths, longest codes first. `build_table` gives a
  table equal to `canon` of the weights' lengths, and refuses weights that don't fill it.
- `decode_stream` (4.2.2) gives exactly the number of literals of its stream, and refuses a stream whose bits aren't
  consumed exactly. The four streams of a block (3.1.1.3.1.6) each give `(regen + 3) / 4`, and the last the rest.
- The values of a sequence (3.1.1.3.2.1): the offset, the match length and the literal length, each the baseline of its
  code plus its extra bits, read in this order.
- `repeat` and `shift` (3.1.1.5): the offset of a sequence and the new three repeat offsets.
- `grow`: a match of `ml` bytes at distance `off`, each byte the one `off` before it. `copy_match`, which copies `off`
  bytes at a time, is proved to give exactly that, so an overlapping match repeats as a byte-by-byte copy does.

**The checksum is the XXH64 of the content.** `twox_hash::XxHash64::oneshot` is proved equal to the definition of
XXH64 in [`twox_hash/specs`](twox_hash/specs); the decoder compares its low 32 bits with the frame's.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, `twox_hash` included, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does `decode_all` give the frame of the RFC? | Each piece is proved; that the frame loop and the block loop call them in the right order with the right state is tested on 32,778 files |
| Is each state of an FSE table given to one symbol, as the spread of 4.1.1 says? | Tested by every compressed file; the contract of `build` gives only the table's accuracy |
| Are the counts of an FSE table and the weights of a Huffman table read as the RFC says? | Tested; the contracts give bounds |
| Does it behave as the Rust crate does? | Where the crate and the reference `zstd` agree, the port agrees with both on every file. For damaged files, see [Tests](README.md#tests) |
| Does the time depend on the data? | Yes |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** A proof shows that the code does what they say, not that they say what RFC 8878 means. They
  are short, and name their sections, so that they can be read against the RFC.
- **`twox_hash`**, a copy of [twox-hash-rattle](https://github.com/jiayaoqijia/twox-hash-rattle), whose contracts the
  same build proves.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The contracts of Rattle's standard library**, for slices, `Vec` and `copy_within`, and its model of the processor
  and of Linux.

## How the build was checked

Bugs were planted in the code, one at a time, and the build was run on each: see [the README](README.md#tests). A bug
counts only if the build refused it with an open goal or a proof that a value breaks.
