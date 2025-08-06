use spirv_std::glam::{vec3, Vec2, Vec3};

use crate::uniform::Uniform;

type Color = Vec3;

const MAX_ITER: usize = 500;
const HIT_EPS: f32 = 1e-3;
const MAX_LEN: f32 = 100.0;

fn sphere_sdf(p: Vec3, r: f32) -> f32 {
    p.length() - r
}

fn sdf(p: Vec3) -> f32 {
    sphere_sdf(p - vec3(0.0, 0.0, 10.0), 7.0)
}

fn get_item_color(_p: Vec3) -> Color {
    vec3(1.0, 0.0, 0.0)
}

fn get_bg_color(dir: Vec3) -> Color {
    vec3(0.1, 0.2, 0.3) * (dir.y * 0.5 + 0.5)
}

fn cast_ray(orig: Vec3, dir: Vec3) -> Color {
    let mut p = orig;
    let mut n = 0usize;

    loop {
        let d = sdf(p);

        if d < HIT_EPS || n >= MAX_ITER {
            return get_item_color(p);
        }

        p += dir * d;

        if p.distance(orig) > MAX_LEN {
            return get_bg_color(dir);
        }

        n += 1;
    }

    vec3(0.0, 0.0, 0.0)
}

pub(crate) fn run(uv: Vec2, uni: &Uniform) -> Color {
    let orig = vec3(0.0, 0.0, 0.0);
    let dir = vec3(uv.x, uv.y, 1.0).normalize();

    cast_ray(orig, dir)
}
