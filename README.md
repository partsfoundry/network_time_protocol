# network_time_protocol

[![check](https://github.com/partsfoundry/network_time_protocol/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/partsfoundry/network_time_protocol/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/partsfoundry/network_time_protocol/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/partsfoundry/network_time_protocol/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/partsfoundry/network_time_protocol#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.88%2B-blue.svg)](https://github.com/partsfoundry/network_time_protocol/blob/main/Cargo.toml)

The Network Time Protocol (NTP) version 4 (NTPv4) wire format (`RFC 5905`) is pure computation:
parse and encode the 48-byte packet, convert the 1900-epoch fixed-point timestamp, and compute the
offset and delay. It also runs the response checks that give plain NTP its off-path spoofing
resistance. The crate is `no_std` with no dependencies and no `unsafe`. It owns no socket, no clock
and no policy; the caller that owns the clock applies the offset and holds the authority to set it.

The crate implements unauthenticated NTPv4 only. It has no Network Time Security (NTS) of
`RFC 8915` and no `RFC 5905` symmetric-key message authentication code (MAC). It accepts exactly 48
bytes, so it refuses extension fields and MACs rather than ignore authentication data. An off-path
attacker must guess the 64-bit nonce in `Query::with_nonce`, and an on-path attacker reads that
nonce from the request. Treat every sample as untrusted input that a caller may propose and never
set. The crate carries a fixed era pivot and expires on 26 February 2104; `Timestamp::from_unix`
refuses values outside its window instead of wrapping them.

## What it does

`Packet::parse` decodes 48 bytes without judging them, and `Packet::to_bytes` encodes a packet back
to the same bytes. `Timestamp` holds the 64-bit 1900-epoch value; `Timestamp::from_unix` and
`Timestamp::to_unix` convert between it and Unix seconds and nanoseconds inside the representable
window of 1970 to 2104. `ShortFormat` holds the 16.16 root delay or dispersion, and `Interval` holds
a signed offset or delay with saturating nanosecond and microsecond accessors.

`Query::with_nonce` builds a request carrying the caller's send time and a 64-bit nonce on the wire.
`Query::request` returns the 48 bytes to send. `Query::accept` checks a reply and returns a
`Sample` with the offset, the delay and the parsed response. It refuses a wrong length, a wrong
version or mode, a mismatched origin, a kiss-o'-death, a stratum above `MAXIMUM_STRATUM` and an
unsynchronized leap indicator. It also refuses a zero transmit timestamp, a root distance at or
above `MAXIMUM_ROOT_DISTANCE`, a nonzero reference timestamp later than the transmit timestamp,
and timestamps that disagree with causality. Each refusal is a `PacketError` variant in that order.

The crate owns no socket: the caller sends `Query::request` over the User Datagram Protocol (UDP)
to port 123 (the `PORT` constant) and hands the reply, with its arrival time, to `Query::accept`.
The caller draws the 64 random bits of each nonce from its own entropy source; the crate has no
random number generator and takes the nonce as given. `Sample::offset` is how far the caller's
clock is behind the server's, so the caller adds it to its own clock to agree with the server, and
`Sample::delay` is the round-trip time less the server's turnaround. `Sample::offset` and
`Timestamp::since` compute over the fixed era window, so a clock more than 68 years from the
server still keeps the right sign. The caller must keep its local clock inside the window, 1970
to 2104, for example by starting it from a build date. The crate cannot represent a time outside
it.

A `Query` serves one request. A reply to an earlier query fails the origin check because each query
carries its own nonce. A caller that keeps one nonce across requests must refuse a repeated transmit
timestamp itself, because the crate keeps no replay state. `RFC 5905` drops a packet whose transmit
timestamp equals the last accepted one, and that state belongs to the caller.

## EXAMPLES

```rust
use network_time_protocol::{Packet, Query, Timestamp, VERSION, leap, mode};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    // T1: what our clock said when we sent. The nonce is separate, and is 64 random bits.
    let sent = Timestamp::from_unix(1_800_000_000, 0)?;
    let nonce = Timestamp::from_bits(0x9e37_79b9_7f4a_7c15);
    let query = Query::with_nonce(sent, nonce);

    // On the wire the transmit field is the nonce, not the time; a server never interprets it.
    let request = Packet::parse(&query.request())?;
    assert_eq!(request.transmit, nonce);
    assert_eq!(request.mode, mode::CLIENT);

    // A server whose clock is 2 seconds ahead of ours, taking 1 ms to turn the request around.
    let reply = Packet {
        leap: leap::NONE,
        version: VERSION,
        mode: mode::SERVER,
        stratum: 2,
        origin: request.transmit,
        receive: Timestamp::from_unix(1_800_000_002, 20_000_000)?,
        transmit: Timestamp::from_unix(1_800_000_002, 21_000_000)?,
        ..Packet::default()
    };

    let dest = Timestamp::from_unix(1_800_000_000, 41_000_000)?;
    let sample = query.accept(&reply.to_bytes(), dest)?;

    assert_eq!(sample.offset.nanoseconds() / 1_000_000, 2_000);
    assert_eq!(sample.delay.nanoseconds() / 1_000_000, 40);

    // A reply whose origin does not match the nonce is rejected.
    let mut spoof = reply;
    spoof.origin = Timestamp::ZERO;
    assert!(query.accept(&spoof.to_bytes(), dest).is_err());
    Ok(())
}
```

## What is proven

Nine Kani harnesses in `src/verification.rs` prove these properties, and each carries a
falsification patch under `falsifications/` that turns it red at its own assertion:

- `the_era_pivot_is_exact_over_the_window`: every Unix second from 1970 to 2104 encodes and decodes
  back to itself, across both eras and the 2036 boundary.
- `nanoseconds_survive_the_fixed_point`: every nanosecond below 2^16 survives the tick conversion.
- `decoding_any_wire_value_is_total`: all 2^64 timestamp bit patterns decode without a panic, and
  the nanosecond stays under one second.
- `out_of_range_is_refused`: `Timestamp::from_unix` returns `Ok` exactly inside the window and
  the valid sub-second range, and never aliases a value outside it.
- `parse_then_serialize_is_the_identity`: all 2^384 48-byte packets parse and encode back to the
  same bytes.
- `an_unmatched_origin_is_always_rejected`: all 2^384 packets whose origin differs from the nonce
  fail `Query::accept`, whatever the other 40 bytes hold.
- `accepting_is_total_and_a_sample_is_coherent`: `Query::accept` is total over all 2^384 packets and
  any three timestamps, and an accepted sample has a non-negative delay, a stratum from 1 to 15, a
  server mode and a nonzero transmit timestamp.
- `a_consistent_exchange_is_accepted`: any four timestamps whose decoded differences over the fixed
  era window are non-negative and whose round trip covers the server's turnaround produce an
  accepted reply with the `RFC 5905` offset and delay.
- `the_interval_conversions_are_total`: every `i128` tick count converts to nanoseconds and
  microseconds without overflow and keeps its sign.

The exhaustive nanosecond sweep in `every_nanosecond_survives_the_round_trip` runs the conversion on
all 10^9 values in its domain and takes about 0.6 to 2 s optimized. It took 0.6 s on an M-series
laptop, 1.55 s under `cargo test --release` and 1.9 s under `cargo test` on an x86_64 host. Kani
cannot finish that domain because the conversion composes two multiplications, so the bounded
harness guards the low corner and the test covers every value. The manifest sets
`[profile.test] opt-level = 2` to keep the sweep quick, and under Miri the test walks a prime stride
with the edges included. The measurements and the solver timings are in `docs/what-is-proved.md`.

## The 2036 problem

An NTP timestamp holds 32 bits of seconds since 1900 and 32 bits of binary fraction. The seconds
roll over on 7 February 2036 at 06:28:16 UTC, so the field alone cannot name the era. The crate
reads the high bit of the seconds field as a fixed pivot rather than a guess against a local
clock. High bit set means era 0, counted from 1900; high bit clear means era 1, counted from the
2036 rollover. The representable window runs from 1970 to 2104. `Timestamp::since` and
`Query::accept` subtract decoded timestamps over that window, so an exchange across the rollover
and one between clocks more than 68 years apart both keep the right sign. `docs/era-pivot.md` gives
the epoch arithmetic, the case against a nearest-era rule and the exact window.

## Building and testing

Install Rust with [rustup](https://rustup.rs): run
`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh` and open a new shell.
The `+1.88`, `+nightly` and `rustup target add` commands below assume rustup.

`cargo test` links test binaries, so it needs a C compiler and linker (`cc`); `cargo build` does
not. On Ubuntu, install the `build-essential` package:

```sh
sudo apt-get update
sudo apt-get install build-essential
```

```sh
cargo build
cargo test
rustup target add aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf x86_64-unknown-none
cargo build --lib --target aarch64-unknown-none-softfloat
cargo build --lib --target riscv64imac-unknown-none-elf
cargo build --lib --target x86_64-unknown-none
```

The crate has no feature flags, and `cargo test` runs the host tests and the doctests, including
the example under `EXAMPLES` in this README. The crate package does not carry the `fuzz/`
directory (`Cargo.toml` leaves it out), so fuzzing needs a clone of the repository. The directory
holds a cargo-fuzz target that feeds arbitrary bytes and three arbitrary timestamps to
`Query::accept` and checks the same coherence conditions as the Kani harness. The target needs
cargo-fuzz and a nightly toolchain. From the repository root:

```sh
rustup toolchain install nightly --profile minimal
cargo install --locked cargo-fuzz
mkdir -p target/fuzz-work
cargo +nightly fuzz run network_time_protocol_accept target/fuzz-work -- -max_total_time=300
```

The scratch directory sits under `target/`, which git ignores, so the inputs the fuzzer finds do
not land among the committed inputs. The run stops after five minutes, and a run that reaches the
time limit with no crash is a pass. `fuzz/README.md` describes the target.

### Running the proofs

Install Kani with `cargo install --locked kani-verifier --version 0.68.0`, then run `cargo kani
setup`. The setup step installs the `nightly-2026-08-21` toolchain through rustup and downloads a
model checker, so it needs network access. A full `cargo kani` run takes about 45 seconds and
peaks at about 0.7 gigabytes of memory; measure it with
`/usr/bin/time -v cargo kani`, from the `time` package. On Ubuntu, install that package with
`sudo apt-get update && sudo apt-get install time`. Run one harness with its full path:

```sh
cargo kani --harness verification::the_era_pivot_is_exact_over_the_window --exact
```

A passing run prints warnings about an unstable feature and unsupported constructs, and lines
about `assume(false)` paths and unreachable code. Read the final line instead:
`Complete - 9 successfully verified harnesses, 0 failures, 9 total.`

Each patch under `falsifications/` weakens one property and turns its harness red. Apply one in a
compatible checkout and run its harness alone:

```sh
git apply falsifications/verification.the_era_pivot_is_exact_over_the_window.patch
cargo kani --harness verification::the_era_pivot_is_exact_over_the_window --exact
git checkout -- src
```

A compatible checkout is one that still holds the lines the patch shows as context and as removed,
in the same item of `src/lib.rs`. The patch's `Region:` line holds a digest of those lines. They may
have moved, but a change to any of them makes the patch incompatible. Restore the source before
applying another patch.

Kani prints `VERIFICATION:- FAILED`, and how much it names depends on the assertion it reaches.
Three patches print the failing assertion's text in `src/verification.rs`
(`an_unmatched_origin_is_always_rejected`, `decoding_any_wire_value_is_total` and
`the_interval_conversions_are_total`). `accepting_is_total_and_a_sample_is_coherent` prints the
harness's lines in `src/verification.rs` with Kani's placeholder message (`This is a placeholder
message; Kani doesn't support message formatted at runtime`). The other five
(`the_era_pivot_is_exact_over_the_window`, `nanoseconds_survive_the_fixed_point`,
`out_of_range_is_refused`, `parse_then_serialize_is_the_identity` and
`a_consistent_exchange_is_accepted`) print only that placeholder message at a location inside
`core`, with no `src/verification.rs` line among the failed checks, and the patch's
`Expected to fail` line names the assertion. The patches carry `Region:` headers that tie each
hunk to its source text. The `proofs` job checks
them with `falsify.py`, which is in the helpers directory of
[`partsfoundry/crate-workflows`](https://github.com/partsfoundry/crate-workflows) at the commit
that `.github/workflows/proofs.yml` pins.

## Using it

The project has not published this crate. Depend on it by git,
pinned to a commit of this repository's `main` and never to a branch:

```toml
[dependencies]
network_time_protocol = { git = "https://github.com/partsfoundry/network_time_protocol", rev = "<full commit hash>" }
```

Run `cargo doc --open` in a checkout of this repository to read the documentation. The project
hosts no documentation site while the crate remains unpublished.

## BUGS

- No NTS and no symmetric-key MAC: an on-path attacker reads the nonce and forges a reply that
  passes every check.
- The crate keeps no replay state. A caller that reuses a nonce across requests must reject a
  repeated transmit timestamp itself.
- The crate accepts exactly 48 bytes only, so it refuses any packet with an extension field or a
  MAC.
- No server selection, clock filtering, combining, retry policy or slewing. Those belong to the
  caller that owns the clock.
- The fixed era pivot expires on 26 February 2104, and Unix seconds start at 1970 because the
  crate returns an unsigned second. `Sample::offset` and `Timestamp::since` are exact only inside
  the pivot's window, 1970 to 2104 for a local clock. A caller whose clock has no battery backup
  must start the local clock inside that window, for example from a build date, because the crate
  cannot represent a time outside it. The server's time must lie inside the window too: an
  exchange across 26 February 2104 reads about 136 years wrong. `RFC 5905` section 6 takes the
  modular difference, which reads that exchange right and fails past 68 years instead. This crate
  chooses the fixed window.
- A root distance of exactly 16 seconds is refused, matching the `RFC 5905` reference `packet()`
  check, and a nonzero reference timestamp later than the transmit timestamp is refused.

## Minimum Rust version

Rust 1.88. To check it, install the toolchain and its bare-metal targets, then run the tests and
the three bare-metal builds with `+1.88`:

```sh
rustup toolchain install 1.88 --profile minimal
rustup target add --toolchain 1.88 aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf x86_64-unknown-none
cargo +1.88 test
cargo +1.88 build --lib --target aarch64-unknown-none-softfloat
cargo +1.88 build --lib --target riscv64imac-unknown-none-elf
cargo +1.88 build --lib --target x86_64-unknown-none
```

## License

Licensed under either of the MIT license (`LICENSE-MIT`) or the Apache License, Version 2.0
(`LICENSE-APACHE`), at your option.
