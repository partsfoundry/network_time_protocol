# What the crate proves, and where a solver was the wrong tool

The crate carries nine Kani harnesses in `src/verification.rs`. Each harness quantifies over a
domain that tests cannot enumerate, and each carries a falsification patch under `falsifications/`
that turns it red at its own assertion.

## The harnesses

| harness | what it quantifies over |
|---|---|
| `the_era_pivot_is_exact_over_the_window` | every Unix second from 1970 to 2104, all 4.2 billion: encode then decode returns the identity across both eras and the boundary |
| `nanoseconds_survive_the_fixed_point` | nanoseconds under 2^16 (see below) |
| `decoding_any_wire_value_is_total` | all 2^64 timestamp bit patterns: no panic, and the nanosecond returned stays under one second |
| `out_of_range_is_refused` | every input to `from_unix`: `Ok` exactly inside the window, never an aliased answer |
| `parse_then_serialize_is_the_identity` | all 2^384 48-byte packets |
| `an_unmatched_origin_is_always_rejected` | all 2^384 packets: no combination of the other 40 bytes gets one past the nonce check |
| `accepting_is_total_and_a_sample_is_coherent` | all 2^384 packets and any three timestamps: `accept` never panics or overflows, and an accepted sample has a non-negative delay, a stratum from 1 to 15, mode 4 and a nonzero transmit timestamp |
| `a_consistent_exchange_is_accepted` | any four timestamps whose decoded differences over the fixed era window are non-negative, with a round trip covering the turnaround: `accept` takes the reply, and the delay and offset are the `RFC 5905` formulas |
| `the_interval_conversions_are_total` | every `i128` tick count `Interval::from_ticks` takes: `nanoseconds` and `microseconds` never overflow, and neither changes the interval's sign |

A model checker earns its place on the three 2^384 harnesses, because the domain is unenumerable
and the code reads bytes from the network.

## The nanosecond round trip is the exception

The property is `ticks_to_nanoseconds(nanoseconds_to_ticks(n)) == n`. A tick is 2^-32 seconds,
about 233 ps, so rounding to nearest in both directions brings every nanosecond back. Truncating
only the conversion to ticks still does, because the lost part of a tick is under half a nanosecond.
Truncating the conversion back to nanoseconds does not: 1 ns becomes 4 ticks and then 0 ns. The
failure reaches across the whole domain, not only the low corner below 2^16. With both directions
truncating, 65,535 of the first 65,536 values and 65,536 of the last 65,536 values below 10^9 fail
the round trip. Kani is bad at this property because a bit-blasting model checker handles
multiplication poorly and this composes two multiplications.
Measured on an M-series laptop with kissat:

| bound on `n` | solver time |
|---|---|
| 2^16 | 9 s |
| 2^20 | 212 s |
| 2^30 (the real range) | killed at 10 minutes, twice |

The solver cost grows by about four times per bit, so the full range is out of reach by roughly
five orders of magnitude. A restatement of the division by its defining inequality
(`t*d <= x < (t+1)*d`) replaces a division circuit with a shift-and-add one. It did not help, and
that experiment identified the multiplication rather than the division as the cost.

The answer is not a cleverer harness. The domain is 10^9 values, and running the code on every one
of them takes about 0.6 s. The test `every_nanosecond_survives_the_round_trip` therefore tries all
of them, which is a complete verification and strictly stronger than a bounded solver result. The
manifest sets `[profile.test] opt-level = 2` to keep that sweep quick, and under Miri the test
walks a prime stride with the edges included. The bounded Kani harness stays as the regression
guard on the low corner, and the sweep covers the whole domain, where truncation fails the round
trip as the counts above show.

The general rule is worth keeping. A model checker is the tool for domains too big to enumerate,
not a better tool for domains that are not. Check first whether you can try all of them.
