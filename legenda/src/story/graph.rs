//! Граф истории: узлы и выборы между ними. Граф не знает, что лежит в узле,
//! реплика, шаг квеста или сцена главы. Он отвечает на три вопроса: куда можно
//! попасть от старта, откуда можно дойти до финала и через какие узлы проходит
//! каждый путь к финалу.
use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

/// Узел истории: имя, куда ведут его выборы и можно ли на нём закончить.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoryNode {
    pub id: String,
    #[serde(default)]
    pub next: Vec<String>,
    #[serde(default)]
    pub ending: bool,
}

impl StoryNode {
    /// Узел с выходами `next`, не финал.
    pub fn new(id: &str, next: &[&str]) -> Self {
        Self {
            id: id.to_string(),
            next: next.iter().map(|to| to.to_string()).collect(),
            ending: false,
        }
    }

    /// Финал без выходов.
    pub fn end(id: &str) -> Self {
        Self {
            ending: true,
            ..Self::new(id, &[])
        }
    }
}

/// Граф истории: имя стартового узла и узлы по порядку. Порядок узлов это
/// порядок всех ответов анализа.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoryGraph {
    pub start: String,
    pub nodes: Vec<StoryNode>,
}

/// Ошибка устройства графа: такой граф нельзя исполнять.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphError {
    /// Второй узел с уже занятым именем.
    Duplicate(String),
    /// Стартового узла нет среди узлов.
    NoStart(String),
    /// Выбор ведёт в узел, которого нет.
    Broken { from: String, to: String },
}

/// Что не так с историей, которая устроена правильно.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphReport {
    /// Узлы, до которых не дойти от старта.
    pub unreachable: Vec<String>,
    /// Тупики: узлы, до которых дойти можно, а дойти от них до финала нельзя.
    pub dead_ends: Vec<String>,
}

impl GraphReport {
    /// История без недостижимых узлов и без тупиков.
    pub fn is_sound(&self) -> bool {
        self.unreachable.is_empty() && self.dead_ends.is_empty()
    }
}

impl StoryGraph {
    /// Номер первого узла с этим именем.
    pub fn position(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|node| node.id == id)
    }

    /// Имена финалов по порядку узлов.
    pub fn endings(&self) -> Vec<String> {
        self.nodes
            .iter()
            .filter(|node| node.ending)
            .map(|node| node.id.clone())
            .collect()
    }
}

impl StoryGraph {
    /// Устройство графа, по порядку: повтор имени (второй узел с занятым
    /// именем), старт среди узлов, потом выходы каждого узла по порядку узлов
    /// и выходов. Первая найденная беда это ошибка.
    pub fn validate(&self) -> Result<(), GraphError> {
        for (index, node) in self.nodes.iter().enumerate() {
            if self.nodes[..index].iter().any(|seen| seen.id == node.id) {
                return Err(GraphError::Duplicate(node.id.clone()));
            }
        }
        if self.position(&self.start).is_none() {
            return Err(GraphError::NoStart(self.start.clone()));
        }
        for node in &self.nodes {
            if let Some(to) = node.next.iter().find(|to| self.position(to).is_none()) {
                return Err(GraphError::Broken {
                    from: node.id.clone(),
                    to: to.clone(),
                });
            }
        }
        Ok(())
    }

    /// Обход в ширину от старта по выходам, не заходя в узел `skip`.
    fn reach(&self, skip: Option<usize>) -> Vec<bool> {
        let mut seen = vec![false; self.nodes.len()];
        let Some(start) = self
            .position(&self.start)
            .filter(|&start| Some(start) != skip)
        else {
            return seen;
        };
        seen[start] = true;
        let mut queue = VecDeque::from([start]);
        while let Some(index) = queue.pop_front() {
            for to in &self.nodes[index].next {
                if let Some(next) = self.position(to)
                    && !seen[next]
                    && Some(next) != skip
                {
                    seen[next] = true;
                    queue.push_back(next);
                }
            }
        }
        seen
    }

    /// Куда можно попасть от старта: `true` по номеру узла. Выход в
    /// несуществующий узел пропускается, без старта не достижимо ничего.
    pub fn reachable(&self) -> Vec<bool> {
        self.reach(None)
    }

    /// Откуда можно дойти до финала: финал сам и узлы, у которых есть выход в
    /// такой узел.
    pub fn finishable(&self) -> Vec<bool> {
        let mut done: Vec<bool> = self.nodes.iter().map(|node| node.ending).collect();
        let mut changed = true;
        while changed {
            changed = false;
            for (index, node) in self.nodes.iter().enumerate() {
                if !done[index]
                    && node
                        .next
                        .iter()
                        .any(|to| self.position(to).is_some_and(|next| done[next]))
                {
                    done[index] = true;
                    changed = true;
                }
            }
        }
        done
    }

    /// Недостижимые узлы и тупики по порядку узлов.
    pub fn report(&self) -> GraphReport {
        let (reachable, finishable) = (self.reachable(), self.finishable());
        let pick = |keep: &dyn Fn(usize) -> bool| -> Vec<String> {
            (0..self.nodes.len())
                .filter(|&index| keep(index))
                .map(|index| self.nodes[index].id.clone())
                .collect()
        };
        GraphReport {
            unreachable: pick(&|index| !reachable[index]),
            dead_ends: pick(&|index| reachable[index] && !finishable[index]),
        }
    }

    /// Горлышки: достижимые узлы, кроме старта и финалов, без которых от
    /// старта не дойти ни до одного финала. По порядку узлов; если финал
    /// недостижим и так, горлышек нет.
    pub fn bottlenecks(&self) -> Vec<String> {
        let reaches_end = |seen: &[bool]| {
            self.nodes
                .iter()
                .zip(seen)
                .any(|(node, &seen)| seen && node.ending)
        };
        let reachable = self.reachable();
        if !reaches_end(&reachable) {
            return Vec::new();
        }
        let start = self.position(&self.start);
        self.nodes
            .iter()
            .enumerate()
            .filter(|&(index, node)| {
                reachable[index]
                    && Some(index) != start
                    && !node.ending
                    && !reaches_end(&self.reach(Some(index)))
            })
            .map(|(_, node)| node.id.clone())
            .collect()
    }
}
