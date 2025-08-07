use spirv_std::glam::Vec3;

pub(crate) fn sphere_sdf(p: Vec3, r: f32) -> f32 {
    p.length() - r
}
