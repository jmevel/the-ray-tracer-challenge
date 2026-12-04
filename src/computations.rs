use crate::{Intersection, Point, Ray, Shape, Vector, float::EPSILON};

#[derive(Debug)]
pub struct Computations {
    pub t: f64,
    pub object: Shape,
    pub point: Point,
    pub over_point: Point,
    pub eye_vector: Vector,
    pub normal_vector: Vector,
    pub inside: bool,
}

impl Computations {
    pub fn from_intersection_and_ray(
        intersection: &Intersection,
        ray: &Ray,
    ) -> Result<Computations, String> {
        let point = ray.position(intersection.t());
        let eye_vector = -ray.direction();
        let mut normal_vector = intersection.shape().normal_at(&point.clone())?;

        let inside = {
            if normal_vector.dot_product(&eye_vector) < 0.0 {
                normal_vector = -normal_vector;
                true
            } else {
                false
            }
        };

        let over_point = &point + &(normal_vector * EPSILON);

        Ok(Self {
            t: intersection.t().to_owned(),
            object: intersection.shape().clone(),
            point,
            over_point,
            eye_vector,
            normal_vector,
            inside,
        })
    }
}
