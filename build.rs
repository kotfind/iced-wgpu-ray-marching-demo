use spirv_builder::{MetadataPrintout, SpirvBuilder};

const SHADER_CRATE_NAME: &str = "fragment_shader";
const TARGET_NAME: &str = "spirv-unknown-spv1.6";

fn main() {
    SpirvBuilder::new(SHADER_CRATE_NAME, TARGET_NAME)
        .print_metadata(MetadataPrintout::Full)
        .build()
        .expect("failed to build shader");
}
