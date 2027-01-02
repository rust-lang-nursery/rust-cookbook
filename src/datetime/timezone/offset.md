## Examine the current time with a UTC offset

[![time-badge]][time] [![cat-date-and-time-badge]][cat-date-and-time] [![cat-value-formatting-badge]][cat-value-formatting]

Gets the current [`OffsetDateTime`] in UTC and converts it to a fixed offset
with [`OffsetDateTime::to_offset`]. A fixed offset carries no time zone rules,
so daylight saving time is never applied.

```rust
{{#include ../../../crates/datetime/time/src/bin/now.rs::25 }}
```

[`OffsetDateTime`]: https://docs.rs/time/*/time/struct.OffsetDateTime.html
[`OffsetDateTime::to_offset`]: https://docs.rs/time/*/time/struct.OffsetDateTime.html#method.to_offset

<!-- needs-no-features: time -->
