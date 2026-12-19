//! Глава «Легенды»: квест, диалоги собеседников, реплики NPC и прохождения в
//! одном RON. Проверка главы собирает всё, что умеет движок: граф квеста без
//! тупиков, развилку на три ветки с горлышком, ориентиры мира, диалог у
//! каждого собеседника и прохождения, которые кончаются своими исходами.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    Anchor, Bark, Dialogue, DialogueError, Outcome, Qualities, Quest, QuestError, QuestEvent,
    QuestState, QuestStatus, StoryGraph,
};

/// Прохождение: качества героя, события мира по порядку и исход, которым
/// квест обязан кончиться.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Playthrough {
    pub name: String,
    #[serde(default)]
    pub qualities: Qualities,
    pub events: Vec<QuestEvent>,
    pub outcome: Outcome,
}

/// Глава: квест, диалог на каждое имя из `Talked`, реплики NPC и
/// прохождения.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapter {
    pub title: String,
    pub quest: Quest,
    #[serde(default)]
    pub dialogues: BTreeMap<String, Dialogue>,
    #[serde(default)]
    pub barks: Vec<Bark>,
    #[serde(default)]
    pub playthroughs: Vec<Playthrough>,
}

/// Глава, которую пишет автор: `src/story/chapter.ron`.
pub const CHAPTER: &str = include_str!("chapter.ron");

/// Что не так с главой.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChapterProblem {
    /// Квест не прошёл `validate`; дальше глава не проверяется.
    Quest(QuestError),
    /// Шаг, до которого не дойти от старта.
    Unreachable(String),
    /// Шаг, от которого не дойти ни до одного финала.
    DeadEnd(String),
    /// Нет шага, чьи переходы ведут в три разных шага.
    NoFork,
    /// Ветки после развилки не сходятся в горлышке.
    NoBottleneck,
    /// Квест идёт к ориентиру, которого нет в мире.
    UnknownAnchor(String),
    /// С персонажем из `Talked` нечего обсудить: диалога нет.
    Silent(String),
    /// Граф диалога устроен неправильно: имя собеседника и ошибка.
    Dialogue(String, DialogueError),
    /// Реплика диалога, от которой разговор не кончится: собеседник и узел.
    DialogueDeadEnd(String, String),
    /// Прохождение кончилось не тем исходом.
    WrongOutcome(String),
}

/// Глава из RON; ошибка это текст ошибки RON. Проверку делает `review`.
pub fn parse_chapter(text: &str) -> Result<Chapter, String> {
    ron::from_str(text).map_err(|error| error.to_string())
}

/// Прохождение квеста: `begin`, потом `handle` каждого события с качествами
/// прохождения.
pub fn play(quest: &Quest, run: &Playthrough) -> QuestState {
    let mut state = quest.begin();
    for event in &run.events {
        quest.handle(&mut state, event, &run.qualities);
    }
    state
}

/// Куда можно попасть из шага `from`: тот же обход, старт другой.
fn reachable_from(graph: &StoryGraph, from: &str) -> Vec<bool> {
    StoryGraph {
        start: from.to_string(),
        nodes: graph.nodes.clone(),
    }
    .reachable()
}

/// Разные шаги, в которые ведут переходы шага, по порядку первого появления.
fn targets(quest: &Quest, index: usize) -> Vec<&str> {
    let mut targets: Vec<&str> = Vec::new();
    for exit in &quest.steps[index].exits {
        if !targets.contains(&exit.to.as_str()) {
            targets.push(&exit.to);
        }
    }
    targets
}

/// Проверка главы по порядку, все беды списком; пустой список это глава,
/// которую можно играть.
pub fn review(chapter: &Chapter, anchors: &[Anchor]) -> Vec<ChapterProblem> {
    let quest = &chapter.quest;
    if let Err(error) = quest.validate() {
        return vec![ChapterProblem::Quest(error)];
    }
    let graph = quest.graph();
    let report = graph.report();
    let mut problems: Vec<ChapterProblem> = report
        .unreachable
        .into_iter()
        .map(ChapterProblem::Unreachable)
        .chain(report.dead_ends.into_iter().map(ChapterProblem::DeadEnd))
        .collect();

    let reachable = graph.reachable();
    let fork =
        (0..quest.steps.len()).find(|&index| reachable[index] && targets(quest, index).len() >= 3);
    match fork {
        None => problems.push(ChapterProblem::NoFork),
        Some(fork) => {
            let branches: Vec<Vec<bool>> = targets(quest, fork)
                .into_iter()
                .map(|branch| reachable_from(&graph, branch))
                .collect();
            let joined = graph.bottlenecks().iter().any(|neck| {
                graph
                    .position(neck)
                    .is_some_and(|neck| branches.iter().all(|seen| seen[neck]))
            });
            if !joined {
                problems.push(ChapterProblem::NoBottleneck);
            }
        }
    }

    problems.extend(
        quest
            .missing_anchors(anchors)
            .into_iter()
            .map(ChapterProblem::UnknownAnchor),
    );

    let mut silent: Vec<String> = Vec::new();
    for exit in quest.steps.iter().flat_map(|step| &step.exits) {
        if let QuestEvent::Talked(name) = &exit.on
            && !chapter.dialogues.contains_key(name)
            && !silent.contains(name)
        {
            silent.push(name.clone());
        }
    }
    problems.extend(silent.into_iter().map(ChapterProblem::Silent));

    for (name, dialogue) in &chapter.dialogues {
        let graph = dialogue.graph();
        match graph.validate() {
            Err(error) => problems.push(ChapterProblem::Dialogue(
                name.clone(),
                DialogueError::Graph(error),
            )),
            Ok(()) => problems.extend(
                graph
                    .report()
                    .dead_ends
                    .into_iter()
                    .map(|node| ChapterProblem::DialogueDeadEnd(name.clone(), node)),
            ),
        }
    }

    for run in &chapter.playthroughs {
        let expected = match run.outcome {
            Outcome::Completed => QuestStatus::Completed,
            Outcome::Failed => QuestStatus::Failed,
        };
        if play(quest, run).status != expected {
            problems.push(ChapterProblem::WrongOutcome(run.name.clone()));
        }
    }
    problems
}
