use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, Pod, Zeroable)]
pub(super) struct Uniform {
    /// Number of seconds from the start of the program
    pub(super) secs: f32,

    pub(super) _padding: [f32; 1],

    /// Screen resolution
    pub(super) res: [u32; 2],
}
