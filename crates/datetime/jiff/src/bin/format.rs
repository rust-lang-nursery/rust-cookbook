use jiff::{ZonedDateTime, fmt::rfc2822};

fn main() -> Result<(), jiff::Error> {
    let now = ZonedDateTime::now().in_tz("UTC")?;

    println!("UTC now is: {now}");
    println!("UTC now in RFC 2822 is: {}", rfc2822::to_string(&now)?);
    println!("UTC now in RFC 3339 is: {}", now.timestamp());
    println!(
        "UTC now in a custom format is: {}",
        now.strftime("%a %b %e %T %Y")
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_well_known_and_custom() -> Result<(), jiff::Error> {
        let zdt: ZonedDateTime = "2017-11-12T17:33:44Z[UTC]".parse()?;
        assert_eq!(rfc2822::to_string(&zdt)?, "Sun, 12 Nov 2017 17:33:44 +0000");
        assert_eq!(zdt.timestamp().to_string(), "2017-11-12T17:33:44Z");
        assert_eq!(
            zdt.strftime("%a %b %e %T %Y").to_string(),
            "Sun Nov 12 17:33:44 2017"
        );
        Ok(())
    }
}
