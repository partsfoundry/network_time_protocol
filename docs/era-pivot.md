# The 2036 problem in detail: the epoch, the wrap and the fixed pivot

A Network Time Protocol (NTP) timestamp holds 64 bits: 32 bits of seconds since 1 January 1900 and
32 bits of binary fraction. The NTP epoch differs from Unix's by 2,208,988,800 seconds. That
is 25,567 days: 70 years of 365 days plus the 17 leap days from 1904 to 1968. 1900 does not count
as a leap year because 100 divides it and 400 does not, and assuming it does puts the constant one
day out.

The seconds field wraps on 7 February 2036 at 06:28:16 UTC. Thirty-two bits of seconds span 136
years, and the field alone cannot say which 136 years it means. Something has to decide, and the
choice changes what every decoded timestamp means.

## Why the crate uses a fixed pivot

Several implementations pick the era that puts the timestamp nearest to the time the caller
believes. That rule has three problems here.

1. It makes decoding depend on the clock. The same bytes decode to different instants depending on
   when a caller asks, which is a property no parser should have.
2. It makes the function untestable without injecting a current time, and therefore unprovable.
   Kani quantifies over inputs, and a hidden input is not one of them.
3. It fails when the clock is wrong. A machine that boots believing it is January 1970 picks the
   wrong era with total confidence, and a wrong clock is exactly the case a time protocol serves.

The crate therefore reads the high bit of the seconds field as a fixed pivot:

| seconds field | era | covers |
|---|---|---|
| high bit set (at least 2^31) | era 0, counted from 1900 | 1968-01-20 to 2036-02-07 |
| high bit clear | era 1, counted from the 2036 rollover | 2036-02-07 to 2104-02-26 |

## The window

The representable window in Unix seconds is `0..=4_233_462_143`, the Unix epoch to 2104-02-26
09:42:23 UTC. The crate clips the lower edge at 1970 because it uses unsigned Unix seconds.
`Timestamp::from_unix` returns an error outside the window rather than wrapping a value onto a date
136 years off.

## The arithmetic across the boundary

The fixed pivot decodes the 32-bit seconds field into consecutive Unix seconds from 20 January
1968 to 26 February 2104. The fraction is the tick inside that second, so every 64-bit timestamp
has one position in the window. `Timestamp::since` subtracts those positions and returns the exact
signed difference in `Interval` ticks; it never wraps. An exchange straddling the 2036 boundary
therefore comes out as three seconds instead of minus 136 years. Clocks more than 68 years apart
keep the right sign of the offset as long as both lie inside the window, which spans about 136
years. `Timestamp::to_unix` clips the pre-1970 corner to zero because Unix seconds take no sign;
`Timestamp::since` keeps the signed positions so the mapping stays one-to-one. `Query::accept`
uses `Timestamp::since` for the offset and the causality checks. Tests drive an exchange across
the rollover and a pair of clocks more than 68 years apart.
