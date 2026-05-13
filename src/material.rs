use crate::color::Color;
use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rtweekend::Random;
use crate::vec3::{dot, random_unit_vector, reflect, unit_vector};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScatterRecord {
    pub color_multiplier: Color,
    pub scattered: Ray,
}

pub trait Material: Send + Sync {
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
    fuzz: f64,
}

impl Metal {
    pub fn new(reflectance: Color, fuzz: f64) -> Self {
        Self {
            reflectance,
            fuzz: fuzz.min(1.0),
        }
    }
}

impl Material for Metal {
    fn scatter(
        &self,
        ray_in: Ray,
        hit_record: &HitRecord,
        random: &mut Random,
    ) -> Option<ScatterRecord> {
        let reflected = unit_vector(reflect(ray_in.direction(), hit_record.normal))
            + self.fuzz * random_unit_vector(random);
        let scattered = Ray::new(hit_record.point, reflected);

        if dot(scattered.direction(), hit_record.normal) > 0.0 {
            Some(ScatterRecord {
                color_multiplier: self.reflectance,
                scattered,
            })
        } else {
            None
        }
    }
}
