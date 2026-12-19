//! Октавы (fBm) и искажение области: крупные формы, на них всё более мелкие
//! детали, а потом сами координаты карты гнутся другим шумом.
use std::f32::consts::FRAC_1_SQRT_2;

use bevy::math::Vec2;

use crate::perlin;

/// Сколько слоёв шума сложить и как каждый следующий отличается от прошлого:
/// частота растёт в `lacunarity` раз, вклад падает в `gain` раз.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Octaves {
    pub count: u32,
    pub lacunarity: f32,
    pub gain: f32,
}

/// Пять октав, каждая вдвое мельче и вдвое тише прошлой.
pub const OCTAVES: Octaves = Octaves {
    count: 5,
    lacunarity: 2.0,
    gain: 0.5,
};

/// Соли сида для двух шумов искажения: у x и y свой шум.
pub const WARP_X: u64 = 0x5741_5250_0000_0058;
pub const WARP_Y: u64 = 0x5741_5250_0000_0059;

/// Шум Перлина и fBm из отрезка `±FRAC_1_SQRT_2` в `[0, 1]`.
pub fn to_unit(value: f32) -> f32 {
    (0.5 + value * FRAC_1_SQRT_2).clamp(0.0, 1.0)
}

/// Сумма октав Перлина: октава `i` берёт сид `seed + i`, точку `p * частота` и
/// вклад `амплитуда`; первая октава с частотой и амплитудой 1. Сумма делится на
/// сумму амплитуд, поэтому fBm остаётся в границах одного шума Перлина.
/// Ноль октав дают 0.
pub fn fbm(seed: u64, p: Vec2, octaves: &Octaves) -> f32 {
    let mut sum = 0.0;
    let mut norm = 0.0;
    let mut amplitude = 1.0;
    let mut frequency = 1.0;
    for octave in 0..octaves.count {
        sum += amplitude * perlin(seed.wrapping_add(u64::from(octave)), p * frequency);
        norm += amplitude;
        amplitude *= octaves.gain;
        frequency *= octaves.lacunarity;
    }
    if norm == 0.0 { 0.0 } else { sum / norm }
}

/// Искажение области: точка сдвигается на `strength` ячеек, умноженные на два
/// своих fBm, с сидами `seed ^ WARP_X` по x и `seed ^ WARP_Y` по y.
pub fn warp(seed: u64, p: Vec2, strength: f32, octaves: &Octaves) -> Vec2 {
    let shift = Vec2::new(
        fbm(seed ^ WARP_X, p, octaves),
        fbm(seed ^ WARP_Y, p, octaves),
    );
    p + shift * strength
}
