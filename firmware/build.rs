fn main() {
    // The linker runs from the workspace root, so it can't see memory.x here.
    println!(concat!(
        "cargo::rustc-link-search=",
        env!("CARGO_MANIFEST_DIR")
    ));
    println!("cargo::rerun-if-changed=memory.x");
}
