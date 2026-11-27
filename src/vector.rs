use crate::Matrix;
use crate::Tuple;
use crate::float::float_equals;
use crate::impl_display_for_tuple;
use crate::impl_div_f32_for_tuple;
use crate::impl_mul_f32_for_tuple;
use crate::impl_mul_matrix_for_tuple;
use crate::impl_neg_for_tuple;
use crate::impl_partial_eq_for_tuple;
use crate::impl_sub_for_tuple;
use std::fmt::{Display, Formatter};
use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy)]
pub struct Vector {
    x: f32,
    y: f32,
    z: f32,
    w: f32,
}

impl Vector {
    pub fn new_vector(x: f32, y: f32, z: f32) -> Vector {
        Vector { x, y, z, w: 0.0 }
    }

    pub fn with_w(mut self, w: f32) -> Self {
        self.w = w;
        self
    }

    pub fn magnitude(&self) -> f32 {
        (self
            .x
            .powi(2)
            // https://blog.rust-lang.org/2026/08/20/Rust-1.98.0/#algebraic-floating-point-methods
            // https://github.com/rust-lang/libs-team/issues/532
            .algebraic_add(self.y.powi(2))
            .algebraic_add(self.z.powi(2))
            .algebraic_add(self.w.powi(2)))
        .sqrt()
    }

    pub fn normalize(&self) -> Vector {
        let mag = self.magnitude();
        if mag == 0.0 {
            panic!("Magnitude is 0");
        }
        Self {
            x: self.x / mag,
            y: self.y / mag,
            z: self.z / mag,
            w: self.w / mag,
        }
    }

    pub fn dot_product(&self, other: &Vector) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    pub fn cross_product(&self, other: &Vector) -> Vector {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
            w: 0.0,
        }
    }

    pub fn reflect(&self, normal: &Vector) -> Vector {
        let dot_product = self.dot_product(normal);
        self - &(normal * 2.0 * dot_product)
    }
}

impl Tuple for Vector {
    fn x(&self) -> f32 {
        self.x
    }
    fn y(&self) -> f32 {
        self.y
    }
    fn z(&self) -> f32 {
        self.z
    }
    fn w(&self) -> f32 {
        self.w
    }
    fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
}

impl Add for &Vector {
    type Output = Vector;

    fn add(self, rhs: Self) -> Self::Output {
        Vector::new(
            self.x + rhs.x(),
            self.y + rhs.y(),
            self.z + rhs.z(),
            self.w + rhs.w(),
        )
    }
}

#[allow(clippy::op_ref)]
impl Add for Vector {
    type Output = Vector;

    fn add(self, rhs: Self) -> Self::Output {
        &self + &rhs
    }
}

impl_display_for_tuple!(Vector);
impl_partial_eq_for_tuple!(Vector);
impl_sub_for_tuple!(Vector);
impl_neg_for_tuple!(Vector);
impl_mul_f32_for_tuple!(Vector);
impl_mul_matrix_for_tuple!(Vector);
impl_div_f32_for_tuple!(Vector);
