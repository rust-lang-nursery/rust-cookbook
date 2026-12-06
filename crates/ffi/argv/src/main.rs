use anyhow::Result;
use std::env;
use std::ffi::{CString, OsString, c_char, c_int};
use std::os::unix::ffi::OsStringExt;
use std::ptr;

unsafe extern "C" {
    fn print_args(argc: c_int, argv: *mut *mut c_char) -> c_int;
}

/// The program's arguments laid out the way C's `main` receives them.
struct CArgs {
    argc: c_int,
    /// Owns each argument as NUL-terminated bytes, which C may read or write. Only `argv`
    /// reads it, through the pointers.
    _strings: Vec<Vec<u8>>,
    /// Pointers into `strings`, followed by a NULL.
    argv: Vec<*mut c_char>,
}

impl CArgs {
    fn new(args: impl IntoIterator<Item = OsString>) -> Result<CArgs> {
        let mut strings = args
            .into_iter()
            .map(|arg| Ok(CString::new(arg.into_vec())?.into_bytes_with_nul()))
            .collect::<Result<Vec<_>>>()?;
        // Moving `strings` into the struct below moves the outer `Vec`, not the bytes these
        // pointers refer to, so they stay valid for as long as `CArgs` lives.
        let mut argv: Vec<*mut c_char> =
            strings.iter_mut().map(|s| s.as_mut_ptr().cast()).collect();
        argv.push(ptr::null_mut());
        let argc = c_int::try_from(strings.len())?;
        Ok(CArgs {
            argc,
            _strings: strings,
            argv,
        })
    }
}

/// Hands the arguments to the C library and returns how many it saw.
fn c_print_args(args: &mut CArgs) -> c_int {
    // SAFETY: `argv` holds `argc` pointers to NUL-terminated strings followed by NULL, as C
    // expects, and `args` keeps them alive and writable for the whole call.
    unsafe { print_args(args.argc, args.argv.as_mut_ptr()) }
}

fn main() -> Result<()> {
    let mut args = CArgs::new(env::args_os())?;
    let seen = c_print_args(&mut args);
    println!("C saw {seen} argument(s)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{CArgs, c_print_args};
    use std::ffi::OsString;

    #[test]
    fn c_finds_every_argument_and_the_terminator() {
        let args = ["prog", "--name", "naïve value"].map(OsString::from);
        let mut args = CArgs::new(args).expect("no NUL bytes");
        assert_eq!(args.argc, 3);
        assert_eq!(c_print_args(&mut args), 3);
    }

    #[test]
    fn rejects_an_argument_with_a_nul_byte() {
        assert!(CArgs::new([OsString::from("a\0b")]).is_err());
    }
}
