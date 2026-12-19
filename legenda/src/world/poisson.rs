//! Диск Пуассона (алгоритм Бридсона): точки не ближе радиуса друг к другу,
//! и новые точки растут от старых, пока есть место. Деревья без кучек и проплешин.
use std::f32::consts::SQRT_2;

use bevy::math::Vec2;
use rand::RngExt;
use rand_chacha::ChaCha8Rng;

use crate::{Biome, Cell, Grid};

/// Сколько кандидатов вокруг активной точки пробовать, прежде чем её закрыть.
pub const POISSON_ATTEMPTS: u32 = 30;
/// Деревья не ближе двух клеток друг к другу.
pub const TREE_RADIUS: f32 = 2.0;
/// Камни реже: не ближе пяти клеток.
pub const STONE_RADIUS: f32 = 5.0;

/// Случайное смещение в кольце от `radius` до `2 * radius`: два броска
/// `random_range(-2r..2r)`, x и потом y, пока длина не попадёт в кольцо.
/// Без синуса и косинуса, поэтому одинаково на любой машине.
pub fn annulus(radius: f32, rng: &mut ChaCha8Rng) -> Vec2 {
    let reach = 2.0 * radius;
    loop {
        let offset = Vec2::new(
            rng.random_range(-reach..reach),
            rng.random_range(-reach..reach),
        );
        let length2 = offset.length_squared();
        if length2 >= radius * radius && length2 < reach * reach {
            return offset;
        }
    }
}

impl Biome {
    /// Где растут деревья: лес и болото.
    pub const fn grows_trees(self) -> bool {
        matches!(self, Biome::Forest | Biome::Swamp)
    }

    /// Где лежат камни: луг, песок и скалы.
    pub const fn holds_stones(self) -> bool {
        matches!(self, Biome::Meadow | Biome::Sand | Biome::Rock)
    }
}

/// Деревья и камни карты: клетки в порядке, в котором их поставил диск Пуассона.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Props {
    pub trees: Vec<Cell>,
    pub stones: Vec<Cell>,
}

/// Точки в `[0, width) x [0, height)`, попарно не ближе `radius`. Первая точка
/// `(random_range(0..width), random_range(0..height))`. Пока есть активные
/// точки: `slot = random_range(0..active.len())`, до `POISSON_ATTEMPTS`
/// кандидатов `центр + annulus(radius, rng)`; первый кандидат внутри области
/// и не ближе `radius` ко всем точкам добавляется в конец списка и в конец
/// активных, а если ни один не подошёл, `active.swap_remove(slot)`. Пустая
/// область даёт пустой список.
pub fn poisson_disk(width: f32, height: f32, radius: f32, rng: &mut ChaCha8Rng) -> Vec<Vec2> {
    if width <= 0.0 || height <= 0.0 {
        return Vec::new();
    }
    // В клетке фоновой сетки со стороной radius / √2 помещается не больше одной точки.
    let side = radius / SQRT_2;
    let columns = (width / side).ceil() as usize;
    let rows = (height / side).ceil() as usize;
    // Точка у самого края может округлиться в несуществующий столбец: прижимаем.
    let slot_of = |p: Vec2| {
        (
            ((p.x / side) as usize).min(columns - 1),
            ((p.y / side) as usize).min(rows - 1),
        )
    };
    let mut background: Vec<Option<usize>> = vec![None; columns * rows];
    let mut points: Vec<Vec2> = Vec::new();
    let mut active: Vec<usize> = Vec::new();

    let far_enough = |points: &[Vec2], background: &[Option<usize>], p: Vec2| {
        let (column, row) = slot_of(p);
        let rows_near = row.saturating_sub(2)..(row + 3).min(rows);
        rows_near.into_iter().all(|r| {
            (column.saturating_sub(2)..(column + 3).min(columns)).all(|c| {
                background[r * columns + c]
                    .is_none_or(|index| points[index].distance_squared(p) >= radius * radius)
            })
        })
    };

    let first = Vec2::new(rng.random_range(0.0..width), rng.random_range(0.0..height));
    let (column, row) = slot_of(first);
    background[row * columns + column] = Some(0);
    points.push(first);
    active.push(0);

    while !active.is_empty() {
        let slot = rng.random_range(0..active.len());
        let center = points[active[slot]];
        let mut placed = false;
        for _ in 0..POISSON_ATTEMPTS {
            let candidate = center + annulus(radius, rng);
            let inside = candidate.x >= 0.0
                && candidate.x < width
                && candidate.y >= 0.0
                && candidate.y < height;
            if inside && far_enough(&points, &background, candidate) {
                let (column, row) = slot_of(candidate);
                background[row * columns + column] = Some(points.len());
                active.push(points.len());
                points.push(candidate);
                placed = true;
                break;
            }
        }
        if !placed {
            active.swap_remove(slot);
        }
    }
    points
}

/// Клетки предметов одного вида: точки `poisson_disk` во всю карту
/// (`biomes.width` на `biomes.height`), клетка точки `(p.x as i32, p.y as i32)`;
/// остаются те, чей биом подходит `fits`, в порядке точек.
pub fn scatter(
    biomes: &Grid<Biome>,
    radius: f32,
    fits: impl Fn(Biome) -> bool,
    rng: &mut ChaCha8Rng,
) -> Vec<Cell> {
    poisson_disk(biomes.width as f32, biomes.height as f32, radius, rng)
        .into_iter()
        .map(|p| Cell::new(p.x as i32, p.y as i32))
        .filter(|cell| biomes.get(*cell).is_some_and(|biome| fits(*biome)))
        .collect()
}

/// Деревья (`TREE_RADIUS`, `Biome::grows_trees`) из генератора `trees` и камни
/// (`STONE_RADIUS`, `Biome::holds_stones`) из генератора `stones`.
pub fn place_props(biomes: &Grid<Biome>, trees: &mut ChaCha8Rng, stones: &mut ChaCha8Rng) -> Props {
    Props {
        trees: scatter(biomes, TREE_RADIUS, Biome::grows_trees, trees),
        stones: scatter(biomes, STONE_RADIUS, Biome::holds_stones, stones),
    }
}
