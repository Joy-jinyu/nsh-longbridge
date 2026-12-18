//! Link arguments reach only the final `cdylib`, so the ones
//! `nsh-platform-android`'s build script sets are repeated here: 16 KB page
//! alignment, which Android 15 devices with 16 KB pages require, and packed
//! relocations.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-arg-cdylib=-Wl,-z,max-page-size=16384");
        println!("cargo:rustc-link-arg-cdylib=-Wl,-z,common-page-size=16384");
        println!("cargo:rustc-link-arg-cdylib=-Wl,--pack-dyn-relocs=android");
    }
}
