//! Мир из одного сида. У каждого слоя свой поток сида, поэтому правка одного
//! слоя не сдвигает другие, а мир строится один раз и кадры его не меняют.
use bevy::prelude::{App, Commands, Plugin, Res, Resource, Startup};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use crate::{
    Cell, Grid, Props, TERRAIN, Terrain, TerrainParams, VILLAGE_TILES, hash2, place_props, terrain,
    village, village_frame, wfc,
};

/// Независимые слои мира: у каждого свой поток сида.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stream {
    Terrain,
    Trees,
    Stones,
    Village,
}

impl Stream {
    pub const ALL: [Stream; 4] = [
        Stream::Terrain,
        Stream::Trees,
        Stream::Stones,
        Stream::Village,
    ];
}

/// Ориентир, который ставит автор: название, клетка и полуширина поляны.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anchor {
    pub name: &'static str,
    pub cell: Cell,
    pub clearing: i32,
}

/// Всё, кроме сида, из чего строится мир.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct WorldParams {
    pub width: usize,
    pub height: usize,
    pub terrain: TerrainParams,
    /// Левый верхний угол деревни на карте.
    pub village_at: Cell,
    pub village_size: (usize, usize),
    pub anchors: Vec<Anchor>,
}

/// Мир 64 на 48 с деревней 16 на 10 в правом верхнем углу, без ориентиров.
pub fn world_params() -> WorldParams {
    WorldParams {
        width: 64,
        height: 48,
        terrain: TERRAIN,
        village_at: Cell::new(40, 6),
        village_size: (16, 10),
        anchors: Vec::new(),
    }
}

/// Готовый мир: рельеф, деревья и камни, деревня (`None`, если WFC отказал)
/// и дороги, которые проложат ориентиры.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct WorldMap {
    pub seed: u64,
    pub terrain: Terrain,
    pub props: Props,
    pub village: Option<Grid<usize>>,
    pub village_at: Cell,
    pub roads: Vec<Cell>,
}

impl WorldMap {
    /// Тайл деревни в клетке мира; вне деревни или без деревни `None`.
    pub fn village_tile(&self, cell: Cell) -> Option<usize> {
        let village = self.village.as_ref()?;
        let local = Cell::new(cell.x - self.village_at.x, cell.y - self.village_at.y);
        village.get(local).copied()
    }
}

pub const ROAD_GLYPH: char = '=';
pub const TREE_GLYPH: char = 'T';
pub const STONE_GLYPH: char = 'o';

/// Сид мира, с которым его построили.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldSeed(pub u64);

/// Хеш FNV-1a: короткий отпечаток снимка карты для теста.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    })
}

/// Плагин мира: сид и параметры в ресурсы, мир строит `build_world` в `Startup`.
pub struct WorldPlugin {
    pub seed: u64,
    pub params: WorldParams,
}

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(WorldSeed(self.seed))
            .insert_resource(self.params.clone())
            .add_systems(Startup, build_world);
    }
}

/// Сид потока: `hash2(seed, stream as i32, 0)`.
pub fn stream_seed(seed: u64, stream: Stream) -> u64 {
    hash2(seed, stream as i32, 0)
}

/// Генератор потока: `ChaCha8Rng::seed_from_u64(stream_seed(seed, stream))`.
pub fn stream_rng(seed: u64, stream: Stream) -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(stream_seed(seed, stream))
}

/// Мир из сида: рельеф из потока `Terrain`, деревья и камни из своих потоков,
/// деревня `wfc(&village(), ..)` с рамкой `village_frame` из потока `Village`,
/// в конце ориентиры `params.anchors`.
pub fn generate_world(seed: u64, params: &WorldParams) -> WorldMap {
    let land = terrain(
        stream_seed(seed, Stream::Terrain),
        params.width,
        params.height,
        &params.terrain,
    );
    let props = place_props(
        &land.biomes,
        &mut stream_rng(seed, Stream::Trees),
        &mut stream_rng(seed, Stream::Stones),
    );
    let (width, height) = params.village_size;
    let houses = wfc(
        &village(),
        width,
        height,
        &village_frame(width, height),
        &mut stream_rng(seed, Stream::Village),
    )
    .ok();
    let mut world = WorldMap {
        seed,
        terrain: land,
        props,
        village: houses,
        village_at: params.village_at,
        roads: Vec::new(),
    };
    // Ориентиры ставит автор: недостижимый даже по дороге это ошибка в данных, а не случайность.
    if let Err(cell) = crate::anchor_world(&mut world, &params.anchors) {
        panic!("ориентир в {cell:?} недостижим даже по дороге");
    }
    world
}

impl WorldMap {
    /// Символ клетки сверху вниз по слоям: дорога, деревня, дерево, камень,
    /// биом; за краем пробел.
    pub fn glyph(&self, cell: Cell) -> char {
        let Some(biome) = self.terrain.biomes.get(cell) else {
            return ' ';
        };
        if self.roads.contains(&cell) {
            ROAD_GLYPH
        } else if let Some(tile) = self.village_tile(cell) {
            VILLAGE_TILES[tile].glyph
        } else if self.props.trees.contains(&cell) {
            TREE_GLYPH
        } else if self.props.stones.contains(&cell) {
            STONE_GLYPH
        } else {
            biome.glyph()
        }
    }

    /// Кусок карты `width` на `height` от клетки `from`: строка на ряд,
    /// ряды через `\n`, без `\n` в конце.
    pub fn region(&self, from: Cell, width: usize, height: usize) -> String {
        (0..height as i32)
            .map(|dy| {
                (0..width as i32)
                    .map(|dx| self.glyph(Cell::new(from.x + dx, from.y + dy)))
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Система `Startup`: ресурс `WorldMap` из `generate_world(seed, params)`.
pub fn build_world(mut commands: Commands, seed: Res<WorldSeed>, params: Res<WorldParams>) {
    commands.insert_resource(generate_world(seed.0, &params));
}
