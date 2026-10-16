//! Embeds the Windows manifest and the icon in the executable.

fn main() {
    let manifest = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets this")).join("hushpad.manifest");
    println!("cargo:rerun-if-changed=hushpad.manifest");
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}", manifest.display());

    println!("cargo:rerun-if-changed=assets/hushpad.ico");
    embed_resource::compile("hushpad.rc", embed_resource::NONE)
        .manifest_optional()
        .expect("the icon resource compiles");
}
