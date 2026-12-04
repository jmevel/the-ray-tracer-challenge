use std::ops::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ReflectionValue {
    value: f64,
}

impl ReflectionValue {
    pub fn new(value: f64) -> ReflectionValue {
        if value < 0.0 || value > 1.0 {
            panic!("{value} must be between 0 and 1");
        }

        Self { value }
    }

    pub fn value(&self) -> f64 {
        self.value
    }
}

impl PartialEq<f64> for ReflectionValue {
    fn eq(&self, other: &f64) -> bool {
        &self.value == other
    }
}

impl Deref for ReflectionValue {
    type Target = f64;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}
