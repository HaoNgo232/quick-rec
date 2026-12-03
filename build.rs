fn main() {
    println!("cargo:rerun-if-changed=ui");
    let ui_entry = std::path::Path::new("ui/app.slint");
    if ui_entry.exists() {
        slint_build::compile(ui_entry).expect("Failed to compile ui/app.slint");
    }
}
