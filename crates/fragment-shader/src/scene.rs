use core::f32::consts::PI;

use crate::{objects::sphere, operators::SdfOps, sdf::Sdf};
use spirv_std::glam::vec3;

pub(crate) fn new(time: f32) -> impl Sdf {
    let middle = sphere(5.0).subtract(sphere(2.0).shift(2.0, 2.0, -2.0));

    let rot = |i: usize, n: usize| {
        let axis = vec3(1.0, 1.0, 1.0).normalize();
        let ort = vec3(1.0, -1.0, 0.0).normalize();

        let shift = ort * 7.0;

        let delta_angle = 2.0 * PI / n as f32;
        let angle = i as f32 * delta_angle + time * 2.5;

        sphere(1.0).vshift(shift).vrotate(angle, axis)
    };

    middle
        .unite(rot(0, 10))
        .unite(rot(1, 10))
        .unite(rot(2, 10))
        .unite(rot(3, 10))
        .unite(rot(4, 10))
        .unite(rot(5, 10))
        .unite(rot(6, 10))
        .unite(rot(7, 10))
        .unite(rot(8, 10))
        .unite(rot(9, 10))
        .shift(0.0, 0.0, 15.0)
}
