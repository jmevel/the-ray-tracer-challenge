use crate::RayTracerWorld;
use cucumber::{given, then, when};
use std::f64;
use the_ray_tracer_challenge::{Matrix, Point, Vector};

#[given(expr = "{word} ← translation\\({int}, {int}, {int})")]
fn transform_is_translation(
    world: &mut RayTracerWorld,
    translation: String,
    x: f64,
    y: f64,
    z: f64,
) {
    let transform = Matrix::new_translation(x, y, z);
    world.add_matrix4x4(translation.clone(), transform);
}

#[given(expr = "{word} ← scaling\\({float}, {float}, {float})")]
fn transform_is_scaling(world: &mut RayTracerWorld, scaling: String, x: f64, y: f64, z: f64) {
    let transform = Matrix::new_scaling(x, y, z);
    world.add_matrix4x4(scaling.clone(), transform);
}

#[given(expr = "{word} ← rotation_x\\(π \\/ {float})")]
fn rotation_x_is(world: &mut RayTracerWorld, rotation: String, denominator: f64) {
    let fraction = f64::consts::PI / denominator;
    let transform = Matrix::new_rotation_x(fraction);
    world.add_matrix4x4(rotation.clone(), transform);
}

#[given(expr = "{word} ← rotation_y\\(π \\/ {float})")]
fn rotation_y_is(world: &mut RayTracerWorld, rotation: String, denominator: f64) {
    let fraction = f64::consts::PI / denominator;
    let transform = Matrix::new_rotation_y(fraction);
    world.add_matrix4x4(rotation.clone(), transform);
}

#[given(expr = "{word} ← rotation_z\\(π \\/ {float})")]
fn rotation_z_is(world: &mut RayTracerWorld, rotation: String, denominator: f64) {
    let fraction = f64::consts::PI / denominator;
    let transform = Matrix::new_rotation_z(fraction);
    world.add_matrix4x4(rotation.clone(), transform);
}

#[given(expr = "{word} ← shearing\\({float}, {float}, {float}, {float}, {float}, {float})")]
#[allow(clippy::too_many_arguments)]
fn shearing_is(
    world: &mut RayTracerWorld,
    shearing: String,
    xy: f64,
    xz: f64,
    yx: f64,
    yz: f64,
    zx: f64,
    zy: f64,
) {
    let transform = Matrix::new_shearing(xy, xz, yx, yz, zx, zy);
    world.add_matrix4x4(shearing.clone(), transform);
}

#[then(expr = "{word} * {word} = point\\({int}, {int}, {int})")]
fn transform_multiplied_by_point_equals_point(
    world: &mut RayTracerWorld,
    transformation: String,
    point_name: String,
    x: f64,
    y: f64,
    z: f64,
) {
    let transformation = world.get_matrix4x4(&transformation);
    let point = world.get_point(&point_name);
    let expected = Point::new_point(x, y, z);

    assert_eq!(transformation * point, expected);
}

#[then(expr = "{word} * {word} = vector\\({int}, {int}, {int})")]
fn transformation_multiplied_by_vector_equals_vector(
    world: &mut RayTracerWorld,
    transformation: String,
    vector: String,
    x: f64,
    y: f64,
    z: f64,
) {
    let transformation = world.get_matrix4x4(&transformation);
    let vector = world.get_vector(&vector);
    let expected = Vector::new_vector(x, y, z);
    let actual = transformation * vector;

    assert_eq!(actual, expected);
}

#[then(expr = "{word} * {word} = point\\({int}, √{int}\\/{int}, √{int}\\/{int})")]
#[allow(clippy::too_many_arguments)]
fn rotation_multiplied_by_point_equals_point(
    world: &mut RayTracerWorld,
    rotation: String,
    point: String,
    x: f64,
    y_numerator: f64,
    y_denominator: f64,
    z_numerator: f64,
    z_denominator: f64,
) {
    let y = f64::sqrt(y_numerator) / y_denominator;
    let z = f64::sqrt(z_numerator) / z_denominator;
    let expected = Point::new_point(x, y, z);

    point_multiplied_by_transformation_equals_expected(world, point, rotation, expected);
}

#[then(expr = "{word} * {word} = point\\(√{int}\\/{int}, {int}, √{int}\\/{int})")]
#[allow(clippy::too_many_arguments)]
fn rotation_multiplied_by_point_equals_point2(
    world: &mut RayTracerWorld,
    rotation: String,
    point: String,
    x_numerator: f64,
    x_denominator: i32,
    y: f64,
    z_numerator: i32,
    z_denominator: i32,
) {
    let x = f64::sqrt(x_numerator) / x_denominator as f64;
    let z = f64::sqrt(z_numerator as f64) / z_denominator as f64;
    let expected = Point::new_point(x, y, z);

    point_multiplied_by_transformation_equals_expected(world, point, rotation, expected);
}

#[then(expr = "{word} * {word} = point\\(-√{int}\\/{int}, √{int}\\/{int}, {int})")]
#[allow(clippy::too_many_arguments)]
fn rotation_multiplied_by_point_equals_point3(
    world: &mut RayTracerWorld,
    rotation: String,
    point: String,
    x_numerator: f64,
    x_denominator: i32,
    y_numerator: f64,
    y_denominator: i32,
    z: f64,
) {
    let x = f64::sqrt(x_numerator) / x_denominator as f64;
    let y = f64::sqrt(y_numerator) / y_denominator as f64;
    let expected = Point::new_point(-x, y, z);

    point_multiplied_by_transformation_equals_expected(world, point, rotation, expected);
}

#[then(expr = "{word} * {word} = point\\({int}, √{int}\\/{int}, -√{int}\\/{int})")]
#[allow(clippy::too_many_arguments)]
fn inverse_of_rotation_multiplied_by_point_equals_point(
    world: &mut RayTracerWorld,
    rotation: String,
    point: String,
    x: f64,
    y_numerator: i32,
    y_denominator: i32,
    z_numerator: i32,
    z_denominator: i32,
) {
    let y = f64::sqrt(y_numerator as f64) / y_denominator as f64;
    let z = f64::sqrt(z_numerator as f64) / z_denominator as f64;
    let expected = Point::new_point(x, y, -z);

    point_multiplied_by_transformation_equals_expected(world, point, rotation, expected);
}

fn point_multiplied_by_transformation_equals_expected(
    world: &mut RayTracerWorld,
    point: String,
    transformation: String,
    expected: Point,
) {
    let transformation = world.get_matrix4x4(&transformation);
    let point = world.get_point(&point);

    assert_eq!(point * transformation, expected);
}

#[when(expr = "{word} ← view_transform\\({word}, {word}, {word})")]
fn transformation_is_view_transform(
    world: &mut RayTracerWorld,
    transformation_name: String,
    from: String,
    to: String,
    up: String,
) {
    let transformation = Matrix::<4, 4>::view_transform(
        world.get_point(&from),
        world.get_point(&to),
        world.get_vector(&up),
    );
    world.add_matrix4x4(transformation_name, transformation);
}
