use std::env;
use std::error::Error;

use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};

fn main() -> Result<(), Box<dyn Error>> {
    let server = env::var("SMTP_SERVER")?;
    let username = env::var("SMTP_USERNAME")?;
    let password = env::var("SMTP_PASSWORD")?;

    let email = Message::builder()
        .from("Ferris <ferris@example.com>".parse()?)
        .to("Corro <corro@example.com>".parse()?)
        .subject("Hello from Rust")
        .body(String::from("This email was sent with lettre."))?;

    let mailer = SmtpTransport::relay(&server)?
        .credentials(Credentials::new(username, password))
        .build();

    mailer.send(&email)?;
    println!("Email sent");

    Ok(())
}
