use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, Pod, Zeroable)]
pub(super) struct Uniform {
    /// Number of milliseconds from the start of the program
    pub(super) millis: f32,
}
