pub mod camera;
pub mod color;
pub mod hittable;
pub mod hittable_list;
pub mod interval;
pub mod material;
pub mod point3;
pub mod ray;
pub mod rtweekend;
pub mod sphere;
pub mod vec3;

use camera::Camera;
use color::Color;
use hittable_list::HittableList;
use material::{Lambertian, Metal};
use point3::Point3;
use rtweekend::{IMAGE_ASPECT_RATIO, IMAGE_WIDTH, MAX_RAY_DEPTH, SAMPLES_PER_PIXEL};
use sphere::Sphere;
use std::io::{self, BufWriter, Write};
use std::sync::Arc;
use std::time::Instant;

fn main() -> io::Result<()> {
    let material_ground = Arc::new(Lambertian::new(Color::new(0.8, 0.8, 0.0)));
    let material_center = Arc::new(Lambertian::new(Color::new(0.1, 0.2, 0.5)));
    let material_left = Arc::new(Metal::new(Color::new(0.8, 0.8, 0.8), 0.3));
    let material_right = Arc::new(Metal::new(Color::new(0.8, 0.6, 0.2), 0.4));

    let mut world = HittableList::new();
    world.add(Sphere::new(
        Point3::new(0.0, -100.5, -1.0),
        100.0,
        material_ground,
    ));
    world.add(Sphere::new(
        Point3::new(0.0, 0.0, -1.2),
        0.5,
        material_center,
    ));
    world.add(Sphere::new(
        Point3::new(-1.0, 0.0, -1.0),
        0.5,
        material_left,
    ));
    world.add(Sphere::new(
        Point3::new(1.0, 0.0, -1.0),
        0.5,
        material_right,
    ));

    let mut camera = Camera::new();
    camera.aspect_ratio = IMAGE_ASPECT_RATIO;
    camera.image_width = IMAGE_WIDTH;
    camera.samples_per_pixel = SAMPLES_PER_PIXEL;
    camera.max_depth = MAX_RAY_DEPTH;

    let stdout = io::stdout();
    let mut output = BufWriter::new(stdout.lock());

    let stderr = io::stderr();
    let mut log = stderr.lock();

    let render_started_at: Instant = Instant::now();
    camera.render(&world, &mut output, &mut log)?;
    writeln!(log, "Render time: {:.2?}", render_started_at.elapsed())
}
