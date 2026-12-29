# Changelog

Dates are UTC. One section per release, what changed and why, so a reader of the diff has the
sentence beside it.

## 0.1.0-pre.1

- First version.
- `Timestamp::from_unix` now returns `Result<Timestamp, TimestampError>`; `TimestampError` names
  the refused value and says whether the nanoseconds or the seconds were out of range.
- `Query::accept` and `Packet::parse` now return `PacketError` in place of `Reject`; `PacketError` carries each refused value in a named field, keeps the enum exhaustive with each data-bearing variant `#[non_exhaustive]`, and implements `Display` and `core::error::Error`.
- `PacketError` now implements `Hash`.
- `Timestamp::since` and `Sample::offset` decode over the fixed era window, so a clock more than 68
  years from the server keeps the right sign of the offset. The caller must keep its local clock
  inside the window, 1970 to 2104.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
