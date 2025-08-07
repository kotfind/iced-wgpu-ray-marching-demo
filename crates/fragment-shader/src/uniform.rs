use spirv_std::glam::UVec2;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct Uniform {
    pub(crate) secs: f32,
    pub(crate) res: UVec2,
}
