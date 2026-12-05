## Parse a string into a date and time

[![jiff-badge]][jiff] [![cat-date-and-time-badge]][cat-date-and-time]

Parses strings in the well-known formats [RFC 2822] and [RFC 3339], and in a
custom format, using [`rfc2822::parse`], [`str::parse`] into a [`Timestamp`],
and [`ZonedDateTime::strptime`] respectively.

The conversion specifiers available to [`ZonedDateTime::strptime`] are listed in
[`jiff::fmt::strtime`]. A [`ZonedDateTime`] must identify a single instant, so
the input needs an offset or time zone. For dates and times without one, parse
into the civil types [`Date`], [`Time`] and [`DateTime`].

```rust
{{#include ../../../crates/datetime/jiff/src/bin/parse.rs::24 }}
```

[`Date`]: https://docs.rs/jiff/*/jiff/civil/struct.Date.html
[`DateTime`]: https://docs.rs/jiff/*/jiff/civil/struct.DateTime.html
[`jiff::fmt::strtime`]: https://docs.rs/jiff/*/jiff/fmt/strtime/index.html
[`rfc2822::parse`]: https://docs.rs/jiff/*/jiff/fmt/rfc2822/fn.parse.html
[`str::parse`]: https://doc.rust-lang.org/std/primitive.str.html#method.parse
[`Time`]: https://docs.rs/jiff/*/jiff/civil/struct.Time.html
[`Timestamp`]: https://docs.rs/jiff/*/jiff/struct.Timestamp.html
[`ZonedDateTime`]: https://docs.rs/jiff/*/jiff/struct.ZonedDateTime.html
[`ZonedDateTime::strptime`]: https://docs.rs/jiff/*/jiff/struct.ZonedDateTime.html#method.strptime

[RFC 2822]: https://www.ietf.org/rfc/rfc2822.txt
[RFC 3339]: https://www.ietf.org/rfc/rfc3339.txt
