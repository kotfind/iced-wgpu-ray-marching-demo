#![no_std]
#![allow(unexpected_cfgs)]
// // HACK to view warnings:
// #![deny(warnings)]

use spirv_std::{
    glam::{UVec2, Vec4, vec2, vec4},
    spirv,
};

use crate::run::run;

mod objects;
mod operators;
mod run;
mod scene;
mod sdf;

#[spirv(fragment)]
pub fn fs_main(
    #[spirv(position)] cord4d: Vec4,
    #[spirv(uniform, descriptor_set = 0, binding = 0)] secs: &f32,
    #[spirv(uniform, descriptor_set = 0, binding = 1)] res: &UVec2,
    output: &mut Vec4,
) {
    let cord = vec2(cord4d.x, cord4d.y);
    let res = res.as_vec2();

    let mut uv = (cord - res / 2.0) / res.x.min(res.y) * 2.0;
    uv.y = -uv.y;

    let color = run(uv, *secs);
    *output = vec4(color.x, color.y, color.z, 1.0);
}
