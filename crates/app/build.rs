use std::path::Path;

fn main() {
    private_parts();
    tauri_build::build()
}

/// `private/` açık kaynakta yer almayan parçaları tutar. Klasör yoksa veya `TRANSLATEAI_PRIVATE=0` ise
/// uygulama onlar olmadan, eksiksiz derlenir.
fn private_parts() {
    println!("cargo:rustc-check-cfg=cfg(private)");
    println!("cargo:rerun-if-env-changed=TRANSLATEAI_PRIVATE");
    println!("cargo:rerun-if-env-changed=TRANSLATEAI_PRIVATE_CONFIG");
    let folder = Path::new(&std::env::var("CARGO_MANIFEST_DIR").expect("cargo verir")).join("private");
    let config = std::env::var("TRANSLATEAI_PRIVATE_CONFIG").map_or(folder.join("config.json"), Into::into);
    if folder.join("mod.rs").is_file() && std::env::var("TRANSLATEAI_PRIVATE").as_deref() != Ok("0") {
        println!("cargo:rustc-cfg=private");
        println!("cargo:rustc-env=TRANSLATEAI_PRIVATE_CONFIG={}", config.display());
    }
}
