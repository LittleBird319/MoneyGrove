use shipfitter::windows::{VersionInfo, embed_manifest};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    embed_manifest("Money Grove").expect("Could not embed the Windows application manifest");
    VersionInfo {
        product_name: "Money Grove",
        company: "Jodie",
        copyright: "Money Grove",
        original_filename: "Money Grove.exe",
        icon: None,
        ..VersionInfo::default()
    }
    .embed()
    .expect("Could not embed the Windows version information");
}
