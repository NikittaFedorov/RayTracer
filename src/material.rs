use crate::color::Color;
use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rtweekend::Random;
use crate::vec3::{random_unit_vector, reflect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScatterRecord {
    pub color_multiplier: Color,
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lambertian {
    reflectance: Color,
}

impl Lambertian {
    pub const fn new(reflectance: Color) -> Self {
        Self { reflectance }
    }
}

impl Material for Lambertian {
    fn scatter(
        &self,
        _ray_in: Ray,
        hit_record: &HitRecord,
        random: &mut Random,
    ) -> Option<ScatterRecord> {
        let mut scatter_direction = hit_record.normal + random_unit_vector(random);

        if scatter_direction.near_zero() {
            scatter_direction = hit_record.normal;
        }

        Some(ScatterRecord {
            color_multiplier: self.reflectance,
            scattered: Ray::new(hit_record.point, scatter_direction),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metal {
    reflectance: Color,
}

impl Metal {
    pub const fn new(reflectance: Color) -> Self {
        Self { reflectance }
    }
}

impl Material for Metal {
    fn scatter(
        &self,
        ray_in: Ray,
        hit_record: &HitRecord,
        _random: &mut Random,
    ) -> Option<ScatterRecord> {
        let reflected = reflect(ray_in.direction(), hit_record.normal);

        Some(ScatterRecord {
            color_multiplier: self.reflectance,
            scattered: Ray::new(hit_record.point, reflected),
        })
    }
}
