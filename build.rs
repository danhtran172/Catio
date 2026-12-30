//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_manifest_file("res/catio.manifest").set("ProductName", "Catio").set("FileDescription", "Catio").set("OriginalFilename", "catio.exe").set("InternalName", "catio");
    if std::path::Path::new("res/catio.ico").exists() {
        r.set_icon("res/catio.ico");
    }
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
