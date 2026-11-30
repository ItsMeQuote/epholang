use std::{env, io};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-env-changed=WINRES_TOOLKIT_PATH");
        let mut resource = winres::WindowsResource::new();
        if let Ok(path) = env::var("WINRES_TOOLKIT_PATH") {
            resource.set_toolkit_path(&path);
        }
        resource.compile()?;
    }
    Ok(())
}
