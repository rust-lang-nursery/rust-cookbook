use time::{Duration, OffsetDateTime};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a datetime at 2017-11-12 17:33:44 UTC and convert to UNIX timestamp.
    let dt = time::macros::datetime!(2017-11-12 17:33:44 +0);
    println!(
        "Number of seconds between 1970-01-01 00:00:00 and {} is {}.",
        dt,
        dt.unix_timestamp()
    );

    // Calculate what the date was after one billion seconds since the UNIX epoch.
    let after_billion = OffsetDateTime::from_unix_timestamp(0)?
        .checked_add(Duration::seconds(1_000_000_000))
        .ok_or("timestamp overflow")?;
    println!(
        "Date after a billion seconds since 1970-01-01 00:00:00 was {}.",
        after_billion
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_to_and_from_unix_timestamp() -> Result<(), Box<dyn std::error::Error>> {
        let dt = OffsetDateTime::from_unix_timestamp(1_510_523_624)?;
        assert_eq!(dt.unix_timestamp(), 1_510_523_624);

        let after_billion = OffsetDateTime::from_unix_timestamp(0)?
            .checked_add(Duration::seconds(1_000_000_000))
            .ok_or("timestamp overflow")?;
        assert_eq!(after_billion.unix_timestamp(), 1_000_000_000);
        Ok(())
    }
}
