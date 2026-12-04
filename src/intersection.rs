use std::cmp::Ordering;

use crate::Shape;

#[derive(Debug, Clone)]
pub struct Intersection {
    t: f64,
    shape: Shape,
}

impl Intersection {
    pub fn new(t: f64, shape: Shape) -> Self {
        Self { t, shape }
    }

    pub fn t(&self) -> &f64 {
        &self.t
    }

    pub fn shape(&self) -> &Shape {
        &self.shape
    }
}

impl PartialEq for Intersection {
    fn eq(&self, other: &Self) -> bool {
        self.t == other.t
    }
}

impl Eq for Intersection {}

impl PartialOrd for Intersection {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Intersection {
    fn cmp(&self, other: &Self) -> Ordering {
        self.t.total_cmp(&other.t)
    }
}
