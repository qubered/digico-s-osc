//! Shared inbound parameter pipeline.
//!
//! Every path that receives a parameter value FROM the console — the GP OSC
//! state-mirror loop, the Mode 2 iPad mirror loop, and the Mode 3 proxy
//! capture loop — funnels through [`apply_inbound_parameter`], so the full
//! side-effect chain (mirror update, dirty screening, operator-override
//! detection, gang propagation, pan link, macro-learn capture) behaves
//! identically regardless of which dialect carried the message.
//!
//! Historically only the GP loop ran the full chain; the iPad loops updated
//! the mirror and dirty tracker and stopped there, so a desk move seen only
//! via the iPad protocol never gang-propagated. Consolidating here fixes
//! that — and is what lets a future Pad-only console family (SD/Quantum)
//! reuse the whole engine stack unchanged.

use tracing::debug;

use crate::console::connection::DaemonState;
use crate::model::parameter::{ParameterAddress, ParameterPath, ParameterValue};

/// Which link produced an inbound parameter. Mostly informational (log
/// wording); only the console-load gate tells them apart, see
/// [`apply_operator_change`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InboundSource {
    /// The GP OSC connection.
    GpOsc,
    /// The iPad/Pad protocol — Mode 2 direct link or Mode 3 proxy capture.
    Pad,
    /// Hardware the daemon drives itself (the fader sidecar). See
    /// [`apply_operator_change`].
    Sidecar,
}

// Post-recall / layer-change fader reports jitter by a few tenths of a dB; the
// auto-preselect "dirty" screening ignores that mechanical jitter. Bands widen
// as the level drops — the physical track compresses a large dB range into a
// sliver down low, mirroring the `FADER_GANG_FLOOR_DB` reasoning in `parameter`.
const FADER_DEADBAND_HI_DB: f32 = 0.2; //  value >= -10 dB
const FADER_DEADBAND_MID_DB: f32 = 0.3; // -40 <= value < -10 dB
const FADER_DEADBAND_LO_DB: f32 = 0.4; //  value <  -40 dB

/// Whether an inbound change is a *meaningful* move away from the previous
/// value — i.e. it should mark the cell dirty for the self-actualising scope.
///
/// Fader-controllable level params (see [`ParameterPath::is_fader_level`]) get a
/// dB deadband, banded by the new (settled) value, so post-recall / layer-change
/// fader jitter doesn't auto-preselect. Every other parameter keeps exact
/// equality, matching the original `prev != value` behaviour.
///
/// Note: the comparison is against the immediately-preceding stored value
/// (`ConsoleState::update` overwrites on every message). A very slow continuous
/// fader ride in sub-deadband steps could therefore ride a long way without ever
/// marking dirty — accepted, because this screens recall/layer-change jitter,
/// not live rides (a real ride moves faster than the band per message). True
/// hysteresis would need a separate "last-marked value" map, not a change to the
/// live mirror.
pub(crate) fn is_meaningful_change(
    path: &ParameterPath,
    prev: &ParameterValue,
    new: &ParameterValue,
) -> bool {
    use ParameterValue::Float;
    if path.is_fader_level()
        && let (Float(a), Float(b)) = (prev, new)
    {
        let band = if *b >= -10.0 {
            FADER_DEADBAND_HI_DB
        } else if *b >= -40.0 {
            FADER_DEADBAND_MID_DB
        } else {
            FADER_DEADBAND_LO_DB
        };
        return (a - b).abs() > band;
    }
    prev != new
}

/// Apply one inbound parameter to the daemon: update the state mirror and run
/// the full post-update side-effect chain.
///
/// The chain, in order (matching the original GP `process_message` body):
/// 1. Drop console-derived read-only values (`TotalGain`).
/// 2. Update the `ConsoleState` mirror (capturing the previous value).
/// 3. Mirror the address for the Macros tab's "track latest OSC" affordance.
/// 4. Dirty-mark on a meaningful change — gated on the console-load window so
///    a memory-load flood can't pollute the dirty set ("palette bleed").
/// 5. Operator live-override: a hands-on move cancels a running timed recall
///    for exactly that parameter.
/// 6. Gang propagation, then pan-link propagation (gangs first so a
///    gang-driven pan change also pushes to linked aux sends). Both are
///    skipped during a console-load window (re-propagating the desk's own
///    coherent snapshot flood fights the desk and can stall outbound OSC).
/// 7. Macro learn-mode capture.
///
/// Echo handling: the iPad/Pad link echoes our own engine writes back at us
/// (GP OSC does not). Steps 5 and 6 are skipped when the value matches the
/// shared [`SentLog`](crate::console::console_tx::SentLog) — otherwise a
/// snapshot recall touching one gang member would be mistaken for an operator
/// move and dragged across the whole gang.
pub async fn apply_inbound_parameter(
    daemon: &DaemonState,
    addr: &ParameterAddress,
    value: &ParameterValue,
    source: InboundSource,
) {
    // Echo of our own engine write? (iPad/Pad link only — GP doesn't echo.)
    // Such a value is the desk confirming OUR send, not an operator move, so
    // it must not cancel automation or propagate through gangs / pan link.
    let is_own_echo = daemon.sent_log.is_echo(addr, value);
    apply_parameter_change(daemon, addr, value, source, is_own_echo).await;
}

/// An operator move made on hardware the daemon drives itself (the fader
/// sidecar), already sent to the desk. Runs the same chain as a move on the
/// desk, so it cancels a running fade on that parameter, propagates through
/// gangs and pan link, marks the cell dirty and is recorded by macro learn.
///
/// Sidecar moves used to update only the mirror: GP OSC doesn't echo, and the
/// iPad link's echo is screened as our own write, so the chain never ran for
/// them (audit H7). The echo check is skipped here for the same reason: the
/// send has just put this value in the sent-value log. So is the console-load
/// gate: a desk memory load floods values from the desk, never from here.
pub async fn apply_operator_change(
    daemon: &DaemonState,
    addr: &ParameterAddress,
    value: &ParameterValue,
) {
    apply_parameter_change(daemon, addr, value, InboundSource::Sidecar, false).await;
}

/// Send one value the operator typed in the app (the scope editor's live
/// entry) to the desk, then run the chain a move on the desk runs: the mirror
/// follows, the cell is marked changed, a fade on that parameter stops, and
/// gangs and pan link propagate. The same two steps as a fader-sidecar move.
///
/// It does not go through the recall engine, so the show's safe, which holds
/// parameters back from recalls, does not apply: this is a deliberate change
/// of one value, not a recall. Returns how the send went; the chain runs
/// only if it was sent.
pub async fn send_operator_value(
    tx: &crate::console::console_tx::ConsoleTx,
    daemon: &DaemonState,
    addr: &ParameterAddress,
    value: ParameterValue,
) -> crate::console::console_tx::SendOutcome {
    let value = addr.parameter.clamp_value_with_profile(value, tx.profile());
    let outcome = tx.send_parameter(addr, &value).await;
    if outcome.is_sent() {
        apply_operator_change(daemon, addr, &value).await;
    }
    outcome
}

/// The chain behind [`apply_inbound_parameter`] and [`apply_operator_change`].
async fn apply_parameter_change(
    daemon: &DaemonState,
    addr: &ParameterAddress,
    value: &ParameterValue,
    source: InboundSource,
    is_own_echo: bool,
) {
    // TotalGain (GP OSC `total/gain`) is a console-derived, read-only
    // monitor value (post-fader + CG sum). It can't be written back or
    // meaningfully recalled, so drop it on receipt before it pollutes
    // the state mirror, dirty tracker, override registry, gangs,
    // pan-link, or macro recording. Mirrors macro_manager::record_change.
    if matches!(addr.parameter, ParameterPath::TotalGain) {
        return;
    }
    debug!(%addr, %value, ?source, "Parameter update");
    let old_value = daemon
        .state
        .write()
        .await
        .update(addr.clone(), value.clone());

    // Mirror the most recent parameter address for the Macros
    // tab's "track latest OSC" affordance.
    *daemon.last_received.write().await = Some(addr.clone());

    // While a console snapshot is loading, treat the desk's echo flood
    // as the desk applying a coherent snapshot — not operator input.
    // Computed BEFORE the dirty mark below so the flood can't pollute
    // the dirty set either. A sidecar move can't be part of that flood:
    // it is always the operator. Gated too, a grab on the D700 in the first
    // seconds of a recall didn't cancel the fade, reach gangs or get learned.
    let in_console_load = source != InboundSource::Sidecar
        && crate::console::snapshot_engine::console_load_active(&daemon.console_load_suppression);

    // Mark this cell dirty IF the value actually changed. The dirty
    // tracker is suppression-aware, so echoes from snapshot recall
    // (which holds a suppression guard while sending) are ignored. The
    // first sample after a connection comes through old_value=None,
    // which we treat as "this is the baseline" — not a change.
    // Also gated on the console-load window: a memory load floods
    // genuinely-different values for up to CONSOLE_LOAD_SUPPRESSION_MS
    // — well past the recall's settle — and those are the DESK's
    // changes, not the operator's. Without this gate the flood tail
    // lands in the dirty set and the palette absorb loop folds it
    // into whichever palette is live (the "palette bleed").
    if !in_console_load
        && let Some(prev) = &old_value
        && is_meaningful_change(&addr.parameter, prev, value)
    {
        daemon.dirty_tracker.write().await.mark(addr);
    }

    // Operator live-override: if this inbound change is the operator
    // (hands on the desk) grabbing a parameter that a timed recall is
    // currently pre-waiting or fading, the registry drops that one so the
    // running fade/pre-wait stops sending it and the hands-on value wins.
    // Gated on `!in_console_load`: the desk's own snapshot-load flood
    // overlaps the first seconds of a memory-backed recall and would
    // otherwise look like a storm of operator moves, spuriously
    // cancelling the very recall it belongs to. Gated on `!is_own_echo`:
    // the desk echoing our own automation write back (iPad link) is not
    // the operator grabbing the fader.
    if !in_console_load
        && !is_own_echo
        && let Some(reg) = &daemon.automation_override
        && matches!(
            reg.maybe_override(addr, value),
            crate::console::automation_registry::Override::Operator
        )
    {
        debug!(%addr, "Operator override — automation cancelled for this parameter");
    }

    // Gang propagation — before macro recording so the engineer's
    // original change is what gets recorded, not ganged echoes. Works from a
    // copy of the relevant gangs, with the manager's lock already released:
    // holding it across the propagation's state locks and sends deadlocked
    // against autosave plus a queued gang edit (audit H4).
    if !in_console_load && !is_own_echo {
        let gangs = daemon
            .gang_manager
            .read()
            .await
            .snapshot_for_channel(&addr.channel);
        if !gangs.groups.is_empty() {
            daemon
                .gang_engine
                .write()
                .await
                .process_gang_update(addr, value, old_value.as_ref(), &gangs)
                .await;
        }
    }

    // Pan link propagation — runs after gangs so a gang-driven
    // pan change on an input also pushes to its linked aux sends.
    if !in_console_load && !is_own_echo {
        let engine = daemon.pan_link_engine.read().await;
        engine.process_pan_update(addr, value).await;
    }

    // Feed into macro learn mode if recording. Checked under a read lock so
    // the common case doesn't queue a write on every inbound message. Not the
    // desk echoing our own writes, nor its snapshot-load flood: neither is
    // the operator, and both used to be recorded (audit M18).
    if !in_console_load && !is_own_echo && daemon.macro_manager.read().await.is_recording() {
        let mut mgr = daemon.macro_manager.write().await;
        if mgr.is_recording() {
            mgr.record_change(addr.clone(), value.clone());
        }
    }
}
