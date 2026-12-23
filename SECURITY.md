# Security policy

A security report here is about shipped code: a way to make the crate corrupt memory it confines,
spend unbounded resources, or verify a property that does not hold. Report through GitHub's
private vulnerability reporting, which this repository has enabled. What you get back is a real
person reading the report, not a triage queue.

Two facts about how this code is written are worth knowing before you read it. Most of it was
written by AI agents working in parallel, with one human reviewing the design and the
outcomes. And only some of the properties the crate claims are proved. Each property listed under
`What is proven` in `README.md` is a Kani harness in `src/verification.rs`, with a falsification
patch under `falsifications/` that shows what turns it red. The harness for the nanosecond round
trip covers only the values below 2^16; the unit test `every_nanosecond_survives_the_round_trip`
runs all 10^9. Some other claims rest on unit tests in `src/lib.rs`, which check chosen inputs.
Among them are the refusals in `Query::accept` that no harness covers: a wrong length
(`a_reply_of_the_wrong_size_is_refused_rather_than_truncated`), a wrong version
(`the_wrong_mode_is_refused_even_when_everything_else_is_perfect`), an unsynchronized leap
indicator (`a_server_that_says_it_is_lost_is_believed`), a root distance at or above
`MAXIMUM_ROOT_DISTANCE` (`a_server_claiming_an_impossible_root_distance_is_refused`), a
nonzero reference timestamp later than the transmit timestamp
(`a_reference_timestamp_after_the_transmit_timestamp_is_refused`), and a reply sent before the
server received the request or received before the client sent it
(`timestamps_that_disagree_with_causality_are_refused`). A report that contradicts a
harness or a unit test is also a bug in that harness or test, and both halves are interesting.

## Supported versions

One line: the newest release. The shared workflows fail a call at an older template release, and
 Dependabot proposes the crate's dependencies weekly, 7 days after each release and a security fix
at once, so a fix lands as a version bump you can take.
