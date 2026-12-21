//! The athlete's own training: the gym blocks, the plyometric blocks, and
//! the rules that place them.
//!
//! A block is **not** a session and **not** a plan. It is the **content**
//! the plan names: "legs", "upper", "plyo A". The plan says which block a
//! day carries; the block says what that work is.
//!
//! ## Why the rules live here
//!
//! The rig holds two kinds of rule. The **methods' own** rules are read from
//! the books with their chapters, and they live in `method_rules.json`. The
//! **athlete's own** rules — where the gym goes, where the plyo goes, and
//! how far apart two gym days sit — are in no book, so they are not in the
//! methods' file. They live here, beside the blocks they place.
//!
//! The plan maker reads this same file, so the plan and the app cannot
//! disagree about where a block belongs.
//!
//! ## What is not here
//!
//! **A block the rig does not hold is a block that is not invented.** A plan
//! may name a block this file does not carry; the reading then says so in the
//! rig's own words, and the session keeps its own words. The rig never
//! guesses what a missing block was.

use std::sync::OnceLock;

use crate::plan_bases::json::{Reader, Value};

/// The canonical copy of the blocks and their rules, inside the crate.
const TRAINING_JSON: &str = include_str!("training.json");

/// What kind of training a block is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainingKind {
    /// The gym work: the weights and the machines.
    Gym,
    /// The plyometric work: the hops and the jumps.
    Plyo,
}

impl TrainingKind {
    /// The kind's own word, as the rig prints it.
    pub fn word(self) -> String {
        let id = match self {
            TrainingKind::Gym => "plan.training.kind.gym",
            TrainingKind::Plyo => "plan.training.kind.plyo",
        };
        crate::strings::text(id).unwrap_or_default().to_string()
    }

    /// The kind's key: the name it travels under.
    pub fn key(self) -> &'static str {
        match self {
            TrainingKind::Gym => "gym",
            TrainingKind::Plyo => "plyo",
        }
    }
}

/// The kind of day a block belongs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainingDay {
    /// A hard day: the threshold day, the X day, the long run.
    Hard,
    /// An easy day: the recovery run, the easy run.
    Easy,
}

impl TrainingDay {
    /// The day's own word, as the rig prints it: "a hard day".
    pub fn word(self) -> String {
        let id = match self {
            TrainingDay::Hard => "plan.training.day.hard",
            TrainingDay::Easy => "plan.training.day.easy",
        };
        crate::strings::text(id).unwrap_or_default().to_string()
    }

    /// The day's key: the name it travels under.
    pub fn key(self) -> &'static str {
        match self {
            TrainingDay::Hard => "hard",
            TrainingDay::Easy => "easy",
        }
    }
}

/// One movement in a block.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockExercise {
    /// The movement's own name, in the athlete's words.
    pub name: String,
    /// How many sets of it.
    pub sets: u32,
    /// What one set is, in the athlete's words: "8 each side", "40 seconds".
    pub reps: String,
    /// The load: "RPE 7", "bodyweight", "light band".
    pub load: String,
}

impl BlockExercise {
    /// The movement as the rig prints it: "Deadlift — 3 × 5, RPE 7".
    pub fn line(&self) -> String {
        let sets = self.sets.to_string();
        crate::strings::render(
            "plan.training.exercise",
            &[
                ("name", &self.name),
                ("sets", &sets),
                ("reps", &self.reps),
                ("load", &self.load),
            ],
        )
        .unwrap_or_default()
    }
}

/// A block of training: the gym work or the plyometric work.
#[derive(Clone, Debug, PartialEq)]
pub struct TrainingBlock {
    /// The block's own id — the name a plan uses to carry it.
    pub id: String,
    /// The block's own name, in the athlete's words.
    pub name: String,
    /// What kind of training it is.
    pub kind: TrainingKind,
    /// The kind of day it belongs on.
    pub day: TrainingDay,
    /// How long it takes, in minutes.
    pub minutes: u32,
    /// When the block sits against the run: "after the run", "before the
    /// run".
    pub when: String,
    /// The athlete's own note about it.
    pub guidance: String,
    /// Its movements, in the order the athlete wrote them.
    pub exercises: Vec<BlockExercise>,
}

impl TrainingBlock {
    /// The block as the rig prints it: "Legs — 35 minutes".
    pub fn line(&self) -> String {
        let minutes = self.minutes.to_string();
        crate::strings::render(
            "plan.training.block",
            &[("name", &self.name), ("minutes", &minutes)],
        )
        .unwrap_or_default()
    }
}

/// A rule that places a block.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacementRule {
    /// The stable name the rule is read by.
    pub id: String,
    /// Where the rule is printed.
    pub citation: String,
    /// What the rule is about, in the athlete's own terms.
    pub about: String,
    /// The kind of day the rule places a block on, when it names one.
    pub day: Option<TrainingDay>,
    /// The fewest days between two blocks of this kind, when the rule names
    /// one.
    pub min_days: Option<usize>,
}

/// The blocks, in the order the file lists them.
static CATALOGUE: OnceLock<Vec<TrainingBlock>> = OnceLock::new();
/// The placement rules, in the order the file lists them.
static RULES: OnceLock<Vec<PlacementRule>> = OnceLock::new();

/// The athlete's blocks: the gym work and the plyometric work.
pub fn catalogue() -> &'static [TrainingBlock] {
    CATALOGUE
        .get_or_init(|| read_blocks(TRAINING_JSON))
        .as_slice()
}

/// The block with this id, when the rig holds one.
pub fn block(id: &str) -> Option<&'static TrainingBlock> {
    catalogue().iter().find(|block| block.id == id)
}

/// The rules that place the blocks.
pub fn rules() -> &'static [PlacementRule] {
    RULES.get_or_init(|| read_rules(TRAINING_JSON)).as_slice()
}

/// The rule with this id, when there is one.
pub fn rule(id: &str) -> Option<&'static PlacementRule> {
    rules().iter().find(|rule| rule.id == id)
}

/// The rule that places a kind of block, when there is one.
///
/// The gym rule places the gym work; the plyometric rule places the
/// plyometric work. A kind with no rule is a kind the athlete did not
/// place, and the rig says nothing about it.
pub fn placement_of(kind: TrainingKind) -> Option<&'static PlacementRule> {
    let id = match kind {
        TrainingKind::Gym => "athlete.gym_day",
        TrainingKind::Plyo => "athlete.plyo_day",
    };
    rule(id)
}

/// The rule that spaces two blocks of a kind apart, when there is one.
pub fn spacing_of(kind: TrainingKind) -> Option<&'static PlacementRule> {
    let id = match kind {
        TrainingKind::Gym => "athlete.gym_spacing",
        TrainingKind::Plyo => "athlete.plyo_spacing",
    };
    rule(id)
}

/// A block, read for the athlete who will do it.
///
/// `None` when the rig holds no block by that id: the rig does not invent
/// one, and the caller says so in the rig's own words.
pub fn reading(id: &str) -> Option<TrainingReading> {
    block(id).map(|block| TrainingReading {
        id: block.id.clone(),
        name: block.name.clone(),
        kind: block.kind.word(),
        kind_key: block.kind.key().to_string(),
        day: block.day.word(),
        day_key: block.day.key().to_string(),
        minutes: block.minutes,
        when: block.when.clone(),
        guidance: block.guidance.clone(),
        exercises: block.exercises.clone(),
    })
}

/// A block, read for the app.
#[derive(Clone, Debug, PartialEq)]
pub struct TrainingReading {
    /// The block's own id.
    pub id: String,
    /// The block's own name.
    pub name: String,
    /// What kind of training it is, in the rig's words.
    pub kind: String,
    /// The kind's key: the name it travels under.
    pub kind_key: String,
    /// The kind of day it belongs on, in the rig's words.
    pub day: String,
    /// The day's key: the name it travels under.
    pub day_key: String,
    /// How long it takes, in minutes.
    pub minutes: u32,
    /// When the block sits against the run.
    pub when: String,
    /// The athlete's own note about it.
    pub guidance: String,
    /// Its movements.
    pub exercises: Vec<BlockExercise>,
}

impl TrainingReading {
    /// The block as the rig prints it: "Legs — 35 minutes".
    pub fn line(&self) -> String {
        let minutes = self.minutes.to_string();
        crate::strings::render(
            "plan.training.block",
            &[("name", &self.name), ("minutes", &minutes)],
        )
        .unwrap_or_default()
    }
}

/// The rig's own words for a block the rig does not hold.
pub fn missing_line(id: &str) -> String {
    crate::strings::render("plan.training.unknown", &[("block", id)]).unwrap_or_default()
}

/// Where a block sits against the day it is on.
///
/// **A fact about the plan, not a verdict on the athlete.** It names the
/// rule, the citation and the day the block was put on, and it stops there.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
    /// The block the reading is about.
    pub id: String,
    /// Whether the block is on a day of its own kind.
    pub placed: bool,
    /// The rule it was read against.
    pub rule: &'static PlacementRule,
    /// What the rig says about it.
    pub line: String,
}

/// Read a block against the day it sits on.
///
/// `None` when the rig holds no block by that id: there is nothing to
/// place, and the rig does not invent a block to place.
pub fn check_placement(block_id: &str, day: Option<TrainingDay>) -> Option<Placement> {
    let block = block(block_id)?;
    let rule = placement_of(block.kind)?;
    let wanted = rule.day;
    let placed = match (wanted, day) {
        (Some(wanted), Some(actual)) => wanted == actual,
        // A day off, or a day the rig cannot call: the rule is not broken,
        // and the rig says nothing about it.
        (_, None) => true,
        (None, _) => true,
    };
    let line = match (placed, wanted, day) {
        (true, Some(wanted), Some(_)) => crate::strings::render(
            "plan.training.placed",
            &[("block", &block.name), ("day", &wanted.word())],
        ),
        (false, Some(wanted), Some(actual)) => crate::strings::render(
            "plan.training.misplaced",
            &[
                ("block", &block.name),
                ("day", &actual.word()),
                ("wanted", &wanted.word()),
            ],
        ),
        _ => None,
    };
    Some(Placement {
        id: block.id.clone(),
        placed,
        rule,
        line: line.unwrap_or_default(),
    })
}

/// The fewest days two blocks of a kind sit apart, when the athlete's own
/// rule names a number.
pub fn min_days_between(kind: TrainingKind) -> Option<usize> {
    spacing_of(kind).and_then(|rule| rule.min_days)
}

/// Read two blocks of one kind against the spacing rule.
///
/// `None` when the athlete's own rule does not space that kind of block.
pub fn spacing_line(kind: TrainingKind, days_apart: i64) -> Option<String> {
    let rule = spacing_of(kind)?;
    let minimum = rule.min_days?;
    let days = days_apart.to_string();
    let minimum = minimum.to_string();
    crate::strings::render(
        "plan.training.spacing",
        &[("days", &days), ("minimum", &minimum)],
    )
}

// ------------------------------------------------------------- the reading

/// Read the blocks out of the file.
fn read_blocks(text: &str) -> Vec<TrainingBlock> {
    let document = match Reader::read(text) {
        Some(document) => document,
        None => return Vec::new(),
    };
    let blocks = match document.get("blocks").and_then(Value::as_array) {
        Some(blocks) => blocks,
        None => return Vec::new(),
    };
    blocks.iter().filter_map(read_block).collect()
}

/// Read one block out of the file.
fn read_block(value: &Value) -> Option<TrainingBlock> {
    let id = value.get("id")?.as_str()?.to_string();
    let name = value.get("name")?.as_str()?.to_string();
    let kind = match value.get("kind")?.as_str()? {
        "gym" => TrainingKind::Gym,
        "plyo" => TrainingKind::Plyo,
        _ => return None,
    };
    let day = match value.get("day")?.as_str()? {
        "hard" => TrainingDay::Hard,
        "easy" => TrainingDay::Easy,
        _ => return None,
    };
    let minutes = value.get("minutes").and_then(Value::as_f64).unwrap_or(0.0);
    let when = value
        .get("when")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let guidance = value
        .get("guidance")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let exercises = value
        .get("exercises")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(read_exercise).collect())
        .unwrap_or_default();
    Some(TrainingBlock {
        id,
        name,
        kind,
        day,
        minutes: if minutes.is_finite() && minutes > 0.0 {
            minutes as u32
        } else {
            0
        },
        when,
        guidance,
        exercises,
    })
}

/// Read one movement out of the file.
fn read_exercise(value: &Value) -> Option<BlockExercise> {
    let name = value.get("name")?.as_str()?.to_string();
    let sets = value.get("sets").and_then(Value::as_f64).unwrap_or(0.0);
    let reps = value
        .get("reps")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let load = value
        .get("load")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    Some(BlockExercise {
        name,
        sets: if sets.is_finite() && sets > 0.0 {
            sets as u32
        } else {
            0
        },
        reps,
        load,
    })
}

/// Read the rules out of the file.
fn read_rules(text: &str) -> Vec<PlacementRule> {
    let document = match Reader::read(text) {
        Some(document) => document,
        None => return Vec::new(),
    };
    let rules = match document.get("rules").and_then(Value::as_array) {
        Some(rules) => rules,
        None => return Vec::new(),
    };
    rules.iter().filter_map(read_rule).collect()
}

/// Read one rule out of the file.
fn read_rule(value: &Value) -> Option<PlacementRule> {
    let id = value.get("id")?.as_str()?.to_string();
    let citation = value
        .get("citation")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let about = value
        .get("about")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let day = match value.get("day").and_then(Value::as_str) {
        Some("hard") => Some(TrainingDay::Hard),
        Some("easy") => Some(TrainingDay::Easy),
        _ => None,
    };
    let min_days = value
        .get("min_days")
        .and_then(Value::as_f64)
        .filter(|days| days.is_finite() && *days > 0.0)
        .map(|days| days as usize);
    Some(PlacementRule {
        id,
        citation,
        about,
        day,
        min_days,
    })
}
