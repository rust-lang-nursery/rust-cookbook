use jiff::civil::{Date, DateTime, Time};
use jiff::{Timestamp, ZonedDateTime, fmt::rfc2822};

fn main() -> Result<(), jiff::Error> {
    let rfc2822 = rfc2822::parse("Tue, 1 Jul 2003 10:52:37 +0200")?;
    println!("{rfc2822}");

    let rfc3339: Timestamp = "1996-12-19T16:39:57-08:00".parse()?;
    println!("{rfc3339}");

    let custom = ZonedDateTime::strptime("%d.%m.%Y %l:%M %P %z", "5.8.1994 8:00 am +0000")?;
    println!("{custom}");

    let time_only = Time::strptime("%H:%M:%S", "23:56:04")?;
    println!("{time_only}");

    let date_only: Date = "2015-09-05".parse()?;
    println!("{date_only}");

    let no_timezone = DateTime::strptime("%Y-%m-%d %H:%M:%S", "2015-09-05 23:56:04")?;
    println!("{no_timezone}");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_well_known_and_custom() -> Result<(), jiff::Error> {
        let rfc2822 = rfc2822::parse("Tue, 1 Jul 2003 10:52:37 +0200")?;
        assert_eq!(rfc2822.timestamp().as_second(), 1_057_049_557);

        let rfc3339: Timestamp = "1996-12-19T16:39:57-08:00".parse()?;
        assert_eq!(rfc3339.to_string(), "1996-12-20T00:39:57Z");

        let custom = ZonedDateTime::strptime("%d.%m.%Y %l:%M %P %z", "5.8.1994 8:00 am +0000")?;
        assert_eq!(custom.timestamp().to_string(), "1994-08-05T08:00:00Z");

        assert_eq!(
            Time::strptime("%H:%M:%S", "23:56:04")?,
            jiff::civil::time(23, 56, 4, 0)
        );
        assert!(DateTime::strptime("%Y-%m-%d", "not a date").is_err());
        Ok(())
    }
}
