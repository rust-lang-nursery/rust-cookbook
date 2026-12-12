mod clippy;
mod fmt;
mod fmt_md;
mod mdbook;
mod tests;

use std::path::{Path, PathBuf};
use std::{env, error::Error};

fn main() {
    if let Err(e) = try_main() {
        eprintln!("{}", e);
        std::process::exit(-1);
    }
}

fn try_main() -> Result<(), Box<dyn Error>> {
    let task = env::args().nth(1);
    match task.as_deref() {
        Some("check-all") => run_all_checks()?,
        Some("clippy") => {
            let check = env::args().any(|a| a == "--check");
            clippy::run_clippy(check)?
        }
        Some("fmt") => {
            let check = env::args().any(|a| a == "--check");
            fmt::run_fmt(check)?
        }
        Some("test") => {
            let sub_task = env::args().nth(2).unwrap_or_else(|| "all".to_string());
            tests::run_test(&sub_task)?
        }
        Some("fmt-md") => {
            let check = env::args().any(|a| a == "--check");
            fmt_md::run_fmt_md(check)?
        }
        Some("book") => {
            let sub_task = env::args().nth(2).unwrap_or_else(|| "build".to_string());
            mdbook::run_book(&sub_task)?
        }
        _ => print_help(),
    }
    Ok(())
}

fn project_root() -> PathBuf {
    Path::new(&env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(1)
        .unwrap()
        .to_path_buf()
}

fn run_all_checks() -> Result<(), Box<dyn Error>> {
    let mut failures = Vec::new();

    if tests::run_test("all").is_err() {
        failures.push("test");
    }

    if fmt_md::run_fmt_md(true).is_err() {
        failures.push("fmt-md");
    }

    if clippy::run_clippy(true).is_err() {
        failures.push("clippy --check");
    }

    if fmt::run_fmt(true).is_err() {
        failures.push("fmt --check");
    }

    if !failures.is_empty() {
        println!("\n--- Check Summary ---");
        for name in failures {
            eprintln!("❌ {name} failed! Re-run with the command:");
            eprintln!("   cargo xtask {name}");
        }
        Err(Box::new(std::io::Error::other("check failed")))
    } else {
        println!("\n🎉 All checks passed!");
        Ok(())
    }
}

fn print_help() {
    eprintln!("Available tasks:");
    eprintln!(
        "  check-all                    - Run all the checks, as close as possible to how CI does it."
);
    eprintln!(
        "  fmt [--check]                - Format the Rust code in the crate. See [fmt-md] for further formatting."
);
    eprintln!("  clippy [--check]             - Lint the Rust code in the crate.");
    eprintln!(
        "  test [all|cargo|spellcheck|link|workspace]    - Run the tests. Use 'all' to run all tests (default), or specify individual tests."
    );
    eprintln!(
        "  book [build]  - Build the book using mdbook. Default if no subcommand is specified."
    );
    eprintln!("  book serve    - Serve the book using mdbook and open it in a browser.");
    eprintln!(
        "  fmt-md [--check]             - Format the Rust code blocks written inline in the book's markdown."
    );
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  cargo xtask <task> [subcommand]");
    eprintln!();
    eprintln!("Examples:");
    eprintln!("  cargo xtask test");
    eprintln!("  cargo xtask test all");
    eprintln!("  cargo xtask test cargo");
    eprintln!("  cargo xtask book");
    eprintln!("  cargo xtask book serve");
    eprintln!("  cargo xtask fmt-md --check");
}
