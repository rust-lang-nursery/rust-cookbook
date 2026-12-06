use std::ffi::CStr;
use std::io;

/// Returns this machine's host name.
fn hostname() -> io::Result<String> {
    // POSIX limits host names to 255 bytes, plus one for the terminating NUL.
    let mut buf = [0u8; 256];
    // SAFETY: `buf` is valid for writes of `buf.len()` bytes for the whole call, and
    // `gethostname` writes no more than the length it is given.
    let rc = unsafe { libc::gethostname(buf.as_mut_ptr().cast(), buf.len()) };
    if rc != 0 {
        // C functions report what went wrong through `errno`, which this reads.
        return Err(io::Error::last_os_error());
    }
    // A name that fills the buffer may not be NUL-terminated, so check rather than assume.
    let name = CStr::from_bytes_until_nul(&buf)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "host name is not terminated"))?;
    Ok(name.to_string_lossy().into_owned())
}

fn main() -> io::Result<()> {
    println!("This machine is {}", hostname()?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::hostname;

    #[test]
    fn reads_a_non_empty_name() {
        let name = hostname().expect("gethostname failed");
        assert!(!name.is_empty());
        assert!(!name.contains('\0'));
    }
}
