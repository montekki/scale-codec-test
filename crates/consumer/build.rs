use scale_info::PortableRegistry;
use scale_typegen::typegen::ir::ToTokensWithSettings;
use scale_typegen::{TypeGenerator, TypeGeneratorSettings, utils::ensure_unique_type_paths};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use syn::parse_quote;

const REGISTRY_JSON_PATH: &str = "../../metadata/scale-type-info.json";

fn main() {
    println!("cargo:rerun-if-changed={REGISTRY_JSON_PATH}");
    println!("cargo:rustc-env=GENERATED_TYPES_REGISTRY_PATH={REGISTRY_JSON_PATH}");

    let generated_source = generate_source_from_registry(Path::new(REGISTRY_JSON_PATH));
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR should be set by Cargo"));
    let generated_path = out_dir.join("generated_types.rs");
    fs::write(&generated_path, generated_source).expect("generated types should be writable");
}

fn generate_source_from_registry(registry_path: &Path) -> String {
    let registry_json = fs::read_to_string(registry_path).unwrap_or_else(|error| {
        panic!(
            "failed to read registry JSON at {}: {error}. Run `cargo run --bin scale-codec-test` to refresh it.",
            registry_path.display()
        )
    });
    let mut registry: PortableRegistry =
        serde_json::from_str(&registry_json).expect("registry JSON should deserialize");
    ensure_unique_type_paths(&mut registry).expect("registry type paths should be unique");

    let settings = TypeGeneratorSettings::new()
        .type_mod_name("generated")
        .should_gen_docs(false)
        .insert_codec_attributes()
        .compact_type_path(parse_quote!(::parity_scale_codec::Compact))
        .compact_as_type_path(parse_quote!(::parity_scale_codec::CompactAs))
        .add_derives_for_all([
            parse_quote!(::core::fmt::Debug),
            parse_quote!(::core::clone::Clone),
            parse_quote!(::core::cmp::PartialEq),
            parse_quote!(::core::cmp::Eq),
            parse_quote!(::parity_scale_codec::Encode),
            parse_quote!(::parity_scale_codec::Decode),
        ]);

    let module = TypeGenerator::new(&registry, &settings)
        .generate_types_mod()
        .expect("type generation should succeed");
    let tokens = module.to_token_stream(&settings);
    let file = syn::parse2(tokens).expect("generated tokens should parse as Rust");

    format!(
        "// Generated at compile time from {REGISTRY_JSON_PATH}.\n// Do not edit manually.\n\n{}",
        prettyplease::unparse(&file)
    )
}
