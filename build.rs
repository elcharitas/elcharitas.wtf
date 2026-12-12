use std::process::Command;

fn main() {
    // Page classes must also trigger Tailwind regeneration.
    println!("cargo:rerun-if-changed=src/components");
    println!("cargo:rerun-if-changed=src/app");
    println!("cargo:rerun-if-changed=global.css");

    let status = Command::new("npx")
        .args([
            "--yes",
            "tailwindcss@3.4.17",
            "-i",
            "./global.css",
            "-o",
            "./public/styles.css",
            "--minify",
        ])
        .status()
        .expect("Failed to build your CSS");

    if !status.success() {
        panic!("Build Script execution failed");
    }
}
