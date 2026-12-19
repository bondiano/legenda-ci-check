//! Качества мира: имя и целое число. Ключ в кармане, доверие мельника, ночь
//! на дворе, уже сыгранная сцена: всё это качества. Условия только читают их,
//! эффекты только пишут, поэтому диалог, сторилет, квест и реплика по
//! контексту говорят на одном языке.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Качества мира. Неизвестное качество равно нулю, и ноль в словаре не
/// хранится: два набора с одинаковыми значениями равны.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Qualities(pub BTreeMap<String, i32>);

impl Qualities {
    pub fn new() -> Self {
        Self::default()
    }

    /// Качества из пар имя и значение.
    pub fn from_pairs(pairs: &[(&str, i32)]) -> Self {
        let mut qualities = Self::new();
        for &(name, value) in pairs {
            qualities.set(name, value);
        }
        qualities
    }

    /// Значение качества; неизвестное равно нулю.
    pub fn get(&self, name: &str) -> i32 {
        self.0.get(name).copied().unwrap_or(0)
    }

    /// Записать значение; ноль убирает качество из словаря.
    pub fn set(&mut self, name: &str, value: i32) {
        if value == 0 {
            self.0.remove(name);
        } else {
            self.0.insert(name.to_string(), value);
        }
    }
}

/// Условие на качества. Список условий выполнен, если выполнено каждое.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Condition {
    /// Качество не меньше числа: `AtLeast("ключ", 1)` значит «ключ есть».
    AtLeast(String, i32),
    /// Качество меньше числа: `Below("ключ", 1)` значит «ключа нет».
    Below(String, i32),
    /// Выполнено хотя бы одно из условий; пустой список не выполнен.
    Any(Vec<Condition>),
}

/// Изменение качества.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    /// Записать значение.
    Set(String, i32),
    /// Прибавить число, отрицательное убавляет; без переполнения.
    Add(String, i32),
}

impl Condition {
    /// Выполнено ли условие на этих качествах.
    pub fn holds(&self, qualities: &Qualities) -> bool {
        match self {
            Condition::AtLeast(name, value) => qualities.get(name) >= *value,
            Condition::Below(name, value) => qualities.get(name) < *value,
            Condition::Any(options) => options.iter().any(|option| option.holds(qualities)),
        }
    }
}

/// Выполнено ли каждое условие списка; пустой список выполнен всегда.
pub fn all_hold(conditions: &[Condition], qualities: &Qualities) -> bool {
    conditions
        .iter()
        .all(|condition| condition.holds(qualities))
}

impl Effect {
    /// Применить эффект: `Set` записывает, `Add` прибавляет через
    /// `saturating_add`.
    pub fn apply(&self, qualities: &mut Qualities) {
        match self {
            Effect::Set(name, value) => qualities.set(name, *value),
            Effect::Add(name, delta) => {
                qualities.set(name, qualities.get(name).saturating_add(*delta))
            }
        }
    }
}
