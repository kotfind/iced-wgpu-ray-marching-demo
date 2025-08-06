use spirv_std::{
    glam::{vec3, Vec2, Vec3},
    num_traits::Float,
};

use crate::uniform::Uniform;

pub(crate) fn run(uv: Vec2, uni: &Uniform) -> Vec3 {
    if uv.length() < 1.0 {
        vec3(uni.secs.sin() * 0.5 + 0.5, uni.secs.cos() * 0.5 + 0.5, 1.0)
    } else {
        vec3(1.0, 1.0, 1.0)
    }
}
