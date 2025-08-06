#![no_std]

use spirv_std::{
    glam::{vec4, Vec4},
    num_traits::Float,
    spirv,
};

#[spirv(fragment)]
pub fn fs_main(#[spirv(position)] cord4d: Vec4, output: &mut Vec4) {
    *output = vec4(
        (cord4d.x / 30.0).sin() / 2.0 + 0.5,
        (cord4d.y / 30.0).sin() / 2.0 + 0.5,
        0.0,
        1.0,
    );
}
