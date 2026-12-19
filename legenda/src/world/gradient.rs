//! Градиентный шум (Перлин): в узле лежит не высота, а наклон. Узел сам всегда
//! на нуле, а холм вырастает между узлами, поэтому сетка решётки не видна.
use std::f32::consts::FRAC_1_SQRT_2;

use bevy::math::Vec2;

use crate::{hash2, lerp};

/// Восемь направлений единичной длины: четыре по осям и четыре диагонали.
/// Обходятся без синуса и косинуса, поэтому одинаковы на любой машине.
pub const GRADIENTS: [Vec2; 8] = [
    Vec2::new(1.0, 0.0),
    Vec2::new(FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    Vec2::new(0.0, 1.0),
    Vec2::new(-FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    Vec2::new(-1.0, 0.0),
    Vec2::new(-FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
    Vec2::new(0.0, -1.0),
    Vec2::new(FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
];

/// Градиент узла: одно из восьми направлений по старшим трём битам хеша.
pub fn gradient(seed: u64, x: i32, y: i32) -> Vec2 {
    GRADIENTS[(hash2(seed, x, y) >> 61) as usize]
}

/// Кривая Перлина `6t⁵ - 15t⁴ + 10t³`: на концах нулевой не только наклон,
/// но и изгиб, поэтому на линиях решётки не остаётся складок.
pub fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Шум Перлина в точке `p`, от `-FRAC_1_SQRT_2` до `FRAC_1_SQRT_2`: вклад
/// каждого из четырёх узлов это скалярное произведение его градиента на
/// смещение от узла до точки, вклады смешаны по x, потом по y с весами `fade`.
pub fn perlin(seed: u64, p: Vec2) -> f32 {
    let base = p.floor();
    let (x, y) = (base.x as i32, base.y as i32);
    let t = p - base;
    let corner =
        |dx: i32, dy: i32| gradient(seed, x + dx, y + dy).dot(t - Vec2::new(dx as f32, dy as f32));
    let (u, v) = (fade(t.x), fade(t.y));
    let top = lerp(corner(0, 0), corner(1, 0), u);
    let bottom = lerp(corner(0, 1), corner(1, 1), u);
    lerp(top, bottom, v)
}
