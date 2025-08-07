use spirv_std::{
    glam::{Vec2, Vec3, vec3},
    num_traits::Pow,
};

use crate::{operators::SdfOps, scene::Scene, sdf::Sdf};

type Color = Vec3;

const WHITE: Color = vec3(1.0, 1.0, 1.0);

const MAX_ITER: usize = 500;
const HIT_EPS: f32 = 1e-2;
const MAX_LEN: f32 = 100.0;

const LIGHT_POS: Vec3 = vec3(5.0, 5.0, 0.0);

fn get_item_color(p: Vec3, dir: Vec3, scene: &impl Sdf) -> Color {
    let norm = scene.norm(p);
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

fn cast_ray(orig: Vec3, dir: Vec3, scene: &impl Sdf) -> Color {
    let mut p = orig;
    let mut n = 0usize;

    loop {
        let d = scene.sdf(p);

        if d < HIT_EPS || n >= MAX_ITER {
            return get_item_color(p, dir, scene);
        }

        p += dir * d;

        if p.distance(orig) > MAX_LEN {
            return get_bg_color(dir);
        }

        n += 1;
    }
}

pub(crate) fn run(uv: Vec2, time: f32) -> Color {
    let scene = Scene { time }.shift(0.0, 0.0, 15.0);
    let orig = vec3(0.0, 0.0, 0.0);
    let dir = vec3(uv.x, uv.y, 1.0).normalize();

    cast_ray(orig, dir, &scene)
}
