use spirv_std::glam::Vec3;

use crate::sdf::Sdf;

pub(crate) struct Sphere {
    pub(crate) r: f32,
}

pub(crate) fn sphere(r: f32) -> Sphere {
    Sphere { r }
}

impl Sdf for Sphere {
    fn sdf(&self, p: Vec3) -> f32 {
        p.length() - self.r
    }
}
