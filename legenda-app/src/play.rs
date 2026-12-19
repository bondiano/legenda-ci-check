//! Отклик игры в окне: зоны ориентиров, замах, мигание неуязвимых, полоска
//! здоровья над Тоней, призрак павшего волка, путь и зрение волков по `F3` и
//! файл сохранения. Всё только читает компоненты и сообщения игры и ничего в
//! ней не меняет.
use bevy::prelude::*;
#[cfg(feature = "stage-22")]
use bevy::sprite_render::Material2dPlugin;
use legenda::{TILE, TRIGGER_REACH, Trigger};

#[cfg(feature = "stage-22")]
use crate::{FIGURE, Sheets, dissolve::DissolveMaterial};
#[cfg(feature = "stage-22")]
use legenda::{AtlasIndex, Character, Enemy, Health};

pub fn plugin(app: &mut App) {
    app.add_systems(Update, outline_zones);
    #[cfg(feature = "stage-22")]
    app.add_plugins(Material2dPlugin::<DissolveMaterial>::default())
        .add_observer(dress_swing)
        .add_observer(ghost_of_wolf)
        .add_systems(Startup, spawn_hp_bar)
        .add_systems(
            Update,
            (blink, show_hp, fade_ghosts).after(legenda::Play::Feedback),
        );
    #[cfg(feature = "stage-24")]
    app.add_systems(Update, show_brains);
    #[cfg(feature = "stage-26")]
    app.add_systems(Startup, read_save)
        .add_systems(Update, write_save);
}

/// Зона ориентира: клетка триггера и соседние, как считает `touches`.
fn outline_zones(mut gizmos: Gizmos, zones: Query<&Transform, With<Trigger>>) {
    let side = (2 * TRIGGER_REACH + 1) as f32 * TILE;
    for at in &zones {
        let center = Isometry2d::from_translation(at.translation.truncate());
        gizmos.rect_2d(center, Vec2::splat(side), Color::srgb(1.0, 0.85, 0.3));
    }
}

/// Хитбокс замаха виден, пока живёт: светлый у Тони, красный у волка.
#[cfg(feature = "stage-22")]
fn dress_swing(
    add: On<Add<legenda::Hitbox>>,
    hitboxes: Query<&legenda::Hitbox>,
    mut commands: Commands,
) {
    if let Ok(hitbox) = hitboxes.get(add.entity) {
        let color = match hitbox.side {
            legenda::Side::Friend => Color::srgba(1.0, 1.0, 0.7, 0.6),
            legenda::Side::Foe => Color::srgba(1.0, 0.3, 0.2, 0.6),
        };
        commands
            .entity(add.entity)
            .insert(Sprite::from_color(color, hitbox.half * 2.0));
    }
}

/// Неуязвимый мигает шесть раз в секунду.
#[cfg(feature = "stage-22")]
fn blink(
    time: Res<Time>,
    mut bodies: Query<(&mut Visibility, Has<legenda::Invulnerable>), With<Health>>,
) {
    let off = (time.elapsed_secs() * 6.0).fract() < 0.5;
    for (mut visibility, shielded) in &mut bodies {
        visibility.set_if_neq(match shielded && off {
            true => Visibility::Hidden,
            false => Visibility::Inherited,
        });
    }
}

#[cfg(feature = "stage-22")]
#[derive(Component)]
struct HpBar {
    fill: bool,
}

#[cfg(feature = "stage-22")]
const BAR: Vec2 = Vec2::new(16.0, 2.0);

#[cfg(feature = "stage-22")]
fn spawn_hp_bar(mut commands: Commands) {
    for (fill, color) in [
        (false, Color::srgb(0.2, 0.05, 0.05)),
        (true, Color::srgb(0.9, 0.2, 0.2)),
    ] {
        commands.spawn((
            HpBar { fill },
            Sprite::from_color(color, BAR),
            Transform::default(),
        ));
    }
}

/// Полоска над Тоней: заливка по доле здоровья от левого края.
#[cfg(feature = "stage-22")]
fn show_hp(
    heroes: Query<(&Transform, &Health), With<legenda::Hero>>,
    mut bars: Query<(&HpBar, &mut Transform, &mut Sprite), Without<legenda::Hero>>,
) {
    let Some((hero, health)) = heroes.iter().next() else {
        return;
    };
    let share = (health.current as f32 / health.max.max(1) as f32).clamp(0.0, 1.0);
    for (bar, mut at, mut sprite) in &mut bars {
        let (width, z) = match bar.fill {
            true => (BAR.x * share, 5.1),
            false => (BAR.x, 5.0),
        };
        at.translation =
            hero.translation.truncate().extend(z) + Vec3::new((width - BAR.x) / 2.0, 12.0, 0.0);
        sprite.custom_size = Some(Vec2::new(width, BAR.y));
    }
}

/// Призрак тает столько секунд.
#[cfg(feature = "stage-22")]
const GHOST_SECONDS: f32 = 0.8;

/// Метка призрака: сущность окна, которой нет в игре.
#[cfg(feature = "stage-22")]
#[derive(Component)]
struct Ghost;

/// Волк исчез с нулём здоровья: на его месте тает его последний кадр. Волка,
/// которого убрал переход на другую карту или загрузка, окно не провожает.
#[cfg(feature = "stage-22")]
fn ghost_of_wolf(
    remove: On<Remove<Enemy>>,
    bodies: Query<(&Transform, &Health, &AtlasIndex, &Character)>,
    sheets: Res<Sheets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<DissolveMaterial>>,
    mut commands: Commands,
) {
    let Ok((transform, health, index, character)) = bodies.get(remove.entity) else {
        return;
    };
    if health.current > 0 {
        return; // волка убрал переход на другую карту, а не удар
    }
    commands.spawn((
        Ghost,
        Mesh2d(meshes.add(Rectangle::new(FIGURE, FIGURE))),
        MeshMaterial2d(materials.add(DissolveMaterial {
            progress: 0.0,
            edge: 0.08,
            edge_color: LinearRgba::rgb(1.0, 0.6, 0.2),
            frame: frame_rect(index.0),
            sheet: sheets.image(&character.0),
        })),
        *transform,
    ));
}

/// Угол кадра `index` в листе 9 на 4 и его размер, в долях листа.
#[cfg(feature = "stage-22")]
fn frame_rect(index: usize) -> Vec4 {
    let (columns, rows) = (crate::sheet::COLUMNS as usize, crate::sheet::ROWS as usize);
    let (column, row) = (index % columns, index / columns);
    Vec4::new(
        column as f32 / columns as f32,
        row as f32 / rows as f32,
        1.0 / columns as f32,
        1.0 / rows as f32,
    )
}

#[cfg(feature = "stage-22")]
fn fade_ghosts(
    time: Res<Time>,
    mut commands: Commands,
    ghosts: Query<(Entity, &MeshMaterial2d<DissolveMaterial>), With<Ghost>>,
    mut materials: ResMut<Assets<DissolveMaterial>>,
) {
    for (ghost, material) in &ghosts {
        let Some(mut material) = materials.get_mut(&material.0) else {
            continue;
        };
        material.progress += time.delta_secs() / GHOST_SECONDS;
        if material.progress >= 1.0 {
            commands.entity(ghost).despawn();
        }
    }
}

/// `F3`: радиус зрения каждого волка и путь A*, который он сейчас держит.
#[cfg(feature = "stage-24")]
fn show_brains(
    input: Res<ButtonInput<KeyCode>>,
    mut on: Local<bool>,
    mut gizmos: Gizmos,
    wolves: Query<(&Transform, &legenda::Brain)>,
) {
    if input.just_pressed(KeyCode::F3) {
        *on = !*on;
    }
    if !*on {
        return;
    }
    for (at, brain) in &wolves {
        let center = at.translation.truncate();
        gizmos.circle_2d(
            Isometry2d::from_translation(center),
            brain.sight,
            Color::srgba(1.0, 0.4, 0.4, 0.7),
        );
        let path = brain.path.iter().map(|&cell| legenda::cell_center(cell));
        gizmos.linestrip_2d(
            std::iter::once(center).chain(path),
            Color::srgb(1.0, 0.9, 0.2),
        );
    }
}

/// Сохранение лежит рядом с местом запуска, текст можно открыть блокнотом.
#[cfg(feature = "stage-26")]
const SAVE_FILE: &str = "legenda-save.ron";

/// При старте файл читается в слот, и `F9` загрузит его, если он годится.
#[cfg(feature = "stage-26")]
fn read_save(mut slot: ResMut<legenda::SaveSlot>) {
    if let Ok(text) = std::fs::read_to_string(SAVE_FILE) {
        info!("{SAVE_FILE} прочитан в слот, F9 загрузит его");
        slot.0 = Some(text);
    }
}

#[cfg(feature = "stage-26")]
fn write_save(
    slot: Res<legenda::SaveSlot>,
    mut saved: MessageReader<legenda::Saved>,
    mut loaded: MessageReader<legenda::Loaded>,
    mut failed: MessageReader<legenda::LoadFailed>,
) {
    if saved.read().count() > 0
        && let Some(text) = &slot.0
    {
        match std::fs::write(SAVE_FILE, text) {
            Ok(()) => info!("сохранено в {SAVE_FILE}"),
            Err(error) => warn!("{SAVE_FILE} не записан: {error}"),
        }
    }
    for _ in loaded.read() {
        info!("сохранение загружено");
    }
    for legenda::LoadFailed(error) in failed.read() {
        warn!("сохранение не загружено: {error:?}");
    }
}
