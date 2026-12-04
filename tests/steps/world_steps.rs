use cucumber::{given, then, when};
use the_ray_tracer_challenge::{Color, Point, PointLight, World};

use crate::steps::{
    ray_tracer_world::{
        ElementType::{self},
        RayTracerWorld,
    },
    utils::Nth,
};

#[given(expr = "{word} ← world\\()")]
fn world_is_new_world(world: &mut RayTracerWorld, world_name: String) {
    world.add_world(world_name, World::new());
}

#[given(expr = "{word} ← default_world\\()")]
#[when(expr = "{word} ← default_world\\()")]
fn world_is_default_world(world: &mut RayTracerWorld, world_name: String) {
    world.add_world(world_name, World::default());
}

#[given(expr = "{word} ← the {nth} object in {word}")]
fn shape_is_the_nth_element_in_world(
    world: &mut RayTracerWorld,
    shape_name: String,
    nth: Nth,
    world_name: String,
) {
    let shape_id = {
        let scene_world = world.get_mut_world(&world_name); // First mutable borrow of world
        let shape = &scene_world.elements[nth as usize];
        // shape.id() returns a reference which in this case is tied to the MUTABLE borrow of world
        // Uuid is Copy so we can actually clone it to obtain an owned value and the mutable borrow of world is dropped at the end of this block
        // This allows us to later borrow world again as mutable to add the object reference
        *shape.id()
    };

    world.add_object_reference(shape_name, world_name, shape_id); // Second mutable borrow of world
}

// w.light ← point_light(point(0, 0.25, 0), color(1, 1, 1))
#[given(
    expr = "{word}.light ← point_light\\(point\\({float}, {float}, {float}), color\\({float}, {float}, {float}))"
)]
#[allow(clippy::too_many_arguments)]
fn light_of_world_is(
    world: &mut RayTracerWorld,
    world_name: String,
    x: f64,
    y: f64,
    z: f64,
    red: f64,
    green: f64,
    blue: f64,
) {
    let position = Point::new_point(x, y, z);
    let intensity = Color::new_color(red, green, blue);
    let scene_world = world.get_mut_world(&world_name);
    scene_world.lights = Some(vec![PointLight::new(position, intensity)]);
}

#[when(expr = "{word} ← intersect_world\\({word}, {word})")]
fn intersections_is_world_intersected_with_ray(
    world: &mut RayTracerWorld,
    intersections_name: String,
    world_name: String,
    ray: String,
) {
    let scene_world = world.get_world(&world_name);
    let ray = world.get_ray(&ray);
    let intersections = scene_world.intersect(ray).unwrap();

    world.add_intersections_collection(intersections_name, intersections);
}

#[when(expr = "{word} ← shade_hit\\({word}, {word})")]
fn color_is_shade_it_result(
    world: &mut RayTracerWorld,
    color_name: String,
    world_name: String,
    computations: String,
) {
    let scene_world = world.get_world(&world_name);
    let computations = world.get_computations(&computations);
    let color = scene_world.shade_hit(computations);
    world.add_color(color_name, color);
}

#[when(expr = "{word} ← color_at\\({word}, {word})")]
fn color_is_color_at(
    world: &mut RayTracerWorld,
    color_name: String,
    world_name: String,
    ray: String,
) {
    let scene_world = world.get_world(&world_name);
    let ray = world.get_ray(&ray);
    world.add_color(color_name, scene_world.color_at(ray).unwrap());
}

#[then(expr = "{word} contains no objects")]
fn world_contains_no_objects(world: &mut RayTracerWorld, world_name: String) {
    assert!(world.get_world(&world_name).elements.is_empty());
}

#[then(expr = "{word} has no light source")]
fn world_has_no_light_source(world: &mut RayTracerWorld, world_name: String) {
    assert!(world.get_world(&world_name).lights.is_none());
}

#[then(expr = "{word}.light = {word}")]
fn world_light_equals_light(world: &mut RayTracerWorld, world_name: String, light: String) {
    let expected = world.get_point_light(&light);
    let scene_world = world.get_world(&world_name);
    assert_eq!(
        scene_world.lights.as_ref().unwrap().first().unwrap(),
        expected
    );
}

#[then(expr = "{word} contains {word}")]
fn world_contains_element(world: &mut RayTracerWorld, world_name: String, element: String) {
    let scene_world = world.get_world(&world_name);
    match world.get_element(&element) {
        ElementType::Shape(expected) => {
            assert!(scene_world.elements.iter().any(|actual| {
                actual.material() == expected.material()
                    && actual.transform() == expected.transform()
            }));
        }
        _ => panic!("Not implemented"),
    }
}

// is_shadowed(w, p) is false
#[then(regex = r"^is_shadowed\((\w+), (\w+)\) is (true|false)$")]
fn is_shadowed_is(world: &mut RayTracerWorld, scene_world: String, point: String, expected: bool) {
    let scene_world = world.get_world(&scene_world);
    let light = scene_world.lights.as_ref().unwrap().first().unwrap();
    let point = world.get_point(&point);

    assert_eq!(scene_world.is_shadowed(point, light), expected);
}

#[given(expr = "{word} is added to {word}")]
fn element_is_added_to_world(world: &mut RayTracerWorld, element: String, scene_world: String) {
    let object = match world.get_element(&element) {
        ElementType::Shape(shape) => shape.clone(),
        _ => panic!("Not implemented"),
    };
    let scene_world = world.get_mut_world(&scene_world);
    scene_world.elements.push(object);
}
