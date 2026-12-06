use libz_sys::{crc32, uInt, zlibVersion};
use std::ffi::CStr;

/// The version of the zlib this program is linked against.
fn zlib_version() -> String {
    // SAFETY: `zlibVersion` returns a pointer to a NUL-terminated string that zlib keeps for
    // the life of the program.
    let version = unsafe { CStr::from_ptr(zlibVersion()) };
    version.to_string_lossy().into_owned()
}

/// The CRC-32 checksum of `data`, as gzip, zip and PNG use.
fn checksum(data: &[u8]) -> u32 {
    let mut crc = 0;
    // zlib takes the length as a 32-bit `uInt`, so feed it larger inputs in pieces.
    for chunk in data.chunks(uInt::MAX as usize) {
        // SAFETY: `chunk` is valid for reads of `chunk.len()` bytes, which fits in a `uInt`.
        crc = unsafe { crc32(crc, chunk.as_ptr(), chunk.len() as uInt) };
    }
    // A CRC-32 always fits in 32 bits, even though zlib returns it in a C `unsigned long`.
    crc as u32
}

fn main() {
    println!("zlib {}", zlib_version());
    let data = b"The quick brown fox jumps over the lazy dog";
    println!("crc32 = {:08x}", checksum(data));
}

#[cfg(test)]
mod tests {
    use super::{checksum, zlib_version};

    #[test]
    fn matches_the_standard_check_value() {
        // Every CRC-32 implementation gives this for the ASCII digits 1 to 9.
        assert_eq!(checksum(b"123456789"), 0xcbf4_3926);
        assert_eq!(checksum(b""), 0);
    }

    #[test]
    fn reports_a_version() {
        assert!(zlib_version().starts_with('1'));
    }
}
