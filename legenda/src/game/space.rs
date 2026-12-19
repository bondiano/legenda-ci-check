//! Общий язык игры, как `grid.rs` у мира: размер клетки на экране, перевод
//! клеток в точки мира Bevy и обратно, герой, скорость и наборы систем кадра.
//! У карты `y` растёт вниз, у мира Bevy вверх: клетка (0, 0) лежит в левом
//! верхнем углу карты, и её центр это (8, -8).
use bevy::math::Vec2;
use bevy::prelude::{Component, SystemSet};

use crate::Cell;

/// Сторона клетки в единицах мира: тайл 16 на 16.
pub const TILE: f32 = 16.0;

/// Центр клетки в мире: x вправо, y вверх.
pub fn cell_center(cell: Cell) -> Vec2 {
    Vec2::new((cell.x as f32 + 0.5) * TILE, -(cell.y as f32 + 0.5) * TILE)
}

/// Клетка, в которой лежит точка мира.
pub fn cell_at(point: Vec2) -> Cell {
    Cell::new(
        (point.x / TILE).floor() as i32,
        (-point.y / TILE).floor() as i32,
    )
}

/// Герой, которым управляет игрок. Плагины этапов вешают на него свои
/// компоненты наблюдателем на появление `Hero`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hero;

/// Скорость в единицах мира в секунду.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Velocity(pub Vec2);

/// Наборы систем кадра `Update` по порядку: перехват ввода (этап 27),
/// управление, движение, столкновения и подборы, отклик (анимация, камера,
/// интерфейс, звук). `LegendaPlugin` выстраивает их цепочкой.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Play {
    Input,
    Control,
    Motion,
    Contact,
    Feedback,
}
