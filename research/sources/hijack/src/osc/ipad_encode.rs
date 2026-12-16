use rosc::OscType;

use super::ipad_values;
use crate::model::channel::ChannelId;
use crate::model::family::{BoolWire, LevelWire, PadWire, PanWire};
use crate::model::parameter::{ParameterAddress, ParameterPath, ParameterValue};

/// Encode a parameter address and value into an OSC path and args for the
/// given wire dialect.
///
/// Returns None for parameters with no representation on the shared Pad tree
/// (S-series GP OSC-only paths). Applies the surface's path prefix and level
/// scaling, and the family's pan and boolean wire conventions.
pub fn encode_pad_parameter(
    addr: &ParameterAddress,
    value: &ParameterValue,
    wire: &PadWire,
) -> Option<(String, Vec<OscType>)> {
    let path = pad_path(&addr.channel, &addr.parameter, wire)?;
    let effective_value = convert_value_for_pad(&addr.parameter, value, wire);
    let args = vec![value_to_osc_type(&effective_value, wire.quirks.bool_wire)];
    Some((path, args))
}

/// [`encode_pad_parameter`] under the hardware-verified S21 dialect.
#[inline]
pub fn encode_ipad_parameter(
    addr: &ParameterAddress,
    value: &ParameterValue,
) -> Option<(String, Vec<OscType>)> {
    encode_pad_parameter(addr, value, &PadWire::S21)
}

/// Encode a query message — the parameter's own address with `/?` appended and
/// no argument. The desk replies on the un-suffixed path.
pub fn encode_pad_query(
    channel: &ChannelId,
    parameter: &ParameterPath,
    wire: &PadWire,
) -> Option<String> {
    Some(format!("{}/?", pad_path(channel, parameter, wire)?))
}

/// [`encode_pad_query`] under the hardware-verified S21 dialect.
#[inline]
pub fn encode_ipad_query(channel: &ChannelId, parameter: &ParameterPath) -> Option<String> {
    encode_pad_query(channel, parameter, &PadWire::S21)
}

/// The full address for a parameter on this surface: surface prefix, then the
/// channel prefix, then the parameter suffix.
fn pad_path(channel: &ChannelId, parameter: &ParameterPath, wire: &PadWire) -> Option<String> {
    // The master is known on GP OSC only: nothing is sent for it here.
    if !channel.has_pad_address() {
        return None;
    }
    let chan = channel.to_pad_path_prefix(&wire.quirks);
    let suffix = parameter.to_pad_suffix(&wire.quirks)?;
    Some(format!("{}{chan}/{suffix}", wire.surface.path_prefix()))
}

/// Convert an internal value to its on-the-wire form: pan range, and level
/// scaling on surfaces that carry normalized positions instead of dB.
fn convert_value_for_pad(
    parameter: &ParameterPath,
    value: &ParameterValue,
    wire: &PadWire,
) -> ParameterValue {
    match parameter {
        ParameterPath::Pan | ParameterPath::SendPan(_) => match (value, wire.quirks.pan_wire) {
            (ParameterValue::Float(f), PanWire::ZeroToOne) => {
                ParameterValue::Float(ipad_values::internal_pan_to_ipad(*f))
            }
            // SignedUnit matches the internal representation — no conversion.
            _ => value.clone(),
        },
        p if p.is_fader_level() && wire.surface.level_wire() == LevelWire::Normalized01 => {
            match value {
                ParameterValue::Float(db) => {
                    ParameterValue::Float(ipad_values::db_to_normalized(*db))
                }
                _ => value.clone(),
            }
        }
        _ => value.clone(),
    }
}

fn value_to_osc_type(value: &ParameterValue, bool_wire: BoolWire) -> OscType {
    match value {
        ParameterValue::Float(f) => OscType::Float(*f),
        ParameterValue::Int(i) => OscType::Int(*i),
        // The S21 sends toggles (mute, solo, *_enabled, …) as a FLOAT 0.0/1.0
        // — confirmed in the live OSC log ("0f"/"1f"). This is a different
        // convention from GP OSC (OSC booleans); only genuinely boolean params
        // reach this arm, so enum-ish Pad ints (stereo_mode, main_alt_in) —
        // which are `ParameterValue::Int` — are unaffected. Inbound parsing
        // accepts all three encodings regardless (`ipad_parse::extract_bool`),
        // so this choice only governs what we send.
        ParameterValue::Bool(b) => match bool_wire {
            BoolWire::Float01 => OscType::Float(if *b { 1.0 } else { 0.0 }),
            BoolWire::OscBool => OscType::Bool(*b),
            BoolWire::Int01 => OscType::Int(if *b { 1 } else { 0 }),
        },
        ParameterValue::String(s) => OscType::String(s.clone()),
    }
}
