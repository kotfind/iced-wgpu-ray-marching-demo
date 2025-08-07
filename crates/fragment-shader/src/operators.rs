use spirv_std::glam::{Quat, Vec3, vec3};

pub(crate) fn vshift(p: Vec3, shift: Vec3) -> Vec3 {
    p - shift
}

pub(crate) fn shift(p: Vec3, x: f32, y: f32, z: f32) -> Vec3 {
    vshift(p, vec3(x, y, z))
}

/// Axis may or may not be normalized
pub(crate) fn vrotate(p: Vec3, angle: f32, axis: Vec3) -> Vec3 {
    let q = Quat::from_axis_angle(axis.normalize(), angle);

    q.inverse() * p
}

pub(crate) fn rotate(p: Vec3, angle: f32, x: f32, y: f32, z: f32) -> Vec3 {
    vrotate(p, angle, vec3(x, y, z))
}

pub(crate) fn unite(d1: f32, d2: f32) -> f32 {
    d1.min(d2)
}

pub(crate) fn subtract(d1: f32, d2: f32) -> f32 {
    d1.max(-d2)
}

pub(crate) fn norm(p: Vec3, sdf: impl Fn(Vec3) -> f32) -> Vec3 {
    const NORM_EPS: f32 = 1e-3;

    let d = sdf(p);
    let dx = sdf(p + vec3(NORM_EPS, 0.0, 0.0));
    let dy = sdf(p + vec3(0.0, NORM_EPS, 0.0));
    let dz = sdf(p + vec3(0.0, 0.0, NORM_EPS));

    vec3(dx - d, dy - d, dz - d).normalize()
}
