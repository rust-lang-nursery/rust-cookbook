## Check if given version is pre-release.

[![semver-badge]][semver] [![cat-config-badge]][cat-config]

Given two versions, checks [`Version::pre`] to assert that one is pre-release and the other is not.
A version is a pre-release when it has a tag such as `-alpha`, which makes `pre` non-empty.

```rust,edition2024
use semver::{Error, Version};

fn main() -> Result<(), Error> {
    let version_1 = Version::parse("1.0.0-alpha")?;
    let version_2 = Version::parse("1.0.0")?;

    assert!(!version_1.pre.is_empty());
    assert!(version_2.pre.is_empty());

    Ok(())
}
```

[`Version::pre`]: https://docs.rs/semver/*/semver/struct.Version.html#structfield.pre
