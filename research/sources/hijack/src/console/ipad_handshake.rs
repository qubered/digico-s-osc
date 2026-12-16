use std::time::Duration;

use tokio::sync::mpsc;
use tokio::time;
use tracing::{debug, info, warn};

use crate::model::config::ConsoleConfig;
use crate::osc::client::ReceivedOscMessage;
use crate::osc::ipad_client::IpadSender;
use crate::osc::ipad_parse::{self, BankData, IpadConfigMessage, ParsedIpadMessage};

/// Default timeout for handshake phases.
const DEFAULT_PHASE_TIMEOUT: Duration = Duration::from_secs(5);

/// Result of a successful iPad handshake.
#[derive(Debug)]
pub struct HandshakeResult {
    pub config: ConsoleConfig,
    pub layout_banks: Vec<BankData>,
    pub current_snapshot: Option<i32>,
    /// How many replies the console sent during the handshake.
    ///
    /// A handshake returns `Ok` even when the desk never answers — it simply
    /// times out with defaults — so this is the only evidence the console is
    /// actually reachable. Pad-only connections use it to decide whether to
    /// report a live link or stay in `Connecting`.
    pub responses_seen: u32,
}

/// Tuning for [`perform_handshake_with`].
///
/// The defaults reproduce the S-series behaviour exactly: the nine queries
/// captured from a real iPad session, and both collection phases running
/// their full timeout regardless of what arrives. That path is
/// hardware-verified and its regression run is still outstanding, so it is
/// deliberately left alone.
#[derive(Clone, Debug)]
pub struct HandshakeOptions {
    /// Extra `/?` queries appended to the standard set. Pad-only consoles ask
    /// for the channel counts the S-series learns from GP OSC instead.
    pub extra_config_queries: &'static [&'static str],
    /// Stop collecting as soon as this many replies have arrived rather than
    /// waiting out the timeout. `None` always waits — the S-series behaviour.
    pub config_early_exit_after: Option<u32>,
    /// Whether to query the surface layout banks at all. A Pad-only console
    /// may not implement `/Layout/Layout/Banks`, and waiting a full timeout
    /// for a reply that never comes doubles connect latency for nothing.
    pub query_layout_banks: bool,
    /// Gap between consecutive queries, or `None` to send them back to back.
    ///
    /// The whole enumeration sweep is paced one-query-in-flight because SD
    /// desks are reported to drop bursts — yet this handshake opens with a
    /// dozen-odd queries fired instantly, which is the same burst by another
    /// name. Every reply lost there is a channel count silently left at its
    /// default. S-series stays back-to-back: that timing is what the
    /// hardware-verified path does today.
    pub query_pacing: Option<Duration>,
}

impl Default for HandshakeOptions {
    fn default() -> Self {
        Self {
            extra_config_queries: &[],
            config_early_exit_after: None,
            query_layout_banks: true,
            query_pacing: None,
        }
    }
}

impl HandshakeOptions {
    /// Counts the S-series gets from GP OSC `/console/channel/counts`, which a
    /// Pad-only console has no other way to learn. Without these, matrix,
    /// matrix-input, Control Group and Graphic EQ counts stay at their
    /// defaults and the scope editor shows the wrong channel set.
    ///
    /// The aux and group counts are here for a subtler reason: `BASE_QUERIES`
    /// asks those two buses for their *modes*, never their *count*, and an S21
    /// happens to volunteer the count alongside the modes reply. That is an
    /// observed courtesy of one desk, not a protocol guarantee, so ask
    /// outright rather than let a console that stays quiet leave the app
    /// mirroring the wrong number of buses.
    pub const PAD_ONLY_COUNT_QUERIES: &'static [&'static str] = &[
        "/Console/Aux_Outputs/?",
        "/Console/Group_Outputs/?",
        "/Console/Matrix_Outputs/?",
        "/Console/Matrix_Inputs/?",
        "/Console/Control_Groups/?",
        "/Console/Graphic_EQ/?",
    ];

    /// Options for a Pad-only console (SD/Quantum).
    pub fn pad_only() -> Self {
        Self {
            extra_config_queries: Self::PAD_ONLY_COUNT_QUERIES,
            // One reply per query is the ideal; settle for most of them so a
            // console that ignores an unknown query still connects promptly.
            // Late replies are not lost either way — the mirror loop feeds
            // config messages through the same `apply_config_message`.
            config_early_exit_after: Some(12),
            // The bank phase has no early exit, so it always runs its full
            // timeout — five seconds added to every single connect. The Pad
            // connection then throws `layout_banks` away, so that is five
            // seconds bought for nothing. Skip it.
            query_layout_banks: false,
            // Cheap insurance: fifteen queries spaced this far apart still
            // finish inside a third of a second.
            query_pacing: Some(Duration::from_millis(20)),
        }
    }
}

/// Errors that can occur during the iPad handshake.
#[derive(Debug)]
pub enum HandshakeError {
    SendFailed(std::io::Error),
    Timeout { phase: String },
}

impl std::fmt::Display for HandshakeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SendFailed(e) => write!(f, "Failed to send handshake query: {e}"),
            Self::Timeout { phase } => write!(f, "Handshake timed out during {phase}"),
        }
    }
}

impl std::error::Error for HandshakeError {}

impl From<std::io::Error> for HandshakeError {
    fn from(e: std::io::Error) -> Self {
        Self::SendFailed(e)
    }
}

/// Perform the iPad protocol handshake.
///
/// Mimics the query sequence observed in iPad_handshake.txt:
/// 1. Send configuration queries
/// 2. Collect config responses with timeout
/// 3. Send layout bank query
/// 4. Collect bank responses with timeout
pub async fn perform_handshake(
    sender: &IpadSender,
    rx: &mut mpsc::Receiver<ReceivedOscMessage>,
    timeout: Duration,
) -> Result<HandshakeResult, HandshakeError> {
    perform_handshake_with(sender, rx, timeout, &HandshakeOptions::default()).await
}

/// [`perform_handshake`] with explicit options — see [`HandshakeOptions`].
pub async fn perform_handshake_with(
    sender: &IpadSender,
    rx: &mut mpsc::Receiver<ReceivedOscMessage>,
    timeout: Duration,
    opts: &HandshakeOptions,
) -> Result<HandshakeResult, HandshakeError> {
    let mut config = ConsoleConfig::default();
    let mut current_snapshot: Option<i32> = None;
    let mut layout_banks = Vec::new();
    let mut responses_seen = 0u32;

    // Phase 1: Send config queries
    info!("iPad handshake: sending config queries...");
    const BASE_QUERIES: &[&str] = &[
        "/Snapshots/Current_Snapshot/?",
        "/Console/Name/?",
        "/Console/Session/Filename/?",
        "/Console/Channels/?",
        "/Console/Input_Channels/modes/?",
        "/Console/Aux_Outputs/modes/?",
        "/Console/Aux_Outputs/types/?",
        "/Console/Group_Outputs/modes/?",
        "/Console/Multis/?",
    ];

    for (i, query) in BASE_QUERIES
        .iter()
        .chain(opts.extra_config_queries)
        .enumerate()
    {
        if let Some(gap) = opts.query_pacing
            && i > 0
        {
            time::sleep(gap).await;
        }
        sender.send(query, vec![]).await?;
        debug!(query, "Sent handshake query");
    }

    // Phase 2: Collect config responses
    let deadline = time::Instant::now() + timeout;
    let mut config_responses = 0u32;

    loop {
        let remaining = deadline.saturating_duration_since(time::Instant::now());
        if remaining.is_zero() {
            info!(config_responses, "Config phase complete (timeout)");
            break;
        }

        tokio::select! {
            Some(msg) = rx.recv() => {
                let parsed = ipad_parse::parse_ipad_message(&msg.path, &msg.args);
                match parsed {
                    ParsedIpadMessage::ConfigResponse(cfg_msg) => {
                        apply_config_message(&mut config, &cfg_msg);
                        config_responses += 1;
                        responses_seen += 1;
                    }
                    ParsedIpadMessage::SnapshotInfo { current } => {
                        current_snapshot = Some(current);
                        config_responses += 1;
                        responses_seen += 1;
                    }
                    _ => {
                        debug!(path = msg.path, "Handshake: ignoring non-config message");
                    }
                }
                // Stop early once the console has answered enough of the
                // queries — only when the caller opted in, so the S-series
                // path keeps its original always-wait-the-timeout timing.
                if let Some(limit) = opts.config_early_exit_after
                    && config_responses >= limit
                {
                    info!(config_responses, "Config phase complete (all expected replies)");
                    break;
                }
            }
            _ = time::sleep(remaining) => {
                info!(config_responses, "Config phase complete (timeout)");
                break;
            }
        }
    }

    info!(
        name = %config.console_name,
        inputs = config.input_channel_count,
        auxes = config.aux_output_count,
        groups = config.group_output_count,
        "iPad handshake: config collected"
    );

    // Phase 3: Send layout banks query
    if opts.query_layout_banks {
        info!("iPad handshake: querying layout banks...");
        sender.send("/Layout/Layout/Banks/?", vec![]).await?;

        // Phase 4: Collect bank responses
        let bank_deadline = time::Instant::now() + timeout;

        loop {
            let remaining = bank_deadline.saturating_duration_since(time::Instant::now());
            if remaining.is_zero() {
                break;
            }

            tokio::select! {
                Some(msg) = rx.recv() => {
                    let parsed = ipad_parse::parse_ipad_message(&msg.path, &msg.args);
                    match parsed {
                        ParsedIpadMessage::LayoutBank(bank) => {
                            debug!(side = %bank.side, bank = bank.bank_number, "Received layout bank");
                            layout_banks.push(bank);
                            responses_seen += 1;
                        }
                        ParsedIpadMessage::ConfigResponse(cfg_msg) => {
                            // Late config response — still apply
                            apply_config_message(&mut config, &cfg_msg);
                            responses_seen += 1;
                        }
                        _ => {
                            debug!(path = msg.path, "Handshake banks: ignoring message");
                        }
                    }
                }
                _ = time::sleep(remaining) => {
                    break;
                }
            }
        }
    }

    info!(
        bank_count = layout_banks.len(),
        "iPad handshake: layout banks collected"
    );

    // Phase 5: Send meters clear (as the real iPad does)
    if let Err(e) = sender.send("/Meters/clear", vec![]).await {
        warn!("Failed to send /Meters/clear: {e}");
    }

    Ok(HandshakeResult {
        config,
        layout_banks,
        current_snapshot,
        responses_seen,
    })
}

/// Apply a config message to update the ConsoleConfig.
///
/// Used both during the initial handshake and during the steady-state
/// mirror loop — the console may push fresh `Aux_Outputs/modes` (etc.)
/// when the user reconfigures channel stereo/mono on the desk, and the
/// daemon's mirror needs to follow so the Pan Link tab and other
/// config-driven UI track the live state.
pub(crate) fn apply_config_message(config: &mut ConsoleConfig, msg: &IpadConfigMessage) {
    match msg {
        IpadConfigMessage::ConsoleName { name, serial } => {
            config.console_name = name.clone();
            config.console_serial = serial.clone();
            info!(name, serial, "Console identified");
        }
        IpadConfigMessage::SessionFilename(filename) => {
            config.session_filename = filename.clone();
            debug!(filename = ?config.session_filename, "Session filename");
        }
        IpadConfigMessage::ChannelCount {
            channel_type,
            count,
        } => {
            let count = *count;
            match channel_type.as_str() {
                "Input_Channels" | "Channels" => config.input_channel_count = count,
                "Aux_Outputs" => {
                    config.aux_output_count = count;
                    reconcile_bus_counts(config);
                }
                "Group_Outputs" => {
                    config.group_output_count = count;
                    reconcile_bus_counts(config);
                }
                "Matrix_Outputs" => config.matrix_output_count = count,
                "Matrix_Inputs" => config.matrix_input_count = count,
                "Control_Groups" => config.control_group_count = count,
                "Graphic_EQ" => config.graphic_eq_count = count,
                "Talkback_Outputs" => config.talkback_output_count = count,
                "Multis" => { /* Not stored in config currently */ }
                other => {
                    debug!(other, count, "Unknown channel type in handshake");
                }
            }
        }
        IpadConfigMessage::OutputModes {
            channel_type,
            modes,
        } => match channel_type.as_str() {
            "Input_Channels" => config.input_modes = modes.clone(),
            "Aux_Outputs" => config.mix_output_modes = modes.clone(),
            "Group_Outputs" => config.group_modes = modes.clone(),
            other => {
                debug!(other, "Unknown mode channel type");
            }
        },
        IpadConfigMessage::OutputTypes { types } => {
            config.mix_output_types = types.clone();
            reconcile_bus_counts(config);
        }
    }
}

/// Take the aux/group split from the bus types when the counts are the pool.
///
/// An S21 reports its whole pool of mix buses as both the aux and the group
/// count: 17 and 17 for 8 auxes and 9 groups in the captured handshake
/// (`Documentation/iPad_handshake.txt`), with `/Console/Aux_Outputs/types`
/// giving the split. Stored as they came, 17/17 overwrote the GP counts and
/// group 17 collided with the master bus (audit M10). So once the types are
/// known and either count is the pool size, the counts come from the types.
/// A console that reports true per-type counts is left as it reported.
/// (Inferred from the capture; to confirm on a desk with another split.)
///
/// "Either" is for the S family only, where it is what the capture shows.
/// An SD or Quantum desk reporting real per-type counts with an aux-only
/// types list would have its aux count equal the list's length, and its group
/// count would come out 0; there both counts must be the pool.
fn reconcile_bus_counts(config: &mut ConsoleConfig) {
    let Ok(pool) = u16::try_from(config.mix_output_types.len()) else {
        return;
    };
    let (aux_is_pool, group_is_pool) = (
        config.aux_output_count == pool,
        config.group_output_count == pool,
    );
    let pool_counts = if config.family == crate::model::family::ConsoleFamily::SSeries {
        aux_is_pool || group_is_pool
    } else {
        aux_is_pool && group_is_pool
    };
    if pool == 0 || !pool_counts {
        return;
    }
    let aux = config.mix_output_types.iter().filter(|&&t| t).count() as u16;
    config.aux_output_count = aux;
    config.group_output_count = pool - aux;
}

/// Merge what a Mode 2 handshake learned into the live config. Only the iPad
/// protocol reports the bus types and modes and the console's name, and
/// Mode 2 used to log the name and drop the rest, so Pan Link never learned an
/// aux's mode (audit M11). The other channel counts stay the GP link's; the
/// aux/group split follows the types.
pub fn merge_handshake_config(live: &mut ConsoleConfig, handshake: &ConsoleConfig) {
    if !handshake.console_name.is_empty() {
        live.console_name = handshake.console_name.clone();
        live.console_serial = handshake.console_serial.clone();
    }
    if handshake.session_filename.is_some() {
        live.session_filename = handshake.session_filename.clone();
    }
    if !handshake.input_modes.is_empty() {
        live.input_modes = handshake.input_modes.clone();
    }
    if !handshake.mix_output_modes.is_empty() {
        live.mix_output_modes = handshake.mix_output_modes.clone();
    }
    if !handshake.group_modes.is_empty() {
        live.group_modes = handshake.group_modes.clone();
    }
    if !handshake.mix_output_types.is_empty() {
        live.mix_output_types = handshake.mix_output_types.clone();
        let aux = live.mix_output_types.iter().filter(|&&t| t).count();
        live.aux_output_count = aux as u16;
        live.group_output_count = (live.mix_output_types.len() - aux) as u16;
    }
}
