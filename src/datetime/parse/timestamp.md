## Convert date to UNIX timestamp and vice versa

[![time-badge]][time] [![cat-date-and-time-badge]][cat-date-and-time] [![cat-value-formatting-badge]][cat-value-formatting]

Converts a date and time given with the [`datetime!`] macro to a [UNIX timestamp]
using [`OffsetDateTime::unix_timestamp`]. Then it calculates what the date was
after one billion seconds since January 1, 1970 0:00:00 UTC, using
[`OffsetDateTime::from_unix_timestamp`] and [`OffsetDateTime::checked_add`].

> This recipe requires the [`macros`] feature flag of `time` to be enabled in `Cargo.toml`.

```rust
{{#include ../../../crates/datetime/time/src/bin/timestamp.rs::22 }}
```

[`datetime!`]: https://docs.rs/time/*/time/macros/macro.datetime.html
[`OffsetDateTime::checked_add`]: https://docs.rs/time/*/time/struct.OffsetDateTime.html#method.checked_add
[`OffsetDateTime::from_unix_timestamp`]: https://docs.rs/time/*/time/struct.OffsetDateTime.html#method.from_unix_timestamp
[`OffsetDateTime::unix_timestamp`]: https://docs.rs/time/*/time/struct.OffsetDateTime.html#method.unix_timestamp
[`macros`]: https://docs.rs/crate/time/*/features#macros

[UNIX timestamp]: https://en.wikipedia.org/wiki/Unix_time
