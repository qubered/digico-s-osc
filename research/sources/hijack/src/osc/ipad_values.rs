use crate::model::parameter::FADER_INF_DB;

/// iPad pan 0–1 (0.5 = center) → internal -1 to +1 (0 = center).
pub fn ipad_pan_to_internal(ipad: f32) -> f32 {
    (ipad * 2.0) - 1.0
}

/// Internal pan -1 to +1 (0 = center) → iPad 0–1 (0.5 = center).
pub fn internal_pan_to_ipad(internal: f32) -> f32 {
    (internal + 1.0) / 2.0
}

// ─── Normalized level scaling (the `/sd/` "Other OSC" surface) ──────────
//
// DiGiCo's Other OSC list carries levels as a normalized `0.0 ..= 1.0`
// position rather than dB (`/sd/Input_Channels/1/fader, f, 1` = maximum), so
// levels crossing that surface need converting in both directions.
//
// **HYPOTHESIS — not verified against hardware.** The breakpoints below come
// from the Bitfocus Companion DiGiCo module's fader table, the only published
// mapping we have, and they describe a piecewise-linear law: 0.025 per dB
// above −10 dB, half that from −10 to −30, half again below. Confirm with the
// Phase 2a probe (send a known normalized value, read the desk's dB) before
// trusting recall on this surface. If the real law turns out smooth rather
// than piecewise, replace the table — nothing else needs to change.
const NORMALIZED_LEVEL_TABLE: &[(f32, f32)] = &[
    (FADER_INF_DB, 0.0),
    (-50.0, 0.125),
    (-30.0, 0.25),
    (-10.0, 0.5),
    (0.0, 0.75),
    (10.0, 1.0),
];

/// Internal dB → the normalized `0.0 ..= 1.0` position used by `/sd/`.
pub fn db_to_normalized(db: f32) -> f32 {
    interpolate(db, NORMALIZED_LEVEL_TABLE, |p| p.0, |p| p.1)
}

/// Normalized `0.0 ..= 1.0` position from `/sd/` → internal dB.
pub fn normalized_to_db(norm: f32) -> f32 {
    interpolate(norm, NORMALIZED_LEVEL_TABLE, |p| p.1, |p| p.0)
}

/// Piecewise-linear lookup over a table sorted ascending by `key`, clamping
/// at both ends. Shared by both directions so they cannot drift apart.
fn interpolate(
    x: f32,
    table: &[(f32, f32)],
    key: impl Fn(&(f32, f32)) -> f32,
    val: impl Fn(&(f32, f32)) -> f32,
) -> f32 {
    let first = &table[0];
    let last = &table[table.len() - 1];
    // NaN fails every comparison below and would fall through to the top of
    // the table (+10 dB). The bottom is the safe reading.
    if x.is_nan() || x <= key(first) {
        return val(first);
    }
    if x >= key(last) {
        return val(last);
    }
    for pair in table.windows(2) {
        let (lo, hi) = (&pair[0], &pair[1]);
        if x <= key(hi) {
            let span = key(hi) - key(lo);
            // Guard a degenerate table entry rather than dividing by zero.
            if span.abs() < f32::EPSILON {
                return val(hi);
            }
            let t = (x - key(lo)) / span;
            return val(lo) + t * (val(hi) - val(lo));
        }
    }
    val(last)
}
