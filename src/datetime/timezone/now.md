## Examine the current time with a time zone

[![jiff-badge]][jiff] [![cat-date-and-time-badge]][cat-date-and-time]

Gets the current [`ZonedDateTime`] in the system time zone, converts it to
another zone such as `Asia/Tokyo` with [`ZonedDateTime::in_tz`], and reads its
parts. A [`ZonedDateTime`] carries its time zone, so the UTC offset is always
correct for that instant.

```rust
{{#include ../../../crates/datetime/jiff/src/bin/now.rs::28 }}
```

[`ZonedDateTime`]: https://docs.rs/jiff/*/jiff/struct.ZonedDateTime.html
[`ZonedDateTime::in_tz`]: https://docs.rs/jiff/*/jiff/struct.ZonedDateTime.html#method.in_tz
