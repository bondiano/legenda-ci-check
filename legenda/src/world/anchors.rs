//! Ручные ориентиры. Важные места стоят там, где их поставил автор, генератор
//! делает вариации вокруг, а обход в ширину доказывает, что от старта можно
//! дойти до каждого ориентира.
use std::collections::VecDeque;

use crate::{Anchor, Biome, Cell, Grid, VILLAGE_TILES, WorldMap, WorldParams, world_params};

/// Ориентиры «Легенды» на карте `world_params()`. Первый это старт героя.
pub const ANCHORS: [Anchor; 6] = [
    Anchor {
        name: "Камень-указатель",
        cell: Cell::new(12, 24),
        clearing: 2,
    },
    Anchor {
        name: "Ворота деревни",
        cell: Cell::new(39, 11),
        clearing: 1,
    },
    Anchor {
        name: "Мельница",
        cell: Cell::new(6, 6),
        clearing: 2,
    },
    Anchor {
        name: "Старый дуб",
        cell: Cell::new(24, 40),
        clearing: 1,
    },
    Anchor {
        name: "Башня",
        cell: Cell::new(56, 36),
        clearing: 2,
    },
    Anchor {
        name: "Курган",
        cell: Cell::new(30, 8),
        clearing: 3,
    },
];

/// Параметры мира «Легенды»: `world_params()` с ориентирами `ANCHORS`.
pub fn legend_params() -> WorldParams {
    WorldParams {
        anchors: ANCHORS.to_vec(),
        ..world_params()
    }
}

/// Тайл деревни проходим, если это не стена дома: трава, дороги, двери и двор.
pub fn tile_walkable(tile: usize) -> bool {
    VILLAGE_TILES.get(tile).is_some_and(|def| def.glyph != '#')
}

/// Можно ли встать на клетку. За краем нельзя. Дорога проходима всегда (над
/// водой это мост). Клетку деревни решает `tile_walkable`. Иначе нельзя в
/// воду, на скалы, на снег, на дерево и на камень.
pub fn walkable(world: &WorldMap, cell: Cell) -> bool {
    let Some(&biome) = world.terrain.biomes.get(cell) else {
        return false;
    };
    if world.roads.contains(&cell) {
        return true;
    }
    if let Some(tile) = world.village_tile(cell) {
        return tile_walkable(tile);
    }
    !matches!(biome, Biome::Water | Biome::Rock | Biome::Snow)
        && !world.props.trees.contains(&cell)
        && !world.props.stones.contains(&cell)
}

/// Обход в ширину от `from` по четырём сторонам через проходимые клетки.
/// Сетка размером с карту: `true` там, куда можно дойти. Непроходимый старт
/// не достигает ничего, даже себя.
pub fn reachable(world: &WorldMap, from: Cell) -> Grid<bool> {
    let biomes = &world.terrain.biomes;
    let mut seen = Grid::new(biomes.width, biomes.height, false);
    if !walkable(world, from) {
        return seen;
    }
    seen.set(from, true);
    let mut queue = VecDeque::from([from]);
    while let Some(cell) = queue.pop_front() {
        for next in cell.neighbors() {
            if seen.get(next) == Some(&false) && walkable(world, next) {
                seen.set(next, true);
                queue.push_back(next);
            }
        }
    }
    seen
}

/// Поляна: квадрат со стороной `2 * clearing + 1` вокруг клетки ориентира
/// (часть за краем отрезается) становится лугом без деревьев и камней.
/// Высота и влажность не меняются.
pub fn clear_around(world: &mut WorldMap, anchor: &Anchor) {
    let (center, r) = (anchor.cell, anchor.clearing);
    for dy in -r..=r {
        for dx in -r..=r {
            world
                .terrain
                .biomes
                .set(Cell::new(center.x + dx, center.y + dy), Biome::Meadow);
        }
    }
    let outside = |cell: &Cell| (cell.x - center.x).abs() > r || (cell.y - center.y).abs() > r;
    world.props.trees.retain(outside);
    world.props.stones.retain(outside);
}

/// Дорога буквой Г: от `from` по x до столбца `to`, потом по y до `to`, оба
/// конца включены. Клетки карты идут в конец `roads` по порядку пути, кроме
/// тех, что уже там есть; за краем пропускаются. Деревья и камни с дороги
/// убираются.
pub fn lay_road(world: &mut WorldMap, from: Cell, to: Cell) {
    let along_x = (0..=(to.x - from.x).abs())
        .map(|i| Cell::new(from.x + i * (to.x - from.x).signum(), from.y));
    let along_y =
        (1..=(to.y - from.y).abs()).map(|i| Cell::new(to.x, from.y + i * (to.y - from.y).signum()));
    for cell in along_x.chain(along_y) {
        if world.terrain.biomes.contains(cell) && !world.roads.contains(&cell) {
            world.roads.push(cell);
        }
    }
    let roads = &world.roads;
    world.props.trees.retain(|cell| !roads.contains(cell));
    world.props.stones.retain(|cell| !roads.contains(cell));
}

/// Ориентиры на мир. Без ориентиров ничего не меняется. Сначала поляна вокруг
/// каждого; потом каждый ориентир после первого по порядку: если от старта
/// (первого) до него не дойти, от старта к нему ложится дорога. В конце
/// проверка: первый ориентир, до которого не дойти и теперь, это `Err(клетка)`.
pub fn anchor_world(world: &mut WorldMap, anchors: &[Anchor]) -> Result<(), Cell> {
    let Some(start) = anchors.first() else {
        return Ok(());
    };
    for anchor in anchors {
        clear_around(world, anchor);
    }
    for anchor in &anchors[1..] {
        if reachable(world, start.cell).get(anchor.cell) != Some(&true) {
            lay_road(world, start.cell, anchor.cell);
        }
    }
    let seen = reachable(world, start.cell);
    match anchors
        .iter()
        .find(|anchor| seen.get(anchor.cell) != Some(&true))
    {
        Some(anchor) => Err(anchor.cell),
        None => Ok(()),
    }
}
