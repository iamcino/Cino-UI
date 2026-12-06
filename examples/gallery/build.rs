fn main() {
    // Direct .slint compilation stays on edition 1.18. Edition 1.19 is an
    // explicit opt-in on this gallery path only.
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(cino_ui::library_paths())
        .with_edition((1, 19));
    slint_build::compile_with_config("ui/gallery.slint", config).expect("Slint UI failed to compile");
}
