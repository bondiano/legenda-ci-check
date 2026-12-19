//! Диалог как данные. Реплики, выборы, условия и эффекты лежат в RON, а
//! интерпретатор только исполняет их: правка реплики не трогает код, а
//! сломанную ссылку ловит проверка графа до первого разговора.
use serde::{Deserialize, Serialize};

use crate::{Condition, Effect, GraphError, Qualities, StoryGraph, StoryNode, all_hold};

/// Вариант ответа: текст, куда ведёт, когда виден и что меняет.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub text: String,
    pub next: String,
    #[serde(default)]
    pub when: Vec<Condition>,
    #[serde(default)]
    pub effects: Vec<Effect>,
}

/// Реплика: кто говорит, что, что меняется при входе в узел и какие ответы
/// дальше. Узел без выборов заканчивает разговор.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueNode {
    pub id: String,
    pub speaker: String,
    pub text: String,
    #[serde(default)]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub choices: Vec<Choice>,
}

/// Диалог: стартовый узел и узлы по порядку.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dialogue {
    pub start: String,
    pub nodes: Vec<DialogueNode>,
}

/// Где сейчас разговор. Только имя узла: диалог и качества живут отдельно,
/// поэтому один диалог ведут сразу несколько разговоров.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueRun {
    pub node: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DialogueError {
    /// RON не разобрался: текст ошибки с местом в файле.
    Parse(String),
    /// Граф диалога устроен неправильно.
    Graph(GraphError),
    /// Разговор окончен: у узла нет выборов.
    Finished,
    /// Номер вне списка доступных выборов.
    NoChoice(usize),
}

impl Dialogue {
    /// Узел по имени.
    pub fn node(&self, id: &str) -> Option<&DialogueNode> {
        self.nodes.iter().find(|node| node.id == id)
    }

    /// Окончен ли разговор: узла нет или у него нет выборов.
    pub fn is_over(&self, run: &DialogueRun) -> bool {
        self.node(&run.node)
            .is_none_or(|node| node.choices.is_empty())
    }
}

impl Dialogue {
    /// Диалог из RON. Ошибка разбора это `Parse` с текстом ошибки RON;
    /// разобранный диалог проходит `graph().validate()`, ошибка графа это
    /// `Graph`.
    pub fn parse(text: &str) -> Result<Dialogue, DialogueError> {
        let dialogue: Dialogue =
            ron::from_str(text).map_err(|error| DialogueError::Parse(error.to_string()))?;
        dialogue.graph().validate().map_err(DialogueError::Graph)?;
        Ok(dialogue)
    }

    /// Граф диалога: узел на реплику, выходы это `next` выборов по порядку,
    /// финал это реплика без выборов. Условия выборов граф не читает.
    pub fn graph(&self) -> StoryGraph {
        StoryGraph {
            start: self.start.clone(),
            nodes: self
                .nodes
                .iter()
                .map(|node| StoryNode {
                    id: node.id.clone(),
                    next: node
                        .choices
                        .iter()
                        .map(|choice| choice.next.clone())
                        .collect(),
                    ending: node.choices.is_empty(),
                })
                .collect(),
        }
    }

    /// Начать разговор: эффекты стартовой реплики применяются по порядку.
    pub fn start(&self, qualities: &mut Qualities) -> DialogueRun {
        if let Some(node) = self.node(&self.start) {
            for effect in &node.effects {
                effect.apply(qualities);
            }
        }
        DialogueRun {
            node: self.start.clone(),
        }
    }

    /// Выборы текущей реплики, чьи условия выполнены, по порядку.
    pub fn available<'a>(&'a self, run: &DialogueRun, qualities: &Qualities) -> Vec<&'a Choice> {
        self.node(&run.node)
            .map(|node| {
                node.choices
                    .iter()
                    .filter(|choice| all_hold(&choice.when, qualities))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Выбрать `pick`-й из доступных выборов (с нуля). Окончен разговор: это
    /// `Finished`; номера нет среди доступных: `NoChoice(pick)`; в обоих
    /// случаях ничего не меняется. Иначе эффекты выбора по порядку, переход в
    /// `next` и эффекты новой реплики по порядку.
    pub fn choose(
        &self,
        run: &mut DialogueRun,
        pick: usize,
        qualities: &mut Qualities,
    ) -> Result<(), DialogueError> {
        if self.is_over(run) {
            return Err(DialogueError::Finished);
        }
        let choice = *self
            .available(run, qualities)
            .get(pick)
            .ok_or(DialogueError::NoChoice(pick))?;
        for effect in &choice.effects {
            effect.apply(qualities);
        }
        run.node = choice.next.clone();
        if let Some(node) = self.node(&run.node) {
            for effect in &node.effects {
                effect.apply(qualities);
            }
        }
        Ok(())
    }
}
