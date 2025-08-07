use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, Pod, Zeroable)]
pub struct Uniform {
    /// Number of seconds from the start of the program
    pub secs: f32,

    pub _pad0: u32,

    /// Screen resolution
    pub res: [u32; 2],
}
