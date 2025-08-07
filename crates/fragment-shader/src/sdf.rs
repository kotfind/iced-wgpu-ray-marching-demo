use core::mem::MaybeUninit;

use spirv_std::glam::{Vec3, vec3};

pub(crate) trait Sdf {
    fn sdf(&self, p: Vec3) -> f32;

    fn norm(&self, p: Vec3) -> Vec3 {
        const NORM_EPS: f32 = 1e-3;

        let d = self.sdf(p);
        let dx = self.sdf(p + vec3(NORM_EPS, 0.0, 0.0));
        let dy = self.sdf(p + vec3(0.0, NORM_EPS, 0.0));
        let dz = self.sdf(p + vec3(0.0, 0.0, NORM_EPS));

        vec3(dx - d, dy - d, dz - d).normalize()
    }
}

// HACK
// I have absolutely no ideas on how to handle this better
impl<T: Sdf> Sdf for MaybeUninit<T> {
    fn sdf(&self, p: Vec3) -> f32 {
        unsafe { self.assume_init_ref() }.sdf(p)
    }
}
