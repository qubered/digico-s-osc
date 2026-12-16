use rosc::OscType;

use crate::model::channel::ChannelId;
use crate::model::parameter::{ParameterAddress, ParameterPath, ParameterValue};

/// Result of parsing a GP OSC message.
#[derive(Debug)]
pub enum ParsedOscMessage {
    /// A channel parameter update.
    ParameterUpdate(ParameterAddress, ParameterValue),
    /// Console ping (keepalive).
    Ping,
    /// Console pong (keepalive response).
    Pong,
    /// Discovery response: channel count for a specific type (per-type sub-path form).
    DiscoveryCount { channel_type: String, count: u16 },
    /// Discovery response: positional channel counts reply.
    /// `/console/channel/counts <inputs> <aux> <groups> <control_groups> <matrices> <master>`
    /// This is the canonical GP OSC reply form on the real S21+.
    ChannelCounts {
        inputs: u16,
        aux: u16,
        groups: u16,
        control_groups: u16,
        matrices: u16,
        master: u16,
    },
    /// The console's current snapshot row, for Console→App follow. Parsed from
    /// an inbound `/digico/snapshots/fire <n>` — the desk echoing its own
    /// snapshot-fire command (exact inbound path pending real-desk
    /// verification; see `process_message`).
    CurrentSnapshot(i32),
    /// Unrecognized message.
    Unknown(String),
}

/// Parse a GP OSC message path and arguments into a typed result.
pub fn parse_gp_osc(path: &str, args: &[OscType]) -> ParsedOscMessage {
    parse_gp_osc_with_config(path, args, None)
}

/// Config-aware GP OSC parser that correctly classifies aux vs group buses.
pub fn parse_gp_osc_with_config(
    path: &str,
    args: &[OscType],
    mix_output_types: Option<&[bool]>,
) -> ParsedOscMessage {
    // System commands
    match path {
        "/console/ping" => return ParsedOscMessage::Ping,
        "/console/pong" => return ParsedOscMessage::Pong,
        _ => {}
    }

    // Current-snapshot report (Console→App follow). The desk echoes its
    // snapshot-fire command; an inbound `/digico/snapshots/fire <n>` carries
    // the row the desk just loaded.
    if path == "/digico/snapshots/fire"
        && let Some(n) = args.first().and_then(extract_i32)
    {
        return ParsedOscMessage::CurrentSnapshot(n);
    }

    // Positional channel counts (canonical GP OSC reply form):
    // /console/channel/counts <inputs> <aux> <groups> <control_groups> <matrices> <master>
    if path == "/console/channel/counts" && args.len() >= 6 {
        if let (Some(inputs), Some(aux), Some(groups), Some(cgs), Some(matrices), Some(master)) = (
            extract_u16(&args[0]),
            extract_u16(&args[1]),
            extract_u16(&args[2]),
            extract_u16(&args[3]),
            extract_u16(&args[4]),
            extract_u16(&args[5]),
        ) {
            return ParsedOscMessage::ChannelCounts {
                inputs,
                aux,
                groups,
                control_groups: cgs,
                matrices,
                master,
            };
        }
    }

    // Per-type discovery responses (kept for back-compat with mock/iPad sources):
    // /console/channel/counts/{type} INT
    if let Some(type_name) = path.strip_prefix("/console/channel/counts/") {
        if let Some(count) = args.first().and_then(extract_u16) {
            return ParsedOscMessage::DiscoveryCount {
                channel_type: type_name.to_string(),
                count,
            };
        }
    }

    // Channel parameter: /channel/{ch}/...
    if let Some(rest) = path.strip_prefix("/channel/") {
        if let Some(parsed) = parse_channel_parameter(rest, args, mix_output_types) {
            return ParsedOscMessage::ParameterUpdate(parsed.0, parsed.1);
        }
    }

    ParsedOscMessage::Unknown(path.to_string())
}

fn extract_u16(arg: &OscType) -> Option<u16> {
    match arg {
        OscType::Int(i) => u16::try_from(*i).ok(),
        OscType::Float(f) if f.is_finite() => u16::try_from(*f as i32).ok(),
        _ => None,
    }
}

fn extract_i32(arg: &OscType) -> Option<i32> {
    match arg {
        OscType::Int(i) => Some(*i),
        OscType::Long(l) => Some(*l as i32),
        OscType::Float(f) if f.is_finite() => Some(*f as i32),
        _ => None,
    }
}

/// Parse a channel parameter path like "{ch}/fader" with its args.
fn parse_channel_parameter(
    path: &str,
    args: &[OscType],
    mix_output_types: Option<&[bool]>,
) -> Option<(ParameterAddress, ParameterValue)> {
    // Split into channel number and parameter suffix
    let slash = path.find('/')?;
    let ch_str = &path[..slash];
    let suffix = &path[slash + 1..];

    let ch_num: u8 = ch_str.parse().ok()?;
    let channel = ChannelId::from_gp_osc_number_with_config(ch_num, mix_output_types)?;
    let parameter = ParameterPath::from_gp_osc_suffix(suffix)?;

    let value = extract_value(&parameter, args)?;

    Some((ParameterAddress { channel, parameter }, value))
}

/// Extract a typed value from OSC args based on the expected parameter type.
fn extract_value(parameter: &ParameterPath, args: &[OscType]) -> Option<ParameterValue> {
    let arg = args.first()?;

    match parameter {
        // String parameters
        ParameterPath::Name => match arg {
            OscType::String(s) => Some(ParameterValue::String(s.clone())),
            _ => None,
        },
        // Boolean parameters
        ParameterPath::Mute
        | ParameterPath::Solo
        | ParameterPath::GainTracking
        | ParameterPath::DelayEnabled
        | ParameterPath::DigitubeEnabled
        | ParameterPath::EqEnabled
        | ParameterPath::HighpassEnabled
        | ParameterPath::LowpassEnabled
        | ParameterPath::EqBandDynEnabled(_)
        | ParameterPath::Dyn1Enabled
        | ParameterPath::Dyn1Listen(_)
        | ParameterPath::Dyn2Enabled
        | ParameterPath::Dyn2Listen
        | ParameterPath::SendEnabled(_) => extract_bool(arg),
        // Integer parameters
        ParameterPath::Polarity
        | ParameterPath::DigitubeBias
        | ParameterPath::Dyn1Mode
        | ParameterPath::Dyn1Knee(_)
        | ParameterPath::Dyn2Mode
        | ParameterPath::Dyn2Knee => extract_int(arg),
        // Everything else is float
        _ => extract_float(arg),
    }
}

/// NaN and the infinities are dropped here, at the edge, so they never reach
/// the mirror (audit H3). A double is checked after narrowing: `1e39` is
/// finite as an f64 but infinite as an f32.
fn extract_float(arg: &OscType) -> Option<ParameterValue> {
    let f = match arg {
        OscType::Float(f) => *f,
        OscType::Double(d) => *d as f32,
        OscType::Int(i) => *i as f32,
        OscType::Long(l) => *l as f32,
        _ => return None,
    };
    f.is_finite().then_some(ParameterValue::Float(f))
}

fn extract_int(arg: &OscType) -> Option<ParameterValue> {
    match arg {
        OscType::Int(i) => Some(ParameterValue::Int(*i)),
        OscType::Long(l) => Some(ParameterValue::Int(*l as i32)),
        OscType::Float(f) if f.is_finite() => Some(ParameterValue::Int(*f as i32)),
        _ => None,
    }
}

fn extract_bool(arg: &OscType) -> Option<ParameterValue> {
    match arg {
        OscType::Bool(b) => Some(ParameterValue::Bool(*b)),
        OscType::Int(i) => Some(ParameterValue::Bool(*i != 0)),
        OscType::Float(f) if f.is_finite() => Some(ParameterValue::Bool(*f != 0.0)),
        _ => None,
    }
}
