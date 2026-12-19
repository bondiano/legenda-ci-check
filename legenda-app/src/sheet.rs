//! Лист персонажа, нарисованный кодом, в раскладке `LPC_WALK`: девять
//! столбцов на четыре ряда, кадр 64 на 64. Ряды смотрят вверх, влево, вниз и
//! вправо, столбец 0 это стойка, 1-8 шаг: фаза шага выносит ноги и руки.
//! Фигура это голова, тело и ноги ровными цветами, без сглаживания.
use bevy::asset::RenderAssetUsages;
use bevy::image::TextureAtlasLayout;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub const FRAME: u32 = 64;
pub const COLUMNS: u32 = 9;
pub const ROWS: u32 = 4;

/// Цвета фигуры: кожа (у волка шерсть головы) и рубаха.
#[derive(Clone, Copy)]
pub struct Look {
    pub skin: [u8; 4],
    pub shirt: [u8; 4],
}

pub const TONYA: Look = Look {
    skin: [240, 200, 160, 255],
    shirt: [200, 60, 60, 255],
};

const HAIR: [u8; 4] = [80, 50, 30, 255];
const EYE: [u8; 4] = [20, 20, 30, 255];
const LEGS: [u8; 4] = [60, 60, 90, 255];

/// Насколько фаза шага 1-8 выносит ногу вперёд, в пикселях.
const STRIDE: [i32; 8] = [0, 2, 3, 2, 0, -2, -3, -2];

/// Картинка листа: кадры по рядам слева направо, как ждёт `TextureAtlasLayout`.
pub fn image(look: Look) -> Image {
    let (width, height) = (FRAME * COLUMNS, FRAME * ROWS);
    let mut data = vec![0u8; (width * height * 4) as usize];
    for row in 0..ROWS {
        for column in 0..COLUMNS {
            let stride = match column {
                0 => 0,
                _ => STRIDE[column as usize - 1],
            };
            let (left, top) = ((column * FRAME) as i32, (row * FRAME) as i32);
            let mut paint = |x: i32, y: i32, w: i32, h: i32, color: [u8; 4]| {
                for py in y..y + h {
                    for px in x..x + w {
                        let at = (((top + py) as u32 * width + (left + px) as u32) * 4) as usize;
                        data[at..at + 4].copy_from_slice(&color);
                    }
                }
            };
            figure(row, stride, look, &mut paint);
        }
    }
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Разметка атласа по сетке листа.
pub fn layout() -> TextureAtlasLayout {
    TextureAtlasLayout::from_grid(UVec2::splat(FRAME), COLUMNS, ROWS, None, None)
}

/// Одна фигура в кадре 64 на 64: ряд 0 спиной, 2 лицом, 1 и 3 боком.
fn figure(row: u32, stride: i32, look: Look, paint: &mut impl FnMut(i32, i32, i32, i32, [u8; 4])) {
    let sleeve = look.shirt.map(|channel| channel / 4 * 3);
    if row.is_multiple_of(2) {
        // Спиной или лицом: шагающая нога короче, рука напротив неё выше.
        paint(26, 42, 5, 12 - stride.max(0), LEGS);
        paint(33, 42, 5, 12 - (-stride).max(0), LEGS);
        paint(21, 29, 3, 12 - (-stride).max(0), sleeve);
        paint(40, 29, 3, 12 - stride.max(0), sleeve);
        paint(24, 28, 16, 15, look.shirt);
        paint(25, 15, 14, 13, look.skin);
        if row == 0 {
            paint(25, 15, 14, 11, HAIR);
        } else {
            paint(25, 15, 14, 4, HAIR);
            paint(28, 21, 2, 2, EYE);
            paint(34, 21, 2, 2, EYE);
        }
    } else {
        // Боком: ноги расходятся вперёд и назад, рука идёт против ноги.
        let facing = if row == 3 { 1 } else { -1 };
        paint(29 - stride * facing, 42, 5, 12, LEGS);
        paint(29 + stride * facing, 42, 5, 12, LEGS);
        paint(26, 28, 12, 15, look.shirt);
        paint(30 - stride * facing, 29, 4, 11, sleeve);
        paint(26, 15, 12, 13, look.skin);
        paint(26, 15, 12, 4, HAIR);
        paint(if facing > 0 { 26 } else { 34 }, 15, 4, 9, HAIR);
        paint(if facing > 0 { 34 } else { 28 }, 21, 2, 2, EYE);
    }
}
