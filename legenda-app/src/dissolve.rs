//! Материал растворения урока 171: порог `progress`, ширина и цвет края, кадр
//! листа в долях листа. Шейдер `assets/shaders/dissolve.wesl` считает шум
//! хешем без текстуры. Им тает призрак волка в окне и лист в примере `dissolve`.
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d};

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DissolveMaterial {
    #[uniform(0)]
    pub progress: f32,
    #[uniform(0)]
    pub edge: f32,
    #[uniform(0)]
    pub edge_color: LinearRgba,
    #[uniform(0)]
    pub frame: Vec4, // угол кадра в листе и его размер, в долях листа
    #[texture(1)]
    #[sampler(2)]
    pub sheet: Handle<Image>,
}

impl Material2d for DissolveMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/dissolve.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}
