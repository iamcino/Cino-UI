fn main() {
    let config = slint_build::CompilerConfiguration::new().with_library_paths(cino_ui::library_paths());
    slint_build::compile_with_config("ui/gallery.slint", config).expect("Slint UI failed to compile");
}
