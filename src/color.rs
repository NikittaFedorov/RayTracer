use crate::interval::Interval;
use crate::vec3::Vec3;
use std::io::{self, Write};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color(Vec3);

impl Color {
    pub const fn new(red: f64, green: f64, blue: f64) -> Self {
        Self(Vec3::new(red, green, blue))
    }

    pub const fn red(self) -> f64 {
        self.0.x()
    }

    pub const fn green(self) -> f64 {
        self.0.y()
    }

    pub const fn blue(self) -> f64 {
        self.0.z()
    }
}

impl Add for Color {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl AddAssign for Color {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl Mul for Color {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self(self.0 * rhs.0)
    }
}

impl Mul<f64> for Color {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        Self(self.0 * rhs)
    }
}

impl Mul<Color> for f64 {
    type Output = Color;

    fn mul(self, rhs: Color) -> Self::Output {
        rhs * self
    }
}

impl MulAssign<f64> for Color {
    fn mul_assign(&mut self, rhs: f64) {
        self.0 *= rhs;
    }
}

impl Div<f64> for Color {
    type Output = Self;

    fn div(self, rhs: f64) -> Self::Output {
        Self(self.0 / rhs)
    }
}

impl DivAssign<f64> for Color {
    fn div_assign(&mut self, rhs: f64) {
        self.0 /= rhs;
    }
}

pub fn write_color<W>(output: &mut W, pixel_color: Color) -> io::Result<()>
where
    W: Write,
{
    let r = linear_to_gamma(pixel_color.red());
    let g = linear_to_gamma(pixel_color.green());
    let b = linear_to_gamma(pixel_color.blue());

    let intensity = Interval::new(0.0, 0.999);
    let rbyte = (256.0 * intensity.clamp(r)) as u16;
    let gbyte = (256.0 * intensity.clamp(g)) as u16;
    let bbyte = (256.0 * intensity.clamp(b)) as u16;

    writeln!(output, "{rbyte} {gbyte} {bbyte}")
}

fn linear_to_gamma(linear_component: f64) -> f64 {
    if linear_component > 0.0 {
        linear_component.sqrt()
    } else {
        0.0
    }
}
