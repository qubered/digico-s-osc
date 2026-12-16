use rosc::OscType;

use crate::model::parameter::{ParameterAddress, ParameterPath, ParameterValue};

/// GP OSC commands that can be sent to the console.
///
/// Connection-lifecycle commands confirmed working on the real S21+ (2026-04-09):
///   - `/console/resend` — full parameter dump
///   - `/console/channel/counts` (no args) → positional reply
///   - `/console/ping` → `/console/pong` connection check
pub enum SystemCommand {
    SnapshotFire(i32),
    SnapshotNext,
    SnapshotPrevious,
    /// Request a full parameter dump from the console.
    Resend,
    /// Query channel counts (positional reply).
    ChannelCountsQuery,
    /// Connection-check ping. Console replies with `/console/pong`.
    Ping,
    /// Pong reply (used if the console ever sends us a ping).
    Pong,
}

impl SystemCommand {
    /// Get the OSC path for this system command.
    pub fn path(&self) -> &str {
        match self {
            SystemCommand::SnapshotFire(_) => "/digico/snapshots/fire",
            SystemCommand::SnapshotNext => "/digico/snapshots/fire/next",
            SystemCommand::SnapshotPrevious => "/digico/snapshots/fire/previous",
            SystemCommand::Resend => "/console/resend",
            SystemCommand::ChannelCountsQuery => "/console/channel/counts",
            SystemCommand::Ping => "/console/ping",
            SystemCommand::Pong => "/console/pong",
        }
    }

    /// Get the OSC arguments for this system command.
    pub fn args(&self) -> Vec<OscType> {
        match self {
            SystemCommand::SnapshotFire(n) => vec![OscType::Int(*n)],
            _ => vec![],
        }
    }
}

/// Encode a parameter query: a GP OSC address sent without a value, which the
/// console answers with that parameter's current value (its own OSC help
/// screen says so: OSC field note 17). Numbered for the desk's bus split, as
/// [`encode_parameter_with_config`] is. Returns None for iPad-only parameters
/// and for channels without a GP number.
pub fn encode_parameter_query(
    addr: &ParameterAddress,
    mix_output_types: Option<&[bool]>,
) -> Option<(String, Vec<OscType>)> {
    let ch_num = addr
        .channel
        .to_gp_osc_number_with_config(mix_output_types)?;
    let suffix = addr.parameter.to_gp_osc_suffix()?;
    Some((format!("/channel/{ch_num}/{suffix}"), Vec::new()))
}

/// Encode a parameter address and value into a GP OSC path and args,
/// assuming the default 8-aux bus split. Returns None for iPad-only
/// parameters. See [`encode_parameter_with_config`].
pub fn encode_parameter(
    addr: &ParameterAddress,
    value: &ParameterValue,
) -> Option<(String, Vec<OscType>)> {
    encode_parameter_with_config(addr, value, None)
}

/// Encode a parameter for the desk's actual aux/group bus split
/// (`ConsoleConfig::mix_output_types`), the inverse of the config-aware
/// parser. Returns None for iPad-only parameters and for channels outside
/// the GP number space or their type's range.
pub fn encode_parameter_with_config(
    addr: &ParameterAddress,
    value: &ParameterValue,
    mix_output_types: Option<&[bool]>,
) -> Option<(String, Vec<OscType>)> {
    let ch_num = addr
        .channel
        .to_gp_osc_number_with_config(mix_output_types)?;
    let suffix = addr.parameter.to_gp_osc_suffix()?;
    let path = format!("/channel/{ch_num}/{suffix}");
    let args = vec![value_to_osc_type(&addr.parameter, value)];
    Some((path, args))
}

/// Convert a ParameterValue to the appropriate OscType based on the parameter.
fn value_to_osc_type(_parameter: &ParameterPath, value: &ParameterValue) -> OscType {
    match value {
        ParameterValue::Float(f) => OscType::Float(*f),
        ParameterValue::Int(i) => OscType::Int(*i),
        ParameterValue::Bool(b) => {
            // GP OSC toggles are OSC 1.1 booleans (T/F type tags) — confirmed
            // both by the DiGiCo OSC CSV (mute/solo/…/enabled = "Boolean
            // true/false") and the live OSC log. The iPad protocol uses a
            // different convention (float 0.0/1.0) — see `ipad_encode`.
            OscType::Bool(*b)
        }
        ParameterValue::String(s) => OscType::String(s.clone()),
    }
}
