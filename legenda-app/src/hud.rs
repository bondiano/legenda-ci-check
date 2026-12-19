//! Надписи поверх игры, латиницей. До этапа 27 окно собирает HUD прямо из
//! ресурсов игры: ячейки внизу, окно диалога над ними, цель справа сверху,
//! уровень слева сверху. С этапа 27 узлы `bevy_ui` строятся по модели `Ui`:
//! панели по её прямоугольникам, окно разговора слоем `Modal` поверх `Hud`.
//! Оригиналы реплик и целей кириллицей окно печатает в терминал.
use bevy::prelude::*;
use legenda::Play;
#[cfg(feature = "stage-27")]
use legenda::{Panel, PanelId, Ui};

#[cfg(feature = "stage-20")]
use crate::names::translit;

/// Экран, в котором раскладывается HUD: 640 на 360, растёт вместе с окном.
#[cfg(not(feature = "stage-27"))]
const SCREEN: Vec2 = Vec2::new(640.0, 360.0);
#[cfg(feature = "stage-27")]
use legenda::SCREEN;

const FONT: f32 = 12.0;
#[cfg(not(feature = "stage-27"))]
const PANEL: Color = Color::srgba(0.08, 0.08, 0.12, 0.85);

pub fn plugin(app: &mut App) {
    app.add_systems(Update, scale_ui);
    #[cfg(not(feature = "stage-27"))]
    app.add_systems(Startup, spawn_hud)
        .add_systems(Update, show_slots.after(Play::Feedback));
    #[cfg(all(feature = "stage-20", not(feature = "stage-27")))]
    app.add_systems(Update, show_dialogue.after(Play::Feedback));
    #[cfg(all(feature = "stage-21", not(feature = "stage-27")))]
    app.add_systems(Update, show_goal.after(Play::Feedback));
    #[cfg(all(feature = "stage-23", not(feature = "stage-27")))]
    app.add_systems(Update, show_level.after(Play::Feedback));
    #[cfg(feature = "stage-20")]
    app.add_systems(Update, print_dialogue.after(Play::Feedback));
    #[cfg(feature = "stage-21")]
    app.add_systems(Update, print_goal.after(Play::Feedback));
    #[cfg(feature = "stage-27")]
    app.add_systems(
        Update,
        (draw_panels, fill_panels).chain().after(Play::Feedback),
    );
}

/// `UiScale` умножает все `Val::Px`: HUD в 640 на 360 растягивается на окно
/// по меньшей стороне, чтобы у широкого окна нижние панели не ушли за край.
fn scale_ui(windows: Query<&Window>, mut scale: ResMut<UiScale>) {
    if let Some(window) = windows.iter().next() {
        let next = (window.width() / SCREEN.x).min(window.height() / SCREEN.y);
        if scale.0 != next {
            scale.0 = next;
        }
    }
}

/// Полоса ячеек одной строкой: `MUSHROOM 1  KEY 1`.
fn slot_line<'a>(stacks: impl Iterator<Item = (&'a str, u32)>) -> String {
    stacks
        .map(|(id, count)| format!("{} {count}", crate::names::item(id).0))
        .collect::<Vec<_>>()
        .join("  ")
}

/// Открытый разговор: кто, что сказал и доступные ответы, по которым считает
/// номер `choose_reply`.
#[cfg(feature = "stage-20")]
fn talk(
    conversation: &legenda::Conversation,
    story: &legenda::Story,
) -> Option<(String, String, Vec<String>)> {
    let talk = conversation.0.as_ref()?;
    let dialogue = story.chapter.dialogues.get(&talk.speaker)?;
    let node = dialogue.node(&talk.run.node)?;
    let choices = dialogue
        .available(&talk.run, &story.qualities)
        .into_iter()
        .map(|choice| choice.text.clone())
        .collect();
    Some((node.speaker.clone(), node.text.clone(), choices))
}

/// Окно диалога латиницей: имя, реплика и ответы под своими цифрами.
#[cfg(feature = "stage-20")]
fn dialogue_text(speaker: &str, text: &str, choices: &[String]) -> String {
    let mut lines = vec![translit(speaker).to_uppercase(), translit(text)];
    lines.extend(
        choices
            .iter()
            .enumerate()
            .map(|(index, choice)| format!("{}. {}", index + 1, translit(choice))),
    );
    if choices.is_empty() {
        lines.push("E".to_string());
    }
    lines.join("\n")
}

#[cfg(feature = "stage-20")]
fn print_dialogue(
    conversation: Res<legenda::Conversation>,
    story: Res<legenda::Story>,
    mut last: Local<Option<(String, String, Vec<String>)>>,
) {
    let view = talk(&conversation, &story);
    if *last != view {
        if let Some((speaker, text, choices)) = &view {
            info!("{speaker}: {text}");
            for (index, choice) in choices.iter().enumerate() {
                info!("  {}. {choice}", index + 1);
            }
        }
        *last = view;
    }
}

#[cfg(feature = "stage-21")]
fn print_goal(log: Res<legenda::QuestLog>, mut last: Local<Option<String>>) {
    let goal = log.goal().map(str::to_string);
    if *last != goal {
        if let Some(goal) = &goal {
            info!("цель: {goal}");
        }
        *last = goal;
    }
}

#[cfg(not(feature = "stage-27"))]
fn text(line: &str) -> (Text, TextFont, TextColor) {
    (
        Text::new(line),
        TextFont::from_font_size(FONT),
        TextColor(Color::srgb(0.95, 0.93, 0.85)),
    )
}

fn replace(text: &mut Text, line: String) {
    if text.0 != line {
        text.0 = line;
    }
}

#[cfg(not(feature = "stage-27"))]
#[derive(Component)]
struct Slots;

#[cfg(all(feature = "stage-20", not(feature = "stage-27")))]
#[derive(Component)]
struct DialogueBox;

#[cfg(all(feature = "stage-21", not(feature = "stage-27")))]
#[derive(Component)]
struct Goal;

#[cfg(all(feature = "stage-23", not(feature = "stage-27")))]
#[derive(Component)]
struct LevelText;

#[cfg(all(feature = "stage-23", not(feature = "stage-27")))]
#[derive(Component)]
struct XpFill;

#[cfg(not(feature = "stage-27"))]
fn panel(left: f32, top: f32, width: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(left),
        top: Val::Px(top),
        width: Val::Px(width),
        padding: UiRect::all(Val::Px(2.0)),
        ..default()
    }
}

/// Ячейки внизу посередине, окно диалога над ними, цель справа сверху,
/// уровень с полоской опыта слева сверху.
#[cfg(not(feature = "stage-27"))]
fn spawn_hud(mut commands: Commands) {
    let slots = 32.0 * legenda::INVENTORY_SLOTS as f32;
    commands.spawn((
        Slots,
        text(""),
        Node {
            height: Val::Px(32.0),
            ..panel((SCREEN.x - slots) / 2.0, SCREEN.y - 40.0, slots)
        },
        BackgroundColor(PANEL),
    ));
    #[cfg(feature = "stage-20")]
    commands.spawn((
        DialogueBox,
        text(""),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(8.0),
            right: Val::Px(8.0),
            bottom: Val::Px(44.0),
            padding: UiRect::all(Val::Px(8.0)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(PANEL),
    ));
    #[cfg(feature = "stage-21")]
    commands.spawn((
        Goal,
        text(""),
        Node {
            display: Display::None,
            ..panel(SCREEN.x - 264.0, 8.0, 256.0)
        },
        BackgroundColor(PANEL),
    ));
    #[cfg(feature = "stage-23")]
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                ..panel(8.0, 8.0, 128.0)
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|stats| {
            stats.spawn((LevelText, text("LV 1")));
            stats
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(4.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.15, 0.25)),
                ))
                .with_child((
                    XpFill,
                    Node {
                        width: Val::Percent(0.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.35, 0.6, 1.0)),
                ));
        });
}

#[cfg(not(feature = "stage-27"))]
fn show_slots(inventory: Res<legenda::Inventory>, mut slots: Query<&mut Text, With<Slots>>) {
    let stacks = inventory.stacks.iter();
    let line = slot_line(stacks.map(|stack| (stack.item.as_str(), stack.count)));
    for mut text in &mut slots {
        replace(&mut text, line.clone());
    }
}

#[cfg(all(feature = "stage-20", not(feature = "stage-27")))]
fn show_dialogue(
    conversation: Res<legenda::Conversation>,
    story: Res<legenda::Story>,
    mut boxes: Query<(&mut Text, &mut Node), With<DialogueBox>>,
) {
    let view = talk(&conversation, &story);
    for (mut text, mut node) in &mut boxes {
        let display = match view {
            Some(_) => Display::Flex,
            None => Display::None,
        };
        if node.display != display {
            node.display = display;
        }
        if let Some((speaker, line, choices)) = &view {
            replace(&mut text, dialogue_text(speaker, line, choices));
        }
    }
}

#[cfg(all(feature = "stage-21", not(feature = "stage-27")))]
fn show_goal(log: Res<legenda::QuestLog>, mut goals: Query<(&mut Text, &mut Node), With<Goal>>) {
    let goal = log.goal().map(translit);
    for (mut text, mut node) in &mut goals {
        let display = match goal {
            Some(_) => Display::Flex,
            None => Display::None,
        };
        if node.display != display {
            node.display = display;
        }
        replace(&mut text, goal.clone().unwrap_or_default());
    }
}

/// `LV` и доля пути от порога своего уровня до порога следующего.
#[cfg(all(feature = "stage-23", not(feature = "stage-27")))]
fn show_level(
    heroes: Query<&legenda::Level, With<legenda::Hero>>,
    mut texts: Query<&mut Text, With<LevelText>>,
    mut fills: Query<&mut Node, With<XpFill>>,
) {
    let Some(level) = heroes.iter().next() else {
        return;
    };
    let from = legenda::xp_threshold(level.level);
    let to = legenda::xp_threshold(level.level + 1);
    let share = level.xp.saturating_sub(from) as f32 / to.saturating_sub(from).max(1) as f32;
    for mut text in &mut texts {
        replace(&mut text, format!("LV {}", level.level));
    }
    let width = Val::Percent(100.0 * share.min(1.0));
    for mut fill in &mut fills {
        if fill.width != width {
            fill.width = width;
        }
    }
}

/// Узел панели модели: окно пишет в него текст по `PanelId`.
#[cfg(feature = "stage-27")]
#[derive(Component)]
struct PanelNode(PanelId);

#[cfg(feature = "stage-27")]
fn draw_panels(
    mut commands: Commands,
    ui: Res<Ui>,
    mut drawn: Local<Vec<Panel>>,
    old: Query<Entity, With<PanelNode>>,
) {
    if *drawn == ui.panels {
        return; // раскладка та же, узлы на месте
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    for panel in &ui.panels {
        let size = panel.max - panel.min;
        commands.spawn((
            PanelNode(panel.id),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(panel.min.x),
                top: Val::Px(panel.min.y),
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                padding: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            GlobalZIndex(panel.layer.z() as i32),
            BackgroundColor(Color::srgba(0.08, 0.08, 0.12, 0.85)),
            Text::default(),
            TextFont::from_font_size(FONT),
        ));
    }
    *drawn = ui.panels.clone();
}

#[cfg(feature = "stage-27")]
fn fill_panels(ui: Res<Ui>, mut panels: Query<(&PanelNode, &mut Text)>) {
    let hud = &ui.hud;
    for (panel, mut text) in &mut panels {
        let line = match panel.0 {
            PanelId::Health => format!("HP {}/{}", hud.hp.0, hud.hp.1),
            PanelId::Experience => format!("LV {}  XP {}/{}", hud.level, hud.xp.0, hud.xp.1),
            PanelId::Goal => hud.goal.as_deref().map(translit).unwrap_or_default(),
            PanelId::Slots => slot_line(hud.slots.iter().map(|(id, count)| (id.as_str(), *count))),
            PanelId::Dialogue => ui
                .dialogue
                .as_ref()
                .map(|view| dialogue_text(&view.speaker, &view.text, &view.choices))
                .unwrap_or_default(),
        };
        replace(&mut text, line);
    }
}
