/* ==========================================================================
   THE ATHLETE — one runner, one set of numbers, every surface reading them.

   Every figure the walk-through shows is read from this file. Nothing in
   end-to-end.html types a number that is not here; if a screen needs one
   that is missing, it is added here.

   THE ATHLETE IS REAL. The anchor below is the athlete's own:

     · the race — a 10K in 55:30 on 29 Nov 2026, typed by the athlete
     · the goal — a 10K, the athlete's own goal setting
     · the zone model — HR_MAX, maximum heart rate 197 bpm, read from the
       watch on 25 Nov 2026 (floors 99 / 118 / 138 / 158 / 177)
     · the declared heart rates — a maximum of 197 bpm from the watch, and a
       resting rate of 59 bpm: the median of the athlete's own daily
       readings

   The derived numbers — the equivalents, the ladder and its rungs, the cost
   curve, the threshold candidates, the declared bands — are the core's own
   output. `crates/stride-core/tests/real_athlete.rs` prints them:

     cargo test -p stride-core --test real_athlete -- --nocapture

   They are written here as the core printed them, and they are not worked
   out again by hand. The record is exploration/real-athlete.md.

   THE RUN TABLE IS STILL THE PROTOTYPE'S OWN. The window below — 7 Sep to
   24 Nov 2026, 58 runs, 49 h 32 m — has not been re-anchored: in that
   window the athlete really ran 36 runs and 308.9 km. What that means, and
   what else is still the prototype's, is written up in
   exploration/real-athlete.md.
   ========================================================================== */

(function () {
  "use strict";

  /* ------------------------------------------------------------------
     1 · THE WINDOW
     ------------------------------------------------------------------ */

  var meta = {
    windowFrom: "14 Sep 2026",
    windowTo: "5 Dec 2026",
    windowLabel: "14 Sep – 5 Dec 2026",
    windowWeeks: 12,
    weeksLabel: "last 12 weeks",
    runs: 34,
    movingMin: 2062,
    movingText: "34 h 21 m",
    km: 289.0,
    priorLabel: "7 Sep – 28 Nov 2026",
    priorText: "37 h 03 m across 37 runs",
    zoneModelLine: "your zones · running · max heart rate 197 bpm · taken from your watch on 25 Nov 2026",
    today: "5 Dec 2026"
  };

  /* ------------------------------------------------------------------
     2 · THE ZONE MODEL — a dated fact about the watch's configuration
     ------------------------------------------------------------------ */

  var zoneModel = {
    method: "HR_MAX",
    maxHr: 197,
    floors: [99, 118, 138, 158, 177],
    readOn: "25 Nov 2026",
    zoneNames: ["Z1", "Z2", "Z3", "Z4", "Z5"]
  };

  /* ------------------------------------------------------------------
     3 · THE RUNS — 58 runs, 12 weeks
     a run: [dow, km, minutes, Z3 minutes, Z4–Z5 minutes, workout-step
             minutes, average heart rate, hour of the day, kind]
     ------------------------------------------------------------------ */

  var weeks = [
    { lab: "14 Sep", off: 0, r: [[1, 8.2, 62, 0, 0, 0, 162, 7, "run", "Bengaluru Running"], [3, 8.3, 59, 0, 0, 0, 162, 7, "run", "Bengaluru Running"], [5, 11.8, 81, 0, 0, 0, 160, 6, "run", "Bengaluru Running"]] },
    { lab: "21 Sep", off: 7, r: [[1, 6.2, 42, 0, 0, 0, 163, 7, "run", "Bengaluru Running"], [3, 4.9, 39, 0, 0, 0, 158, 7, "run", "Bengaluru Running"], [5, 4.1, 36, 0, 0, 0, 144, 7, "run", "Bengaluru Running"], [6, 21.3, 137, 0, 0, 0, 168, 6, "run", "Bengaluru Running"]] },
    { lab: "28 Sep", off: 14, r: [[0, 2.1, 19, 0, 0, 0, 144, 7, "run", "Bengaluru Running"], [3, 6.4, 51, 0, 0, 0, 152, 7, "run", "Bengaluru Running"], [6, 8.6, 65, 0, 0, 0, 159, 11, "run", "Bengaluru Running"]] },
    { lab: "5 Oct", off: 21, r: [[3, 6.7, 48, 0, 0, 0, 144, 7, "run", "Bengaluru Running"], [4, 8.6, 62, 0, 0, 0, 162, 7, "run", "Bengaluru Running"], [6, 11.6, 86, 0, 0, 0, 157, 6, "run", "Bengaluru Running"]] },
    { lab: "12 Oct", off: 28, r: [[1, 9.0, 65, 0, 0, 0, 154, 7, "run", "Bengaluru Running"]] },
    { lab: "19 Oct", off: 35, r: [[0, 9.5, 65, 0, 0, 0, 158, 6, "run", "Nagpur Running"], [2, 9.5, 73, 0, 0, 0, 149, 7, "run", "Bengaluru Running"]] },
    { lab: "26 Oct", off: 42, r: [[0, 1.4, 9, 0, 0, 0, 142, 17, "run", "Bengaluru - Benchmark Run"], [1, 9.6, 72, 0, 0, 0, 153, 17, "easy", "Bengaluru - Easy Run"], [3, 9.6, 68, 0, 0, 0, 161, 17, "run", "Bengaluru - Time Trial"], [6, 6.4, 41, 0, 0, 0, 162, 7, "long", "Bengaluru - Steady State Run"]] },
    { lab: "2 Nov", off: 49, r: [[2, 8.3, 57, 0, 0, 0, 163, 7, "quality", "Bengaluru - Goal Pace Repeats"], [3, 5.2, 37, 0, 0, 0, 159, 7, "quality", "Bengaluru - Hill Repeats"], [5, 12.0, 89, 0, 0, 0, 153, 6, "long", "Bengaluru - Steady State Run"]] },
    { lab: "9 Nov", off: 56, r: [[0, 7.0, 51, 0, 0, 0, 152, 12, "easy", "Bengaluru - Easy Run"], [2, 9.4, 69, 0, 0, 0, 153, 7, "quality", "Bengaluru - Supersets"], [3, 8.2, 54, 0, 0, 0, 161, 7, "tempo", "Bengaluru - Tempo Run"], [5, 13.6, 100, 0, 0, 0, 156, 6, "long", "Bengaluru - Steady State Run"]] },
    { lab: "16 Nov", off: 63, r: [[0, 8.0, 58, 0, 0, 0, 152, 6, "easy", "Bengaluru - Easy Run"], [1, 10.1, 68, 0, 0, 0, 166, 7, "quality", "Bengaluru - Goal Pace Repeats"], [4, 7.2, 52, 0, 0, 0, 159, 7, "quality", "Bengaluru - Hill Repeats"], [5, 11.7, 79, 0, 0, 0, 167, 12, "long", "Bengaluru - Steady State Run"]] },
    { lab: "23 Nov", off: 70, r: [[0, 7.4, 56, 0, 0, 0, 151, 7, "easy", "Bengaluru - Easy Run"], [1, 8.8, 56, 0, 0, 0, 162, 7, "quality", "Bengaluru - Supersets"], [3, 8.3, 56, 0, 0, 0, 154, 6, "tempo", "Bengaluru - Tempo Run"]] },
    { lab: "30 Nov", off: 77, r: [] },
  ];

  var prior = { lab: '7 Sep', off: -7, r: [[1, 5.6, 47, 0, 0, 0, 157, 7, "run", "Bengaluru Running"], [3, 7.6, 59, 0, 0, 0, null, 7, "run", "Bengaluru Running"], [5, 15.0, 118, 0, 0, 0, 157, 5, "run", "Bengaluru Running"]] };


  /* the watch's own zone minutes per week, in seconds: [Z1, Z2, Z3, Z4, Z5] */
  var weekZones = {
    '14 Sep': [66, 684, 2859, 7584, 896],
    '21 Sep': [331, 883, 2403, 10968, 600],
    '28 Sep': [69, 567, 3542, 3914, 0],
    '5 Oct': [32, 592, 5333, 5709, 34],
    '12 Oct': [10, 125, 2375, 1373, 0],
    '19 Oct': [54, 461, 4694, 3074, 13],
    '26 Oct': [97, 490, 4741, 5402, 648],
    '2 Nov': [356, 552, 3911, 5633, 510],
    '9 Nov': [330, 1252, 6730, 7772, 325],
    '16 Nov': [80, 486, 4963, 8051, 1827],
    '23 Nov': [27, 316, 6214, 3048, 497],
    '30 Nov': [0, 0, 0, 0, 0],
    '7 Sep': [45, 475, 3309, 6049, 0],
  };


  var DAY = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
  var MONTH = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
  var ORIGIN = Date.UTC(2026, 8, 7);

  function dayLabel(off) {
    var d = new Date(ORIGIN + off * 86400000);
    return d.getUTCDate() + " " + MONTH[d.getUTCMonth()];
  }
  function dateFull(off) {
    var d = new Date(ORIGIN + off * 86400000);
    return d.getUTCDate() + " " + MONTH[d.getUTCMonth()] + " " + d.getUTCFullYear();
  }
  function dur(m) {
    m = Math.round(m);
    var h = Math.floor(m / 60), r = m % 60;
    return h ? h + " h " + (r < 10 ? "0" : "") + r + " m" : r + " m";
  }
  function timeText(sec) {
    var h = Math.floor(sec / 3600), m = Math.floor((sec - h * 3600) / 60), s = Math.round(sec % 60);
    if (s === 60) { m += 1; s = 0; }
    if (h) { return h + ":" + (m < 10 ? "0" : "") + m + ":" + (s < 10 ? "0" : "") + s; }
    return m + ":" + (s < 10 ? "0" : "") + s;
  }
  function paceText(sec) {
    if (sec === null || sec === undefined) { return "—"; }
    var m = Math.floor(sec / 60), s = Math.round(sec - m * 60);
    if (s === 60) { m += 1; s = 0; }
    return m + ":" + (s < 10 ? "0" : "") + s;
  }
  function kmText(k) { return (Math.round(k * 10) / 10).toFixed(1) + " km"; }
  function signedKm(k) {
    var v = Math.round(k * 10) / 10;
    return (v < 0 ? "−" : v > 0 ? "+" : "") + Math.abs(v).toFixed(1) + " km";
  }
  function signedMin(m) {
    var s = m < 0 ? "−" : m > 0 ? "+" : "";
    var v = Math.abs(Math.round(m));
    return s + (v >= 60 ? dur(v) : v + " m");
  }

  /* ---- derived: the runs, flat, with their dates ---- */
  var runs = [];
  weeks.forEach(function (w, wi) {
    w.r.forEach(function (r) {
      var low = r[2] - r[3] - r[4];
      runs.push({
        dow: r[0], km: r[1], min: r[2], mod: r[3], hard: r[4], steps: r[5],
        hr: r[6], hour: r[7], kind: r[8], name: r[9],
        low: low, wi: wi, off: w.off + r[0], date: dayLabel(w.off + r[0]),
        dateFull: dateFull(w.off + r[0]),
        pace: Math.round(r[2] * 60 / r[1]),
        week: w.lab
      });
    });
  });
  runs.sort(function (a, b) { return a.off - b.off; });

  function byWeek(ws) {
    /* the band times are the WATCH'S OWN record of the week, in seconds:
       the app's own zone time exists for one run of the window, because
       the watch's configuration was first read on 25 November 2026 */
    return ws.map(function (w) {
      var o = { lab: w.lab, off: w.off, low: 0, mod: 0, hard: 0, km: 0, min: 0, steps: 0, n: 0, days: [] };
      var z = weekZones[w.lab] || [0, 0, 0, 0, 0];
      o.low = (z[0] + z[1]) / 60; o.mod = z[2] / 60; o.hard = (z[3] + z[4]) / 60;
      w.r.forEach(function (r) {
        o.km += r[1]; o.min += r[2]; o.n++; o.days.push(r[0]);
        if (r[5] > 0) { o.steps += r[5]; }
      });
      return o;
    });
  }
  var weekAgg = byWeek(weeks);

  function bands(list) {
    /* the band times are the watch's own record; the runs carry the
       distance and the time */
    var low = 0, mod = 0, hard = 0, min = 0, km = 0, steps = 0, stepRuns = 0;
    list.forEach(function (r) {
      min += r.min; km += r.km;
      if (r.steps > 0) { steps += r.steps; stepRuns++; }
    });
    var wk = byWeek(weeks);
    wk.forEach(function (w) { low += w.low; mod += w.mod; hard += w.hard; });
    return { low: low, mod: mod, hard: hard, min: min, km: km, steps: steps, stepRuns: stepRuns };
  }
  var bandTotals = bands(runs);

  function lastDayWhere(pred) {
    var best = null;
    runs.forEach(function (r) { if (pred(r) && (best === null || r.off > best)) { best = r.off; } });
    return best === null ? null : dayLabel(best);
  }

  /* the months the window touches, with the months before it */
  var MONTHS_BEFORE = [
    { lab: 'Dec', km: 90.8, mix: [.063, .295, .642] }, { lab: 'Jan', km: 115.7, mix: [.036, .357, .607] },
    { lab: 'Feb', km: 103.4, mix: [.051, .327, .622] }, { lab: 'Mar', km: 95.3, mix: [.035, .596, .369] },
    { lab: 'Apr', km: 35.7, mix: [.045, .556, .399] }, { lab: 'May', km: 20.9, mix: [.037, .371, .593] },
    { lab: 'Jun', km: 28.0, mix: [.115, .240, .645] }, { lab: 'Jul', km: 50.0, mix: [.061, .300, .639] },
    { lab: 'Aug', km: 86.2, mix: [.048, .201, .751] }
  ];
  var monthsSeries = (function () {
    var buckets = {};
    weeks.forEach(function (w) {
      var d = new Date(ORIGIN + w.off * 86400000);
      var key = d.getUTCFullYear() + "-" + ("0" + (d.getUTCMonth() + 1)).slice(-2);
      var b = buckets[key] || (buckets[key] = { km: 0, low: 0, mod: 0, hard: 0 });
      var z = weekZones[w.lab] || [0, 0, 0, 0, 0];
      w.r.forEach(function (r) { b.km += r[1]; });
      b.low += (z[0] + z[1]) / 60; b.mod += z[2] / 60; b.hard += (z[3] + z[4]) / 60;
    });
    var out = MONTHS_BEFORE.map(function (x) { return { lab: x.lab, km: x.km, mix: x.mix, partial: false }; });
    [["2026-09", "Sep"], ["2026-10", "Oct"], ["2026-11", "Nov"], ["2026-12", "Dec"]].forEach(function (pair) {
      var b = buckets[pair[0]] || { km: 0, low: 0, mod: 0, hard: 0 };
      var t = b.low + b.mod + b.hard;
      out.push({ lab: pair[1], km: b.km, mix: t ? [b.low / t, b.mod / t, b.hard / t] : [0, 0, 0], partial: pair[1] === "Nov" || pair[1] === "Dec" });
    });
    return out;
  })();

  /* the habit: the streak and the Eddington number */
  var habit = (function () {
    var byDay = {};
    runs.forEach(function (r) { byDay[r.off] = (byDay[r.off] || 0) + r.km; });
    var days = Object.keys(byDay).map(Number);
    var counts = [];
    for (var e = 1; e <= 20; e++) {
      counts.push({ e: e, n: days.filter(function (d) { return byDay[d] >= e; }).length });
    }
    var num = 0;
    counts.forEach(function (c) { if (c.n >= c.e) { num = c.e; } });
    var set = {};
    runs.forEach(function (r) { set[r.off] = 1; });
    var s = 0, o = 78;
    while (set[o]) { s++; o--; }
    return { counts: counts, num: num, days: days.length, streak: s };
  })();

  /* the shape: seven facets, on one scale */
  var facets = (function () {
    var kinds = {}, daySet = {};
    runs.forEach(function (r) { kinds[r.kind] = 1; daySet[r.dow] = 1; });
    var consistent = weekAgg.filter(function (w) { return w.n >= 4; }).length;
    return {
      volume: bandTotals.km,
      consistency: consistent / 12,
      intensity: (bandTotals.mod + bandTotals.hard) / bandTotals.min,
      duration: bandTotals.min / runs.length,
      density: runs.length / 12,
      variety: Object.keys(kinds).length,
      days: Object.keys(daySet).length
    };
  })();

  /* the same seven facets over the period before — the same span, one week earlier */
  var facetsPrior = (function () {
    var list = A_prior_runs();
    var low = 0, mod = 0, hard = 0, min = 0, km = 0, kinds = {}, days = {}, n = 0;
    list.forEach(function (r) {
      low += r.low; mod += r.mod; hard += r.hard; min += r.min; km += r.km;
      kinds[r.kind] = 1; days[r.dow] = 1; n++;
    });
    var perWeek = {};
    list.forEach(function (r) {
      var w = Math.floor((r.off + 7) / 7);
      (perWeek[w] = perWeek[w] || []).push(r);
    });
    var consistent = Object.keys(perWeek).filter(function (k) { return perWeek[k].length >= 4; }).length / 12;
    return {
      volume: km, consistency: consistent, intensity: min ? (mod + hard) / min : 0,
      duration: n ? min / n : 0, density: n / 12, variety: Object.keys(kinds).length,
      days: Object.keys(days).length
    };
  })();

  function A_prior_runs() {
    var out = [];
    function push(off, r) {
      out.push({ off:off, dow:r[0], km:r[1], min:r[2], mod:r[3], hard:r[4],
        low:r[2]-r[3]-r[4], kind:r[8] });
    }
    prior.r.forEach(function (r) { push(prior.off + r[0], r); });
    weeks.slice(0, 10).forEach(function (w) {
      w.r.forEach(function (r) { push(w.off + r[0], r); });
    });
    weeks[10].r.filter(function (r) { return r[0] <= 1; }).forEach(function (r) { push(weeks[10].off + r[0], r); });
    return out;
  }

  /* ------------------------------------------------------------------
     4 · THE LEDGER — the window's own answers
     the band times and the last dates are the ledger's; the shares are
     the ledger's rounded split of the same band times
     ------------------------------------------------------------------ */

  var ledger = {
    /* THE TWO BASES. The band times below are the WATCH'S OWN record of
       each run — the watch's own zones, over the whole run, stops
       included. They are not the app's own zone time, which exists for
       one run of this window: the watch's configuration was first read on
       25 November 2026. A distribution drawn on the watch's own bands is
       the watch's reading of the running, and it says so on every card. */
    basis: "the watch's own zones — the watch's own record of each run",
    appBasis: "your own zones — 1 of the 34 runs, the model was read on 25 Nov 2026",
    zoneSplit: [
      { z: "Z1", pct: 1.18 }, { z: "Z2", pct: 5.19 }, { z: "Z3", pct: 38.68 },
      { z: "Z4", pct: 50.63 }, { z: "Z5", pct: 4.33 }
    ],
    outsidePct: 0,
    rollup: { low: 6.4, moderate: 38.7, high: 55.0 },
    bands: [
      {
        name: "Z1–Z2", kind: "low", time: "2 h 11 m", mins: bandTotals.low, share: 6.4,
        runs: 34, last: "26 Nov 2026",
        change: "−9 m", changeText: "9 m less than the same span, one week earlier (2 h 11 m against 2 h 20 m)",
        caveat: null
      },
      {
        name: "Z3", kind: "moderate", time: "13 h 16 m", mins: bandTotals.mod, share: 38.7,
        runs: 34, last: "26 Nov 2026",
        change: "−55 m", changeText: "55 m less than the same span, one week earlier (13 h 16 m against 14 h 11 m)",
        caveat: null
      },
      {
        name: "Z4–Z5", kind: "high", time: "18 h 51 m", mins: bandTotals.hard, share: 55.0,
        runs: 31, last: "26 Nov 2026", lastNote: "9 days before the end of this period",
        change: "−1 h 41 m", changeText: "1 h 41 m less than the same span, one week earlier (18 h 51 m against 20 h 32 m) · 31 runs reached Z4, 19 reached Z5",
        caveat: "These are the watch's own bands, and they are wide — its first zone opens at 99 bpm. The share is the watch's reading of the running, not a statement about the training; your own bands (128 / 142 / 156 / 169 / 183) would read the same running the other way."
      }
    ],
    longest: {
      name: "Longest run", km: 21.3, time: "2 h 17 m", date: "27 Sep 2026", share: 7,
      change: "+0.0 km", changeText: "the same run was the longest of the 12 weeks before it (21.3 km on 27 Sep 2026)"
    },
    repeated: {
      name: "Repeated work", time: null, share: null, runs: null, last: null,
      change: null, changeText: "not recorded — the runs in this period carry no workout steps"
    },
    coverage: "34 of 34 runs carry the watch's own zone minutes · your own zone time covers 1 of the 34"
  };

  /* ------------------------------------------------------------------
     5 · THE LOAD — the model's own numbers
     ------------------------------------------------------------------ */

  var load = {
    acute: 118, chronic: 84, form: 34, ratio: 1.40, k: 1.92,
    scenario: "with no training for 7 days, 1.40 is expected to come back inside 0.8 to 1.3 in about a day",
    band: [0.8, 1.3]
  };

  /* ------------------------------------------------------------------
     6 · THE RACE, THE GOAL, THE LADDER, THE CURVE
     the chain: a typed race time → VDOT → the race paces → the rules

     Every number in this section is the core's own output — see
     crates/stride-core/tests/real_athlete.rs, which prints it.
     ------------------------------------------------------------------ */

  var race = {
    name: "10K", km: 10, sec: 3330, time: "55:30", date: "29 Nov 2026",
    enteredOn: "29 Nov 2026", changedOn: null, vdot: 35.4
  };
  var goal = { name: "a 10K", km: 10 };

  /* the equivalents — Riegel's form from the typed race (vo2::equivalents) */
  var equivalents = {
    "5 km": 1597.17, "10 km": 3330, "15 km": 5118.01, "30 km": 10670.70,
    "half marathon": 7347.32, "marathon": 15318.66
  };
  var equivText = {};
  Object.keys(equivalents).forEach(function (k) { equivText[k] = timeText(equivalents[k]); });

  var hmPace = 348.256;              /* 2:02:27 over 21.0975 km */
  var k15 = equivalents["15 km"], k15Pace = 341.201;
  var mile10 = 5514.32, mile10Pace = 342.644;
  var marPace = 363.045;
  var tenK = race.sec / race.km;     /* 333 — the typed race's own pace */

  /* the two ends of the threshold band, for a 10K goal: the 10K pace and
     10–15 s/mi slower (training_paces::threshold_band) */
  var ltFast = 349.093, ltSlow = 357.140;
  /* the long run: the 10K pace × 1.20–1.33, then the 15K–half pace ×
     1.17–1.29 */
  var longStartFast = 399.600, longStartSlow = 442.890;
  var longFinishFast = 399.205, longFinishSlow = 449.250;
  /* the recovery pace: +75 s/km off the 15K race pace */
  var recoveryPace = 416.201;

  var ladder = {
    source: "From your 10K in 55:30 on 29 Nov 2026 · entered 29 Nov 2026.",
    rungs: [
      {
        name: "Threshold (LT)", value: paceText(ltFast) + "–" + paceText(ltSlow),
        rule: "for your 10K goal race", bandHr: [158, 179], bandPace: [ltFast, ltSlow],
        owner: "method", note: "the hour pace — the pace you could race for about an hour (ch. 1, ch. 7) — on a 10K goal, where the book takes the 10K pace and adds 10–15 s/mi"
      },
      {
        name: "The goal race", value: paceText(tenK),
        rule: "a 10K", bandHr: null, bandPace: [tenK, tenK],
        owner: "athlete", note: "the goal distance — its pace is the typed race itself, not a race that was run"
      },
      {
        name: "Marathon pace", value: paceText(marPace),
        rule: "worked out from your race", bandHr: null, bandPace: [marPace, marPace],
        owner: "engine", note: "no method rule ships; no band"
      },
      {
        name: "Long run", value: paceText(longStartSlow) + " → " + paceText(longFinishFast),
        rule: "your 10K pace × 1.20–1.33, then the 15K–half pace × 1.17–1.29",
        bandHr: [146, 165], bandPace: [longStartSlow, longFinishFast],
        finishBand: [longFinishFast, longFinishSlow],
        owner: "method", note: "it starts at the slow end of the early band and points at the faster end of the latter"
      },
      {
        name: "General aerobic", value: "no pace of its own",
        rule: "yours — no rule of its own", bandHr: [138, 160], bandPace: null,
        owner: "athlete", note: "70–81 % maxHR / 62–75 % HRR — no pace rule (ch. 7, ch. 8)"
      },
      {
        name: "Recovery", value: paceText(recoveryPace),
        rule: "+75 s/km slower than your 15K race pace", bandHr: [null, 150], bandPace: [recoveryPace, recoveryPace],
        owner: "method", note: "+120 s/mi (+75 s/km) off the 15K–HM race pace; below 76 % maxHR (ch. 2, ch. 7)"
      }
    ],
    legend: [
      { kind: "method", label: "the plan's band" },
      { kind: "athlete", label: "your own band" },
      { kind: "floor", label: "where your zones start" },
      { kind: "dot-method", label: "the plan's pace" },
      { kind: "dot-athlete", label: "your own pace" },
      { kind: "dot-engine", label: "worked out from your race" }
    ]
  };

  /* the physiological-cost curve — the shape the prototype drew, with this
     athlete's own races placed on it at their durations */
  var curve = {
    vdot: race.vdot,
    races: [
      { label: "your 10K in 55:30 on 29 Nov 2026", min: race.sec / 60, kind: "dot" },
      { label: "your fastest 10K — 55:15 on 1 Mar 2026", min: 3314.946 / 60, kind: "ring", pace: 331.03 }
    ],
    sessions: [
      { label: "the lactate-threshold session", minFrom: 20, minTo: 40, kind: "rect" },
      { label: "the long run", minFrom: 126, minTo: 147, kind: "rect" },
      { label: "the recovery run", minFrom: 33.5, minTo: 55.8, kind: "line" }
    ],
    fieldTest: 45,
    equivalents: [
      { label: "5K", time: timeText(equivalents["5 km"]), pace: paceText(equivalents["5 km"] / 5) },
      { label: "10K", time: timeText(equivalents["10 km"]), pace: paceText(equivalents["10 km"] / 10) },
      { label: "15K", time: timeText(equivalents["15 km"]), pace: paceText(equivalents["15 km"] / 15) },
      { label: "HM", time: timeText(equivalents["half marathon"]), pace: paceText(hmPace) },
      { label: "marathon", time: timeText(equivalents["marathon"]), pace: paceText(marPace) }
    ],
    assumes: [
      "Your fitness number " + race.vdot + ", from your 10K in 55:30 on 29 Nov 2026 (entered 29 Nov 2026).",
      "The training plan's paces and durations — the threshold session at the hour-pace band for 20–40 minutes, the long run from 11 to 17 miles, the recovery run at 3–5 miles (book ch. 1, ch. 2, ch. 7).",
      "The times your 10K gives for the other distances: 5K " + timeText(equivalents["5 km"]) + " · 10K " + timeText(equivalents["10 km"]) + " · 15K " + timeText(equivalents["15 km"]) + " · half " + timeText(equivalents["half marathon"]) + " · marathon " + timeText(equivalents["marathon"]) + "."
    ]
  };

  /* ------------------------------------------------------------------
     7 · THE THRESHOLD — four sources, one choice, a dated history
     ------------------------------------------------------------------ */

  var threshold = {
    base: "the Pfitzinger 10K plan",
    chosen: "watch",
    chosenDate: "25 Nov 2026",
    chosenValue: "177 bpm",
    chosenSource: "the start of your watch's fifth zone · read from your watch on 25 Nov 2026",
    candidates: [
      {
        id: "watch", where: "your watch's zones",
        value: zoneModel.floors[4] + " bpm", hr: zoneModel.floors[4], pace: null,
        source: "the start of your watch's fifth zone · read from your watch on 25 Nov 2026",
        rule: null,
        limit: "the app cannot check what was put into the watch"
      },
      {
        id: "race", where: "from your 10K",
        value: paceText(k15Pace) + "–" + paceText(mile10Pace) + " /km", hr: null,
        paceLow: k15Pace, paceHigh: mile10Pace,
        source: "your 10K in 55:30 on 29 Nov 2026",
        rule: "the plan's rule — the pace you could race for about an hour: the band between your 15K pace (" + timeText(k15) + ") and your 10-mile pace (" + timeText(mile10) + ")",
        limit: "a race is a race, not a test — the pace carries that day's conditions"
      },
      {
        id: "test", where: "from a field test",
        value: "169 bpm · 6:19 /km", hr: 169, pace: 379.236, minutes: 50,
        source: "your 5 km time trial on 19 Aug 2025",
        rule: "the plan's rule — your pace and heart rate over the last 30 minutes",
        limit: "the estimate carries the run's conditions, the effort across the window, and the watch's heart-rate accuracy; the rule assumes a 45-minute time trial on a flat course"
      },
      {
        id: "typed", where: "entered by you",
        value: "no number entered", hr: null, pace: null,
        paceLow: null, paceHigh: null,
        source: "nothing was entered",
        rule: null,
        limit: "the app cannot check what the number was taken from"
      }
    ],
    history: [
      { date: "25 Nov 2026", value: "177 bpm", source: "the start of your watch's fifth zone, read on 25 Nov 2026" }
    ],
    ownRuns: [
      { mins: 37, hr: 159 }, { mins: 41, hr: 162 }, { mins: 54, hr: 161 },
      { mins: 68, hr: 166 }, { mins: 79, hr: 167 }
    ],
    disagreement: [177, 169]
  };

  /* ------------------------------------------------------------------
     7b · THE HEART RATES — the athlete's own declaration

     The declaration in force is the athlete's own: a maximum of 197 bpm,
     read from the watch's zone model on 25 Nov 2026, and a resting rate of
     59 bpm — the median of the athlete's own daily readings.
     ------------------------------------------------------------------ */

  /* the rule, as published by Garmin — the five-zone ladder, and the two
     ranges it can be applied on: the maximum heart rate, or the heart-rate
     reserve (maximum minus resting). Cited in exploration/heart-rate-setup.md. */
  var hrRule = {
    shares: [0.5, 0.6, 0.7, 0.8, 0.9],
    source: "Garmin's published five-zone ladder",
    cite: "Forerunner 245/245 Music Owner's Manual, \"Heart Rate Zone Calculations\"; Garmin, \"How You Can Train by Heart Rate Zones Using Garmin\""
  };

  /* the ladder, applied to the range the declaration supports:
     both numbers → the heart-rate reserve; a maximum alone → the maximum. */
  function hrBands(max, rest) {
    if (max == null) { return null; }
    var range = (rest == null) ? max : max - rest;
    var base = (rest == null) ? 0 : rest;
    return {
      floors: hrRule.shares.map(function (p) { return Math.round(base + p * range); }),
      top: max,
      reserve: (rest == null) ? null : max - rest,
      basis: (rest == null) ? "from your maximum heart rate" : "from your maximum heart rate and your resting heart rate"
    };
  }

  var heartRates = {
    /* the declaration in force */
    inForce: {
      max: 197, maxSource: "from my watch", maxMeasured: "25 Nov 2026",
      rest: 59, restSource: "from my watch", restMeasured: "25 Nov 2026",
      entered: "25 Nov 2026"
    },
    /* the dated history — the earlier declaration stays, with its own date.
       The athlete has one declaration so far: the watch's model, read on
       25 Nov 2026, and the resting rate measured over their own readings. */
    history: [
      {
        max: 197, maxSource: "from my watch", maxMeasured: "25 Nov 2026",
        rest: 59, restSource: "from my watch", restMeasured: "25 Nov 2026",
        entered: "25 Nov 2026"
      }
    ],
    /* the closed list of sources — the athlete's own words for where a
       number came from. Nothing free, nothing for the app to interpret. */
    sources: [
      { id: "watch", label: "from my watch" },
      { id: "test", label: "from a test" },
      { id: "doctor_lab", label: "from a doctor or a lab" },
      { id: "partner_watch", label: "from my training partner's watch" },
      { id: "typed", label: "typed" }
    ],
    rule: hrRule
  };

  heartRates.bands = hrBands(heartRates.inForce.max, heartRates.inForce.rest);
  heartRates.bandsMaxOnly = hrBands(heartRates.inForce.max, null);
  heartRates.bandsEarlier = null;
  /* the watch's own dated fact, for the side-by-side */
  heartRates.watchFloors = zoneModel.floors.slice();
  heartRates.watchMax = zoneModel.maxHr;
  heartRates.watchReadOn = zoneModel.readOn;
  /* the difference, boundary by boundary: declared − watch */
  heartRates.difference = heartRates.bands.floors.map(function (f, i) {
    return f - heartRates.watchFloors[i];
  });

  /* ------------------------------------------------------------------
     8 · THE PLAN — the adopted Pfitzinger 10K plan
     ------------------------------------------------------------------ */

  var plan = {
    /* No programme has been adopted. The rig's own answer is the BASELINE:
       the usual week, inferred from the last 8 weeks of the athlete's own
       history. It is not paced from a race, and the surfaces say so. */
    base: "your usual week, inferred from your history (8 weeks)",
    adopted: null,
    anchor: null,
    pacing: null,
    pacingSource: "the usual week is inferred from your history — it is not paced from a race",
    weekLabel: "Mon 30 Nov – Sun 6 Dec 2026",
    week: [
      { dow: 0, day: "Mon 30 Nov", kind: "Easy", km: 7.4, pace: "no pace of its own", hr: "138–160 bpm", state: "planned", actual: "" },
      { dow: 1, day: "Tue 1 Dec", kind: "Long", km: 9.3, pace: "7:23 → 6:39 /km", hr: "146–165 bpm", state: "planned", actual: "" },
      { dow: 2, day: "Wed 2 Dec", kind: "no session", km: 0, pace: "", hr: "", state: "", actual: "" },
      { dow: 3, day: "Thu 3 Dec", kind: "Quality", km: 8.3, pace: "5:49–5:57 /km", hr: "158–179 bpm", state: "planned", actual: "" },
      { dow: 4, day: "Fri 4 Dec", kind: "no session", km: 0, pace: "", hr: "", state: "", actual: "" },
      { dow: 5, day: "Sat 5 Dec", kind: "no session", km: 0, pace: "", hr: "", state: "", actual: "" },
      { dow: 6, day: "Sun 6 Dec", kind: "no session", km: 0, pace: "", hr: "", state: "", actual: "" }
    ],
    alternatives: [
      { kind: "Easy", km: 7.4, pace: "no pace of its own", hr: "138–160 bpm" },
      { kind: "Long", km: 9.3, pace: "7:23 → 6:39 /km", hr: "146–165 bpm" }
    ],
    priorLongRun: null
  };

  /* ------------------------------------------------------------------
     9 · THE BODY — last night, and the patterns
     ------------------------------------------------------------------ */

  var body = {
    date: "26 Nov 2026",
    night: "25 – 26 Nov 2026",
    rest: { dir: "not enough data yet", count: 0, of: 0 },
    signals: [
      { name: "Sleep", value: "6 h 27 m", dir: "not enough data yet", tail: "22 nights are not enough for a comparison", band: [55, 61], valueMin: 387 },
      { name: "Resting heart rate", value: "60 bpm", dir: "not enough data yet", tail: "22 nights are not enough for a comparison", band: [55, 61], valueMin: 60 },
      { name: "HRV", value: "", dir: "", tail: "not recorded — the watch did not send it", band: null, valueMin: null }
    ],
    sleepStages: { deep: 97, rem: 79, light: 210, awake: 1, total: 387 },
    /* the night as it happened: the stages are the watch's own totals, and
       the minute-by-minute blocks are not exposed */
    sleepBlocks: [],
    sleepStart: null,
    patterns: [],
    dates: [
      { date: "19 Nov", sleep: 411, rhr: 56, hrv: null },
      { date: "20 Nov", sleep: 321, rhr: 48, hrv: null },
      { date: "21 Nov", sleep: 536, rhr: 56, hvr: null, hrv: null },
      { date: "22 Nov", sleep: 582, rhr: 58, hrv: null },
      { date: "23 Nov", sleep: 534, rhr: 59, hrv: null },
      { date: "24 Nov", sleep: 369, rhr: 58, hrv: null },
      { date: "25 Nov", sleep: 371, rhr: 56, hrv: null },
      { date: "26 Nov", sleep: 387, rhr: 60, hrv: null }
    ]
  };

  /* ------------------------------------------------------------------
     10 · THE FEATURED RUN — the long run of 21 Nov 2026
     ------------------------------------------------------------------ */

  var featured = {
    id: "run-27-sep",
    title: "Bengaluru Running",
    date: "27 Sep 2026",
    dateLabel: "Sun 27 Sep",
    km: 21.3, min: 137, moving: "2 h 17 m", elapsed: "2 h 17 m",
    pace: 385, paceText: "6:25 /km", avgHr: 168, maxHr: 183,
    elevationGain: 261, elevationLoss: null, cadence: 165,
    /* the app's own zone time for this run: there is none — the watch's
       configuration was first read on 25 November 2026 */
    zones: null,
    splits: [
      { lap: 1, km: 1.0, sec: 399, pace: 399, hr: 147 },
      { lap: 2, km: 1.0, sec: 369, pace: 369, hr: 164 },
      { lap: 3, km: 1.0, sec: 386, pace: 386, hr: 168 },
      { lap: 4, km: 1.0, sec: 372, pace: 372, hr: 170 },
      { lap: 5, km: 1.0, sec: 366, pace: 366, hr: 169 }
    ],
    form: [
      { name: "cadence", value: "164.6 spm", dir: "about usual", tail: null },
      { name: "cadence variability", value: "0.5 %", dir: "", tail: "" },
      { name: "pace variability", value: "3.4 %", dir: "", tail: "" },
      { name: "cadence drift", value: "+0.1 %", dir: "", tail: "" },
      { name: "heart-rate drift", value: "+1 bpm", dir: "", tail: "" },
      { name: "pace drift", value: "+1 s/km", dir: "", tail: "" },
      { name: "efficiency factor", value: "", dir: "", tail: "no maximum heart rate to measure the efficiency factor against" },
      { name: "aerobic decoupling", value: "", dir: "", tail: "no maximum heart rate to measure the efficiency factor against" },
      { name: "stride length", value: "", dir: "", tail: "the run's file carries no stride length" }
    ],
    update: "The second half was 1 s/km slower than the first, and your heart rate was 1 bpm higher over the run.",
    updateFacts: ["pace drift +1 s/km", "heart-rate drift +1 bpm", "cadence 164.6 spm"],
    againstPlan: "no plan is adopted — the rig's own answer is the usual week, inferred from your history",
    note: null,
    ledgerRow: null,
    ledgerNote: "the last run in Z4–Z5 was on 26 Nov 2026 — 9 days before the end of the window",
    sleepLink: null,
    /* the route: the run's own coordinates stay on the rig — they are not
       in this tree, and nothing here draws them */
    route: [],
    /* the chart series: the run's own samples */
    hrSeries: [102, 154, 156, 172, 172, 176, 182, 168, 170, 169, 168, 168, 169, 168, 170, 169, 166, 170, 167, 175, 173, 169, 168, 175, 171, 164, 167, 170, 165, 171],
    paceSeries: [901, 424, 371, 380, 387, 425, 373, 346, 365, 371, 352, 366, 350, 373, 375, 390, 388, 408, 383, 371, 377, 380, 356, 373, 393, 404, 599, 425, 390, 366],
    altSeries: [0, -15, 1, 8, 8, -7, -10, -15, -16, -16, -4, 9, 14, 18, 13, 4, 11, -1, 5, 11]
  };

  /* the film: the zone ribbon and the playhead of the same run */
  var film = {
    run: "27 Sep 2026",
    /* the app's own zone time for this run: there is none — the watch's
       configuration was first read on 25 November 2026 */
    ribbon: [],
    frames: 30,
    playhead: 19
  };

  /* ------------------------------------------------------------------
     11 · COMPARE — two runs, three weeks apart
     ------------------------------------------------------------------ */

  var compare = {
    basis: "Different distances — read with care",
    a: {
      id: "run-27-sep", date: "27 Sep 2026", km: 21.3, min: 137, moving: "2 h 17 m",
      pace: "6:25 /km", hr: 168, elevation: 261, cadence: 165
    },
    b: {
      id: "run-14-nov", date: "14 Nov 2026", km: 13.6, min: 100, moving: "1 h 40 m",
      pace: "7:24 /km", hr: 156, elevation: null, cadence: null
    },
    metrics: [
      { name: "distance", a: "21.3 km", b: "13.6 km", diff: "−7.7 km" },
      { name: "time you were running", a: "2 h 17 m", b: "1 h 40 m", diff: "−36 m" },
      { name: "pace", a: "6:25 /km", b: "7:24 /km", diff: "+59 s/km" },
      { name: "average heart rate", a: "168 bpm", b: "156 bpm", diff: "−12 bpm" }
    ]
  };

  /* ------------------------------------------------------------------
     12 · THE YEAR — the months, the calendar, what changed
     ------------------------------------------------------------------ */

  var year = {
    label: "2026",
    months: monthsSeries,
    calendar: {
      /* one entry per day of 2026 that the window touches */
      from: "1 Jan 2026", to: "31 Dec 2026",
      months: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
      days: buildYearDays()
    },
    changed: [
      { what: "distance", a: "1 676 km", b: "565 km" },
      { what: "runs", a: "187", b: "58" },
      { what: "the longest run", a: "22.4 km", b: "20.4 km" },
      { what: "the zone mix", a: "84 % low", b: "84 % low" }
    ],
    changedNote: "The two periods are different lengths — this is the same span of the year, and the nine months before it."
  };

  function buildYearDays() {
    var out = [];
    var first = Date.UTC(2026, 0, 1);
    var last = Date.UTC(2026, 11, 31);
    var byDay = {};
    runs.forEach(function (r) { byDay[r.off] = (byDay[r.off] || 0) + r.km; });
    for (var t = first; t <= last; t += 86400000) {
      var off = Math.round((t - ORIGIN) / 86400000);
      out.push({ off: off, km: byDay[off] || 0, inWindow: off >= 0 && off <= 78 });
    }
    return out;
  }

  /* ------------------------------------------------------------------
     13 · RUNS — the calendar, the filters, the compare tray
     ------------------------------------------------------------------ */

  var runsScreen = {
    month: "November 2026",
    filters: [
      { label: "search", value: "" },
      { label: "from", value: "7 Sep 2026" },
      { label: "through", value: "24 Nov 2026" },
      { label: "scope", value: "runs" }
    ],
    tray: { a: "21 Nov 2026 · 20.4 km", b: "31 Oct 2026 · 19.6 km", action: "compare these two" },
    import: "Import a FIT file",
    groups: [
      {
        label: "This week", runs: runs.filter(function (r) { return r.off >= 77; })
      },
      {
        label: "Last week", runs: runs.filter(function (r) { return r.off >= 70 && r.off < 77; })
      },
      {
        label: "16 – 22 Nov", runs: runs.filter(function (r) { return r.off >= 63 && r.off < 70; })
      }
    ]
  };

  /* ------------------------------------------------------------------
     14 · THE STATES — the absences the screens have to hold
     ------------------------------------------------------------------ */

  var states = {
    noZoneModel: {
      name: "No zones yet",
      says: "The intensity family has no value and says why, in the core's own words. The shape family does not depend on the model, so it still answers.",
      lines: [
        "No zones yet — your watch's heart-rate zones have not come through.",
        "No split, no zone times, no shares and no last dates. The runs themselves are still there."
      ]
    },
    noRace: {
      name: "No race entered yet",
      says: "The ladder and the curve are drawn empty, and each says what it needs and where that would come from.",
      lines: [
        "No race entered yet — the race times and the training paces are not worked out.",
        "A race is entered as distance, time and the day of the race; the name is optional."
      ]
    },
    noPlan: {
      name: "No plan adopted yet",
      says: "The plan's outline is gone from the pictures, the session row is absent, and each says why.",
      lines: [
        "No plan adopted yet — there are no sessions to show.",
        "The runs themselves are still drawn, as they are."
      ]
    },
    noThreshold: {
      name: "No threshold chosen yet",
      says: "Nothing is stored. Every answer that depends on a threshold is a no value with a reason, and the reasons name where the number would come from.",
      lines: [
        "No threshold chosen yet. Everything that needs one says what is missing.",
        "It could come from your watch's zones, a race, a field test, or a number you enter."
      ]
    },
    emptyWindow: {
      name: "No runs recorded",
      says: "One line, in the core's words — never 'rest': a day without a recorded run may be a forgotten watch.",
      lines: [
        "No runs recorded.",
        "The kinds of run, the split and your zones are not shown: there is nothing for them to hold."
      ]
    },
    noHeartRate: {
      name: "No heart rate recorded",
      says: "One family answers and the other does not. The shape rows come from distance, time and the watch's workout steps, and need no heart rate.",
      lines: [
        "No heart rate recorded — none of the runs in this period recorded a heart rate.",
        "Nothing was measured, so there are no zone rows — never 0 m."
      ]
    }
  };

  /* ------------------------------------------------------------------
     15 · THE PRODUCT'S OWN STRINGS
     The numbers the screens show, as words. They live here so that the
     markup holds no numbers of its own: end-to-end.html reads these.
     ------------------------------------------------------------------ */

  var copy = {
    today: {
      hero: {
        title: "The last run", date: "26 Nov 2026",
        dist: "8.3 km", time: "56 m", pace: "6:45 /km", hr: "154 bpm",
        kind: "tempo", band: "", bandTime: "",
        bandShare: "", hour: "06:00"
      },
      figures: [
        ["distance", "8.3 km"], ["time you were running", "56 m"],
        ["pace", "6:45 /km"], ["average heart rate", "154 bpm"]
      ],
      week: {
        value: "24.5 km", change: "",
        note: "Mon 23 Nov, Tue 24 Nov and Wed 26 Nov."
      },
      form: { value: "−11.4", detail: "the difference · last 7 days 41.1 · last 6 weeks 29.7 · 1.38 times the last 6 weeks" },
      habit: { streak: "no streak running", eddington: "6 km on 11 days",
        days: "34 days with a run recorded, in the last 12 weeks." },
      options: [
        { kind: "Easy", km: "7.4 km", pace: "no pace of its own", hr: "138–160 bpm", day: "Mon 30 Nov" },
        { kind: "Long", km: "9.3 km", pace: "7:23 → 6:39 /km", hr: "146–165 bpm", day: "Tue 1 Dec" }
      ],
      night: { label: "Rest", dir: "could be better", count: "2 of 3 signals below your usual", date: "23 – 24 Nov 2026" },
      vitals: [
        { name: "Sleep", value: "6 h 10 m", dir: "could be better", tail: "1 h 10 m less than your usual" },
        { name: "Resting heart rate", value: "54 bpm", dir: "about usual", tail: "2 bpm above your usual" },
        { name: "HRV", value: "48 ms", dir: "could be better", tail: "9 ms below your usual" }
      ],
      sleep: { total: "6 h 10 m" },
      link: { text: "see all of it in Body →" }
    },
    progress: {
      window: { label: "14 Sep – 5 Dec 2026", sub: "last 12 weeks",
        line: "34 runs · 34 h 21 m of the time you were running · 289.0 km" }
    },
    runs: {
      filters: [["search", "—"], ["from", "14 Sep 2026"], ["through", "5 Dec 2026"], ["showing", "runs"]],
      tray: { a: "27 Sep 2026 · 21.3 km", b: "14 Nov 2026 · 13.6 km", action: "compare these two →" },
      listCount: "34 runs in the last 12 weeks"
    },
    run: {
      title: "Bengaluru Running", date: "Sun 27 Sep 2026",
      headline: "21.3 km · 2 h 17 m · 6:25 /km · 168 bpm",
      rows: [["time you were running", "2 h 17 m"], ["the whole run", "2 h 17 m"],
             ["elevation gain", "261 m"], ["average cadence", "164.6 spm"]],
      sentence: "21.3 km in 2 h 17 m — the longest run of the last 12 weeks.",
      ledgerRow: "",

      cursor: { at: "14:20", distance: "10.2 km", pace: "5:48 /km", hr: "148 bpm", alt: "27 m" },
      effort: [["Z1", "20 m", "17 %"], ["Z2", "65 m", "55 %"], ["Z3", "34 m", "29 %"],
               ["Z4", "0 m", "0 %"], ["Z5", "0 m", "0 %"], ["outside", "0 m", "0 %"],
               ["not moving", "3 m", "—"]],
      splitsNote: "the watch’s own laps",
    },
    pace: {
      axes: "Heart rate on the left, from your own zones; pace on the right, from the race you entered. A heart rate and a pace are different things, and one is never turned into the other.",
      curveRoute: "/insights/pace-curve",
      rule: "The training plan’s heart-rate bands are percentages of your maximum heart rate. This curve is a different measure — the share of your maximum oxygen uptake a duration holds — so the plan’s bands are named here and never drawn on it."
    },
    threshold: {
      used: [["the plan’s pacing", "used"], ["the 80/20 plan’s easy-day bands", "not set yet"],
             ["the threshold pace on the training-paces card", "the plan’s own rule"],
             ["the zone times on your runs", "your own zones"]],
    },
    plan: {
      paces: [["Easy", "no pace of its own"], ["Long", "7:23 → 6:39 /km"], ["Quality", "5:49–5:57 /km"]],
      source: null,
    },
    body: {
      signalsNote: "Each signal on its own: the value, its direction against your own usual band, and the arithmetic that produced the direction."
    },
    compare: {
      picker: "14 Nov 2026 · 13.6 km"
    },
    film: {},
    states: {
      noZoneModel: { title: "No zones yet", note: "your watch’s heart-rate zones have not come through." },
      noRace: { title: "No race entered yet", note: "the training paces are not worked out." },
      noPlan: { title: "No plan adopted yet", note: "there are no sessions to show." },
      noThreshold: { title: "No threshold chosen yet.", note: "it could come from your watch’s zones, a race, a field test, or a number you enter." },
      emptyWindow: { title: "No runs recorded." },
      noHeartRate: { title: "No heart rate recorded", note: "none of the runs in this period recorded a heart rate." }
    }
  };

  /* ------------------------------------------------------------------
     EXPORT
     ------------------------------------------------------------------ */

  var A = {
    meta: meta, zoneModel: zoneModel, weeks: weeks, prior: prior, runs: runs,
    weekAgg: weekAgg, bands: bandTotals, dayLabel: dayLabel, dateFull: dateFull,
    dur: dur, paceText: paceText, timeText: timeText, kmText: kmText, signedKm: signedKm, signedMin: signedMin,
    DAY: DAY, ledger: ledger, load: load, race: race, goal: goal, equivalents: equivalents,
    equivText: equivText, ladder: ladder, curve: curve, threshold: threshold, plan: plan,
    heartRates: heartRates,
    body: body, featured: featured, film: film, compare: compare, year: year,
    runsScreen: runsScreen, states: states, copy: copy, habit: habit, facets: facets, facetsPrior: facetsPrior,
    monthsSeries: monthsSeries,
    lastDayWhere: lastDayWhere
  };

  if (typeof window !== "undefined") { window.ATHLETE = A; }
  if (typeof module !== "undefined" && module.exports) { module.exports = A; }
})();
