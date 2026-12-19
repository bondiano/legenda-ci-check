//! Шум значений: случайное число живёт только в узлах редкой решётки, а между
//! узлами высота плавно перетекает от одного к другому.
use bevy::math::Vec2;

use crate::{Cell, Grid};

/// Перемешивает сид и координаты узла в 64 случайных бита. Ответ зависит только
/// от аргументов, а не от порядка вызовов: узел можно спросить из любого куска карты.
pub fn hash2(seed: u64, x: i32, y: i32) -> u64 {
    let mut z = seed
        ^ u64::from(x as u32).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ u64::from(y as u32).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Значение узла решётки в `[0, 1)`: старшие 24 бита хеша.
pub fn lattice(seed: u64, x: i32, y: i32) -> f32 {
    (hash2(seed, x, y) >> 40) as f32 / 16_777_216.0
}

/// Точка шума для клетки карты: центр клетки, делённый на шаг решётки в клетках.
pub fn cell_point(cell: Cell, step: f32) -> Vec2 {
    (Vec2::new(cell.x as f32, cell.y as f32) + 0.5) / step
}

/// Символ яркости для печати карты в терминале: от пробела (0) до `#` (1).
pub fn shade(value: f32) -> char {
    const RAMP: [char; 8] = [' ', '.', ':', '-', '=', '+', '*', '#'];
    let index = (value.clamp(0.0, 1.0) * RAMP.len() as f32) as usize;
    RAMP[index.min(RAMP.len() - 1)]
}

/// Отрезок от `a` до `b`: при `t = 0` это `a`, при `t = 1` это `b`.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Плавный шаг `3t² - 2t³`: на концах отрезка наклон нулевой, поэтому
/// соседние ячейки решётки сходятся без излома.
pub fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Шум значений в точке `p` (единица это ячейка решётки): четыре узла вокруг,
/// смешанные по x, потом по y с весами `smoothstep`.
pub fn value_noise(seed: u64, p: Vec2) -> f32 {
    let base = p.floor();
    let (x, y) = (base.x as i32, base.y as i32);
    let t = p - base;
    let (sx, sy) = (smoothstep(t.x), smoothstep(t.y));
    let top = lerp(lattice(seed, x, y), lattice(seed, x + 1, y), sx);
    let bottom = lerp(lattice(seed, x, y + 1), lattice(seed, x + 1, y + 1), sx);
    lerp(top, bottom, sy)
}

/// Карта шума: клетка получает `noise(cell_point(cell, step))`.
pub fn noise_grid(
    width: usize,
    height: usize,
    step: f32,
    noise: impl Fn(Vec2) -> f32,
) -> Grid<f32> {
    Grid::from_fn(width, height, |cell| noise(cell_point(cell, step)))
}
