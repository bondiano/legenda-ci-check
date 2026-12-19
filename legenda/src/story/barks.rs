//! Реплики по контексту. NPC не ведёт разговор, а бросает фразу на ходу: про
//! найденный предмет, про ночь, про прошлый визит. Из подходящих реплик
//! звучит самая заметная, а не случайная, и недавно сказанная ждёт своей
//! паузы. Время это номер тика от вызывающего, системного времени нет.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Condition, Qualities, all_hold};

/// Реплика: кто говорит, что, когда она подходит, насколько важна и сколько
/// тиков ждёт после того, как прозвучала.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bark {
    pub id: String,
    pub speaker: String,
    pub text: String,
    #[serde(default)]
    pub when: Vec<Condition>,
    #[serde(default)]
    pub priority: i32,
    #[serde(default)]
    pub cooldown: u64,
}

/// Память реплик: имя реплики и тик, когда она прозвучала в последний раз.
/// Сохранение игры хранит её рядом с качествами.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BarkMemory {
    pub said: BTreeMap<String, u64>,
}

/// Заметность реплики: сначала приоритет, потом точность условия, то есть
/// число условий. Кортежи сравниваются по порядку полей.
pub fn salience(bark: &Bark) -> (i32, usize) {
    (bark.priority, bark.when.len())
}

/// Готова ли реплика: ещё не звучала или пауза кончилась, `now` не меньше
/// `said + cooldown`.
pub fn ready(bark: &Bark, memory: &BarkMemory, now: u64) -> bool {
    memory
        .said
        .get(&bark.id)
        .is_none_or(|&said| now >= said.saturating_add(bark.cooldown))
}

/// Самая заметная реплика говорящего, чьи условия выполнены и пауза
/// кончилась. При равной заметности побеждает более ранняя в списке.
pub fn pick_bark<'a>(
    barks: &'a [Bark],
    speaker: &str,
    context: &Qualities,
    memory: &BarkMemory,
    now: u64,
) -> Option<&'a Bark> {
    let mut best: Option<&Bark> = None;
    for bark in barks.iter().filter(|bark| {
        bark.speaker == speaker && all_hold(&bark.when, context) && ready(bark, memory, now)
    }) {
        // Строгое `>`: при равной заметности остаётся более ранняя.
        if best.is_none_or(|top| salience(bark) > salience(top)) {
            best = Some(bark);
        }
    }
    best
}

/// Выбрать реплику и запомнить, что она прозвучала на тике `now`.
pub fn bark<'a>(
    barks: &'a [Bark],
    speaker: &str,
    context: &Qualities,
    memory: &mut BarkMemory,
    now: u64,
) -> Option<&'a Bark> {
    let picked = pick_bark(barks, speaker, context, memory, now)?;
    memory.said.insert(picked.id.clone(), now);
    Some(picked)
}
