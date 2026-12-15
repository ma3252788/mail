use cfg_aliases::cfg_aliases;

fn main() {
    // The alias as the app's build.rs has it.
    cfg_aliases! {
        system_symbols: { all(feature = "look-apple", any(target_os = "macos", target_os = "ios")) },
    }
    // The look is a library, as in the app: here always the Apple-style one.
    let config = slint_build::CompilerConfiguration::new().with_library_paths(
        std::collections::HashMap::from([(
            "look".to_string(),
            std::path::Path::new("ui/looks").join("apple"),
        )]),
    );
    slint_build::compile_with_config("ui/app.slint", config).unwrap();
}
