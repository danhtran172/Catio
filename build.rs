//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_manifest_file("res/purrch.manifest").set("ProductName", "Purrch").set("FileDescription", "Purrch").set("OriginalFilename", "purrch.exe").set("InternalName", "purrch");
    if std::path::Path::new("res/purrch.ico").exists() {
        r.set_icon("res/purrch.ico");
    }
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
