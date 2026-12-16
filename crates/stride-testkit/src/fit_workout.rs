//! A FIT file that carries a workout, written here.
//!
//! **The frozen corpus carries no workout.** No file in `fixtures/fit/`
//! has a workout step in it, so the decoder's reading of a workout has no
//! file of the corpus to be proven against. This writes one: the header,
//! the local message definitions, and the session, record, lap and
//! workout-step messages of a short structured run.
//!
//! **The file is synthetic.** The distances and the times are round
//! numbers, the run is nowhere in particular, and the step's text is the
//! classifier's own vocabulary. The file is written at run time and it is
//! never committed: a file in the tree is a file in the corpus, and the
//! corpus is frozen.
//!
//! ## What the file says
//!
//! The steps come first and the laps after them, which is the order a
//! watch writes them in and the order a decoder must not depend on: a
//! lap names its step by the step's own index, and a step that comes
//! later in the file is still the step the lap points at.

/// The FIT epoch's seconds for `2026-05-11T00:00:00Z`.
const START_TIMESTAMP_S: u32 = 1_147_392_000;

/// The seconds between two records.
const RECORD_INTERVAL_S: u32 = 10;

/// The local message types the written file uses.
const LOCAL_SESSION: u8 = 0;
const LOCAL_RECORD: u8 = 1;
const LOCAL_LAP: u8 = 2;
const LOCAL_WORKOUT_STEP: u8 = 3;

/// The message numbers the written file uses.
const MESG_SESSION: u16 = 18;
const MESG_LAP: u16 = 19;
const MESG_RECORD: u16 = 20;
const MESG_WORKOUT_STEP: u16 = 27;

/// The FIT base types the written file uses.
const BASE_ENUM: u8 = 0x00;
const BASE_UINT8: u8 = 0x02;
const BASE_UINT16: u8 = 0x84;
const BASE_UINT32: u8 = 0x86;
const BASE_STRING: u8 = 0x07;

/// One step of a written workout.
#[derive(Debug, Clone)]
pub struct WorkoutStep {
    /// The step's own text, as the watch wrote it.
    pub text: String,
    /// The FIT `intensity` code: 0 active, 1 rest, 2 warmup, 3 cooldown,
    /// 4 recovery, 5 interval, 6 other.
    pub intensity: u8,
    /// The FIT `wktStepTarget` code: 0 speed.
    pub target_type: u8,
    /// The custom target's low value, as the file writes it: thousandths
    /// of a metre per second, when the target is a speed.
    pub target_low: u32,
    /// The custom target's high value, as the file writes it.
    pub target_high: u32,
}

/// One lap of a written workout.
#[derive(Debug, Clone)]
pub struct WorkoutLap {
    /// The step the lap belongs to, by its place in the step list. `None`
    /// for a lap that belongs to no step.
    pub step: Option<usize>,
    /// The lap's distance, in metres.
    pub distance_m: u32,
    /// The lap's time, in seconds.
    pub duration_s: u32,
}

/// Write a FIT file that carries the workout.
///
/// The file holds one session, one record every ten seconds, one lap for
/// each lap given, and one workout-step message for each step given.
pub fn write(steps: &[WorkoutStep], laps: &[WorkoutLap]) -> Vec<u8> {
    write_with_heart_rate(steps, laps, 150)
}

/// Write a FIT file of a steady run: the measure's own fixture.
///
/// The run holds no workout: it is one stretch of running at one heart
/// rate, which is what the steady rule reads. The records carry the heart
/// rate for the whole run, and the lap carries the distance and the time.
///
/// **The file is synthetic**, like every file this crate writes: round
/// numbers, nowhere in particular, and never a real route or a real name.
pub fn write_steady(distance_m: u32, duration_s: u32, heart_rate_bpm: u8) -> Vec<u8> {
    write_with_heart_rate(
        &[],
        &[WorkoutLap {
            step: None,
            distance_m,
            duration_s,
        }],
        heart_rate_bpm,
    )
}

/// Write a FIT file that carries the workout, with one heart rate for the
/// whole run.
fn write_with_heart_rate(
    steps: &[WorkoutStep],
    laps: &[WorkoutLap],
    heart_rate_bpm: u8,
) -> Vec<u8> {
    let total_distance_m: u32 = laps.iter().map(|lap| lap.distance_m).sum();
    let total_duration_s: u32 = laps.iter().map(|lap| lap.duration_s).sum();

    // A string field has one size for the whole message, so the size is
    // the longest text of them all.
    let text_size = steps
        .iter()
        .map(|step| step.text.len() + 1)
        .max()
        .unwrap_or(1);

    // The records, and the laps they belong to.
    let mut records: Vec<(u32, u32, u16)> = Vec::new();
    let mut lap_messages: Vec<Vec<Field>> = Vec::new();
    let mut elapsed_s = 0u32;
    let mut cumulative_m = 0u32;
    for (index, lap) in laps.iter().enumerate() {
        let speed_mm_s = speed_of(lap.distance_m, lap.duration_s);
        let mut at = elapsed_s;
        while at < elapsed_s + lap.duration_s {
            at += RECORD_INTERVAL_S;
            let done = (at - elapsed_s).min(lap.duration_s);
            let distance_m = cumulative_m + lap.distance_m * done / lap.duration_s.max(1);
            records.push((START_TIMESTAMP_S + elapsed_s + done, distance_m, speed_mm_s));
        }
        lap_messages.push(lap_fields(&LapFields {
            start_s: START_TIMESTAMP_S + elapsed_s,
            elapsed_s: elapsed_s + lap.duration_s,
            duration_s: lap.duration_s,
            distance_m: lap.distance_m,
            speed_mm_s,
            step_index: lap.step.and_then(|step| u16::try_from(step).ok()),
            message_index: u16::try_from(index).unwrap_or(u16::MAX),
            heart_rate_bpm,
        }));
        elapsed_s += lap.duration_s;
        cumulative_m += lap.distance_m;
    }

    let mut data: Vec<u8> = Vec::new();

    // The definitions.
    definition(
        &mut data,
        LOCAL_SESSION,
        MESG_SESSION,
        &session_fields(total_distance_m, total_duration_s),
    );
    definition(
        &mut data,
        LOCAL_RECORD,
        MESG_RECORD,
        &record_fields(0, 0, 0, heart_rate_bpm),
    );
    definition(
        &mut data,
        LOCAL_LAP,
        MESG_LAP,
        &lap_fields(&LapFields {
            start_s: 0,
            elapsed_s: 0,
            duration_s: 0,
            distance_m: 0,
            speed_mm_s: 0,
            step_index: None,
            message_index: 0,
            heart_rate_bpm,
        }),
    );
    definition(
        &mut data,
        LOCAL_WORKOUT_STEP,
        MESG_WORKOUT_STEP,
        &workout_step_fields("Step", text_size, 0, 0, 0, 0, 0),
    );

    // The session.
    data_message(
        &mut data,
        LOCAL_SESSION,
        &session_fields(total_distance_m, total_duration_s),
    );

    // The records.
    for (timestamp_s, distance_m, speed_mm_s) in &records {
        data_message(
            &mut data,
            LOCAL_RECORD,
            &record_fields(*timestamp_s, *distance_m, *speed_mm_s, heart_rate_bpm),
        );
    }

    // The steps, and then the laps that point at them.
    for (index, step) in steps.iter().enumerate() {
        data_message(
            &mut data,
            LOCAL_WORKOUT_STEP,
            &workout_step_fields(
                &step.text,
                text_size,
                step.target_type,
                step.target_low,
                step.target_high,
                step.intensity,
                u16::try_from(index).unwrap_or(u16::MAX),
            ),
        );
    }
    for fields in &lap_messages {
        data_message(&mut data, LOCAL_LAP, fields);
    }

    // The header, the data, and the file's own CRC.
    let mut file = header(data.len() as u32);
    file.extend_from_slice(&data);
    file.extend_from_slice(&crc16(&data).to_le_bytes());
    file
}

/// The speed of a lap, in millimetres per second.
fn speed_of(distance_m: u32, duration_s: u32) -> u16 {
    if duration_s == 0 {
        return 0;
    }
    (f64::from(distance_m) / f64::from(duration_s) * 1_000.0) as u16
}

/// The file's header: the size, the protocol, the data's size, the
/// signature, and the header's own CRC.
fn header(data_size: u32) -> Vec<u8> {
    let mut header = Vec::with_capacity(14);
    header.push(14); // the header's own size
    header.push(0x20); // the protocol version
    header.extend_from_slice(&2_160u16.to_le_bytes()); // the profile version
    header.extend_from_slice(&data_size.to_le_bytes());
    header.extend_from_slice(b".FIT");
    header.extend_from_slice(&crc16(&header).to_le_bytes());
    header
}

/// The FIT CRC-16, as the FIT protocol defines it.
fn crc16(bytes: &[u8]) -> u16 {
    const TABLE: [u16; 16] = [
        0x0000, 0xCC01, 0xD801, 0x1400, 0xF001, 0x3C00, 0x2800, 0xE401, 0xA001, 0x6C00, 0x7800,
        0xB401, 0x5000, 0x9C01, 0x8801, 0x4400,
    ];
    let mut crc = 0u16;
    for byte in bytes {
        let mut tmp = TABLE[usize::from(crc & 0x0f)];
        crc = (crc >> 4) & 0x0fff;
        crc ^= tmp ^ TABLE[usize::from(byte & 0x0f)];
        tmp = TABLE[usize::from(crc & 0x0f)];
        crc = (crc >> 4) & 0x0fff;
        crc ^= tmp ^ TABLE[usize::from((byte >> 4) & 0x0f)];
    }
    crc
}

/// One field of a written message.
struct Field {
    /// The field's number in the FIT profile.
    number: u8,
    /// The field's base type.
    base_type: u8,
    /// The value written.
    value: Value,
}

/// A value written into a field.
enum Value {
    /// A byte.
    Byte(u8),
    /// A pair of bytes.
    Word(u16),
    /// Four bytes.
    Long(u32),
    /// Text, written into the field's own size and padded with zeros.
    ///
    /// The size is the *definition's* size: a string field has one size
    /// for the whole message, and every message of that local type is
    /// written to it.
    Text { text: String, size: usize },
}

impl Field {
    /// The field's size, in bytes.
    fn size(&self) -> usize {
        match &self.value {
            Value::Byte(_) => 1,
            Value::Word(_) => 2,
            Value::Long(_) => 4,
            Value::Text { size, .. } => *size,
        }
    }

    /// Write the value.
    fn write(&self, bytes: &mut Vec<u8>) {
        match &self.value {
            Value::Byte(value) => bytes.push(*value),
            Value::Word(value) => bytes.extend_from_slice(&value.to_le_bytes()),
            Value::Long(value) => bytes.extend_from_slice(&value.to_le_bytes()),
            Value::Text { text, size } => {
                bytes.extend_from_slice(text.as_bytes());
                bytes.resize(bytes.len() + size - text.len(), 0);
            }
        }
    }
}

/// Write a definition message: the local type, the message number, and
/// the fields that follow.
fn definition(bytes: &mut Vec<u8>, local: u8, mesg_num: u16, fields: &[Field]) {
    bytes.push(0x40 | local);
    bytes.push(0); // reserved
    bytes.push(0); // little endian
    bytes.extend_from_slice(&mesg_num.to_le_bytes());
    bytes.push(fields.len() as u8);
    for field in fields {
        bytes.push(field.number);
        bytes.push(field.size() as u8);
        bytes.push(field.base_type);
    }
}

/// Write a data message: the local type and the field values.
fn data_message(bytes: &mut Vec<u8>, local: u8, fields: &[Field]) {
    bytes.push(local);
    for field in fields {
        field.write(bytes);
    }
}

/// The session's fields.
fn session_fields(distance_m: u32, duration_s: u32) -> Vec<Field> {
    let speed_mm_s = speed_of(distance_m, duration_s);
    vec![
        field(2, BASE_UINT32, Value::Long(START_TIMESTAMP_S)),
        field(5, BASE_ENUM, Value::Byte(1)), // running
        field(7, BASE_UINT32, Value::Long(duration_s * 1_000)),
        field(8, BASE_UINT32, Value::Long(duration_s * 1_000)),
        field(9, BASE_UINT32, Value::Long(distance_m * 100)),
        field(14, BASE_UINT16, Value::Word(speed_mm_s)),
        field(15, BASE_UINT16, Value::Word(speed_mm_s)),
        field(16, BASE_UINT8, Value::Byte(150)),
        field(17, BASE_UINT8, Value::Byte(155)),
        field(18, BASE_UINT8, Value::Byte(0)),
        field(19, BASE_UINT8, Value::Byte(0)),
        field(22, BASE_UINT16, Value::Word(0)),
        field(23, BASE_UINT16, Value::Word(0)),
    ]
}

/// One record's fields.
fn record_fields(
    timestamp_s: u32,
    distance_m: u32,
    speed_mm_s: u16,
    heart_rate_bpm: u8,
) -> Vec<Field> {
    vec![
        field(253, BASE_UINT32, Value::Long(timestamp_s)),
        field(3, BASE_UINT8, Value::Byte(heart_rate_bpm)),
        field(5, BASE_UINT32, Value::Long(distance_m * 100)),
        field(6, BASE_UINT16, Value::Word(speed_mm_s)),
    ]
}

/// One lap, as the file writes it.
struct LapFields {
    /// The time the lap began, in seconds from the start of the run.
    start_s: u32,
    /// The time the lap ended, in seconds from the start of the run.
    elapsed_s: u32,
    /// The lap's own duration, in seconds.
    duration_s: u32,
    /// The lap's distance, in metres.
    distance_m: u32,
    /// The lap's speed, in millimetres per second.
    speed_mm_s: u16,
    /// The step the lap points at, when it points at one.
    step_index: Option<u16>,
    /// The lap's own index.
    message_index: u16,
    /// The heart rate the lap holds, in beats per minute.
    heart_rate_bpm: u8,
}

/// One lap's fields.
fn lap_fields(lap: &LapFields) -> Vec<Field> {
    let LapFields {
        start_s,
        elapsed_s,
        duration_s,
        distance_m,
        speed_mm_s,
        step_index,
        message_index,
        heart_rate_bpm,
    } = *lap;
    vec![
        field(2, BASE_UINT32, Value::Long(start_s)),
        field(7, BASE_UINT32, Value::Long(elapsed_s * 1_000)),
        field(8, BASE_UINT32, Value::Long(duration_s * 1_000)),
        field(9, BASE_UINT32, Value::Long(distance_m * 100)),
        field(13, BASE_UINT16, Value::Word(speed_mm_s)),
        field(14, BASE_UINT16, Value::Word(speed_mm_s)),
        field(15, BASE_UINT8, Value::Byte(heart_rate_bpm)),
        field(
            16,
            BASE_UINT8,
            Value::Byte(heart_rate_bpm.saturating_add(5)),
        ),
        field(17, BASE_UINT8, Value::Byte(0)),
        field(18, BASE_UINT8, Value::Byte(0)),
        field(21, BASE_UINT16, Value::Word(0)),
        field(22, BASE_UINT16, Value::Word(0)),
        // The lap's own grade: the watch did not write one.
        field(23, BASE_ENUM, Value::Byte(0xff)),
        // The step the lap points at, and the lap's own index.
        field(71, BASE_UINT16, Value::Word(step_index.unwrap_or(u16::MAX))),
        field(254, BASE_UINT16, Value::Word(message_index)),
    ]
}

/// One workout step's fields.
fn workout_step_fields(
    text: &str,
    text_size: usize,
    target_type: u8,
    target_low: u32,
    target_high: u32,
    intensity: u8,
    message_index: u16,
) -> Vec<Field> {
    vec![
        field(
            0,
            BASE_STRING,
            Value::Text {
                text: text.to_owned(),
                size: text_size,
            },
        ),
        field(3, BASE_ENUM, Value::Byte(target_type)),
        field(5, BASE_UINT32, Value::Long(target_low)),
        field(6, BASE_UINT32, Value::Long(target_high)),
        field(7, BASE_ENUM, Value::Byte(intensity)),
        field(
            8,
            BASE_STRING,
            Value::Text {
                text: text.to_owned(),
                size: text_size,
            },
        ),
        field(254, BASE_UINT16, Value::Word(message_index)),
    ]
}

/// A field, written out.
fn field(number: u8, base_type: u8, value: Value) -> Field {
    Field {
        number,
        base_type,
        value,
    }
}
