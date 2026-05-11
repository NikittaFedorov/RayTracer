use std::io::{self, BufWriter, Write};

const IMAGE_WIDTH: usize = 256;
const IMAGE_HEIGHT: usize = 256;
const MAX_COLOR_VALUE: u16 = 255;


fn color_to_rgb(r: f64, g: f64, b: f64) -> (u16, u16, u16) {
    let scale = 255.999;

    ((scale * r) as u16, (scale * g) as u16, (scale * b) as u16)
}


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
            let b = 0.0;

            let (ir, ig, ib) = color_to_rgb(r, g, b);
            writeln!(output, "{ir} {ig} {ib}")?;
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
