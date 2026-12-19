//! The plan: the block in force, the day, the week, the count and the
//! results — all of them on the core's engine.
//!
//! Two rules the whole file is about:
//!
//! * **a baseline is not a prescription.** It is inferred from the
//!   athlete's own history, and it never yields "not done".
//! * **an unrecognised session is unclassified**, never given a kind it did
//!   not have.

// The tests are allowed to panic and to expect: they are a separate crate,
// not a `#[cfg(test)]` module, so the lint configuration does not reach them.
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

/// A history of runs: enough for the engine to infer a usual week.
///
/// The engine needs eight weeks and twelve runs; a thinner history yields
/// no baseline, and it says so rather than inventing a week.
fn history(harness: &common::Harness) {
    let days = [
        ("2026-03-23", 10_000.0),
        ("2026-03-26", 8_000.0),
        ("2026-03-29", 12_000.0),
        ("2026-04-02", 10_000.0),
        ("2026-04-05", 9_000.0),
        ("2026-04-09", 14_000.0),
        ("2026-04-12", 11_000.0),
        ("2026-04-16", 7_000.0),
        ("2026-04-19", 10_500.0),
        ("2026-04-23", 13_000.0),
        ("2026-04-26", 12_500.0),
        ("2026-04-30", 9_500.0),
        ("2026-05-03", 10_000.0),
        ("2026-05-07", 15_000.0),
        ("2026-05-10", 11_000.0),
    ];
    for (index, (date, distance)) in days.iter().enumerate() {
        harness.write_run(common::run(
            &format!("a-run-{index}"),
            date,
            *distance,
            3_000.0,
        ));
    }
}

#[test]
fn with_no_plan_of_their_own_the_plan_is_the_baseline() {
    let harness = common::Harness::empty("plan-baseline");
    history(&harness);

    let body = harness.ok_get("/plan/current");
    assert_eq!(body["source"].as_str(), Some("baseline"));
    assert_eq!(body["is_baseline"].as_bool(), Some(true));
    assert_eq!(body["baseline_weeks"].as_u64(), Some(8));
    let block = body.get("block").expect("the baseline is a block");
    assert_eq!(block["source"].as_str(), Some("baseline"));
    assert_eq!(block["is_baseline"].as_bool(), Some(true));
    // The baseline is inferred: it is not a block in the store.
    assert!(block["id"].is_null());
}

#[test]
fn an_inferred_habit_is_not_a_daily_prescription_or_an_adherence_target() {
    let harness = common::Harness::empty("plan-baseline-insights");
    history(&harness);
    assert_eq!(
        harness.ok_get("/plan/current")["source"].as_str(),
        Some("baseline")
    );
    let today = harness.ok_get("/insights/today");
    assert!(today["planned"].is_null());
    assert!(today["options"].as_array().unwrap().is_empty());
    assert!(harness.ok_get("/insights/progress")["adherence"].is_null());
}

#[test]
fn a_plan_of_the_athletes_own_is_the_plan_in_force() {
    let harness = common::Harness::empty("plan-own");
    history(&harness);
    harness.write_plan(
        "My plan",
        "prescribed",
        &[
            ("2026-05-12", "easy", Some(10_000.0)),
            ("2026-05-13", "long", Some(20_000.0)),
        ],
    );

    let body = harness.ok_get("/plan/current");
    assert_eq!(body["source"].as_str(), Some("prescribed"));
    assert_eq!(body["is_baseline"].as_bool(), Some(false));
    assert!(body["baseline_weeks"].is_null());
    assert_eq!(body["block"]["name"].as_str(), Some("My plan"));
    assert_eq!(body["block"]["session_count"].as_u64(), Some(2));
}

#[test]
fn the_baseline_never_says_a_session_was_not_done() {
    let harness = common::Harness::empty("plan-baseline-not-done");
    history(&harness);

    let body = harness.ok_get("/plan/week");
    for session in sessions(&body, "sessions").iter() {
        let status = session["status"].as_str().unwrap_or_default();
        assert_ne!(status, "not_done", "a baseline said a session was not done");
    }
}

#[test]
fn the_week_carries_the_core_s_wording_and_whether_a_run_happened() {
    let harness = common::Harness::empty("plan-week");
    harness.write_run(common::run(
        "a-run-on-the-tenth",
        "2026-05-10",
        10_000.0,
        3_000.0,
    ));
    harness.write_plan(
        "My plan",
        "prescribed",
        &[
            ("2026-05-11", "easy", Some(10_000.0)),
            ("2026-05-12", "long", Some(20_000.0)),
        ],
    );

    let body = harness.ok_get("/plan/week");
    assert_eq!(body["source"].as_str(), Some("prescribed"));
    assert_eq!(body["week_start"].as_str(), Some("2026-05-11"));
    assert_eq!(body["week_end"].as_str(), Some("2026-05-17"));
    let sessions = sessions(&body, "sessions");
    assert_eq!(sessions.len(), 2);

    let first = &sessions[0];
    assert_eq!(first["date"].as_str(), Some("2026-05-11"));
    assert_eq!(first["session_type"].as_str(), Some("easy"));
    // The target is the core's own words, and the number beside it.
    assert_eq!(first["target"]["text"].as_str(), Some("10 km"));
    assert_eq!(first["target"]["raw"].as_f64(), Some(10_000.0));
    // The core's wording, and the core's label inside it.
    assert_eq!(
        first["sentence"].as_str(),
        Some("11 May 2026 — 10 km · easy")
    );
    // The eleventh was a Monday, and nothing was run on it.
    assert_eq!(first["status"].as_str(), Some("not_done"));
    assert!(first["actual"].is_null());

    let second = &sessions[1];
    assert_eq!(second["date"].as_str(), Some("2026-05-12"));
    assert_eq!(second["sentence"].as_str(), Some("Today — 20 km · long"));
    assert_eq!(second["status"].as_str(), Some("planned"));

    // The athlete's day is the api's day, and the app highlights it.
    assert_eq!(body["today"].as_str(), Some("2026-05-12"));

    // The counts are by status: the three add up to the week's sessions.
    let counts = body.get("counts").expect("the week carries its counts");
    let total = counts["done"].as_u64().unwrap_or_default()
        + counts["planned"].as_u64().unwrap_or_default()
        + counts["not_done"].as_u64().unwrap_or_default();
    assert_eq!(total, sessions.len() as u64);
    assert_eq!(counts["not_done"].as_u64(), Some(1));
    assert_eq!(
        body["adherence"]["planned"].as_u64(),
        Some(sessions.len() as u64)
    );
}

#[test]
fn the_day_carries_the_core_s_label_and_wording() {
    let harness = common::Harness::empty("plan-today");
    harness.write_plan(
        "My plan",
        "prescribed",
        &[("2026-05-12", "easy", Some(10_000.0))],
    );

    let body = harness.ok_get("/plan/today");
    assert_eq!(body["date"].as_str(), Some("2026-05-12"));
    let planned = body.get("session").expect("the day has a session");
    // The core's wording, and the core's label inside it.
    assert_eq!(planned["sentence"].as_str(), Some("Today — 10 km · easy"));
    assert_eq!(planned["source"].as_str(), Some("prescribed"));
    assert_eq!(planned["status"].as_str(), Some("planned"));
}

#[test]
fn the_sources_are_named_and_one_of_them_is_in_force() {
    let harness = common::Harness::empty("plan-sources");
    harness.write_plan(
        "My plan",
        "typed",
        &[("2026-05-12", "easy", Some(10_000.0))],
    );

    let body = harness.ok_get("/plan/sources");
    let sources = sessions(&body, "sources");
    assert_eq!(sources.len(), 3);
    let names: Vec<&str> = sources
        .iter()
        .map(|source| source["name"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(names, vec!["prescribed", "typed", "baseline"]);
    // The source in force is named, and it is the typed one.
    assert_eq!(body["active_source"].as_str(), Some("typed"));
    for source in sources.iter() {
        assert!(source["name"].is_string());
    }
}

#[test]
fn the_adherence_is_a_count_and_not_a_score() {
    let harness = common::Harness::empty("plan-adherence");
    harness.write_run(common::run("a-run", "2026-05-10", 10_000.0, 3_000.0));
    harness.write_plan(
        "My plan",
        "prescribed",
        &[
            ("2026-05-10", "easy", Some(10_000.0)),
            ("2026-05-11", "easy", Some(8_000.0)),
            ("2026-05-13", "easy", Some(12_000.0)),
        ],
    );

    let body = harness.ok_get("/plan/adherence");
    let count = body.get("adherence").expect("there is a count");
    assert_eq!(count["planned"].as_u64(), Some(3));
    assert_eq!(count["done"].as_u64(), Some(1));
    // The count is a count: there is no score and no percentage anywhere in
    // the answer.
    assert!(count.get("score").is_none());
    assert!(count.get("percentage").is_none());
}

#[test]
fn the_results_state_the_intent_the_actual_and_the_difference() {
    let harness = common::Harness::empty("plan-results");
    harness.write_run(common::run("a-run", "2026-05-10", 12_400.0, 3_500.0));
    harness.write_plan(
        "My plan",
        "prescribed",
        &[("2026-05-10", "easy", Some(10_000.0))],
    );

    let body = harness.ok_get("/plan/results");
    let results = sessions(&body, "results");
    assert_eq!(results.len(), 1);
    let result = &results[0];
    assert_eq!(result["date"].as_str(), Some("2026-05-10"));
    assert_eq!(result["target"]["text"].as_str(), Some("10 km"));
    assert_eq!(result["actual"]["text"].as_str(), Some("12.4 km"));
    // The difference is the core's statement, and it says nothing that is
    // good or bad.
    assert_eq!(
        result["difference"].as_str(),
        Some("2.4 km more than the 10 km target")
    );
}

#[test]
fn a_difference_within_ten_per_cent_is_not_stated() {
    let harness = common::Harness::empty("plan-results-small-gap");
    harness.write_run(common::run("a-run", "2026-05-10", 10_200.0, 3_000.0));
    harness.write_plan(
        "My plan",
        "prescribed",
        &[("2026-05-10", "easy", Some(10_000.0))],
    );

    let body = harness.ok_get("/plan/results");
    let results = sessions(&body, "results");
    assert!(results[0]["difference"].is_null());
}

#[test]
fn a_plan_the_athlete_typed_in_is_recorded_as_typed() {
    let harness = common::Harness::empty("plan-import-typed");
    let body = harness.post(
        "/plan/import",
        "{\"name\":\"My plan\",\"sessions\":[{\"date\":\"2026-05-12\",\"session_type\":\"easy\",\"target_distance_m\":10000}]}",
    );
    assert_eq!(body["imported"].as_bool(), Some(true));
    assert_eq!(body["sessions"].as_u64(), Some(1));
    assert!(body["block_id"].as_i64().is_some());

    // The source is recorded on the block.
    let current = harness.ok_get("/plan/current");
    assert_eq!(current["source"].as_str(), Some("typed"));
}

#[test]
fn a_plan_the_athlete_imported_is_recorded_as_prescribed() {
    let harness = common::Harness::empty("plan-import-prescribed");
    let body = harness.post(
        "/plan/import",
        "{\"name\":\"A coach's plan\",\"format\":\"csv\",\"content\":\"date,type,distance\\n2026-05-12,easy,10 km\\n2026-05-13,long,20 km\\n\"}",
    );
    assert_eq!(body["imported"].as_bool(), Some(true));
    assert_eq!(body["sessions"].as_u64(), Some(2));

    // The source is recorded on the block.
    let current = harness.ok_get("/plan/current");
    assert_eq!(current["source"].as_str(), Some("prescribed"));
    assert_eq!(current["block"]["name"].as_str(), Some("A coach's plan"));
}

#[test]
fn a_markdown_plan_is_read() {
    let harness = common::Harness::empty("plan-import-markdown");
    let body = harness.post(
        "/plan/import",
        "{\"format\":\"markdown\",\"content\":\"- 2026-05-12: easy 10 km\\n- 2026-05-13: long 20 km\\n\"}",
    );
    assert_eq!(body["imported"].as_bool(), Some(true));
    assert_eq!(body["sessions"].as_u64(), Some(2));

    let week = harness.ok_get("/plan/week");
    let sessions = sessions(&week, "sessions");
    assert_eq!(sessions[0]["session_type"].as_str(), Some("easy"));
    assert_eq!(sessions[0]["target"]["text"].as_str(), Some("10 km"));
    assert_eq!(sessions[1]["session_type"].as_str(), Some("long"));
}

#[test]
fn a_garmin_workout_schedule_is_read() {
    let harness = common::Harness::empty("plan-import-garmin");
    let body = harness.post(
        "/plan/import",
        "{\"format\":\"garmin_csv\",\"content\":\"Workout Name,Date,Distance\\nEasy Run 5K,2026-05-12,5\\nLong Run,2026-05-14,18\\n\"}",
    );
    assert_eq!(body["imported"].as_bool(), Some(true));
    assert_eq!(body["sessions"].as_u64(), Some(2));

    let week = harness.ok_get("/plan/week");
    let sessions = sessions(&week, "sessions");
    assert_eq!(sessions[0]["session_type"].as_str(), Some("easy"));
    assert_eq!(sessions[0]["target"]["text"].as_str(), Some("5 km"));
}

#[test]
fn a_json_plan_is_read() {
    let harness = common::Harness::empty("plan-import-json");
    let body = harness.post(
        "/plan/import",
        "{\"format\":\"json\",\"content\":\"{\\\"name\\\":\\\"A JSON plan\\\",\\\"sessions\\\":[{\\\"date\\\":\\\"2026-05-12\\\",\\\"type\\\":\\\"tempo\\\",\\\"distance_km\\\":8}]}\"}",
    );
    assert_eq!(body["imported"].as_bool(), Some(true));
    assert_eq!(body["sessions"].as_u64(), Some(1));

    let current = harness.ok_get("/plan/current");
    assert_eq!(current["block"]["name"].as_str(), Some("A JSON plan"));
}

#[test]
fn a_workout_the_vocabulary_does_not_know_is_unclassified() {
    let harness = common::Harness::empty("plan-import-unclassified");
    let body = harness.post(
        "/plan/import",
        "{\"format\":\"csv\",\"content\":\"date,type,distance\\n2026-05-12,Hill repeats,10\\n\"}",
    );
    assert_eq!(body["imported"].as_bool(), Some(true));

    let week = harness.ok_get("/plan/week");
    let sessions = sessions(&week, "sessions");
    // Never "easy": the import does not guess. The session keeps the
    // athlete's own words as its title.
    assert_eq!(sessions[0]["session_type"].as_str(), Some("unclassified"));
    assert_eq!(sessions[0]["title"].as_str(), Some("Hill repeats"));
}

#[test]
fn a_plan_the_import_cannot_read_is_refused_and_nothing_is_written() {
    let harness = common::Harness::empty("plan-import-refused");
    let answer = harness.router.call(
        "POST",
        "/plan/import",
        Some("{\"format\":\"csv\",\"content\":\"date,type\\n,easy\\n\"}"),
    );
    assert!(!answer.is_ok());
    assert_eq!(answer.body["code"].as_str(), Some("bad_request"));
    // The refusal says which line it could not read.
    let detail = answer.body["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("line 2"), "the detail was {detail}");

    // Nothing was written.
    let blocks = harness.ok_get("/plan/blocks");
    assert!(blocks["blocks"].as_array().unwrap().is_empty());
    let current = harness.ok_get("/plan/current");
    assert!(current["block"].is_null());
}

#[test]
fn a_plan_in_a_format_the_import_does_not_know_is_refused() {
    let harness = common::Harness::empty("plan-import-unknown-format");
    let answer = harness.router.call(
        "POST",
        "/plan/import",
        Some("{\"format\":\"pdf\",\"content\":\"whatever\"}"),
    );
    assert!(!answer.is_ok());
    assert_eq!(answer.body["code"].as_str(), Some("bad_request"));
}

// ------------------------------------------------------------ third-party plans

/// A run block in the shape a third-party export writes it.
///
/// The header is the export's own: the week, the day, the description and
/// the distance in kilometres. The distances are the file's own — the
/// description rounds them — and the dates are the dates the block was
/// written for.
const RUN_BLOCK: &str = "Week,Date,Description,Distance (km)\n\
1,2026-01-05,Rest,\n\
1,2026-01-06,Run 5 km easy,5.2\n\
1,2026-01-07,Run 4 km very easy,4.1\n\
1,2026-01-08,Run 3 km very easy with 4x30 sec strides,3.2\n\
1,2026-01-09,\"Run 8 km: 2 km warm-up, 2x10 min at subthreshold pace (half-marathon effort) with 2 min easy jog recovery, 2 km cool-down\",8.1\n\
1,2026-01-10,Run 8 km easy,8.3\n\
1,2026-01-11,Race Day: 10K,10.0\n";

/// A strength block in the shape a third-party export writes it.
const STRENGTH_BLOCK: &str = "Week,Date,Day,Workout Type,Description\n\
1,2026-01-05,Monday,Strength Training,\"Primer (1 exercises), Main Hip Hinge (3 exercises), Upper Pull (1 exercises), Accessory (Quad) (1 exercises), Calf Isometrics (1 exercises)\"\n\
1,2026-01-08,Thursday,Strength Training,\"Primer (1 exercises), Main Hip Hinge (3 exercises), Upper Pull (1 exercises), Accessory (Quad) (1 exercises), Calf Isometrics (1 exercises)\"\n";

/// Import a file, as the athlete would.
fn import(harness: &common::Harness, content: &str) -> Value {
    let body = serde_json::json!({"format": "csv", "content": content});
    let answer = harness
        .router
        .call("POST", "/plan/import", Some(&body.to_string()));
    assert!(answer.is_ok(), "the import was refused: {:?}", answer.body);
    answer.body
}

#[test]
fn a_third_party_run_block_is_read_by_the_shape_of_its_columns() {
    let harness = common::Harness::empty("plan-import-run-block");
    let body = import(&harness, RUN_BLOCK);
    assert_eq!(body["imported"].as_bool(), Some(true));
    assert_eq!(body["sessions"].as_u64(), Some(7));

    let results = harness.ok_get("/plan/results");
    let sessions = sessions(&results, "results");
    assert_eq!(sessions.len(), 7);
    // The kind comes from the description: the file has no kind column.
    assert_eq!(sessions[0]["session_type"].as_str(), Some("rest"));
    assert_eq!(sessions[1]["session_type"].as_str(), Some("easy"));
    assert_eq!(sessions[2]["session_type"].as_str(), Some("easy"));
    assert_eq!(sessions[3]["session_type"].as_str(), Some("easy"));
    assert_eq!(sessions[4]["session_type"].as_str(), Some("quality"));
    // The week's longest day is the week's long run.
    assert_eq!(sessions[5]["session_type"].as_str(), Some("long"));
    // A race is a race: it is never the week's long run.
    assert_eq!(sessions[6]["session_type"].as_str(), Some("race"));
    // The distance is the file's own column, not the rounded prose.
    assert_eq!(sessions[1]["target"]["text"].as_str(), Some("5.2 km"));
    assert_eq!(sessions[5]["target"]["text"].as_str(), Some("8.3 km"));
}

#[test]
fn a_third_party_run_block_keeps_the_athletes_own_words() {
    let harness = common::Harness::empty("plan-import-run-block-words");
    import(&harness, RUN_BLOCK);

    let week = harness.ok_get("/plan/week");
    let sessions = sessions(&week, "sessions");
    assert_eq!(sessions.len(), 6);
    assert_eq!(sessions[1]["title"].as_str(), Some("Run 5 km easy"));
    assert_eq!(
        sessions[3]["title"].as_str(),
        Some("Run 3 km very easy with 4x30 sec strides")
    );
}

#[test]
fn a_third_party_strength_block_is_read_by_the_shape_of_its_columns() {
    let harness = common::Harness::empty("plan-import-strength-block");
    let body = import(&harness, STRENGTH_BLOCK);
    assert_eq!(body["sessions"].as_u64(), Some(2));

    let results = harness.ok_get("/plan/results");
    let sessions = sessions(&results, "results");
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[0]["session_type"].as_str(), Some("strength"));
    assert_eq!(sessions[1]["session_type"].as_str(), Some("strength"));
}

#[test]
fn an_imported_block_lands_on_the_athletes_own_calendar() {
    let harness = common::Harness::empty("plan-import-shift");
    // The athlete declared a 10K for the twelfth of October.
    harness.write_race(common::race());
    import(&harness, RUN_BLOCK);

    let blocks = harness.ok_get("/plan/blocks");
    let blocks = blocks["blocks"].as_array().unwrap();
    assert_eq!(blocks.len(), 1);
    // The block moved: it ends on the day the athlete races, and it does
    // not sit in January any more.
    assert_eq!(blocks[0]["start_date"].as_str(), Some("2026-10-06"));
    assert_eq!(blocks[0]["end_date"].as_str(), Some("2026-10-12"));
}

#[test]
fn an_imported_block_without_a_declared_race_starts_on_the_day_it_was_imported() {
    let harness = common::Harness::empty("plan-import-shift-no-race");
    import(&harness, RUN_BLOCK);

    let blocks = harness.ok_get("/plan/blocks");
    let blocks = blocks["blocks"].as_array().unwrap();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0]["start_date"].as_str(), Some(common::TODAY));
}

// -------------------------------------------------------------- the shape

#[test]
fn an_imported_session_carries_the_shape_the_reader_took_from_it() {
    let harness = common::Harness::empty("plan-import-shape");
    // The athlete's own race: it is what resolves the paces for this
    // athlete.
    harness.write_race(common::race());
    import(&harness, RUN_BLOCK);

    // The block landed on the athlete's own calendar: its race is on the
    // day the athlete races.
    let week = harness.ok_get("/plan/week?date=2026-10-10");
    let sessions = sessions(&week, "sessions");
    let shaped = sessions
        .iter()
        .find(|planned| {
            planned["title"]
                .as_str()
                .unwrap_or_default()
                .contains("2x10 min")
        })
        .expect("the session with the repetitions");
    let shape = &shaped["shape"];

    // The shape: the repetitions, the recovery and the anchor.
    assert_eq!(shape["reps"].as_str(), Some("2 x 10 min"));
    assert_eq!(shape["recovery"].as_str(), Some("2 min recovery"));
    assert_eq!(shape["anchor"].as_str(), Some("half marathon pace"));

    // The guide's own row and what the session asked for: two facts, side
    // by side, and neither of them a verdict.
    let table = shape["table"].as_str().unwrap_or_default();
    assert!(table.contains("25-30k race pace"), "the line was {table}");
    let asked = shape["asked"].as_str().unwrap_or_default();
    assert!(asked.contains("half marathon pace"), "the line was {asked}");

    // And the athlete's own words are still the session's own title.
    let title = shaped["title"].as_str().unwrap_or_default();
    assert!(
        title.contains("half-marathon effort"),
        "the title was {title}"
    );
}

#[test]
fn a_session_without_a_race_of_its_own_carries_its_shape_and_no_pace() {
    let harness = common::Harness::empty("plan-import-shape-no-race");
    import(&harness, RUN_BLOCK);

    let week = harness.ok_get("/plan/week");
    let sessions = sessions(&week, "sessions");
    let shaped = sessions
        .iter()
        .find(|planned| {
            planned["title"]
                .as_str()
                .unwrap_or_default()
                .contains("2x10 min")
        })
        .expect("the session with the repetitions");
    let shape = &shaped["shape"];
    // The shape is there — the reader read it out of the words.
    assert_eq!(shape["reps"].as_str(), Some("2 x 10 min"));
    // And the pace has no value, with the core's own reason.
    let asked = shape["asked"].as_str().unwrap_or_default();
    assert!(asked.contains("no race time"), "the line was {asked}");
}

#[test]
fn a_strength_session_carries_its_slots() {
    let harness = common::Harness::empty("plan-import-slots");
    import(&harness, STRENGTH_BLOCK);

    let week = harness.ok_get("/plan/week");
    let sessions = sessions(&week, "sessions");
    let shape = &sessions[0]["shape"];
    let slots = shape["slots"].as_array().expect("the slots");
    assert_eq!(slots.len(), 5);
    // The names are the plan's own words.
    assert_eq!(slots[0]["name"].as_str(), Some("Primer"));
    assert_eq!(slots[0]["exercises"].as_u64(), Some(1));
    assert_eq!(slots[1]["name"].as_str(), Some("Main Hip Hinge"));
    assert_eq!(slots[1]["exercises"].as_u64(), Some(3));
    assert_eq!(slots[3]["name"].as_str(), Some("Accessory (Quad)"));
    assert_eq!(slots[4]["name"].as_str(), Some("Calf Isometrics"));
    // The guide's table has nothing to say about a strength session.
    assert!(shape["table"].is_null());
    assert!(shape["asked"].is_null());
}

#[test]
fn a_session_the_reader_cannot_read_a_shape_for_carries_no_shape() {
    let harness = common::Harness::empty("plan-import-no-shape");
    import(&harness, RUN_BLOCK);

    let week = harness.ok_get("/plan/week");
    let sessions = sessions(&week, "sessions");
    // "Run 5 km easy" carries no repetitions and no slots: it keeps its
    // own words and nothing is invented for it.
    let plain = sessions
        .iter()
        .find(|planned| planned["title"].as_str() == Some("Run 5 km easy"))
        .expect("the easy session");
    assert!(plain["shape"].is_null());
    assert_eq!(plain["title"].as_str(), Some("Run 5 km easy"));
}

// ------------------------------------------------------- the preview

/// A file the rig has never seen, in a shape it can read.
const A_STRANGER_PLAN: &str = "{\"format\":\"csv\",\"file_name\":\"plan_v3(2).csv\",\"content\":\"date,type,distance\\n2026-05-12,easy,10 km\\n2026-05-13,long,20 km\\n2026-05-14,easy,8 km\\n\"}";

/// The same file, asked for as a preview.
const A_STRANGER_PLAN_PREVIEW: &str = "{\"preview\":true,\"format\":\"csv\",\"file_name\":\"plan_v3(2).csv\",\"content\":\"date,type,distance\\n2026-05-12,easy,10 km\\n2026-05-13,long,20 km\\n2026-05-14,easy,8 km\\n\"}";

#[test]
fn a_preview_writes_nothing() {
    let harness = common::Harness::empty("plan-import-preview");
    let body = harness.post("/plan/import", A_STRANGER_PLAN_PREVIEW);

    // Nothing was written: the answer says so, and the log holds no plan.
    assert_eq!(body["imported"].as_bool(), Some(false));
    assert!(body["block_id"].is_null());

    let current = harness.ok_get("/plan/current");
    assert!(current["block"].is_null(), "the preview wrote a block");
}

#[test]
fn a_preview_says_what_the_reader_found() {
    let harness = common::Harness::empty("plan-import-preview-facts");
    let body = harness.post("/plan/import", A_STRANGER_PLAN_PREVIEW);

    let preview = &body["preview"];
    // The block's name, its days, the sessions it holds and the kinds the
    // file holds.
    assert_eq!(preview["name"].as_str(), Some("plan_v3(2)"));
    assert_eq!(preview["start_date"].as_str(), Some("2026-05-12"));
    assert_eq!(preview["end_date"].as_str(), Some("2026-05-14"));
    assert_eq!(preview["sessions"].as_u64(), Some(3));
    let kinds = preview["kinds"].as_array().expect("the kinds");
    assert_eq!(kinds[0].as_str(), Some("easy"));
    assert_eq!(kinds[1].as_str(), Some("long"));
    // And the first seven days: the sessions the reader found there.
    let week = preview["week"].as_array().expect("the week");
    assert_eq!(week.len(), 3);
    assert_eq!(week[0]["date"].as_str(), Some("2026-05-12"));
    assert_eq!(week[0]["target"]["text"].as_str(), Some("10 km"));
}

#[test]
fn the_preview_and_the_import_read_the_same_file() {
    let harness = common::Harness::empty("plan-import-preview-same");
    let preview = harness.post("/plan/import", A_STRANGER_PLAN_PREVIEW);
    let imported = harness.post("/plan/import", A_STRANGER_PLAN);

    // The same file, the same read: the preview promised what the import
    // did.
    assert_eq!(
        preview["preview"]["sessions"].as_u64(),
        imported["preview"]["sessions"].as_u64()
    );
    assert_eq!(
        preview["preview"]["name"].as_str(),
        imported["preview"]["name"].as_str()
    );
    assert_eq!(imported["imported"].as_bool(), Some(true));
    assert_eq!(imported["sessions"].as_u64(), Some(3));
}

#[test]
fn the_block_is_named_by_the_file_without_its_extension() {
    let harness = common::Harness::empty("plan-import-name");
    harness.post("/plan/import", A_STRANGER_PLAN);

    // `plan_v3(2).csv` is `plan_v3(2)`: the extension is not part of the
    // plan's name.
    let current = harness.ok_get("/plan/current");
    assert_eq!(current["block"]["name"].as_str(), Some("plan_v3(2)"));
}

#[test]
fn a_file_the_rig_cannot_read_is_refused_with_its_reason() {
    let harness = common::Harness::empty("plan-import-refused");
    let answer = harness.router.call(
        "POST",
        "/plan/import",
        Some("{\"format\":\"markdown\",\"content\":\"- 2026-05-12: easy 10 km\\n- no date here\\n\"}"),
    );
    assert!(!answer.is_ok(), "the file was read: {}", answer.body);

    // The reason names where the reading stopped, and nothing was written.
    let detail = answer.body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("no date"),
        "the reason is not the reader's: {detail}"
    );
    let current = harness.ok_get("/plan/current");
    assert!(current["block"].is_null(), "the refusal wrote a block");
}
