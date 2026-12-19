//! Клетка, направление и сетка: общий язык всех слоёв мира. `y` растёт вниз,
//! начало в левом верхнем углу, клетки сетки лежат в порядке чтения.
use std::ops::Index;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Dir {
    Up,
    Right,
    Down,
    Left,
}

impl Dir {
    /// Порядок обхода соседей везде в изделии: по часовой стрелке от верха.
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Right, Dir::Down, Dir::Left];

    pub const fn offset(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Right => (1, 0),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
        }
    }

    pub const fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Right => Dir::Left,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
        }
    }

    /// Место направления в `Dir::ALL`: по нему читаются массивы `[_; 4]`.
    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
}

impl Cell {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn step(self, dir: Dir) -> Cell {
        let (dx, dy) = dir.offset();
        Cell::new(self.x.saturating_add(dx), self.y.saturating_add(dy))
    }

    /// Четыре соседа в порядке `Dir::ALL`.
    pub fn neighbors(self) -> [Cell; 4] {
        Dir::ALL.map(|dir| self.step(dir))
    }
}

/// Прямоугольная карта значений: клетка `(x, y)` лежит в `cells[y * width + x]`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<T>,
}

impl<T: Clone> Grid<T> {
    pub fn new(width: usize, height: usize, fill: T) -> Self {
        Self {
            width,
            height,
            cells: vec![fill; width * height],
        }
    }
}

impl<T> Grid<T> {
    /// Сетка, где клетку заполняет `f`; клетки обходятся в порядке чтения.
    pub fn from_fn(width: usize, height: usize, mut f: impl FnMut(Cell) -> T) -> Self {
        let cells = positions(width, height).map(&mut f).collect();
        Self {
            width,
            height,
            cells,
        }
    }

    pub fn contains(&self, cell: Cell) -> bool {
        cell.x >= 0
            && cell.y >= 0
            && (cell.x as usize) < self.width
            && (cell.y as usize) < self.height
    }

    /// Индекс клетки в `cells`; за краем `None`.
    pub fn index(&self, cell: Cell) -> Option<usize> {
        self.contains(cell)
            .then(|| cell.y as usize * self.width + cell.x as usize)
    }

    pub fn get(&self, cell: Cell) -> Option<&T> {
        self.index(cell).map(|index| &self.cells[index])
    }

    pub fn get_mut(&mut self, cell: Cell) -> Option<&mut T> {
        self.index(cell).map(|index| &mut self.cells[index])
    }

    /// Пишет значение в клетку; за краем ничего не делает и возвращает `false`.
    pub fn set(&mut self, cell: Cell, value: T) -> bool {
        match self.get_mut(cell) {
            Some(slot) => {
                *slot = value;
                true
            }
            None => false,
        }
    }

    /// Все клетки в порядке чтения: ряд за рядом сверху, в ряду слева направо.
    pub fn positions(&self) -> impl Iterator<Item = Cell> + use<T> {
        positions(self.width, self.height)
    }

    /// Новая сетка того же размера из значений этой.
    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.cells.iter().map(f).collect(),
        }
    }

    /// Текст сетки: строка на ряд, символ на клетку.
    pub fn render(&self, mut glyph: impl FnMut(&T) -> char) -> String {
        self.cells
            .chunks(self.width.max(1))
            .map(|row| row.iter().map(&mut glyph).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl<T> Index<Cell> for Grid<T> {
    type Output = T;

    /// Клетка сетки; за краем паника, для проверки края есть `get`.
    fn index(&self, cell: Cell) -> &T {
        let index = Grid::index(self, cell).unwrap_or_else(|| {
            panic!(
                "клетка {cell:?} за краем сетки {}x{}",
                self.width, self.height
            )
        });
        &self.cells[index]
    }
}

fn positions(width: usize, height: usize) -> impl Iterator<Item = Cell> {
    (0..height).flat_map(move |y| (0..width).map(move |x| Cell::new(x as i32, y as i32)))
}
