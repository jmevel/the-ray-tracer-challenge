pub const EPSILON: f64 = 0.00001;
pub fn float_equals(first: &f64, second: &f64) -> bool {
    f64::abs(first - second) < EPSILON
}
