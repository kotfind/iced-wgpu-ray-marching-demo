use spirv_std::glam::{Quat, Vec3, vec3};

use crate::sdf::Sdf;

impl<T: Sdf> SdfOps for T {}

pub(crate) trait SdfOps: Sdf + Sized {
    fn vshift(self, shift: Vec3) -> Shift<Self> {
        Shift { obj: self, shift }
    }

    fn shift(self, x: f32, y: f32, z: f32) -> Shift<Self> {
        self.vshift(vec3(x, y, z))
    }

    /// Axis may or may not be normalized
    fn vrotate(self, angle: f32, axis: Vec3) -> Rotate<Self> {
        Rotate {
            obj: self,
            angle,
            axis: axis.normalize(),
        }
    }

    fn rotate(self, angle: f32, x: f32, y: f32, z: f32) -> Rotate<Self> {
        self.vrotate(angle, vec3(x, y, z))
    }

    fn unite<T>(self, r: T) -> Unite<Self, T> {
        Unite { l: self, r }
    }

    fn subtract<T>(self, r: T) -> Subtract<Self, T> {
        Subtract { l: self, r }
    }

    /// Alias for `self.sdf`
    fn apply(self, p: Vec3) -> f32 {
        self.sdf(p)
    }
}

pub(crate) struct Shift<T> {
    obj: T,
    shift: Vec3,
}

impl<T: Sdf> Sdf for Shift<T> {
    fn sdf(&self, p: Vec3) -> f32 {
        self.obj.sdf(p - self.shift)
    }
}

pub(crate) struct Rotate<T> {
    obj: T,
    angle: f32,

    /// Should be normalized
    axis: Vec3,
}

impl<T: Sdf> Sdf for Rotate<T> {
    fn sdf(&self, p: Vec3) -> f32 {
        let q = Quat::from_axis_angle(self.axis, self.angle);
        self.obj.sdf(q.inverse() * p)
    }
}

pub(crate) struct Unite<L, R> {
    l: L,
    r: R,
}

impl<L: Sdf, R: Sdf> Sdf for Unite<L, R> {
    fn sdf(&self, p: Vec3) -> f32 {
        let l = self.l.sdf(p);
        let r = self.r.sdf(p);

        l.min(r)
    }
}

pub(crate) struct Subtract<L, R> {
    l: L,
    r: R,
}

impl<L: Sdf, R: Sdf> Sdf for Subtract<L, R> {
    fn sdf(&self, p: Vec3) -> f32 {
        let l = self.l.sdf(p);
        let r = self.r.sdf(p);

        l.max(-r)
    }
}
