use rosc::OscType;

use super::ipad_values;
use crate::model::channel::ChannelId;
use crate::model::config::ChannelMode;
use crate::model::family::{LevelWire, PadQuirks, PadWire, PanWire};
use crate::model::parameter::{ParameterAddress, ParameterPath, ParameterValue};

/// Result of parsing an iPad protocol OSC message.
#[derive(Debug)]
pub enum ParsedIpadMessage {
    /// A channel parameter update.
    ParameterUpdate(ParameterAddress, ParameterValue),
    /// Console configuration response (from handshake).
    ConfigResponse(IpadConfigMessage),
    /// Layout bank data.
    LayoutBank(BankData),
    /// Meter data.
    MeterValues(Vec<(u8, f32)>),
    /// Current snapshot info.
    SnapshotInfo { current: i32 },
    /// Unrecognized message.
    Unknown(String),
}

/// Console configuration message from iPad handshake.
#[derive(Debug)]
pub enum IpadConfigMessage {
    ConsoleName {
        name: String,
        serial: String,
    },
    SessionFilename(Option<String>),
    ChannelCount {
        channel_type: String,
        count: u16,
    },
    OutputModes {
        channel_type: String,
        modes: Vec<ChannelMode>,
    },
    OutputTypes {
        types: Vec<bool>,
    },
}

/// Layout bank data from `/Layout/Layout/Banks`.
#[derive(Debug, Clone)]
pub struct BankData {
    pub side: String, // "Left" or "Right"
    pub bank_number: u8,
    pub label: String,
    pub channels: Vec<Option<ChannelId>>, // 10 slots, None for empty
}

/// Parse an iPad protocol OSC message.
///
/// Performs no per-type channel-number bounds checking — accepts any number
/// the iPad sends. Production paths should use
/// [`parse_ipad_message_with_config`] so out-of-range channels from a buggy
/// or mis-configured peer are dropped against the live `ConsoleConfig`.
pub fn parse_ipad_message(path: &str, args: &[OscType]) -> ParsedIpadMessage {
    parse_ipad_message_with_config(path, args, None)
}

/// Parse an iPad protocol OSC message, optionally validating channel numbers
/// against the live `ConsoleConfig`. Mirrors the GP OSC parser's
/// `parse_gp_osc_with_config` pattern. Pass `None` during handshake (before
/// config is populated) and in tests; pass `Some(&cfg)` on the proxy /
/// state-mirror hot paths.
pub fn parse_ipad_message_with_config(
    path: &str,
    args: &[OscType],
    config: Option<&crate::model::config::ConsoleConfig>,
) -> ParsedIpadMessage {
    // Wire dialect comes from the live console config when we have one;
    // pre-discovery callers (handshake) get the S21 defaults.
    let wire = config
        .map(|c| {
            let p = c.profile();
            PadWire::new(p.primary_surface(), p.pad_quirks)
        })
        .unwrap_or(PadWire::S21);
    parse_pad_message(path, args, config, &wire)
}

/// Parse an inbound message for an explicit wire dialect.
///
/// Used where the surface is known independently of the stored config — the
/// Protocol Probe, which exercises one surface at a time regardless of which
/// the profile prefers.
pub fn parse_pad_message(
    path: &str,
    args: &[OscType],
    config: Option<&crate::model::config::ConsoleConfig>,
    wire: &PadWire,
) -> ParsedIpadMessage {
    let quirks = wire.quirks;

    // Strip the surface's prefix before anything else: on the `/sd/` surface
    // every address is prefixed, and the rest of this parser (and the
    // `/Console/…`, `/Snapshots/…`, `/Meters/…` literals below) is written
    // against the bare tree. A prefixed surface that hands us an unprefixed
    // path is not ours to interpret.
    let surface_prefix = wire.surface.path_prefix();
    let path = if surface_prefix.is_empty() {
        path
    } else {
        match path.strip_prefix(surface_prefix) {
            Some(rest) => rest,
            None => return ParsedIpadMessage::Unknown(path.to_string()),
        }
    };

    // Snapshot info
    if path == "/Snapshots/Current_Snapshot"
        && let Some(n) = args.first().and_then(extract_i32)
    {
        return ParsedIpadMessage::SnapshotInfo { current: n };
    }

    // Console configuration responses
    if let Some(config) = try_parse_config(path, args) {
        return ParsedIpadMessage::ConfigResponse(config);
    }

    // Layout banks
    if path == "/Layout/Layout/Banks"
        && let Some(bank) = try_parse_layout_bank(args, &quirks)
    {
        return ParsedIpadMessage::LayoutBank(bank);
    }

    // Meter values
    if path == "/Meters/values" {
        return parse_meter_values(args);
    }

    // Channel parameter: /{ChannelType}/{number}/{suffix}
    if let Some((channel, suffix)) = ChannelId::from_ipad_path_with_config(path, config)
        && let Some(parameter) = ParameterPath::from_pad_suffix(suffix, &quirks)
        && let Some(value) = extract_value(&parameter, args, wire)
    {
        let addr = ParameterAddress { channel, parameter };
        return ParsedIpadMessage::ParameterUpdate(addr, value);
    }

    ParsedIpadMessage::Unknown(path.to_string())
}

fn try_parse_config(path: &str, args: &[OscType]) -> Option<IpadConfigMessage> {
    match path {
        "/Console/Name" => {
            // Args: name string, optional serial string
            let name = args.first().and_then(extract_string).unwrap_or_default();
            let serial = if name.contains(' ') {
                let parts: Vec<&str> = name.splitn(2, ' ').collect();
                return Some(IpadConfigMessage::ConsoleName {
                    name: parts[0].to_string(),
                    serial: parts[1].to_string(),
                });
            } else {
                String::new()
            };
            Some(IpadConfigMessage::ConsoleName { name, serial })
        }
        "/Console/Session/Filename" => {
            let filename = args.first().and_then(extract_string);
            Some(IpadConfigMessage::SessionFilename(filename))
        }
        p if p.starts_with("/Console/") && !p.contains("/modes") && !p.contains("/types") => {
            // Channel count: /Console/{ChannelType}  INT
            let channel_type = p.strip_prefix("/Console/")?;
            let count = args.first().and_then(extract_u16)?;
            Some(IpadConfigMessage::ChannelCount {
                channel_type: channel_type.to_string(),
                count,
            })
        }
        p if p.ends_with("/modes") => {
            // Output modes: /Console/{Type}/modes  INT INT INT ...
            let channel_type = p.strip_prefix("/Console/")?.strip_suffix("/modes")?;
            let modes: Vec<ChannelMode> = args
                .iter()
                .filter_map(extract_i32)
                .map(ChannelMode::from_int)
                .collect();
            if modes.is_empty() {
                return None;
            }
            Some(IpadConfigMessage::OutputModes {
                channel_type: channel_type.to_string(),
                modes,
            })
        }
        // Only the aux list carries the bus split. Any other `/types` path
        // used to overwrite it too (audit H1).
        "/Console/Aux_Outputs/types" => {
            // Output types: /Console/Aux_Outputs/types  INT INT INT ...
            let types: Vec<bool> = args
                .iter()
                .filter_map(extract_i32)
                .map(|v| v == 1)
                .collect();
            if types.is_empty() {
                return None;
            }
            Some(IpadConfigMessage::OutputTypes { types })
        }
        _ => None,
    }
}

fn try_parse_layout_bank(args: &[OscType], q: &PadQuirks) -> Option<BankData> {
    // Args: Side BankNumber Label Unknown1 Unknown2 [ChannelType Number] * 10
    if args.len() < 5 {
        return None;
    }
    let side = extract_string(&args[0])?;
    let bank_number = extract_u8(&args[1])?;
    let label = extract_string(&args[2])?;

    let mut channels = Vec::new();
    let mut i = 5; // Skip Side, BankNumber, Label, Unknown1, Unknown2
    while i < args.len() {
        if let Some(ch_type) = extract_string(&args[i]) {
            if ch_type == "0" {
                channels.push(None);
                i += 1;
            } else if i + 1 < args.len() {
                if let Some(num) = extract_u16(&args[i + 1]) {
                    let channel = match ch_type.as_str() {
                        "Input_Channels" => Some(ChannelId::Input(num)),
                        "Aux_Outputs" => Some(ChannelId::Aux(num)),
                        "Group_Outputs" => Some(ChannelId::Group(num)),
                        "Matrix_Outputs" => Some(ChannelId::Matrix(num)),
                        // Same CG numbering quirk as the parameter path (see
                        // `ChannelId::from_ipad_path_with_config`); `checked_add`
                        // keeps a malformed max-value index from overflowing.
                        "Control_Groups" => {
                            if q.control_groups_zero_based {
                                num.checked_add(1).map(ChannelId::ControlGroup)
                            } else {
                                Some(ChannelId::ControlGroup(num))
                            }
                        }
                        "Graphic_EQ" => Some(ChannelId::GraphicEq(num)),
                        "Solo_Outputs" => None, // Not tracked
                        _ => None,
                    };
                    channels.push(channel);
                    i += 2;
                } else {
                    i += 1;
                }
            } else {
                i += 1;
            }
        } else if let Some(n) = extract_i32(&args[i]) {
            if n == 0 {
                channels.push(None);
            }
            i += 1;
        } else {
            i += 1;
        }
    }

    Some(BankData {
        side,
        bank_number,
        label,
        channels,
    })
}

fn parse_meter_values(args: &[OscType]) -> ParsedIpadMessage {
    // Pairs of (meter_index, value)
    let mut meters = Vec::new();
    let mut i = 0;
    while i + 1 < args.len() {
        if let (Some(idx), Some(val)) = (extract_u8(&args[i]), extract_f32(&args[i + 1])) {
            meters.push((idx, val));
            i += 2;
        } else {
            i += 1;
        }
    }
    ParsedIpadMessage::MeterValues(meters)
}

/// Extract a typed value from OSC args, undoing the surface's pan and level
/// wire conventions so the mirror always holds internal units.
fn extract_value(
    parameter: &ParameterPath,
    args: &[OscType],
    wire: &PadWire,
) -> Option<ParameterValue> {
    let q = &wire.quirks;
    let arg = args.first()?;

    let value = match parameter {
        // String parameters
        ParameterPath::Name => match arg {
            OscType::String(s) => Some(ParameterValue::String(s.clone())),
            _ => None,
        },
        // Boolean parameters
        ParameterPath::Mute
        | ParameterPath::Solo
        | ParameterPath::DelayEnabled
        | ParameterPath::EqEnabled
        | ParameterPath::HighpassEnabled
        | ParameterPath::LowpassEnabled
        | ParameterPath::EqBandDynEnabled(_)
        | ParameterPath::Dyn1Enabled
        | ParameterPath::Dyn1Listen(_)
        | ParameterPath::Dyn2Enabled
        | ParameterPath::Dyn2KeySolo
        | ParameterPath::SendEnabled(_)
        | ParameterPath::GroupSendOn(_)
        | ParameterPath::MasterBusOn
        | ParameterPath::InsertAEnabled
        | ParameterPath::InsertBEnabled
        | ParameterPath::MatrixSendOn(_)
        | ParameterPath::GeqEnabled
        | ParameterPath::Phantom => extract_bool(arg),
        // Integer parameters
        ParameterPath::Polarity
        | ParameterPath::EqBandCurve(_)
        | ParameterPath::EqBandDynOverUnder(_)
        | ParameterPath::Dyn1MultibandDeesser
        | ParameterPath::Dyn1Knee(_)
        | ParameterPath::Dyn2Mode
        | ParameterPath::StereoMode
        | ParameterPath::MainAltIn => extract_int(arg),
        // CG membership — bitmask/int
        ParameterPath::CgLevel | ParameterPath::CgMute => extract_int(arg),
        // Everything else is float
        _ => extract_float(arg),
    }?;

    // Undo the wire conventions, wire → internal. `SignedUnit` pan and `Db`
    // levels already match the internal representation, so only the converted
    // forms do work here. Mirrors `ipad_encode::convert_value_for_pad`.
    match parameter {
        ParameterPath::Pan | ParameterPath::SendPan(_) if q.pan_wire == PanWire::ZeroToOne => {
            if let ParameterValue::Float(f) = &value {
                Some(ParameterValue::Float(ipad_values::ipad_pan_to_internal(*f)))
            } else {
                Some(value)
            }
        }
        p if p.is_fader_level() && wire.surface.level_wire() == LevelWire::Normalized01 => {
            if let ParameterValue::Float(n) = &value {
                Some(ParameterValue::Float(ipad_values::normalized_to_db(*n)))
            } else {
                Some(value)
            }
        }
        _ => Some(value),
    }
}

fn extract_string(arg: &OscType) -> Option<String> {
    match arg {
        OscType::String(s) => Some(s.clone()),
        _ => None,
    }
}

fn extract_u8(arg: &OscType) -> Option<u8> {
    match arg {
        OscType::Int(i) => u8::try_from(*i).ok(),
        OscType::Float(f) if f.is_finite() => u8::try_from(*f as i32).ok(),
        _ => None,
    }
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
        OscType::Float(f) if f.is_finite() => Some(*f as i32),
        OscType::Long(l) => Some(*l as i32),
        _ => None,
    }
}

fn extract_f32(arg: &OscType) -> Option<f32> {
    match arg {
        OscType::Float(f) if f.is_finite() => Some(*f),
        OscType::Int(i) => Some(*i as f32),
        _ => None,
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
