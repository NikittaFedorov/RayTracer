pub mod color;
pub mod point3;
pub mod ray;
pub mod vec3;

use color::{Color, write_color};
use point3::Point3;
use ray::Ray;
use std::io::{self, BufWriter, Write};
use vec3::{Vec3, dot, unit_vector};

const ASPECT_RATIO: f64 = 16.0 / 9.0;
const IMAGE_WIDTH: usize = 400;
const MAX_COLOR_VALUE: u16 = 255;

fn hit_sphere(center: Point3, radius: f64, ray: Ray) -> f64 {
    let oc = center - ray.origin();
    let a = dot(ray.direction(), ray.direction());
    let b = -2.0 * dot(ray.direction(), oc);
    let c = dot(oc, oc) - radius * radius;
    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        -1.0
    } else {
        (-b - discriminant.sqrt()) / (2.0 * a)
    }
}

fn ray_color(ray: Ray) -> Color {
    let sphere_center = Point3::new(0.0, 0.0, -1.0);
    let t = hit_sphere(sphere_center, 0.5, ray);

    if t > 0.0 {
        let normal = unit_vector(ray.at(t) - sphere_center);
        return 0.5 * Color::new(normal.x() + 1.0, normal.y() + 1.0, normal.z() + 1.0);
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

    for y in 0..height {
        write!(log, "\rScanlines remaining: {} ", height - y)?;
        log.flush()?;

        for x in 0..width {
            let pixel_center = pixel00_loc + x as f64 * pixel_delta_u + y as f64 * pixel_delta_v;
            let ray_direction = pixel_center - camera_center;
            let ray = Ray::new(camera_center, ray_direction);

            write_color(output, ray_color(ray))?;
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
