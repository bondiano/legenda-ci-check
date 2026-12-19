//! «Легенда»: мир, диалоги и RPG Аркадьича. GD10 строит генератор мира.
//!
//! Генератор это чистые функции сида и параметров: ни глобального генератора,
//! ни системного времени, ни порядка обхода `HashMap` в результате. Поэтому мир
//! одинаков в тесте, в окне `legenda-app` и в сборке босса.
// Без `bevy::prelude::*`: в прелюдии Bevy есть свои `World` и `Rect`.

pub mod world;
pub use world::*;

pub mod story;
pub use story::*;

pub mod game;
pub use game::*;

use bevy::prelude::{App, Commands, IntoScheduleConfigs, Plugin, Startup, Transform, Update};

/// Вся игра: мир из сида с ориентирами и плагины игры по этапам. Окно
/// `legenda-app` добавляет к нему только `DefaultPlugins`, картинку и звук.
pub struct LegendaPlugin {
    pub seed: u64,
}

impl Plugin for LegendaPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(WorldPlugin {
            seed: self.seed,
            params: legend_params(),
        })
        .configure_sets(
            Update,
            (
                Play::Input,
                Play::Control,
                Play::Motion,
                Play::Contact,
                Play::Feedback,
            )
                .chain(),
        )
        .add_systems(Startup, spawn_hero);
    }
}

/// Тоня у Камня-указателя, первого ориентира: лист LPC, стоит лицом к игроку.
pub fn spawn_hero(mut commands: Commands) {
    let sheet = SheetLayout::parse(LPC_WALK).expect("лист LPC_WALK проходит проверку");
    commands.spawn((
        Hero,
        Transform::from_translation(cell_center(ANCHORS[0].cell).extend(1.0)),
        Velocity::default(),
        Sheet(sheet),
        Animation::default(),
        AtlasIndex::default(),
    ));
}
