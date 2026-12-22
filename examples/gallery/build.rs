fn main() {
    // Every gallery page lives in one generated component, which Slint
    // builds on the stack before boxing it: past Windows' default 1 MB
    // main-thread stack (Linux gives 8 MB). Give the binary 8 MB.
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os == "windows" {
        if target_env == "msvc" {
            println!("cargo:rustc-link-arg-bins=/STACK:8388608");
        } else {
            println!("cargo:rustc-link-arg-bins=-Wl,--stack,8388608");
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(&root)
        .output()
        .expect("git is required for capture provenance");
    assert!(output.status.success(), "cannot resolve capture commit");
    let commit = String::from_utf8(output.stdout).unwrap();
    println!("cargo:rustc-env=CINO_UI_CAPTURE_COMMIT={}", commit.trim());
    // A branch switch/commit must refresh the binary's provenance too.
    let git_head = std::process::Command::new("git")
        .args(["rev-parse", "--git-path", "HEAD"])
        .current_dir(&root)
        .output()
        .unwrap();
    let head_path = String::from_utf8(git_head.stdout).unwrap();
    println!(
        "cargo:rerun-if-changed={}",
        root.join(head_path.trim()).display()
    );
    let git_ref = std::process::Command::new("git")
        .args(["rev-parse", "--symbolic-full-name", "HEAD"])
        .current_dir(&root)
        .output()
        .unwrap();
    let reference = String::from_utf8(git_ref.stdout).unwrap();
    if reference.trim() != "HEAD" {
        let path = std::process::Command::new("git")
            .args(["rev-parse", "--git-path", reference.trim()])
            .current_dir(&root)
            .output()
            .unwrap();
        println!(
            "cargo:rerun-if-changed={}",
            root.join(String::from_utf8(path.stdout).unwrap().trim())
                .display()
        );
    }
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let version = manifest
        .lines()
        .find_map(|line| {
            line.strip_prefix("version = \"")
                .and_then(|value| value.strip_suffix('"'))
        })
        .unwrap();
    println!("cargo:rustc-env=CINO_UI_CAPTURE_VERSION={version}");
    println!(
        "cargo:rerun-if-changed={}",
        root.join("Cargo.toml").display()
    );
    // Direct .slint compilation stays on edition 1.18. Edition 1.19 is an
    // explicit opt-in on this gallery path only.
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(cino_ui::library_paths())
        .with_edition((1, 19))
        // Element introspection for the headless screen-reader tests
        // (src/a11y_tests.rs). The gallery is a dev tool, never shipped.
        .with_debug_info(true);
    slint_build::compile_with_config("ui/gallery.slint", config)
        .expect("Slint UI failed to compile");
    // Its own small module: tests/drawn_parts.rs would otherwise compile the
    // whole gallery a second time, which runs out of memory. This call does
    // not name its source to cargo, so an edit there needs the line below.
    println!("cargo:rerun-if-changed=ui/drawn_parts.slint");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let config =
        slint_build::CompilerConfiguration::new().with_library_paths(cino_ui::library_paths());
    slint_build::compile_with_output_path(
        "ui/drawn_parts.slint",
        out.join("drawn_parts.rs"),
        config,
    )
    .expect("drawn_parts.slint failed to compile");
}
