use core::f32::consts::PI;

use spirv_std::glam::{Vec3, vec3};

use crate::{
    objects::sphere_sdf,
    operators::{shift, subtract, vrotate, vshift},
};

pub(crate) fn sdf(p: Vec3, time: f32) -> f32 {
    let p = shift(p, 0.0, 0.0, 15.0);

    let mut ans = subtract(
        sphere_sdf(p, 5.0),
        sphere_sdf(shift(p, 2.0, 2.0, -2.0), 2.0),
    );

    let n = 10;
    for i in 0..n {
        let axis = vec3(1.0, 1.0, 1.0).normalize();
        let ort = vec3(1.0, -1.0, 0.0).normalize();

        let shift = ort * 7.0;

        let delta_angle = 2.0 * PI / n as f32;
        let angle = i as f32 * delta_angle + time * 2.5;

        let d = sphere_sdf(vshift(vrotate(p, angle, axis), shift), 1.0);

        ans = ans.min(d);
    }

    ans
}
