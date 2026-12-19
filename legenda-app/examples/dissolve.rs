//! Растворение урока 171: лист Тони целиком на одном прямоугольнике и
//! материал `DissolveMaterial` из `src/dissolve.rs`. `Up` и `Down` двигают
//! порог, `Space` включает анимацию. Шейдер лежит в
//! `assets/shaders/dissolve.wesl`; игра о материале не знает.
use bevy::prelude::*;
use bevy::sprite_render::Material2dPlugin;
use dissolve::DissolveMaterial;

#[path = "../src/dissolve.rs"]
mod dissolve;
#[allow(dead_code)]
#[path = "../src/sheet.rs"]
mod sheet;

/// За столько секунд растворение проходит от 0 до 1.
const SECONDS: f32 = 0.8;

#[derive(Component)]
struct Hint;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(ImagePlugin::default_nearest()),
            Material2dPlugin::<DissolveMaterial>::default(),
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
    mut materials: ResMut<Assets<DissolveMaterial>>,
) {
    commands.spawn(Camera2d);
    let size = UVec2::new(sheet::COLUMNS, sheet::ROWS).as_vec2() * sheet::FRAME as f32;
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::from_size(size))),
        MeshMaterial2d(materials.add(DissolveMaterial {
            progress: 0.0,
            edge: 0.08,
            edge_color: LinearRgba::rgb(1.0, 0.6, 0.2),
            frame: Vec4::new(0.0, 0.0, 1.0, 1.0), // весь лист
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

/// Анимация ходит туда и обратно: лист тает, потом собирается тем же путём.
fn steer(
    time: Res<Time>,
    input: Res<ButtonInput<KeyCode>>,
    mut playing: Local<bool>,
    mut back: Local<bool>,
    mut materials: ResMut<Assets<DissolveMaterial>>,
    mut hints: Query<&mut Text, With<Hint>>,
) {
    if input.just_pressed(KeyCode::Space) {
        *playing = !*playing;
    }
    let step = time.delta_secs() / SECONDS;
    for (_, material) in materials.iter_mut() {
        let mut progress = material.progress;
        if *playing {
            progress += if *back { -step } else { step };
            if progress >= 1.0 || progress <= 0.0 {
                *back = progress >= 1.0;
            }
        }
        if input.pressed(KeyCode::ArrowUp) {
            progress += step;
        }
        if input.pressed(KeyCode::ArrowDown) {
            progress -= step;
        }
        material.progress = progress.clamp(0.0, 1.0);
        for mut hint in &mut hints {
            hint.0 = format!(
                "PROGRESS {:.2}   UP DOWN   SPACE {}",
                material.progress,
                if *playing { "STOP" } else { "PLAY" }
            );
        }
    }
}
