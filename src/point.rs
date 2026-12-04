use crate::float::float_equals;
use crate::{
    Matrix, impl_display_for_tuple, impl_div_f64_for_tuple, impl_mul_f64_for_tuple,
    impl_mul_matrix_for_tuple, impl_neg_for_tuple, impl_sub_for_tuple,
};
use crate::{Tuple, Vector, impl_partial_eq_for_tuple};
use std::fmt::{Display, Formatter};
use std::ops::Neg;
use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

impl Point {
    pub fn new_point(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z, w: 1.0 }
    }
}

impl Tuple for Point {
    fn x(&self) -> f64 {
        self.x
    }
    fn y(&self) -> f64 {
        self.y
    }
    fn z(&self) -> f64 {
        self.z
    }
    fn w(&self) -> f64 {
        self.w
    }
    fn new(x: f64, y: f64, z: f64, w: f64) -> Self {
        Self { x, y, z, w }
    }
}

impl Add<&Vector> for &Point {
    type Output = Point;

    fn add(self, rhs: &Vector) -> Self::Output {
        Point::new(
            self.x + rhs.x(),
            self.y + rhs.y(),
            self.z + rhs.z(),
            self.w + rhs.w(),
        )
    }
}

impl Sub<&Vector> for &Point {
    type Output = Point;

    fn sub(self, rhs: &Vector) -> Self::Output {
        Point::new(
            self.x - rhs.x(),
            self.y - rhs.y(),
            self.z - rhs.z(),
            self.w - rhs.w(),
        )
    }
}

impl_display_for_tuple!(Point);
impl_partial_eq_for_tuple!(Point);
impl_sub_for_tuple!(Point);
impl_neg_for_tuple!(Point);
impl_mul_f64_for_tuple!(Point);
impl_mul_matrix_for_tuple!(Point);
impl_div_f64_for_tuple!(Point);
