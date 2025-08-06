#![no_std]

use spirv_std::{
    glam::{vec2, vec4, UVec2, Vec2, Vec4},
    num_traits::Float,
    spirv,
};

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct Uniform {
    secs: f32,
    res: UVec2,
}

fn main(uv: Vec2, uni: &Uniform) -> Vec4 {
    if uv.length() < 1.0 {
        vec4(
            uni.secs.sin() * 0.5 + 0.5,
            uni.secs.cos() * 0.5 + 0.5,
            0.0,
            1.0,
        )
    } else {
        vec4(1.0, 1.0, 1.0, 1.0)
    }
}

#[spirv(fragment)]
pub fn fs_main(
    #[spirv(position)] cord4d: Vec4,
    #[spirv(uniform, descriptor_set = 0, binding = 0)] uni: &Uniform,
    output: &mut Vec4,
) {
    let cord = vec2(cord4d.x, cord4d.y);
    let res = uni.res.as_vec2();
    let uv = (cord - res / 2.0) / res.x.min(res.y) * 2.0;

    *output = main(uv, uni);
}
