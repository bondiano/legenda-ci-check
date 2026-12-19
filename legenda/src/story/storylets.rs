//! Сторилеты: короткие истории, которые сами ждут своего часа. Сторилет не
//! стоит в ветке: он доступен, когда качества мира выполняют его условия, а
//! сыгранный меняет качества и этим открывает и закрывает другие. Колода
//! тянет доступные сторилеты по весу генератором вызывающего.
use rand::RngExt;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::{Condition, Effect, Qualities, all_hold};

fn one() -> u32 {
    1
}

/// Сторилет: имя, текст, условия доступности, эффекты и вес в колоде.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Storylet {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub when: Vec<Condition>,
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// Вес в колоде, по умолчанию 1; сторилет с весом 0 не тянется.
    #[serde(default = "one")]
    pub weight: u32,
}

/// Колода сторилетов по порядку. Сумма весов колоды меньше `u32::MAX`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deck {
    pub storylets: Vec<Storylet>,
}

impl Deck {
    /// Колода из RON; ошибка это текст ошибки RON.
    pub fn parse(text: &str) -> Result<Deck, String> {
        ron::from_str(text).map_err(|error| error.to_string())
    }
}

impl Deck {
    /// Номера сторилетов, чьи условия выполнены, по порядку колоды.
    pub fn available(&self, qualities: &Qualities) -> Vec<usize> {
        (0..self.storylets.len())
            .filter(|&index| all_hold(&self.storylets[index].when, qualities))
            .collect()
    }

    /// Вытянуть до `count` разных сторилетов из доступных с весом больше нуля.
    /// Пока карт мало и пул не пуст: `total: u32` это сумма весов пула,
    /// `roll = rng.random_range(0..total)`, карта это первая по порядку пула,
    /// на которой `roll < weight` (иначе `roll -= weight`); она уходит из пула
    /// и встаёт в конец ответа.
    pub fn draw(&self, qualities: &Qualities, count: usize, rng: &mut ChaCha8Rng) -> Vec<usize> {
        let mut pool: Vec<usize> = self
            .available(qualities)
            .into_iter()
            .filter(|&index| self.storylets[index].weight > 0)
            .collect();
        let mut hand = Vec::new();
        while hand.len() < count && !pool.is_empty() {
            let total: u32 = pool.iter().map(|&index| self.storylets[index].weight).sum();
            let mut roll = rng.random_range(0..total);
            let mut slot = 0;
            while roll >= self.storylets[pool[slot]].weight {
                roll -= self.storylets[pool[slot]].weight;
                slot += 1;
            }
            hand.push(pool.remove(slot));
        }
        hand
    }

    /// Сыграть сторилет: его эффекты по порядку.
    pub fn play(&self, index: usize, qualities: &mut Qualities) {
        for effect in &self.storylets[index].effects {
            effect.apply(qualities);
        }
    }

    /// История до `steps` шагов: на каждом шаге `draw` одной карты и `play`;
    /// пустая рука останавливает историю. Ответ это имена сыгранных.
    pub fn tell(
        &self,
        qualities: &mut Qualities,
        steps: usize,
        rng: &mut ChaCha8Rng,
    ) -> Vec<String> {
        let mut told = Vec::new();
        for _ in 0..steps {
            let Some(&index) = self.draw(qualities, 1, rng).first() else {
                break;
            };
            self.play(index, qualities);
            told.push(self.storylets[index].id.clone());
        }
        told
    }
}
