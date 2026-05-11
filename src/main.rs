pub mod color;
pub mod point3;
pub mod vec3;

use color::{Color, write_color};
use std::io::{self, BufWriter, Write};

const IMAGE_WIDTH: usize = 256;
const IMAGE_HEIGHT: usize = 256;
const MAX_COLOR_VALUE: u16 = 255;

fn render_ppm<W, L>(output: &mut W, log: &mut L, width: usize, height: usize) -> io::Result<()>
where
    W: Write,
    L: Write,
{
    writeln!(output, "P3")?;
    writeln!(output, "{width} {height}")?;
    writeln!(output, "{MAX_COLOR_VALUE}")?;

    for y in 0..height {
        write!(log, "\rScanlines remaining: {} ", height - y)?;
        log.flush()?;

        for x in 0..width {
            let r: f64 = x as f64 / (width - 1) as f64;
            let g = y as f64 / (height - 1) as f64;
            let pixel_color = Color::new(r, g, 0.0);

            write_color(output, pixel_color)?;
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

    render_ppm(&mut output, &mut log, IMAGE_WIDTH, IMAGE_HEIGHT)
}
