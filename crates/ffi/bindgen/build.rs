use std::env;
use std::path::PathBuf;

fn main() {
    cc::Build::new().file("src/geometry.c").compile("geometry");

    let out = PathBuf::from(env::var("OUT_DIR").expect("Cargo sets OUT_DIR"));
    bindgen::Builder::default()
        .header("src/geometry.h")
        // Only what this header declares, not everything it includes.
        .allowlist_file("src/geometry.h")
        .rust_edition(bindgen::RustEdition::Edition2024)
        // Rerun this script when the header changes.
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen could not read src/geometry.h")
        .write_to_file(out.join("bindings.rs"))
        .expect("could not write the bindings");
}
