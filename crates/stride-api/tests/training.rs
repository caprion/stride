//! The training block a plan session carries: the gym work and the
//! plyometric work.
//!
//! Four rules the whole file is about:
//!
//! * **the block is read out of the plan file's own column**, and the rig
//!   resolves it against the athlete's own blocks;
//! * **a block the rig does not hold is not invented** — the answer says
//!   so, in the rig's own words;
//! * **the block rides beside the run** and never replaces the session's
//!   own words;
//! * **the placement is a fact about the plan**, not a verdict on the
//!   athlete.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use serde_json::Value;

/// The sessions of an answer.
fn sessions<'a>(body: &'a Value, name: &str) -> &'a Vec<Value> {
    match body.get(name).and_then(|value| value.as_array()) {
        Some(items) => items,
        None => panic!("{name} is not an array"),
    }
}

/// A plan file with a training block on one of its days.
///
/// The shape is the one the plan maker writes: the title carries the kind,
/// and the block rides in its own column.
fn plan_with_a_block(block: &str) -> String {
    format!(
        "Date,Title,Details,Distance (km),Block\n\
         2026-05-12,Quality session - 4 x 6 min at subthreshold pace,1 min recovery jog,8,{block}\n\
         2026-05-13,Easy run,HR up to 150,6,\n"
    )
}

/// The session of a day, in an answer.
fn session_of<'a>(body: &'a Value, date: &str) -> &'a Value {
    sessions(body, "sessions")
        .iter()
        .find(|session| session["date"].as_str() == Some(date))
        .expect("the day is in the week")
}

/// The import of a plan file.
fn import(harness: &common::Harness, block: &str) {
    let content = plan_with_a_block(block).replace('\n', "\\n");
    let body = harness.post(
        "/plan/import",
        &format!("{{\"format\":\"csv\",\"content\":\"{content}\"}}"),
    );
    assert_eq!(body["imported"].as_bool(), Some(true));
}

#[test]
fn a_plan_file_names_the_block_the_day_carries() {
    let harness = common::Harness::empty("training-block-import");
    import(&harness, "legs");

    let week = harness.ok_get("/plan/week?date=2026-05-12");
    let training = &session_of(&week, "2026-05-12")["training"];
    assert_eq!(training["id"].as_str(), Some("legs"));
    assert_eq!(training["name"].as_str(), Some("Legs"));
    assert_eq!(training["kind"].as_str(), Some("gym"));
    assert_eq!(training["day"].as_str(), Some("hard"));
    assert_eq!(training["minutes"].as_u64(), Some(35));
    assert!(training["missing"].is_null());
}

#[test]
fn a_day_with_no_block_carries_none() {
    let harness = common::Harness::empty("training-block-absent");
    import(&harness, "legs");

    let week = harness.ok_get("/plan/week?date=2026-05-13");
    assert!(session_of(&week, "2026-05-13")["training"].is_null());
}

#[test]
fn a_block_the_rig_does_not_hold_is_not_invented() {
    let harness = common::Harness::empty("training-block-unknown");
    import(&harness, "the-athlete-never-wrote-this");

    let week = harness.ok_get("/plan/week?date=2026-05-12");
    let training = &session_of(&week, "2026-05-12")["training"];
    assert_eq!(
        training["id"].as_str(),
        Some("the-athlete-never-wrote-this")
    );
    assert!(training["name"].is_null());
    let missing = training["missing"].as_str().unwrap_or_default();
    assert!(
        missing.contains("the-athlete-never-wrote-this"),
        "the line was {missing}"
    );
}

#[test]
fn the_gym_on_a_hard_day_is_placed_and_the_plyo_on_a_hard_day_is_not() {
    let harness = common::Harness::empty("training-block-placement");
    import(&harness, "plyo-a");

    // The plyometric block sits on a quality day, and the athlete's own
    // rule places it on an easy day.
    let week = harness.ok_get("/plan/week?date=2026-05-12");
    let placement = session_of(&week, "2026-05-12")["training"]["placement"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(
        placement.contains("an easy day"),
        "the line was {placement}"
    );
}

#[test]
fn the_block_rides_beside_the_run_and_never_replaces_it() {
    let harness = common::Harness::empty("training-block-beside");
    import(&harness, "legs");

    let week = harness.ok_get("/plan/week?date=2026-05-12");
    let session = session_of(&week, "2026-05-12");
    // The session's own sentence is still the session's own.
    let sentence = session["sentence"].as_str().unwrap_or_default();
    assert!(sentence.contains("8 km"), "the sentence was {sentence}");
    assert!(sentence.contains("quality"), "the sentence was {sentence}");
    // And the block's movements are there beside it.
    let exercises = session["training"]["exercises"]
        .as_array()
        .map(|items| items.len())
        .unwrap_or_default();
    assert_eq!(exercises, 5);
}
