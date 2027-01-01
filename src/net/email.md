# Send an email over SMTP

[![lettre-badge]][lettre] [![cat-net-badge]][cat-net] [![cat-email-badge]][cat-email]

Builds a plain text email with [`Message::builder`] and sends it through an
authenticated SMTP server. [`SmtpTransport::relay`] connects over TLS on port 465,
and [`Credentials`] collects the username and password. The [`Transport`] trait
provides [`send`], which returns an error if the server rejects the message.

Using `aws-lc-rs` as the backend, `rustls` offers a hybrid post-quantum key exchange, if the server supports it. Building `aws-lc-rs` requires a C compiler.

> This recipe requires the [`aws-lc-rs`], [`builder`], [`rustls`], [`rustls-platform-verifier`] and [`smtp-transport`] feature flags of `lettre` to be enabled in `Cargo.toml`. Set `default-features = false` to exclude `native-tls`.

```rust,edition2024,no_run
{{#include ../../crates/net/lettre/src/bin/send_email.rs}}
```

Set `SMTP_SERVER`, `SMTP_USERNAME` and `SMTP_PASSWORD` before running the
example, and replace the `from` and `to` addresses with your own. For a server
that expects STARTTLS on port 587, use [`SmtpTransport::starttls_relay`] instead.

[`aws-lc-rs`]: https://docs.rs/crate/lettre/*/features#aws-lc-rs
[`builder`]: https://docs.rs/crate/lettre/*/features#builder
[`Credentials`]: https://docs.rs/lettre/*/lettre/transport/smtp/authentication/struct.Credentials.html
[`Message::builder`]: https://docs.rs/lettre/*/lettre/message/struct.Message.html#method.builder
[`rustls-platform-verifier`]: https://docs.rs/crate/lettre/*/features#rustls-platform-verifier
[`rustls`]: https://docs.rs/crate/lettre/*/features#rustls
[`send`]: https://docs.rs/lettre/*/lettre/trait.Transport.html#method.send
[`smtp-transport`]: https://docs.rs/crate/lettre/*/features#smtp-transport
[`SmtpTransport::relay`]: https://docs.rs/lettre/*/lettre/transport/smtp/struct.SmtpTransport.html#method.relay
[`SmtpTransport::starttls_relay`]: https://docs.rs/lettre/*/lettre/transport/smtp/struct.SmtpTransport.html#method.starttls_relay
[`Transport`]: https://docs.rs/lettre/*/lettre/trait.Transport.html

{{#include ../links.md}}
