use std::collections::HashMap;

use cucumber::World;
use the_ray_tracer_challenge::{
    Camera, Canvas, Color, Computations, Intersection, Intersections, Material, Matrix, Point,
    PointLight, Ray, Shape, StripePattern, Vector,
};
use uuid::Uuid;

#[derive(Debug, Default, World)]
#[world(init = Self::new)]
pub struct RayTracerWorld {
    elements: HashMap<String, ElementType>,
}

#[derive(Debug)]
pub enum ElementType {
    Integer(usize),
    Boolean(bool),
    Float(f32),
    Canvas(Canvas),
    Point(Point),
    Color(Color),
    Vector(Vector),
    Ppm(String),
    Matrix2x2(Matrix<2, 2>),
    Matrix3x3(Matrix<3, 3>),
    Matrix4x4(Matrix<4, 4>),
    Ray(Ray),
    Shape(Shape),
    Intersection(Option<Intersection>),
    IntersectionsCollection(Option<Intersections>),
    PointLight(PointLight),
    Material(Material),
    World(the_ray_tracer_challenge::World),
    Computations(Computations),
    SceneWorldObjectReference((String, Uuid)), // String is the name of its parent
    Camera(Camera),
    Pattern(StripePattern),
}

impl RayTracerWorld {
    fn new() -> Self {
        let mut world = RayTracerWorld::default();
        world.add_matrix2x2("identity_matrix".to_string(), Matrix::identity_matrix());
        world.add_matrix3x3("identity_matrix".to_string(), Matrix::identity_matrix());
        world.add_matrix4x4("identity_matrix".to_string(), Matrix::identity_matrix());
        world
    }

    pub fn get_element(&self, element: &str) -> &ElementType {
        self.elements
            .get(element)
            .unwrap_or_else(|| panic!("{element} does not exist"))
    }

    pub fn get_mut_element(&mut self, element: &str) -> &mut ElementType {
        self.elements
            .get_mut(element)
            .unwrap_or_else(|| panic!("{element} does not exist"))
    }

    pub fn add_boolean(&mut self, boolean_name: String, value: bool) {
        self.elements
            .insert(boolean_name, ElementType::Boolean(value));
    }

    pub fn get_boolean(&self, boolean: &str) -> bool {
        let ElementType::Boolean(value) = self
            .elements
            .get(boolean)
            .unwrap_or_else(|| panic!("{boolean} does not exist"))
        else {
            panic!("{boolean} is not a boolean")
        };
        *value
    }

    pub fn add_integer(&mut self, integer_name: String, value: usize) {
        self.elements
            .insert(integer_name, ElementType::Integer(value));
    }

    pub fn get_integer(&self, integer: &str) -> usize {
        let ElementType::Integer(value) = self
            .elements
            .get(integer)
            .unwrap_or_else(|| panic!("{integer} does not exist"))
        else {
            panic!("{integer} is not an integer")
        };
        *value
    }

    pub fn add_float(&mut self, float_name: String, value: f32) {
        self.elements.insert(float_name, ElementType::Float(value));
    }

    pub fn get_float(&self, float: &str) -> f32 {
        let ElementType::Float(value) = self
            .elements
            .get(float)
            .unwrap_or_else(|| panic!("{float} does not exist"))
        else {
            panic!("{float} is not a float")
        };
        *value
    }

    pub fn add_point(&mut self, point_name: String, point: Point) {
        self.elements.insert(point_name, ElementType::Point(point));
    }

    pub fn get_point(&self, point: &str) -> &Point {
        let ElementType::Point(point) = self
            .elements
            .get(point)
            .unwrap_or_else(|| panic!("{point} does not exist"))
        else {
            panic!("{point} is not a point");
        };
        point
    }

    pub fn add_color(&mut self, color_name: String, color: Color) {
        self.elements.insert(color_name, ElementType::Color(color));
    }

    pub fn get_color(&self, color: &str) -> &Color {
        let ElementType::Color(color) = self
            .elements
            .get(color)
            .unwrap_or_else(|| panic!("{color} does not exist"))
        else {
            panic!("{color} is not a color");
        };
        color
    }

    pub fn add_vector(&mut self, vector_name: String, vector: Vector) {
        self.elements
            .insert(vector_name, ElementType::Vector(vector));
    }

    pub fn get_vector(&self, vector: &str) -> &Vector {
        let ElementType::Vector(vector) = self
            .elements
            .get(vector)
            .unwrap_or_else(|| panic!("{vector} does not exist"))
        else {
            panic!("{vector} is not a vector");
        };
        vector
    }

    pub fn add_canvas(&mut self, canvas_name: String, canvas: Canvas) {
        self.elements
            .insert(canvas_name, ElementType::Canvas(canvas));
    }

    pub fn get_canvas(&self, canvas: &str) -> &Canvas {
        let ElementType::Canvas(canvas) = self
            .elements
            .get(canvas)
            .unwrap_or_else(|| panic!("{canvas} does not exist"))
        else {
            panic!("{canvas} is not a canvas");
        };
        canvas
    }

    pub fn get_mut_canvas(&mut self, canvas: &str) -> &mut Canvas {
        let ElementType::Canvas(canvas) = self
            .elements
            .get_mut(canvas)
            .unwrap_or_else(|| panic!("{canvas} does not exist"))
        else {
            panic!("{canvas} is not a canvas");
        };
        canvas
    }

    pub fn add_ppm(&mut self, ppm_name: String, ppm: String) {
        self.elements.insert(ppm_name, ElementType::Ppm(ppm));
    }

    pub fn get_ppm(&self, ppm: &str) -> &str {
        let ElementType::Ppm(ppm) = self
            .elements
            .get(ppm)
            .unwrap_or_else(|| panic!("{ppm} does not exist"))
        else {
            panic!("{ppm} is not a ppm");
        };
        ppm
    }

    pub fn add_matrix2x2(&mut self, matrix_name: String, matrix: Matrix<2, 2>) {
        self.elements
            .insert(matrix_name, ElementType::Matrix2x2(matrix));
    }

    pub fn add_matrix3x3(&mut self, matrix_name: String, matrix: Matrix<3, 3>) {
        self.elements
            .insert(matrix_name, ElementType::Matrix3x3(matrix));
    }

    pub fn get_matrix3x3(&self, matrix: &str) -> &Matrix<3, 3> {
        let ElementType::Matrix3x3(matrix) = self
            .elements
            .get(matrix)
            .unwrap_or_else(|| panic!("{matrix} does not exist"))
        else {
            panic!("{matrix} is not a 3x3 matrix");
        };
        matrix
    }

    pub fn add_matrix4x4(&mut self, matrix_name: String, matrix: Matrix<4, 4>) {
        self.elements
            .insert(matrix_name, ElementType::Matrix4x4(matrix));
    }

    pub fn get_matrix4x4(&self, matrix: &str) -> &Matrix<4, 4> {
        let ElementType::Matrix4x4(matrix) = self
            .elements
            .get(matrix)
            .unwrap_or_else(|| panic!("{matrix} does not exist"))
        else {
            panic!("{matrix} is not a 4x4 matrix");
        };
        matrix
    }

    pub fn add_ray(&mut self, ray_name: String, ray: Ray) {
        self.elements.insert(ray_name, ElementType::Ray(ray));
    }

    pub fn get_ray(&self, ray: &str) -> &Ray {
        let ElementType::Ray(ray) = self
            .elements
            .get(ray)
            .unwrap_or_else(|| panic!("{ray} does not exist"))
        else {
            panic!("{ray} is not a ray");
        };
        ray
    }

    pub fn add_shape(&mut self, shape_name: String, shape: Shape) {
        self.elements.insert(shape_name, ElementType::Shape(shape));
    }

    pub fn get_shape(&self, shape: &str) -> &Shape {
        (match self
            .elements
            .get(shape)
            .unwrap_or_else(|| panic!("{shape} does not exist"))
        {
            ElementType::Shape(shape) => shape,
            ElementType::SceneWorldObjectReference((parent_name, uuid)) => {
                let scene_world = self.get_world(parent_name);
                scene_world
                    .elements
                    .iter()
                    .find(|shape| shape.id() == uuid)
                    .expect("Sphere not found")
            }
            _ => panic!("{shape} is not a sphere"),
        }) as _
    }

    pub fn get_mut_shape(&mut self, shape: &str) -> &mut Shape {
        let ElementType::Shape(shape) = self
            .elements
            .get_mut(shape)
            .unwrap_or_else(|| panic!("{shape} does not exist"))
        else {
            panic!("{shape} is not a sphere");
        };
        shape
    }

    pub fn add_intersection(
        &mut self,
        intersection_name: String,
        intersection: Option<Intersection>,
    ) {
        self.elements
            .insert(intersection_name, ElementType::Intersection(intersection));
    }

    pub fn get_intersection(&self, intersection: &str) -> &Option<Intersection> {
        let ElementType::Intersection(intersection) = self
            .elements
            .get(intersection)
            .unwrap_or_else(|| panic!("{intersection} does not exist"))
        else {
            panic!("{intersection} is not a intersection");
        };
        intersection
    }

    pub fn add_intersections_collection(
        &mut self,
        intersection_collection_name: String,
        intersections: Option<Intersections>,
    ) {
        self.elements.insert(
            intersection_collection_name,
            ElementType::IntersectionsCollection(intersections),
        );
    }

    pub fn get_intersections_collection(
        &self,
        intersections_collection: &str,
    ) -> &Option<Intersections> {
        let ElementType::IntersectionsCollection(intersections_collection) = self
            .elements
            .get(intersections_collection)
            .unwrap_or_else(|| panic!("{intersections_collection} does not exist"))
        else {
            panic!("{intersections_collection} is not a intersections_collection");
        };
        intersections_collection
    }

    pub fn add_point_light(&mut self, point_light_name: String, point_light: PointLight) {
        self.elements
            .insert(point_light_name, ElementType::PointLight(point_light));
    }

    pub fn get_point_light(&self, point_light: &str) -> &PointLight {
        let ElementType::PointLight(point_light) = self
            .elements
            .get(point_light)
            .unwrap_or_else(|| panic!("{point_light} does not exist"))
        else {
            panic!("{point_light} is not a point light");
        };
        point_light
    }

    pub fn add_material(&mut self, material_name: String, material: Material) {
        self.elements
            .insert(material_name, ElementType::Material(material));
    }

    pub fn get_material(&self, material: &str) -> &Material {
        let ElementType::Material(material) = self
            .elements
            .get(material)
            .unwrap_or_else(|| panic!("{material} does not exist"))
        else {
            panic!("{material} is not a material");
        };
        material
    }

    pub fn get_mut_material(&mut self, material: &str) -> &mut Material {
        let ElementType::Material(material) = self
            .elements
            .entry(material.to_string())
            .or_insert(ElementType::Material(Material::default()))
        else {
            panic!("{material} is not a material");
        };
        material
    }

    pub fn add_world(&mut self, world_name: String, world: the_ray_tracer_challenge::World) {
        self.elements.insert(world_name, ElementType::World(world));
    }

    pub fn get_world(&self, world: &str) -> &the_ray_tracer_challenge::World {
        let ElementType::World(world) = self
            .elements
            .get(world)
            .unwrap_or_else(|| panic!("{world} does not exist"))
        else {
            panic!("{world} is not a world");
        };
        world
    }

    pub fn get_mut_world(&mut self, world: &str) -> &mut the_ray_tracer_challenge::World {
        let ElementType::World(world) = self
            .elements
            .get_mut(world)
            .unwrap_or_else(|| panic!("{world} does not exist"))
        else {
            panic!("{world} is not a world");
        };
        world
    }

    pub fn add_computations(&mut self, computations_name: String, computations: Computations) {
        self.elements
            .insert(computations_name, ElementType::Computations(computations));
    }

    pub fn get_computations(&self, computation: &str) -> &Computations {
        let ElementType::Computations(computation) = self
            .elements
            .get(computation)
            .unwrap_or_else(|| panic!("{computation} does not exist"))
        else {
            panic!("{computation} is not a computation");
        };
        computation
    }

    pub fn add_object_reference(&mut self, object_name: String, parent_name: String, id: Uuid) {
        self.elements.insert(
            object_name,
            ElementType::SceneWorldObjectReference((parent_name, id)),
        );
    }

    pub fn add_camera(&mut self, camera_name: String, camera: Camera) {
        self.elements
            .insert(camera_name, ElementType::Camera(camera));
    }

    pub fn get_camera(&self, camera: &str) -> &Camera {
        let ElementType::Camera(value) = self
            .elements
            .get(camera)
            .unwrap_or_else(|| panic!("{camera} does not exist"))
        else {
            panic!("{camera} is not a camera")
        };
        value
    }

    pub fn get_mut_camera(&mut self, camera: &str) -> &mut Camera {
        let ElementType::Camera(value) = self
            .elements
            .get_mut(camera)
            .unwrap_or_else(|| panic!("{camera} does not exist"))
        else {
            panic!("{camera} is not a camera")
        };
        value
    }

    pub fn add_pattern(&mut self, pattern_name: String, pattern: StripePattern) {
        self.elements
            .insert(pattern_name, ElementType::Pattern(pattern));
    }

    pub fn get_pattern(&self, pattern: &str) -> &StripePattern {
        let ElementType::Pattern(value) = self
            .elements
            .get(pattern)
            .unwrap_or_else(|| panic!("{pattern} does not exist"))
        else {
            panic!("{pattern} is not a pattern")
        };
        value
    }
}
