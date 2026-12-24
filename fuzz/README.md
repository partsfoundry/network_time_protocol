# Fuzz targets of `network_time_protocol`

The targets use cargo-fuzz and need a nightly toolchain. From the repository root:

```sh
rustup toolchain install nightly --profile minimal
cargo install --locked cargo-fuzz
cargo +nightly fuzz list
cargo +nightly fuzz build
```

The weekly workflow runs every target for five minutes. To run one by hand for five minutes, give
libFuzzer a scratch directory first, so that what it finds does not land among the committed
inputs. The directory sits under `target/`, which git ignores, so it stays inside the clone:

```sh
mkdir -p target/fuzz-work
cargo +nightly fuzz run <target> target/fuzz-work -- -max_total_time=300
```

A run that reaches the time limit with no crash is a pass.

A crash input is not committed: it becomes a regression test in the crate, beside the code it
broke.

## `network_time_protocol_accept`

The target reads the first 24 bytes of its input as three big-endian timestamps (nonce, send time
and destination time) and feeds the remaining bytes to `Query::accept`. On `Ok`, it asserts the
conditions the Kani coherence harness proves: a non-negative delay, a stratum from 1 to 15, a server
mode and a nonzero transmit timestamp.
