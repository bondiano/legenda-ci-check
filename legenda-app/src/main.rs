//! Окно «Легенды»: игру ведёт `LegendaPlugin` из крейта `legenda`, здесь
//! только картинка и звук. Карта рисуется из `WorldMap`, лист Тони и жителей
//! нарисован кодом, спрайты вешаются наблюдателями, поэтому окно собирается с
//! кодом любого этапа от 14; то, что приносят следующие этапы, включают флаги.
use bevy::asset::RenderAssetUsages;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use legenda::{AtlasIndex, Cell, Hero, LegendaPlugin, Play, TILE, WorldMap};
use sheet::Look;

#[cfg(feature = "stage-22")]
mod dissolve;
#[cfg(feature = "stage-19")]
mod hud;
#[cfg(feature = "stage-19")]
mod names;
#[cfg(feature = "stage-21")]
mod play;
mod sheet;
#[cfg(feature = "stage-28")]
mod tone;

/// Что видно при зуме 1, в единицах мира: двадцать клеток в ширину.
#[cfg(not(feature = "stage-18"))]
const VIEW: Vec2 = Vec2::new(320.0, 180.0);
#[cfg(feature = "stage-18")]
use legenda::VIEW;

/// Сторона спрайта персонажа в мире: кадр 64 на 64 вдвое меньше.
const FIGURE: f32 = 32.0;

/// Листы по шаблонам `characters.ron`; незнакомый шаблон получает последний.
const LOOKS: [(&str, Look); 9] = [
    ("тоня", sheet::TONYA),
    ("часовщик", look([235, 205, 170], [70, 90, 160])),
    ("кузнец", look([200, 150, 110], [60, 50, 45])),
    ("сторож", look([225, 190, 150], [90, 110, 60])),
    ("мельник", look([240, 210, 175], [225, 220, 200])),
    ("торговка", look([240, 200, 165], [210, 130, 40])),
    ("староста", look([230, 195, 160], [120, 60, 110])),
    ("волк", look([130, 130, 135], [95, 95, 100])),
    ("", look([210, 210, 210], [150, 150, 150])),
];

const fn look(skin: [u8; 3], shirt: [u8; 3]) -> Look {
    Look {
        skin: [skin[0], skin[1], skin[2], 255],
        shirt: [shirt[0], shirt[1], shirt[2], 255],
    }
}

fn main() {
    let seed = std::env::var("LEGENDA_SEED")
        .ok()
        .and_then(|seed| seed.parse().ok())
        .unwrap_or(7);
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: format!("Легенда, сид {seed}"),
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest()),
    )
    .insert_resource(ClearColor(Color::srgb(0.02, 0.02, 0.03)))
    .add_plugins(LegendaPlugin { seed })
    .add_systems(PreStartup, load_sheets)
    .add_systems(PostStartup, draw_map)
    .add_systems(PostUpdate, show_frames)
    .add_observer(
        |add: On<Add<Hero>>, sheets: Res<Sheets>, mut commands: Commands| {
            commands.entity(add.entity).insert(sheets.sprite("тоня"));
        },
    );
    #[cfg(not(feature = "stage-18"))]
    app.add_systems(Startup, |mut commands: Commands| {
        commands.spawn((Camera2d, projection(1.0)));
    })
    .add_systems(Update, follow_hero.after(Play::Feedback));
    #[cfg(feature = "stage-15")]
    app.add_systems(
        PostUpdate,
        draw_walls.run_if(resource_exists_and_changed::<legenda::Collision>),
    );
    #[cfg(feature = "stage-16")]
    app.add_systems(PostStartup, draw_rooms)
        .add_observer(mark_spawn);
    #[cfg(feature = "stage-17")]
    app.add_observer(
        |add: On<Add<legenda::Npc>>,
         characters: Query<&legenda::Character>,
         sheets: Res<Sheets>,
         mut commands: Commands| { dress(add.entity, &characters, &sheets, &mut commands) },
    )
    .add_observer(
        |add: On<Add<legenda::Enemy>>,
         characters: Query<&legenda::Character>,
         sheets: Res<Sheets>,
         mut commands: Commands| { dress(add.entity, &characters, &sheets, &mut commands) },
    );
    #[cfg(feature = "stage-18")]
    app.add_observer(
        |add: On<Add<legenda::GameCamera>>, mut commands: Commands| {
            commands
                .entity(add.entity)
                .insert((Camera2d, projection(1.0)));
        },
    )
    .add_systems(Update, zoom_view.after(Play::Feedback));
    #[cfg(feature = "stage-19")]
    app.add_plugins(hud::plugin).add_observer(dress_pickup);
    #[cfg(feature = "stage-21")]
    app.add_plugins(play::plugin);
    #[cfg(feature = "stage-25")]
    app.add_systems(
        PostUpdate,
        show_overworld.run_if(resource_changed::<legenda::CurrentMap>),
    );
    #[cfg(feature = "stage-28")]
    app.add_plugins(tone::plugin);
    app.run();
}

/// Разметка атласа и листы персонажей, нарисованные кодом.
#[derive(Resource)]
struct Sheets {
    layout: Handle<TextureAtlasLayout>,
    images: Vec<(&'static str, Handle<Image>)>,
}

impl Sheets {
    /// Лист шаблона; незнакомый шаблон получает последний лист.
    fn image(&self, template: &str) -> Handle<Image> {
        let (_, image) = self
            .images
            .iter()
            .find(|(id, _)| *id == template)
            .or(self.images.last())
            .expect("листы нарисованы");
        image.clone()
    }

    /// Спрайт листа шаблона с кадром 0; кадр дальше ставит `show_frames`.
    fn sprite(&self, template: &str) -> Sprite {
        let atlas = TextureAtlas {
            layout: self.layout.clone(),
            index: 0,
        };
        let mut sprite = Sprite::from_atlas_image(self.image(template), atlas);
        sprite.custom_size = Some(Vec2::splat(FIGURE));
        sprite
    }
}

fn load_sheets(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.insert_resource(Sheets {
        layout: layouts.add(sheet::layout()),
        images: LOOKS
            .iter()
            .map(|&(id, look)| (id, images.add(sheet::image(look))))
            .collect(),
    });
}

/// Номер кадра из игры становится индексом атласа: игра и тесты знают только число.
fn show_frames(mut bodies: Query<(&AtlasIndex, &mut Sprite)>) {
    for (index, mut sprite) in &mut bodies {
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = index.0;
        }
    }
}

/// Слой наземного мира: прячется, когда героиня в интерьере.
#[derive(Component)]
struct Overworld;

/// Карта сида: клетка это квадрат `TILE` цвета своего символа `glyph`.
fn draw_map(mut commands: Commands, world: Res<WorldMap>, mut images: ResMut<Assets<Image>>) {
    let biomes = &world.terrain.biomes;
    let image = paint(biomes.width, biomes.height, |cell| {
        ground(world.glyph(cell))
    });
    commands.spawn((
        Overworld,
        layer(images.add(image), biomes.width, biomes.height, 0.0),
    ));
}

/// Картинка слоя: пиксель на клетку, ряд 0 сверху, как у `Grid`.
fn paint(width: usize, height: usize, color: impl Fn(Cell) -> [u8; 4]) -> Image {
    let mut data = Vec::with_capacity(width * height * 4);
    for y in 0..height as i32 {
        for x in 0..width as i32 {
            data.extend_from_slice(&color(Cell::new(x, y)));
        }
    }
    Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Спрайт слоя: клетка (0, 0) в левом верхнем углу, y вниз, как у `cell_center`.
fn layer(image: Handle<Image>, width: usize, height: usize, z: f32) -> (Sprite, Transform) {
    let size = Vec2::new(width as f32, height as f32) * TILE;
    let sprite = Sprite {
        image,
        custom_size: Some(size),
        ..default()
    };
    (sprite, Transform::from_xyz(size.x / 2.0, -size.y / 2.0, z))
}

/// Цвет клетки по символу карты.
fn ground(glyph: char) -> [u8; 4] {
    match glyph {
        '~' => [40, 90, 170, 255],                     // вода
        '.' => [220, 200, 140, 255],                   // песок
        ',' => [100, 170, 70, 255],                    // луг и трава деревни
        'f' => [50, 125, 55, 255],                     // лес
        '%' => [95, 110, 60, 255],                     // болото
        '^' => [130, 125, 120, 255],                   // скалы
        '*' => [235, 240, 245, 255],                   // снег
        '=' | '-' | '|' | '+' => [180, 150, 100, 255], // дороги
        '#' => [125, 75, 45, 255],                     // стены домов
        '_' => [195, 175, 135, 255],                   // двор
        'Д' => [70, 40, 20, 255],                      // двери домов
        'T' => [30, 80, 35, 255],                      // дерево
        'o' => [100, 100, 108, 255],                   // камень
        _ => [255, 0, 255, 255],
    }
}

fn projection(zoom: f32) -> Projection {
    Projection::from(OrthographicProjection {
        scaling_mode: ScalingMode::AutoMin {
            min_width: VIEW.x,
            min_height: VIEW.y,
        },
        scale: 1.0 / zoom,
        ..OrthographicProjection::default_2d()
    })
}

/// До этапа 18 камера окна жёстко стоит над героиней.
#[cfg(not(feature = "stage-18"))]
fn follow_hero(
    heroes: Query<&Transform, (With<Hero>, Without<Camera2d>)>,
    mut cameras: Query<&mut Transform, With<Camera2d>>,
) {
    let Some(hero) = heroes.iter().next() else {
        return;
    };
    for mut camera in &mut cameras {
        camera.translation.x = hero.translation.x;
        camera.translation.y = hero.translation.y;
    }
}

/// Стены `Collision` поверх карты; в интерьере ещё и пол, карта мира скрыта.
#[cfg(feature = "stage-15")]
#[derive(Component)]
struct Walls;

#[cfg(feature = "stage-15")]
fn draw_walls(
    mut commands: Commands,
    collision: Res<legenda::Collision>,
    mut images: ResMut<Assets<Image>>,
    old: Query<Entity, With<Walls>>,
    #[cfg(feature = "stage-25")] current: Res<legenda::CurrentMap>,
) {
    #[cfg(feature = "stage-25")]
    let floor = match current.0 == legenda::OVERWORLD {
        true => [0, 0, 0, 0],
        false => [150, 120, 85, 255],
    };
    #[cfg(not(feature = "stage-25"))]
    let floor = [0, 0, 0, 0];
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let solid = &collision.solid;
    let image = paint(solid.width, solid.height, |cell| match solid[cell] {
        true => [15, 15, 20, 150],
        false => floor,
    });
    commands.spawn((
        Walls,
        layer(images.add(image), solid.width, solid.height, 0.2),
    ));
}

/// Ручные куски мира: стены и пол из слоя `Collision` уровней LDtk.
#[cfg(feature = "stage-16")]
fn draw_rooms(
    mut commands: Commands,
    world: Res<WorldMap>,
    rooms: Res<legenda::Rooms>,
    mut images: ResMut<Assets<Image>>,
) {
    let biomes = &world.terrain.biomes;
    let mut ground = legenda::Grid::new(biomes.width, biomes.height, [0, 0, 0, 0]);
    for room in rooms.0.iter().filter(|room| room.depth == 0) {
        for local in room.ground.positions() {
            let color = match room.ground[local] {
                legenda::Ground::Keep => continue,
                legenda::Ground::Wall => [90, 85, 80, 255],
                legenda::Ground::Floor => [170, 140, 100, 255],
            };
            ground.set(room.world(local), color);
        }
    }
    let image = paint(ground.width, ground.height, |cell| ground[cell]);
    commands.spawn((
        Overworld,
        layer(images.add(image), ground.width, ground.height, 0.1),
    ));
}

/// Метка сущности LDtk по виду. Метку перекрывает спрайт жителя или
/// предмета, когда его типы появятся, в каком бы порядке ни пришли команды.
#[cfg(feature = "stage-16")]
fn mark_spawn(
    add: On<Add<legenda::SpawnPoint>>,
    points: Query<&legenda::SpawnPoint>,
    mut commands: Commands,
) {
    let Ok(point) = points.get(add.entity) else {
        return;
    };
    let (color, side) = match point.0.kind.as_str() {
        "Npc" => (Color::srgb(1.0, 0.9, 0.2), 6.0),
        "Enemy" => (Color::srgb(0.9, 0.2, 0.2), 6.0),
        "Item" => (Color::srgb(0.2, 0.9, 0.9), 6.0),
        "Trigger" => (Color::srgb(0.9, 0.3, 0.9), 6.0),
        "Door" => (Color::srgb(0.35, 0.2, 0.1), 14.0),
        _ => (Color::WHITE, 6.0),
    };
    commands
        .entity(add.entity)
        .insert_if_new(Sprite::from_color(color, Vec2::splat(side)));
}

/// Житель и волк в листе цвета своего шаблона.
#[cfg(feature = "stage-17")]
fn dress(
    entity: Entity,
    characters: &Query<&legenda::Character>,
    sheets: &Sheets,
    commands: &mut Commands,
) {
    if let Ok(character) = characters.get(entity) {
        commands.entity(entity).insert(sheets.sprite(&character.0));
    }
}

/// Масштаб камеры из зума игры: зум 2 показывает вдвое меньше.
#[cfg(feature = "stage-18")]
fn zoom_view(
    mut cameras: Query<(&legenda::GameCamera, &mut Projection), Changed<legenda::GameCamera>>,
) {
    for (camera, mut projection) in &mut cameras {
        if let Projection::Orthographic(ortho) = &mut *projection {
            ortho.scale = 1.0 / camera.zoom;
        }
    }
}

/// Предмет на земле: значок цвета предмета.
#[cfg(feature = "stage-19")]
fn dress_pickup(
    add: On<Add<legenda::Pickup>>,
    pickups: Query<&legenda::Pickup>,
    mut commands: Commands,
) {
    if let Ok(pickup) = pickups.get(add.entity) {
        let (_, color) = names::item(&pickup.item);
        commands
            .entity(add.entity)
            .insert(Sprite::from_color(color, Vec2::splat(8.0)));
    }
}

#[cfg(feature = "stage-25")]
fn show_overworld(
    current: Res<legenda::CurrentMap>,
    mut layers: Query<&mut Visibility, With<Overworld>>,
) {
    let visibility = match current.0 == legenda::OVERWORLD {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    };
    for mut layer in &mut layers {
        *layer = visibility;
    }
}
