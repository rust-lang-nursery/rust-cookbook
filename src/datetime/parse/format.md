## Display formatted date and time

[![jiff-badge]][jiff] [![cat-date-and-time-badge]][cat-date-and-time]

Gets the current time with [`ZonedDateTime::now`] and converts it to UTC with
[`ZonedDateTime::in_tz`]. Formats it in the well-known formats [RFC 2822] using
[`rfc2822::to_string`] and [RFC 3339] by displaying its [`Timestamp`], and in a
custom format using [`ZonedDateTime::strftime`].

The conversion specifiers available to [`ZonedDateTime::strftime`] are listed in
[`jiff::fmt::strtime`].

```rust
{{#include ../../../crates/datetime/jiff/src/bin/format.rs::14 }}
```

[`jiff::fmt::strtime`]: https://docs.rs/jiff/*/jiff/fmt/strtime/index.html
[`rfc2822::to_string`]: https://docs.rs/jiff/*/jiff/fmt/rfc2822/fn.to_string.html
[`Timestamp`]: https://docs.rs/jiff/*/jiff/struct.Timestamp.html
[`ZonedDateTime::in_tz`]: https://docs.rs/jiff/*/jiff/struct.ZonedDateTime.html#method.in_tz
[`ZonedDateTime::now`]: https://docs.rs/jiff/*/jiff/struct.ZonedDateTime.html#method.now
[`ZonedDateTime::strftime`]: https://docs.rs/jiff/*/jiff/struct.ZonedDateTime.html#method.strftime

[RFC 2822]: https://www.ietf.org/rfc/rfc2822.txt
[RFC 3339]: https://www.ietf.org/rfc/rfc3339.txt
