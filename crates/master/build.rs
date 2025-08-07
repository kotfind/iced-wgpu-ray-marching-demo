use spirv_builder::{MetadataPrintout, ModuleResult, SpirvBuilder};

const SHADER_FILE_NAME: &str = "fragment-shader.spv";
const SHADER_CRATE_PATH: &str = "../fragment-shader";
const TARGET_NAME: &str = "spirv-unknown-spv1.6";

fn main() {
    let build_result = SpirvBuilder::new(SHADER_CRATE_PATH, TARGET_NAME)
        .print_metadata(MetadataPrintout::None)
        .build()
        .expect("failed to build shader");

    let ModuleResult::SingleModule(shader_path) = build_result.module else {
        panic!("failed to extract shader path");
    };

    println!(
        "cargo:rustc-env={SHADER_FILE_NAME}={}",
        shader_path.display()
    );
}
