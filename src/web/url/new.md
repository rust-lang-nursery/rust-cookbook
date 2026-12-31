## Create new URLs from a base URL

[![url-badge]][url] [![cat-net-badge]][cat-net] [![cat-web-programming-badge]][cat-web-programming]

The [`join`] method creates a new URL from a base and relative path.

```rust,edition2024
use url::{ParseError, Url};

fn main() -> Result<(), ParseError> {
    let path = "/rust-lang/cargo";

    let gh = build_github_url(path)?;

    assert_eq!(gh.as_str(), "https://github.com/rust-lang/cargo");
    println!("The joined URL is: {}", gh);

    Ok(())
}

fn build_github_url(path: &str) -> Result<Url, ParseError> {
    const GITHUB: &'static str = "https://github.com";

    let base = Url::parse(GITHUB).expect("hardcoded URL is known to be valid");
    let joined = base.join(path)?;

    Ok(joined)
}
```

[`join`]: https://docs.rs/url/*/url/struct.Url.html#method.join
