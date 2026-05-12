use crate::color::{Color, write_color};
use crate::hittable::Hittable;
use crate::interval::Interval;
use crate::point3::Point3;
use crate::ray::Ray;
use crate::rtweekend::{INFINITY, Random};
use crate::vec3::{Vec3, unit_vector};
use std::io::{self, Write};

const MAX_COLOR_VALUE: u16 = 255;

#[derive(Debug)]
pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: usize,
    pub samples_per_pixel: usize,
    pub max_depth: usize,
    image_height: usize,
    pixel_samples_scale: f64,
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
    random: Random,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            aspect_ratio: 1.0,
            image_width: 100,
            samples_per_pixel: 10,
            max_depth: 50,
            image_height: 100,
            pixel_samples_scale: 0.1,
            center: Point3::default(),
            pixel00_loc: Point3::default(),
            pixel_delta_u: Vec3::default(),
            pixel_delta_v: Vec3::default(),
            random: Random::default(),
        }
    }
}

impl Camera {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn render<W, L>(
        &mut self,
        world: &impl Hittable,
        output: &mut W,
        log: &mut L,
    ) -> io::Result<()>
    where
        W: Write,
        L: Write,
    {
        self.initialize();

        writeln!(output, "P3")?;
        writeln!(output, "{} {}", self.image_width, self.image_height)?;
        writeln!(output, "{MAX_COLOR_VALUE}")?;

        for y in 0..self.image_height {
            write!(log, "\rScanlines remaining: {} ", self.image_height - y)?;
            log.flush()?;

            for x in 0..self.image_width {
                let mut pixel_color = Color::default();

                for _ in 0..self.samples_per_pixel {
                    let ray = self.get_ray(x, y);
                    pixel_color += self.ray_color(ray, world, self.max_depth);
                }

                write_color(output, self.pixel_samples_scale * pixel_color)?;
            }
        }

        writeln!(log, "\rDone.                 ")?;
        output.flush()
    }

    fn initialize(&mut self) {
        self.image_height = (self.image_width as f64 / self.aspect_ratio) as usize;
        self.image_height = self.image_height.max(1);
        self.samples_per_pixel = self.samples_per_pixel.max(1);
        self.pixel_samples_scale = 1.0 / self.samples_per_pixel as f64;

        self.center = Point3::new(0.0, 0.0, 0.0);

        let focal_length = 1.0;
        let viewport_height = 2.0;
        let viewport_width = viewport_height * (self.image_width as f64 / self.image_height as f64);

        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

        self.pixel_delta_u = viewport_u / self.image_width as f64;
        self.pixel_delta_v = viewport_v / self.image_height as f64;

        let viewport_upper_left =
            self.center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
        self.pixel00_loc = viewport_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);
    }

    fn get_ray(&mut self, x: usize, y: usize) -> Ray {
        let offset = self.sample_square();
        let pixel_sample = self.pixel00_loc
            + (x as f64 + offset.x()) * self.pixel_delta_u
            + (y as f64 + offset.y()) * self.pixel_delta_v;
        let ray_direction = pixel_sample - self.center;

        Ray::new(self.center, ray_direction)
    }

    fn sample_square(&mut self) -> Vec3 {
        Vec3::new(self.random.double() - 0.5, self.random.double() - 0.5, 0.0)
    }

    fn ray_color(&mut self, ray: Ray, world: &impl Hittable, depth: usize) -> Color {
        if depth == 0 {
            return Color::default();
        }

        if let Some(hit_record) = world.hit(ray, Interval::new(0.001, INFINITY)) {
            if let Some(scatter_record) =
                hit_record
                    .material
                    .scatter(ray, &hit_record, &mut self.random)
            {
                return scatter_record.color_multiplier
                    * self.ray_color(scatter_record.scattered, world, depth - 1);
            }

            return Color::default();
        }

        let unit_direction = unit_vector(ray.direction());
        let a = 0.5 * (unit_direction.y() + 1.0);

        (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
    }
}
