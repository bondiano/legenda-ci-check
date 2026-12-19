//! Биомы: высота и влажность из двух независимых шумов, а таблица порогов
//! решает, что растёт в клетке. Шум даёт форму, смысл клетке даёт таблица.
use serde::{Deserialize, Serialize};

use crate::{Grid, OCTAVES, Octaves, cell_point, fbm, to_unit, warp};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Biome {
    Water,
    Sand,
    Meadow,
    Forest,
    Swamp,
    Rock,
    Snow,
}

impl Biome {
    pub const ALL: [Biome; 7] = [
        Biome::Water,
        Biome::Sand,
        Biome::Meadow,
        Biome::Forest,
        Biome::Swamp,
        Biome::Rock,
        Biome::Snow,
    ];

    pub const fn glyph(self) -> char {
        match self {
            Biome::Water => '~',
            Biome::Sand => '.',
            Biome::Meadow => ',',
            Biome::Forest => 'f',
            Biome::Swamp => '%',
            Biome::Rock => '^',
            Biome::Snow => '*',
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Biome::Water => "вода",
            Biome::Sand => "песок",
            Biome::Meadow => "луг",
            Biome::Forest => "лес",
            Biome::Swamp => "болото",
            Biome::Rock => "скалы",
            Biome::Snow => "снег",
        }
    }
}

/// Ниже этой высоты вода.
pub const SEA_LEVEL: f32 = 0.42;
/// От уровня моря до этой высоты песок берега.
pub const SHORE_LEVEL: f32 = 0.44;
/// С этой высоты скалы.
pub const ROCK_LEVEL: f32 = 0.60;
/// С этой высоты снег.
pub const SNOW_LEVEL: f32 = 0.66;
/// Суше этого луг.
pub const DRY: f32 = 0.46;
/// Влажнее этого болото.
pub const WET: f32 = 0.56;

/// Соль сида влажности: у неё свой шум, независимый от высоты.
pub const MOISTURE: u64 = 0x4D4F_4953_5455_5245;

/// Параметры рельефа: шаг решётки первой октавы в клетках, октавы и сила искажения.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainParams {
    pub step: f32,
    pub octaves: Octaves,
    pub warp: f32,
}

pub const TERRAIN: TerrainParams = TerrainParams {
    step: 24.0,
    octaves: OCTAVES,
    warp: 0.6,
};

/// Три слоя одной карты: высота и влажность в `[0, 1]` и биом клетки.
#[derive(Clone, Debug, PartialEq)]
pub struct Terrain {
    pub height: Grid<f32>,
    pub moisture: Grid<f32>,
    pub biomes: Grid<Biome>,
}

/// Таблица биомов. Сначала высота: ниже `SEA_LEVEL` вода, ниже `SHORE_LEVEL`
/// песок, от `SNOW_LEVEL` снег, от `ROCK_LEVEL` скалы. Остальное решает
/// влажность: ниже `DRY` луг, ниже `WET` лес, иначе болото.
pub fn classify(height: f32, moisture: f32) -> Biome {
    if height < SEA_LEVEL {
        Biome::Water
    } else if height < SHORE_LEVEL {
        Biome::Sand
    } else if height >= SNOW_LEVEL {
        Biome::Snow
    } else if height >= ROCK_LEVEL {
        Biome::Rock
    } else if moisture < DRY {
        Biome::Meadow
    } else if moisture < WET {
        Biome::Forest
    } else {
        Biome::Swamp
    }
}

/// Рельеф карты. Клетка берёт `p = cell_point(cell, params.step)`; высота это
/// `to_unit(fbm(seed, warp(seed, p, params.warp, &params.octaves), &params.octaves))`,
/// влажность `to_unit(fbm(seed ^ MOISTURE, p, &params.octaves))` без искажения,
/// биом `classify(высота, влажность)`.
pub fn terrain(seed: u64, width: usize, height: usize, params: &TerrainParams) -> Terrain {
    let octaves = &params.octaves;
    let heights = Grid::from_fn(width, height, |cell| {
        let p = cell_point(cell, params.step);
        to_unit(fbm(seed, warp(seed, p, params.warp, octaves), octaves))
    });
    let moisture = Grid::from_fn(width, height, |cell| {
        to_unit(fbm(seed ^ MOISTURE, cell_point(cell, params.step), octaves))
    });
    let biomes = Grid::from_fn(width, height, |cell| {
        classify(heights[cell], moisture[cell])
    });
    Terrain {
        height: heights,
        moisture,
        biomes,
    }
}
