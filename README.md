# varint-codec

A small unsigned varint codec. Varints pack an integer into seven-bit groups,
least significant group first, setting the high bit on every byte except the
last one. This crate encodes `u64` values and decodes them from anything that
implements `Read`, so a `BufReader` around a file or socket is enough.

## Quick start

```
$ cargo run -- encode 300
172 2

$ cargo run -- encode 300 --hex
ac02

$ cargo run -- decode ac02
300
```

`encode` prints decimal byte values by default; `--hex` gives the compact form
that fits in a log line.

## How it works

`encode_into` shifts seven bits off the value at a time and stops when nothing
is left. `decode` reads one byte at a time, masks the payload, and shifts it into
place, so you can call it repeatedly on the same reader to walk a stream of
numbers.

The decoder rejects three cases: input that ends inside a varint, a varint
longer than ten bytes, and a tenth byte that would overflow a `u64`.

## Commands

| command | what it does |
| --- | --- |
| `encode <number>` | prints the varint bytes for one value |
| `decode <hex>` | turns hex bytes back into a number |
| `stream` | reads one decimal number per line on stdin and prints hex |

Numbers can be decimal or `0x`-prefixed, and underscores are ignored, so
`0xffff_ffff` is accepted.

## Streaming input

```
$ printf '1\n300\n65535\n' | cargo run -- stream
01
ac02
ffff03
```

`stream` wraps stdin in a `BufReader` and writes through a `BufWriter`. Blank
lines are skipped.

## Development

```
cargo test
```

Tests live in `tests/codec_test.rs` and cover boundary values, truncated input,
and the ten byte cap.

## Limitations

Only unsigned 64-bit values are supported; there is no zigzag encoding for
signed numbers. When reading from a stream, `decode` does not report how many
bytes it consumed, so use `decode_slice` when you need the count.
