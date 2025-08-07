use core::f32::consts::PI;

use crate::{objects::sphere, operators::SdfOps, sdf::Sdf};
use spirv_std::glam::{Vec3, vec3};

pub(crate) struct Scene {
    pub(crate) time: f32,
}

impl Sdf for Scene {
    fn sdf(&self, p: Vec3) -> f32 {
        let mut ans = f32::MAX;

        {
            let middle = sphere(5.0).subtract(sphere(2.0).shift(2.0, 2.0, -2.0));
            ans = ans.min(middle.apply(p));
        }

        {
            let n = 10;

            let axis = vec3(1.0, 1.0, 1.0).normalize();
            let ort = vec3(1.0, -1.0, 0.0).normalize();

            let shift = ort * 7.0;

            let delta_angle = 2.0 * PI / n as f32;

            for i in 0..n {
                let angle = i as f32 * delta_angle + self.time * 2.5;

                let s = sphere(1.0).vshift(shift).vrotate(angle, axis);

                ans = ans.min(s.apply(p));
            }
        }

        ans
    }
}
