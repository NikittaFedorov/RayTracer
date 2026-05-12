use crate::interval::Interval;
use crate::point3::Point3;
use crate::ray::Ray;
use crate::vec3::{Vec3, dot};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HitRecord {
    pub point: Point3,
    pub normal: Vec3,
    pub t: f64,
    pub front_face: bool,
}

impl HitRecord {
    pub fn new(ray: Ray, point: Point3, outward_normal: Vec3, t: f64) -> Self {
        let front_face = dot(ray.direction(), outward_normal) < 0.0;
        let normal = if front_face {
            outward_normal
        } else {
            -outward_normal
        };

        Self {
            point,
            normal,
            t,
            front_face,
        }
    }
}

pub trait Hittable {
    fn hit(&self, ray: Ray, ray_t: Interval) -> Option<HitRecord>;
}
