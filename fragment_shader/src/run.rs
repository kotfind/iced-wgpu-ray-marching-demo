use spirv_std::{
    glam::{vec3, Vec2, Vec3},
    num_traits::Pow,
};

use crate::uniform::Uniform;

type Color = Vec3;

const WHITE: Color = vec3(1.0, 1.0, 1.0);

const MAX_ITER: usize = 500;
const HIT_EPS: f32 = 1e-2;
const MAX_LEN: f32 = 100.0;

const NORM_EPS: f32 = 1e-3;

const LIGHT_POS: Vec3 = vec3(5.0, 5.0, 0.0);

fn sphere_sdf(p: Vec3, r: f32) -> f32 {
    p.length() - r
}

fn sdf(p: Vec3) -> f32 {
    sphere_sdf(p - vec3(0.0, 0.0, 10.0), 7.0)
}

fn norm(p: Vec3) -> Vec3 {
    let d = sdf(p);
    let dx = sdf(p + vec3(NORM_EPS, 0.0, 0.0));
    let dy = sdf(p + vec3(0.0, NORM_EPS, 0.0));
    let dz = sdf(p + vec3(0.0, 0.0, NORM_EPS));

    vec3(dx - d, dy - d, dz - d).normalize()
}

fn get_item_color(p: Vec3, dir: Vec3) -> Color {
    let norm = norm(p);
    let light_dir = (LIGHT_POS - p).normalize();

    let ambient = 0.2;
    let diffuse = norm.dot(light_dir).max(0.0);
    let specular = light_dir.reflect(norm).dot(dir).max(0.0).pow(5.0);

    let self_color = vec3(1.0, 0.0, 0.0);

    self_color * (ambient + diffuse) + WHITE * specular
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
            return get_item_color(p, dir);
        }

        p += dir * d;

        if p.distance(orig) > MAX_LEN {
            return get_bg_color(dir);
        }

        n += 1;
    }
}

pub(crate) fn run(uv: Vec2, _uni: &Uniform) -> Color {
    let orig = vec3(0.0, 0.0, 0.0);
    let dir = vec3(uv.x, uv.y, 1.0).normalize();

    cast_ray(orig, dir)
}
