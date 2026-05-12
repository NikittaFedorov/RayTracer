use crate::color::Color;
use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rtweekend::Random;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScatterRecord {
    pub attenuation: Color,
    pub scattered: Ray,
}

pub trait Material {
    fn scatter(
        &self,
        _ray_in: Ray,
        _hit_record: &HitRecord,
        _random: &mut Random,
    ) -> Option<ScatterRecord> {
        None
    }
}
