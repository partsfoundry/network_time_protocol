//! Fuzz `Query::accept` with arbitrary bytes and arbitrary timestamps.
//!
//! A reply parses from bytes an attacker chooses, and the arithmetic over four timestamps runs on
//! hostile input. Kani proves `Query::accept` total and coherent over all 48-byte packets and any
//! three timestamps; this target exercises the compiled code on the same shape. The input carries
//! three timestamps in its first 24 bytes (nonce, send time and destination time) and the reply in
//! the remaining bytes.
//!
//! On `Ok`, the sample carries the coherence conditions the Kani harness proves: a non-negative
//! delay, a stratum from 1 to 15, mode 4 and a nonzero transmit timestamp.

#![no_main]

use libfuzzer_sys::fuzz_target;
use network_time_protocol::{MAXIMUM_STRATUM, Query, Timestamp, mode};

fuzz_target!(|input: &[u8]| {
    let split = input.len().min(24);
    let (stamps, wire) = input.split_at(split);
    let timestamp = |offset: usize| {
        let mut bytes = [0u8; 8];
        if offset < stamps.len() {
            let end = (offset + 8).min(stamps.len());
            bytes[..end - offset].copy_from_slice(&stamps[offset..end]);
        }
        Timestamp::from_bits(u64::from_be_bytes(bytes))
    };
    let nonce = timestamp(0);
    let sent = timestamp(8);
    let destination = timestamp(16);
    let query = Query::with_nonce(sent, nonce);

    if let Ok(sample) = query.accept(wire, destination) {
        assert!(sample.delay.ticks() >= 0, "a negative delay escaped accept");
        assert_ne!(
            sample.response.transmit.bits(),
            0,
            "a zero transmit escaped accept"
        );
        assert!(
            (1..=MAXIMUM_STRATUM).contains(&sample.response.stratum),
            "a stratum outside 1..=15 escaped accept"
        );
        assert_eq!(sample.response.mode, mode::SERVER);
    }
});
