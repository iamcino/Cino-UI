fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(cino_ui::library_paths())
        .with_edition((1, 19))
        // Element introspection for the headless tests in src/lib.rs.
        .with_debug_info(cfg!(debug_assertions));
    slint_build::compile_with_config("ui/app.slint", config).expect("Slint UI failed to compile");
}
