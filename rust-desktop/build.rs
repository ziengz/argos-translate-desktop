fn main() {
    let mut res = winres::WindowsResource::new();
    res.set_icon("resources/icon.ico");
    res.set("ProductName", "Argos Translate Desktop (Rust)");
    res.set("FileDescription", "Argos Translate Desktop - native Rust UI");
    let _ = res.compile();
}
