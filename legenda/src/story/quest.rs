//! Квест как автомат: текущий шаг, журнал, ветки, провал и завершение. Шаг
//! меняется только по событию мира, поэтому повторное событие ничего не
//! выдаёт дважды, а потерянный нужный предмет переводит квест в провал, и
//! журнал не держит цель, которой уже не достичь. Ориентир квест называет
//! именем `Anchor` из мира.
use serde::{Deserialize, Serialize};

use crate::{Anchor, Condition, GraphError, Qualities, StoryGraph, StoryNode, all_hold};

/// Событие мира. Тот же тип в данных квеста называет событие, по которому
/// шаг переходит дальше.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestEvent {
    /// Герой дошёл до ориентира: имя `Anchor`.
    Reached(String),
    /// Герой поговорил с персонажем.
    Talked(String),
    /// Герой получил предмет.
    Got(String),
    /// Герой потерял предмет.
    Lost(String),
}

/// Чем кончился квест.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Completed,
    Failed,
}

/// Переход шага: по событию `on`, если выполнены условия `when`, в шаг `to`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestExit {
    pub on: QuestEvent,
    #[serde(default)]
    pub when: Vec<Condition>,
    pub to: String,
}

/// Шаг квеста: строка журнала, предметы, без которых шаг проваливается,
/// переходы и исход, если шаг последний.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestStep {
    pub id: String,
    pub journal: String,
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub exits: Vec<QuestExit>,
    #[serde(default)]
    pub end: Option<Outcome>,
}

/// Квест: имя, заголовок, стартовый шаг, шаг провала и шаги по порядку.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quest {
    pub id: String,
    pub title: String,
    pub start: String,
    #[serde(default)]
    pub failure: Option<String>,
    pub steps: Vec<QuestStep>,
}

/// Состояние квеста.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestStatus {
    Active,
    Completed,
    Failed,
}

/// Где квест сейчас и что записано в журнал. Сохранение игры хранит его, а не
/// квест: данные квеста лежат в RON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestState {
    pub step: String,
    pub status: QuestStatus,
    pub journal: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuestError {
    /// RON не разобрался: текст ошибки с местом в файле.
    Parse(String),
    /// Граф шагов устроен неправильно.
    Graph(GraphError),
    /// Шаг провала не найден или его исход не `Failed`.
    BadFailure(String),
    /// У шага есть нужные предметы, а шага провала у квеста нет.
    NoFailure(String),
}

impl Quest {
    /// Шаг по имени.
    pub fn step(&self, id: &str) -> Option<&QuestStep> {
        self.steps.iter().find(|step| step.id == id)
    }
}

impl Quest {
    /// Граф шагов: узел на шаг, выходы это `to` переходов по порядку, а у шага
    /// с нужными предметами в конце ещё шаг провала (если он задан); финал
    /// это шаг с исходом.
    pub fn graph(&self) -> StoryGraph {
        StoryGraph {
            start: self.start.clone(),
            nodes: self
                .steps
                .iter()
                .map(|step| {
                    let mut next: Vec<String> =
                        step.exits.iter().map(|exit| exit.to.clone()).collect();
                    if let Some(failure) = self.failure.as_ref().filter(|_| !step.needs.is_empty())
                    {
                        next.push(failure.clone());
                    }
                    StoryNode {
                        id: step.id.clone(),
                        next,
                        ending: step.end.is_some(),
                    }
                })
                .collect(),
        }
    }

    /// Проверка по порядку: `graph().validate()`, потом шаг провала (есть и
    /// его исход `Failed`), потом первый шаг с `needs` у квеста без провала.
    pub fn validate(&self) -> Result<(), QuestError> {
        self.graph().validate().map_err(QuestError::Graph)?;
        if let Some(failure) = &self.failure
            && self.step(failure).and_then(|step| step.end) != Some(Outcome::Failed)
        {
            return Err(QuestError::BadFailure(failure.clone()));
        }
        if self.failure.is_none()
            && let Some(step) = self.steps.iter().find(|step| !step.needs.is_empty())
        {
            return Err(QuestError::NoFailure(step.id.clone()));
        }
        Ok(())
    }

    /// Квест из RON: ошибка разбора это `Parse`, разобранный квест проходит
    /// `validate`.
    pub fn parse(text: &str) -> Result<Quest, QuestError> {
        let quest: Quest =
            ron::from_str(text).map_err(|error| QuestError::Parse(error.to_string()))?;
        quest.validate()?;
        Ok(quest)
    }

    /// Войти в шаг: его строка в конец журнала, исход шага в статус.
    fn enter(&self, state: &mut QuestState, id: &str) {
        state.step = id.to_string();
        if let Some(step) = self.step(id) {
            state.journal.push(step.journal.clone());
            state.status = match step.end {
                Some(Outcome::Completed) => QuestStatus::Completed,
                Some(Outcome::Failed) => QuestStatus::Failed,
                None => QuestStatus::Active,
            };
        }
    }

    /// Начало квеста: стартовый шаг, его строка в журнале, статус по его
    /// исходу (без исхода `Active`).
    pub fn begin(&self) -> QuestState {
        let mut state = QuestState {
            step: String::new(),
            status: QuestStatus::Active,
            journal: Vec::new(),
        };
        self.enter(&mut state, &self.start);
        state
    }

    /// Событие мира. Квест не активен: ничего. `Lost` предмета из `needs`
    /// текущего шага ведёт в шаг провала. Иначе первый по порядку переход,
    /// у которого `on` равно событию и выполнены `when`. Вход в шаг дописывает
    /// журнал и ставит статус. Ответ: сменился ли шаг.
    pub fn handle(
        &self,
        state: &mut QuestState,
        event: &QuestEvent,
        qualities: &Qualities,
    ) -> bool {
        if state.status != QuestStatus::Active {
            return false;
        }
        let Some(step) = self.step(&state.step) else {
            return false;
        };
        let lost_need = matches!(event, QuestEvent::Lost(item) if step.needs.contains(item));
        let to = match &self.failure {
            Some(failure) if lost_need => Some(failure),
            _ => step
                .exits
                .iter()
                .find(|exit| exit.on == *event && all_hold(&exit.when, qualities))
                .map(|exit| &exit.to),
        };
        match to {
            Some(to) => {
                self.enter(state, to);
                true
            }
            None => false,
        }
    }

    /// Имена ориентиров из переходов `Reached`, которых нет среди `anchors`:
    /// по порядку шагов и переходов, каждое один раз.
    pub fn missing_anchors(&self, anchors: &[Anchor]) -> Vec<String> {
        let mut missing: Vec<String> = Vec::new();
        for exit in self.steps.iter().flat_map(|step| &step.exits) {
            if let QuestEvent::Reached(name) = &exit.on
                && !anchors.iter().any(|anchor| anchor.name == name.as_str())
                && !missing.contains(name)
            {
                missing.push(name.clone());
            }
        }
        missing
    }
}
