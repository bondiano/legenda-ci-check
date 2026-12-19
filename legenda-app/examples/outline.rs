//! Контур урока 171: лист Тони целиком и свой `Material2d`, который красит
//! прозрачный пиксель рядом с фигурой в цвет рамки. `Up` и `Down` меняют
//! толщину рамки в пикселях листа. Шейдер лежит в `assets/shaders/outline.wesl`.
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

#[allow(dead_code)]
#[path = "../src/sheet.rs"]
mod sheet;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct OutlineMaterial {
    #[uniform(0)]
    color: LinearRgba,
    #[uniform(0)]
    thickness: f32,
    #[texture(1)]
    #[sampler(2)]
    sheet: Handle<Image>,
}

impl Material2d for OutlineMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/outline.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

#[derive(Component)]
struct Hint;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(ImagePlugin::default_nearest()),
            Material2dPlugin::<OutlineMaterial>::default(),
        ))
        .insert_resource(ClearColor(Color::srgb(0.39, 0.67, 0.27)))
        .add_systems(Startup, setup)
        .add_systems(Update, steer)
        .run();
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<OutlineMaterial>>,
) {
    commands.spawn(Camera2d);
    let size = UVec2::new(sheet::COLUMNS, sheet::ROWS).as_vec2() * sheet::FRAME as f32;
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::from_size(size))),
        MeshMaterial2d(materials.add(OutlineMaterial {
            color: LinearRgba::rgb(1.0, 0.95, 0.3),
            thickness: 1.0,
            sheet: images.add(sheet::image(sheet::TONYA)),
        })),
        Transform::from_scale(Vec3::splat(2.0)),
    ));
    commands.spawn((
        Hint,
        Text::default(),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(12.0),
            top: Val::Px(12.0),
            ..default()
        },
    ));
}

fn steer(
    input: Res<ButtonInput<KeyCode>>,
    mut materials: ResMut<Assets<OutlineMaterial>>,
    mut hints: Query<&mut Text, With<Hint>>,
) {
    for (_, material) in materials.iter_mut() {
        if input.just_pressed(KeyCode::ArrowUp) {
            material.thickness = (material.thickness + 1.0).min(6.0);
        }
        if input.just_pressed(KeyCode::ArrowDown) {
            material.thickness = (material.thickness - 1.0).max(0.0);
        }
        for mut hint in &mut hints {
            hint.0 = format!("THICKNESS {}   UP DOWN", material.thickness);
        }
    }
}
