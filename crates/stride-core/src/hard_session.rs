//! The hard-session bands: the polarised scale, as paces.
//!
//! **Where the scale comes from.** The seven zones and their shares are
//! the **80/20 product's own documentation**, not a research finding: the
//! scale is set from the threshold (LTHR), Z1 72–81 %, Z2 81–90 %, X 90–95 %,
//! Z3 95–100 %, Y 100–102 %, Z4 102–105 %, Z5 above 105 % **of threshold
//! speed** (`exploration/plan-bases-spec.md` §10, and the spine's R3). The
//! app prints the scale as product documentation and never as a rule of
//! physiology; the research behind the distribution is cited separately,
//! where it is cited at all.
//!
//! **What a zone is.** A zone at *f* % of threshold speed holds the paces
//! whose speed sits between *f* % and *(f + width)* % of the athlete's
//! threshold speed. **The threshold's own band is the anchor**: a zone's
//! fastest pace is the threshold's fastest pace divided by the zone's
//! highest share, and its slowest pace is the threshold's slowest pace
//! divided by the zone's lowest share. Above the threshold the edges
//! cross, so the band is ordered by pace and not by share.
//!
//! **The two avoided zones.** X (90–95 %) and Y (100–102 %) are the
//! product's own "avoid" bands — the zones a runner is meant to live
//! *between*. They are carried with their shares and marked, and the app
//! does not draw them as places to train.
//!
//! **What it is not.** This is a scale, not a verdict, and it is not the
//! athlete's plan: the rig states the bands and the athlete decides what
//! to do with them. A threshold the athlete has not chosen is **no value
//! with a reason** — the scale has nothing to anchor on.

use serde::{Deserialize, Serialize};

use crate::training_paces::PaceBand;
use crate::units;

/// One zone of the scale, as the product states it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    /// The zone's key: "z1", "z2", "x", "z3", "y", "z4", "z5".
    pub key: &'static str,
    /// The zone's name, as the scale names it: "Z3", "Zone 4".
    pub label: &'static str,
    /// The low end of the zone, as a share of threshold speed.
    pub share_low: f64,
    /// The high end of the zone, as a share of threshold speed.
    pub share_high: f64,
    /// Whether the scale asks the runner to avoid this zone.
    pub avoided: bool,
}

/// The scale, in its own order.
pub const ZONES: [Zone; 7] = [
    Zone {
        key: "z1",
        label: "Z1",
        share_low: 0.72,
        share_high: 0.81,
        avoided: false,
    },
    Zone {
        key: "z2",
        label: "Z2",
        share_low: 0.81,
        share_high: 0.90,
        avoided: false,
    },
    Zone {
        key: "x",
        label: "X",
        share_low: 0.90,
        share_high: 0.95,
        avoided: true,
    },
    Zone {
        key: "z3",
        label: "Z3",
        share_low: 0.95,
        share_high: 1.00,
        avoided: false,
    },
    Zone {
        key: "y",
        label: "Y",
        share_low: 1.00,
        share_high: 1.02,
        avoided: true,
    },
    Zone {
        key: "z4",
        label: "Z4",
        share_low: 1.02,
        share_high: 1.05,
        avoided: false,
    },
    Zone {
        key: "z5",
        label: "Z5",
        share_low: 1.05,
        share_high: 1.10,
        avoided: false,
    },
];

/// Where the scale is printed from.
pub const SOURCE: &str = "the 80/20 scale, as its own product documentation: zones set from the \
                          threshold, in shares of threshold speed — anchored here on the threshold \
                          pace band the ladder holds, because the rig holds no LTHR";

/// One zone, resolved for the athlete: the shares and the paces.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneBand {
    /// The zone's key.
    pub key: &'static str,
    /// The zone's name.
    pub label: &'static str,
    /// The low end of the zone, as a share of threshold speed.
    pub share_low: f64,
    /// The high end of the zone, as a share of threshold speed.
    pub share_high: f64,
    /// Whether the scale asks the runner to avoid this zone.
    pub avoided: bool,
    /// The zone's share of threshold speed, in the core's own words:
    /// "95-100 %".
    ///
    /// **The core renders it**, because the app never rounds a domain
    /// value of its own.
    pub share: String,
    /// The zone's paces, when the athlete has a threshold to anchor them on.
    pub pace: Option<PaceBand>,
}

/// The scale, resolved for one athlete.
///
/// **The threshold is the anchor, and it is a band.** A zone's fastest pace
/// is the threshold's fastest pace divided by the zone's highest share; its
/// slowest pace is the threshold's slowest pace divided by the zone's lowest
/// share. Above the threshold the two edges cross, so the band is ordered
/// by pace.
pub fn bands(threshold: Option<&PaceBand>) -> Vec<ZoneBand> {
    ZONES
        .iter()
        .map(|zone| ZoneBand {
            key: zone.key,
            label: zone.label,
            share_low: zone.share_low,
            share_high: zone.share_high,
            avoided: zone.avoided,
            share: share_line(zone),
            pace: threshold.and_then(|band| pace_of(zone, band)),
        })
        .collect()
}

/// The zone's share, as the core writes it.
fn share_line(zone: &Zone) -> String {
    format!(
        "{}-{} %",
        units::format_decimal(zone.share_low * 100.0, 0),
        units::format_decimal(zone.share_high * 100.0, 0)
    )
}

/// The paces of one zone, for a threshold band.
fn pace_of(zone: &Zone, threshold: &PaceBand) -> Option<PaceBand> {
    if !threshold.fast_s_per_km.is_finite() || !threshold.slow_s_per_km.is_finite() {
        return None;
    }
    if threshold.fast_s_per_km <= 0.0 || threshold.slow_s_per_km <= 0.0 {
        return None;
    }
    // The zone's fastest pace: the threshold's fastest pace, at the zone's
    // highest share of the speed.
    let fastest = threshold.fast_s_per_km / zone.share_high;
    // The zone's slowest pace: the threshold's slowest pace, at the zone's
    // lowest share.
    let slowest = threshold.slow_s_per_km / zone.share_low;
    let (fast, slow) = if fastest <= slowest {
        (fastest, slowest)
    } else {
        (slowest, fastest)
    };
    if !fast.is_finite() || !slow.is_finite() || fast <= 0.0 {
        return None;
    }
    Some(PaceBand::between(fast, slow))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    /// The threshold band the canonical athlete's own race gives.
    fn threshold() -> PaceBand {
        PaceBand::between(339.2, 342.3)
    }

    #[test]
    fn the_scale_carries_the_products_own_shares() {
        let zones = bands(Some(&threshold()));
        assert_eq!(zones.len(), 7);
        assert_eq!(zones[0].key, "z1");
        assert_eq!(zones[0].share_low, 0.72);
        assert_eq!(zones[6].key, "z5");
        // The two zones the scale asks the runner to avoid.
        assert!(zones[2].avoided);
        assert!(zones[4].avoided);
        assert!(!zones[3].avoided);
    }

    #[test]
    fn a_zone_below_the_threshold_is_slower_than_it() {
        let zones = bands(Some(&threshold()));
        let z3 = zones[3].pace.expect("a band");
        // Z3 is 95 to 100 % of threshold speed: slower than the threshold.
        assert!(z3.slow_s_per_km > 342.3);
        assert!(z3.fast_s_per_km < 339.2 * 1.01);
    }

    #[test]
    fn a_zone_above_the_threshold_is_faster_than_it() {
        let zones = bands(Some(&threshold()));
        let z4 = zones[5].pace.expect("a band");
        assert!(z4.fast_s_per_km < 339.2);
        assert!(z4.slow_s_per_km < 342.3);
    }

    #[test]
    fn a_threshold_the_athlete_has_not_chosen_leaves_the_zones_without_paces() {
        let zones = bands(None);
        assert_eq!(zones.len(), 7);
        assert!(zones.iter().all(|zone| zone.pace.is_none()));
    }
}
