## Include timestamp in log messages

[![log-badge]][log] [![env_logger-badge]][env_logger] [![jiff-badge]][jiff] [![cat-debugging-badge]][cat-debugging]

Creates a custom logger configuration with [`Builder`].
Each log entry calls [`ZonedDateTime::now`] to get the current time in the
system time zone and uses [`ZonedDateTime::strftime`] with the [`strtime`]
conversion specifiers to format a timestamp used in the final log.

This recipe calls [`Builder::format`] to set a closure which formats each
message text with timestamp, [`Record::level`] and body ([`Record::args`]).

```rust,no_run
{{#include ../../../../crates/development_tools/debugging/config_log/src/bin/log-timestamp.rs }}
```

stderr output will contain

```
2017-05-22T21:57:06 [WARN] - warn
2017-05-22T21:57:06 [INFO] - info
```

[`Builder`]: https://docs.rs/env_logger/*/env_logger/struct.Builder.html
[`Builder::format`]: https://docs.rs/env_logger/*/env_logger/struct.Builder.html#method.format
[`Record::args`]: https://docs.rs/log/*/log/struct.Record.html#method.args
[`Record::level`]: https://docs.rs/log/*/log/struct.Record.html#method.level
[`strtime`]: https://docs.rs/jiff/*/jiff/fmt/strtime/index.html
[`ZonedDateTime::now`]: https://docs.rs/jiff/*/jiff/struct.ZonedDateTime.html#method.now
[`ZonedDateTime::strftime`]: https://docs.rs/jiff/*/jiff/struct.ZonedDateTime.html#method.strftime
