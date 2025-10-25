// Módulo para vértices y fragmentos
use nalgebra_glm::Vec3;

#[derive(Debug, Clone)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
}

#[derive(Debug, Clone)]
pub struct Fragment {
    pub position: Vec3,
    pub normal: Vec3,
    pub depth: f32,
    pub world_position: Vec3,  // Para efectos basados en posición mundial
}
