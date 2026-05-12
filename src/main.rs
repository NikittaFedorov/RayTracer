pub mod color;
pub mod hittable;
pub mod hittable_list;
pub mod interval;
pub mod point3;
pub mod ray;
pub mod rtweekend;
pub mod sphere;
pub mod vec3;

use color::{Color, write_color};
use hittable::Hittable;
use hittable_list::HittableList;
use interval::Interval;
use point3::Point3;
use ray::Ray;
use rtweekend::INFINITY;
use sphere::Sphere;
use std::io::{self, BufWriter, Write};
use vec3::{Vec3, unit_vector};

const ASPECT_RATIO: f64 = 16.0 / 9.0;
const IMAGE_WIDTH: usize = 400;
const MAX_COLOR_VALUE: u16 = 255;

fn ray_color(ray: Ray, world: &impl Hittable) -> Color {
    if let Some(hit_record) = world.hit(ray, Interval::new(0.0, INFINITY)) {
        return 0.5
            * Color::new(
                hit_record.normal.x() + 1.0,
                hit_record.normal.y() + 1.0,
                hit_record.normal.z() + 1.0,
            );
    }

    let unit_direction = unit_vector(ray.direction());
    let a = 0.5 * (unit_direction.y() + 1.0);

    (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
}

fn render_ppm<W, L>(output: &mut W, log: &mut L, width: usize, height: usize) -> io::Result<()>
where
    W: Write,
    L: Write,
{
    writeln!(output, "P3")?;
    writeln!(output, "{width} {height}")?;
    writeln!(output, "{MAX_COLOR_VALUE}")?;

    let focal_length = 1.0;
    let viewport_height = 2.0;
    let viewport_width = viewport_height * (width as f64 / height as f64);
    let camera_center = Point3::new(0.0, 0.0, 0.0);

    let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
    let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

    let pixel_delta_u = viewport_u / width as f64;
    let pixel_delta_v = viewport_v / height as f64;

    let viewport_upper_left =
        camera_center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
    let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

    let mut world = HittableList::new();
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5));
    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0));

    for y in 0..height {
        write!(log, "\rScanlines remaining: {} ", height - y)?;
        log.flush()?;

        for x in 0..width {
            let pixel_center = pixel00_loc + x as f64 * pixel_delta_u + y as f64 * pixel_delta_v;
            let ray_direction = pixel_center - camera_center;
            let ray = Ray::new(camera_center, ray_direction);

            write_color(output, ray_color(ray, &world))?;
        }
    }

    writeln!(log, "\rDone.                 ")?;
    output.flush()
}

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    let mut output = BufWriter::new(stdout.lock());

    let stderr = io::stderr();
    let mut log = stderr.lock();

    let image_height = (IMAGE_WIDTH as f64 / ASPECT_RATIO) as usize;
    let image_height = image_height.max(1);

    render_ppm(&mut output, &mut log, IMAGE_WIDTH, image_height)
}
