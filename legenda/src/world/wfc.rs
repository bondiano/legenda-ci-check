//! Коллапс волновой функции: каждая клетка помнит, какие тайлы ей ещё можно,
//! выбор в одной клетке сужает соседей, а тупик откатывается к прошлому выбору
//! или кончается явным отказом. Правила соседства дают форму, а не смысл.
use rand::RngExt;
use rand_chacha::ChaCha8Rng;

use crate::{Cell, Dir, Grid};

/// Тайл: символ на карте, вес при выборе и стыки по сторонам в порядке
/// `Dir::ALL`. Тайл `b` встаёт в сторону `dir` от тайла `a`, если
/// `a.sockets[dir.index()] == b.sockets[dir.opposite().index()]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileDef {
    pub glyph: char,
    pub weight: u32,
    pub sockets: [char; 4],
}

/// Набор тайлов. Номер тайла это его место в `tiles` и номер бита в масках
/// волны, поэтому тайлов не больше 64.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileSet {
    pub tiles: Vec<TileDef>,
}

/// Сколько раз `wfc` может откатить решение, прежде чем сдаться.
pub const WFC_BACKTRACKS: u32 = 500;

/// Номера тайлов деревни, которые ставит рамка `village_frame`.
pub const GRASS: usize = 0;
pub const ROAD_H: usize = 1;
pub const ROAD_V: usize = 2;

const fn tile(glyph: char, weight: u32, sockets: [char; 4]) -> TileDef {
    TileDef {
        glyph,
        weight,
        sockets,
    }
}

/// Тайлы деревни. Стыки: `g` трава, `r` дорога, у дома `T`, `R`, `B`, `L`
/// вдоль верхней, правой, нижней и левой стены и `i` внутри двора, поэтому
/// дом всегда прямоугольник. Тупиков у дорог нет: дорога кончается только у
/// двери дома `Д` или за краем.
pub const VILLAGE_TILES: [TileDef; 25] = [
    // Трава и прямые дороги.
    tile(',', 60, ['g', 'g', 'g', 'g']),
    tile('-', 20, ['g', 'r', 'g', 'r']),
    tile('|', 20, ['r', 'g', 'r', 'g']),
    // Повороты.
    tile('+', 1, ['r', 'r', 'g', 'g']),
    tile('+', 1, ['g', 'r', 'r', 'g']),
    tile('+', 1, ['g', 'g', 'r', 'r']),
    tile('+', 1, ['r', 'g', 'g', 'r']),
    // Развилки на три стороны и перекрёсток.
    tile('+', 1, ['r', 'r', 'r', 'g']),
    tile('+', 1, ['g', 'r', 'r', 'r']),
    tile('+', 1, ['r', 'g', 'r', 'r']),
    tile('+', 1, ['r', 'r', 'g', 'r']),
    tile('+', 1, ['r', 'r', 'r', 'r']),
    // Дом: углы, стены и двор.
    tile('#', 1, ['g', 'T', 'L', 'g']),
    tile('#', 4, ['g', 'T', 'i', 'T']),
    tile('#', 1, ['g', 'g', 'R', 'T']),
    tile('#', 4, ['L', 'i', 'L', 'g']),
    tile('_', 6, ['i', 'i', 'i', 'i']),
    tile('#', 4, ['R', 'g', 'R', 'i']),
    tile('#', 1, ['L', 'B', 'g', 'g']),
    tile('#', 4, ['i', 'B', 'g', 'B']),
    tile('#', 1, ['R', 'g', 'g', 'B']),
    // Двери в верхней, правой, нижней и левой стене: к ним подходит дорога.
    tile('Д', 2, ['r', 'T', 'i', 'T']),
    tile('Д', 2, ['R', 'r', 'R', 'i']),
    tile('Д', 2, ['i', 'B', 'r', 'B']),
    tile('Д', 2, ['L', 'i', 'L', 'r']),
];

/// Набор деревни: трава, дороги, повороты, развилки, перекрёсток, дома с дверями.
pub fn village() -> TileSet {
    TileSet {
        tiles: VILLAGE_TILES.to_vec(),
    }
}

/// Готовые клетки деревни: край из травы, посередине каждой стороны ворота,
/// дорога поперёк края (`ROAD_H` слева и справа, `ROAD_V` сверху и снизу).
/// Клетки в порядке чтения.
pub fn village_frame(width: usize, height: usize) -> Vec<(Cell, usize)> {
    let (w, h) = (width as i32, height as i32);
    Grid::new(width, height, ())
        .positions()
        .filter(|cell| cell.x == 0 || cell.y == 0 || cell.x == w - 1 || cell.y == h - 1)
        .map(|cell| {
            let tile = if (cell.x == 0 || cell.x == w - 1) && cell.y == h / 2 {
                ROAD_H
            } else if (cell.y == 0 || cell.y == h - 1) && cell.x == w / 2 {
                ROAD_V
            } else {
                GRASS
            };
            (cell, tile)
        })
        .collect()
}

/// Номера тайлов маски по возрастанию.
pub fn tiles_of(mask: u64) -> impl Iterator<Item = usize> {
    (0..64).filter(move |tile| mask & (1 << tile) != 0)
}

/// Волна: в каждой клетке маска тайлов, которые там ещё возможны.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wave {
    pub options: Grid<u64>,
}

impl Wave {
    /// Все `tiles` тайлов возможны в каждой клетке.
    pub fn new(width: usize, height: usize, tiles: usize) -> Wave {
        let all = if tiles >= 64 {
            u64::MAX
        } else {
            (1 << tiles) - 1
        };
        Wave {
            options: Grid::new(width, height, all),
        }
    }

    /// Сколько тайлов ещё возможно в клетке; за краем 0.
    pub fn count(&self, cell: Cell) -> u32 {
        self.options.get(cell).map_or(0, |mask| mask.count_ones())
    }
}

/// Почему не вышло: правила не сходятся ни при каком выборе или кончился
/// бюджет откатов.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WfcError {
    Unsatisfiable,
    OutOfBudget,
}

impl TileSet {
    /// Маска тайлов, которые могут стоять в сторону `dir` от тайла `tile`.
    pub fn allowed(&self, tile: usize, dir: Dir) -> u64 {
        let socket = self.tiles[tile].sockets[dir.index()];
        let back = dir.opposite().index();
        self.tiles
            .iter()
            .enumerate()
            .filter(|(_, other)| other.sockets[back] == socket)
            .fold(0, |mask, (index, _)| mask | 1 << index)
    }
}

/// Распространение ограничений от клетки `from`: у каждого соседа снятой со
/// стека клетки маска сужается до объединения `allowed` по её тайлам, а
/// сузившийся сосед идёт в стек. Пустая маска это противоречие: `Err(клетка)`.
pub fn propagate(wave: &mut Wave, set: &TileSet, from: Cell) -> Result<(), Cell> {
    if wave.options.get(from) == Some(&0) {
        return Err(from);
    }
    let mut stack = vec![from];
    while let Some(cell) = stack.pop() {
        let Some(&mask) = wave.options.get(cell) else {
            continue;
        };
        for dir in Dir::ALL {
            let next = cell.step(dir);
            let Some(&old) = wave.options.get(next) else {
                continue;
            };
            let fits = tiles_of(mask).fold(0, |fits, tile| fits | set.allowed(tile, dir));
            let narrowed = old & fits;
            if narrowed != old {
                wave.options.set(next, narrowed);
                if narrowed == 0 {
                    return Err(next);
                }
                stack.push(next);
            }
        }
    }
    Ok(())
}

/// Нерешённая клетка (два тайла и больше) с наименьшим числом вариантов;
/// из равных первая в порядке чтения. Всё решено: `None`.
pub fn lowest_entropy(wave: &Wave) -> Option<Cell> {
    let mut best: Option<(u32, Cell)> = None;
    for cell in wave.options.positions() {
        let count = wave.count(cell);
        if count >= 2 && best.is_none_or(|(least, _)| count < least) {
            best = Some((count, cell));
        }
    }
    best.map(|(_, cell)| cell)
}

/// Тайл из маски по весам: один бросок `random_range(0..сумма весов)`, тайлы
/// по возрастанию номера, выпадает тот, на чей вес пришёлся бросок.
pub fn choose(options: u64, set: &TileSet, rng: &mut ChaCha8Rng) -> usize {
    let total: u32 = tiles_of(options).map(|tile| set.tiles[tile].weight).sum();
    let mut roll = rng.random_range(0..total);
    for tile in tiles_of(options) {
        let weight = set.tiles[tile].weight;
        if roll < weight {
            return tile;
        }
        roll -= weight;
    }
    unreachable!("бросок меньше суммы весов")
}

/// Сетка номеров тайлов. Сначала маски готовых клеток `fixed` сужаются до их
/// тайла, потом `propagate` от каждой клетки в порядке чтения; противоречие
/// здесь это `Unsatisfiable`. Дальше, пока есть `lowest_entropy`: тайл
/// `choose`, в стек снимок волны до выбора с клеткой и тайлом, клетка
/// решается, `propagate` от неё. Противоречие: пустой стек даёт
/// `Unsatisfiable`, потраченный бюджет `WFC_BACKTRACKS` даёт `OutOfBudget`,
/// иначе снятое решение тратит единицу бюджета, волна возвращается к его
/// снимку, его тайл в его клетке запрещается и снова идёт `propagate`.
pub fn wfc(
    set: &TileSet,
    width: usize,
    height: usize,
    fixed: &[(Cell, usize)],
    rng: &mut ChaCha8Rng,
) -> Result<Grid<usize>, WfcError> {
    let mut wave = Wave::new(width, height, set.tiles.len());
    for &(cell, tile) in fixed {
        if let Some(mask) = wave.options.get_mut(cell) {
            *mask &= 1 << tile;
        }
    }
    for cell in wave.options.positions() {
        propagate(&mut wave, set, cell).map_err(|_| WfcError::Unsatisfiable)?;
    }
    let mut decisions: Vec<(Wave, Cell, usize)> = Vec::new();
    let mut backtracks = 0;
    while let Some(cell) = lowest_entropy(&wave) {
        let tile = choose(wave.options[cell], set, rng);
        decisions.push((wave.clone(), cell, tile));
        wave.options.set(cell, 1 << tile);
        let mut result = propagate(&mut wave, set, cell);
        while result.is_err() {
            let Some((snapshot, cell, tile)) = decisions.pop() else {
                return Err(WfcError::Unsatisfiable);
            };
            if backtracks == WFC_BACKTRACKS {
                return Err(WfcError::OutOfBudget);
            }
            backtracks += 1;
            wave = snapshot;
            if let Some(mask) = wave.options.get_mut(cell) {
                *mask &= !(1 << tile);
            }
            result = propagate(&mut wave, set, cell);
        }
    }
    Ok(wave.options.map(|mask| mask.trailing_zeros() as usize))
}
