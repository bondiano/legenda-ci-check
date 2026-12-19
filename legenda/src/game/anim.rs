//! Кадры ходьбы из данных. Лист персонажа это картинка с рядами кадров, а
//! описание листа говорит, какой ряд смотрит в какую сторону и какие столбцы
//! идут шагом. Игра считает только номер кадра в атласе, картинку рисует окно.
use bevy::math::Vec2;
use bevy::prelude::{App, Component, IntoScheduleConfigs, Plugin, Query, Res, Time, Update};
use serde::{Deserialize, Serialize};

use crate::{Dir, Play, Velocity};

/// Описание листа кадров: сколько столбцов, размер кадра в пикселях, порядок
/// рядов по направлениям, столбец позы покоя, столбцы шага по порядку и
/// скорость шага в кадрах в секунду.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SheetLayout {
    pub columns: u32,
    pub frame: (u32, u32),
    pub rows: Vec<Dir>,
    pub idle: u32,
    pub walk: Vec<u32>,
    pub fps: f32,
}

/// Лист ходьбы в раскладке LPC: девять столбцов по 64 пикселя, ряды вверх,
/// влево, вниз, вправо; столбец 0 это поза покоя, 1-8 шаг.
pub const LPC_WALK: &str = "(
    columns: 9,
    frame: (64, 64),
    rows: [Up, Left, Down, Right],
    idle: 0,
    walk: [1, 2, 3, 4, 5, 6, 7, 8],
    fps: 8.0,
)";

/// Чем плох лист. Проверки идут в порядке вариантов.
#[derive(Clone, Debug, PartialEq)]
pub enum SheetError {
    Parse(String),
    NoColumns,
    RepeatedRow(Dir),
    MissingRow(Dir),
    EmptyWalk,
    OutOfSheet(u32),
    BadFps,
}

/// Лист кадров персонажа.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Sheet(pub SheetLayout);

/// Состояние анимации экземпляра: куда смотрит, какой кадр шага, сколько
/// секунд набежало в текущем кадре и идёт ли он.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Animation {
    pub facing: Dir,
    pub phase: usize,
    pub elapsed: f32,
    pub moving: bool,
}

impl Default for Animation {
    /// Стоит лицом к игроку.
    fn default() -> Self {
        Self {
            facing: Dir::Down,
            phase: 0,
            elapsed: 0.0,
            moving: false,
        }
    }
}

/// Номер кадра в атласе: его окно ставит в `TextureAtlas::index`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AtlasIndex(pub usize);

/// Анимация всех, у кого есть лист: система `animate` в наборе `Play::Feedback`.
pub struct AnimPlugin;

impl Plugin for AnimPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, animate.in_set(Play::Feedback));
    }
}

impl SheetLayout {
    pub fn parse(text: &str) -> Result<SheetLayout, SheetError> {
        todo!("ron::from_str и проверки по порядку вариантов SheetError")
    }

    pub fn index(&self, facing: Dir, column: u32) -> usize {
        todo!("ряд направления * columns + column")
    }
}

pub fn facing_from(motion: Vec2, previous: Dir) -> Dir {
    todo!("большая ось; на диагонали прежнее направление или горизонталь")
}

impl Animation {
    pub fn advance(&mut self, sheet: &SheetLayout, motion: Vec2, dt: f32) {
        todo!("направление, остановка или фаза по периоду 1 / fps")
    }

    pub fn atlas_index(&self, sheet: &SheetLayout) -> usize {
        todo!("кадр шага или поза покоя в ряду направления")
    }
}

pub fn animate(
    time: Res<Time>,
    mut bodies: Query<(&Sheet, &Velocity, &mut Animation, &mut AtlasIndex)>,
) {
    todo!("advance по скорости и номер атласа")
}
