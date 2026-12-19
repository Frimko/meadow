use std::{env, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    // Keep the release GUI executable console-free without affecting tests.
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && env::var("PROFILE").as_deref() == Ok("release")
    {
        match env::var("CARGO_CFG_TARGET_ENV").as_deref() {
            Ok("msvc") => {
                println!("cargo:rustc-link-arg-bin=meadow=/SUBSYSTEM:WINDOWS");
                println!("cargo:rustc-link-arg-bin=meadow=/ENTRY:mainCRTStartup");
            }
            Ok("gnu") => println!("cargo:rustc-link-arg-bin=meadow=-mwindows"),
            _ => {}
        }
    }

    // An optional project-local alpha mask replaces the built-in engraving.
    println!("cargo:rerun-if-changed=assets");
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("emblem.png");
    let mask = match fs::read("assets/emblem.png") {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e),
    };
    fs::write(path, mask)
}
