use serde::{Deserialize, Serialize};
use std::fmt;

use crate::model::family::PadQuirks;

/// Logical channel identifier (protocol-agnostic).
/// All channel numbers are 1-based internally.
///
/// Numbers are `u16`: the S-series tops out well below 255, but the SD and
/// Quantum ranges go past it (a Quantum7 has 256 input channels), so the
/// internal model is sized for the largest console, not the first one.
/// The GP OSC *wire* number space stays `u8` (it only spans 1–127).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChannelId {
    Input(u16),        // 1–60 (S series)
    Aux(u16),          // 1–n (depends on aux/group split)
    Group(u16),        // 1–n
    Matrix(u16),       // 1–8
    ControlGroup(u16), // 1–10
    GraphicEq(u16),    // 1–16
    MatrixInput(u16),  // 1–10
    /// The master bus. An S21 has exactly one (`Master(1)`), on GP OSC
    /// channel 120 (OSC field note 15); the number leaves room for a desk
    /// with more. GP OSC only: its Pad-protocol address isn't known.
    Master(u16),
}

/// GP OSC number of the master bus (OSC field note 15).
const GP_MASTER: u8 = 120;

/// GP OSC numbers 70–93 are one pool of 24 buses, split between auxes and
/// groups by the desk's configuration (`ConsoleConfig::mix_output_types`).
const GP_FIRST_BUS: usize = 70;
const GP_BUS_COUNT: usize = 24;
/// The split assumed when the desk's layout isn't known yet: 8 aux, 16 group.
const GP_DEFAULT_AUX_COUNT: usize = 8;

impl ChannelId {
    /// Sort key that lists channels in desk order: by type, then by number.
    /// Used wherever per-channel data is written to the show file, so the
    /// same content always serializes the same way.
    pub fn desk_order(&self) -> (u8, u16) {
        match self {
            ChannelId::Input(n) => (0, *n),
            ChannelId::Aux(n) => (1, *n),
            ChannelId::Group(n) => (2, *n),
            ChannelId::Matrix(n) => (3, *n),
            ChannelId::ControlGroup(n) => (4, *n),
            ChannelId::GraphicEq(n) => (5, *n),
            ChannelId::MatrixInput(n) => (6, *n),
            ChannelId::Master(n) => (7, *n),
        }
    }

    /// Convert to the GP OSC unified channel number, assuming the default
    /// 8-aux bus split. See [`Self::to_gp_osc_number_with_config`].
    pub fn to_gp_osc_number(&self) -> Option<u8> {
        self.to_gp_osc_number_with_config(None)
    }

    /// Convert to the GP OSC unified channel number: the exact inverse of
    /// [`Self::from_gp_osc_number_with_config`] for the same bus layout.
    ///
    /// Aux n and Group n are the n-th aux or group bus in `mix_output_types`.
    /// Always assuming 8 auxes (Aux n → 69+n, Group n → 77+n) sent writes to
    /// the wrong bus on any other split (audit H1).
    ///
    /// Returns None for channel types outside the GP OSC number space and for
    /// numbers outside their type's range, so an out-of-range channel can't
    /// land on another type's number ("CG 11" used to encode as Matrix 1).
    pub fn to_gp_osc_number_with_config(&self, mix_output_types: Option<&[bool]>) -> Option<u8> {
        // Every range here tops out at 127, so the narrowing can't truncate.
        let within = |n: u16, max: u16, base: u16| (1..=max).contains(&n).then(|| (base + n) as u8);
        match self {
            ChannelId::Input(n) => within(*n, 60, 0),
            ChannelId::Aux(n) => gp_bus_number(true, *n, mix_output_types),
            ChannelId::Group(n) => gp_bus_number(false, *n, mix_output_types),
            ChannelId::ControlGroup(n) => within(*n, 10, 109), // CG 1 → 110
            // Matrix 1 → 100; long listed as 120 (OSC field note 14).
            ChannelId::Matrix(n) => within(*n, 8, 99),
            ChannelId::Master(n) => (*n == 1).then_some(GP_MASTER),
            // GraphicEq and MatrixInput are not in the GP OSC number space
            ChannelId::GraphicEq(_) | ChannelId::MatrixInput(_) => None,
        }
    }

    /// Parse from a GP OSC unified channel number.
    /// Parse from a GP OSC unified channel number.
    ///
    /// Buses 70-93 are a shared aux/group pool. Without config data, all
    /// buses in this range are classified by their per-type index using the
    /// `mix_output_types` array. If no config is available, falls back to
    /// assuming aux for 70-77 and group for 78-93 (8 aux / 16 group default).
    pub fn from_gp_osc_number(n: u8) -> Option<Self> {
        Self::from_gp_osc_number_with_config(n, None)
    }

    /// Config-aware version that classifies buses correctly.
    pub fn from_gp_osc_number_with_config(
        n: u8,
        mix_output_types: Option<&[bool]>,
    ) -> Option<Self> {
        match n {
            1..=60 => Some(ChannelId::Input(n as u16)),
            70..=93 => {
                let bus_index_0 = (n - 70) as usize; // 0-based bus index
                if let Some(types) = mix_output_types {
                    if let Some(&is_aux) = types.get(bus_index_0) {
                        if is_aux {
                            // Count how many auxes come before this bus
                            let aux_num =
                                types[..=bus_index_0].iter().filter(|&&t| t).count() as u16;
                            Some(ChannelId::Aux(aux_num))
                        } else {
                            let group_num =
                                types[..=bus_index_0].iter().filter(|&&t| !t).count() as u16;
                            Some(ChannelId::Group(group_num))
                        }
                    } else {
                        // Bus index out of range of config
                        None
                    }
                } else {
                    // No config: fallback — first 8 are aux, rest are group
                    if n <= 77 {
                        Some(ChannelId::Aux((n - 69) as u16))
                    } else {
                        Some(ChannelId::Group((n - 77) as u16))
                    }
                }
            }
            110..=119 => Some(ChannelId::ControlGroup((n - 109) as u16)),
            100..=107 => Some(ChannelId::Matrix((n - 99) as u16)),
            GP_MASTER => Some(ChannelId::Master(1)),
            _ => None,
        }
    }

    /// Convert to the Pad-protocol path prefix under the given wire quirks.
    /// Use [`Self::to_ipad_path_prefix`] for the S21 quirks.
    pub fn to_pad_path_prefix(&self, q: &PadQuirks) -> String {
        match self {
            ChannelId::Input(n) => format!("/Input_Channels/{n}"),
            ChannelId::Aux(n) => format!("/Aux_Outputs/{n}"),
            ChannelId::Group(n) => format!("/Group_Outputs/{n}"),
            ChannelId::Matrix(n) => format!("/Matrix_Outputs/{n}"),
            ChannelId::ControlGroup(n) => {
                // Control Groups are the one channel type the S21 numbers from
                // zero. `saturating_sub` keeps a malformed CG 0 (which
                // `is_within_bounds` rejects anyway) from underflowing here.
                let wire = if q.control_groups_zero_based {
                    n.saturating_sub(1)
                } else {
                    *n
                };
                format!("/Control_Groups/{wire}")
            }
            ChannelId::GraphicEq(n) => format!("/Graphic_EQ/{n}"),
            ChannelId::MatrixInput(n) => format!("/Matrix_Inputs/{n}"),
            // Not a real address: the master's place on the Pad protocol
            // isn't known, and `from_ipad_path` doesn't read this back.
            // Callers check `has_pad_address` first; a console sent this
            // anyway ignores it, as it does any path it doesn't know.
            ChannelId::Master(n) => format!("/Master_Outputs/{n}"),
        }
    }

    /// Whether this channel can be addressed over the Pad protocol. The
    /// master can't yet: only its GP OSC number is known.
    pub fn has_pad_address(&self) -> bool {
        !matches!(self, ChannelId::Master(_))
    }

    /// [`Self::to_pad_path_prefix`] under the hardware-verified S21 quirks.
    #[inline]
    pub fn to_ipad_path_prefix(&self) -> String {
        self.to_pad_path_prefix(&PadQuirks::S21)
    }

    /// Parse from an iPad protocol path.
    /// Expects a path like "/Input_Channels/1/..." and returns (ChannelId, remaining_path).
    ///
    /// Performs no per-type bounds checking — accepts any `0..=255` channel
    /// number. Use [`Self::from_ipad_path_with_config`] when validating
    /// against a live console config.
    pub fn from_ipad_path(path: &str) -> Option<(Self, &str)> {
        Self::from_ipad_path_with_config(path, None)
    }

    /// Parse from an iPad protocol path, optionally validating the channel
    /// number against the live `ConsoleConfig`. Mirrors the GP OSC parser's
    /// `from_gp_osc_number_with_config`. Pass `None` to skip validation
    /// (used during handshake before config is populated, and in tests).
    pub fn from_ipad_path_with_config<'a>(
        path: &'a str,
        config: Option<&crate::model::config::ConsoleConfig>,
    ) -> Option<(Self, &'a str)> {
        let path = path.strip_prefix('/')?;

        let (type_and_num, rest) = split_ipad_prefix(path)?;
        let (channel_type, num_str) = type_and_num;

        // Wire quirks come from the live console config when we have one;
        // pre-discovery callers (handshake) get the S21 defaults.
        let quirks = config
            .map(|c| c.profile().pad_quirks)
            .unwrap_or(PadQuirks::S21);

        let num: u16 = num_str.parse().ok()?;

        let channel = match channel_type {
            "Input_Channels" => ChannelId::Input(num),
            "Aux_Outputs" => ChannelId::Aux(num),
            "Group_Outputs" => ChannelId::Group(num),
            "Matrix_Outputs" => ChannelId::Matrix(num),
            // The S21 numbers Control Groups from 0 on the wire; we store
            // 1-based. `checked_add` rejects the max value gracefully (would
            // overflow); `is_within_bounds` below catches the rest of the
            // out-of-range cases. Found by audit M6 proptest fuzz.
            "Control_Groups" => {
                if quirks.control_groups_zero_based {
                    ChannelId::ControlGroup(num.checked_add(1)?)
                } else {
                    ChannelId::ControlGroup(num)
                }
            }
            "Graphic_EQ" => ChannelId::GraphicEq(num),
            "Matrix_Inputs" => ChannelId::MatrixInput(num),
            _ => return None,
        };

        if let Some(cfg) = config
            && !channel.is_within_bounds(cfg)
        {
            return None;
        }

        Some((channel, rest))
    }

    /// Whether this channel's number is within the documented range for its
    /// type, given the live console config. Used to drop bogus channel
    /// numbers received from the iPad/console proxy paths.
    pub fn is_within_bounds(&self, config: &crate::model::config::ConsoleConfig) -> bool {
        match self {
            ChannelId::Input(n) => (1..=config.input_channel_count).contains(n),
            ChannelId::Aux(n) => (1..=config.aux_output_count).contains(n),
            ChannelId::Group(n) => (1..=config.group_output_count).contains(n),
            ChannelId::Matrix(n) => (1..=config.matrix_output_count).contains(n),
            ChannelId::ControlGroup(n) => (1..=config.control_group_count).contains(n),
            ChannelId::GraphicEq(n) => (1..=config.graphic_eq_count).contains(n),
            ChannelId::MatrixInput(n) => (1..=config.matrix_input_count).contains(n),
            ChannelId::Master(n) => (1..=config.master_output_count).contains(n),
        }
    }
}

/// GP OSC number of the `n`-th (1-based) aux (`aux == true`) or group bus.
/// With a layout, that is the `n`-th matching entry of `mix_output_types`;
/// without one, the default split (Aux 1–8 → 70–77, Group 1–16 → 78–93).
/// Mirrors the bus arm of `from_gp_osc_number_with_config`.
fn gp_bus_number(aux: bool, n: u16, mix_output_types: Option<&[bool]>) -> Option<u8> {
    let n = usize::from(n).checked_sub(1)?;
    let bus = match mix_output_types {
        Some(types) => {
            types
                .iter()
                .take(GP_BUS_COUNT)
                .enumerate()
                .filter(|&(_, &is_aux)| is_aux == aux)
                .nth(n)?
                .0
        }
        None if aux => (n < GP_DEFAULT_AUX_COUNT).then_some(n)?,
        None => (n < GP_BUS_COUNT - GP_DEFAULT_AUX_COUNT).then_some(GP_DEFAULT_AUX_COUNT + n)?,
    };
    u8::try_from(GP_FIRST_BUS + bus).ok()
}

/// Split an iPad path (after leading /) into (channel_type, number) and the remaining path.
/// E.g. "Input_Channels/1/fader" → (("Input_Channels", "1"), "/fader")
fn split_ipad_prefix(path: &str) -> Option<((&str, &str), &str)> {
    // Find first slash → channel type
    let slash1 = path.find('/')?;
    let channel_type = &path[..slash1];
    let after_type = &path[slash1 + 1..];

    // Find second slash (or end) → channel number
    let (num_str, rest) = if let Some(slash2) = after_type.find('/') {
        (&after_type[..slash2], &after_type[slash2..])
    } else {
        (after_type, "")
    };

    Some(((channel_type, num_str), rest))
}

/// The desk's strip colours. They're hard-coded by channel type, the same
/// as its channel selector, so the app's channel pickers and the sidecar
/// surface both draw from here. Masters are groups.
pub const INPUT_COLOR: [u8; 3] = [0x2D, 0x6E, 0x8E]; // blue
pub const AUX_COLOR: [u8; 3] = [0x8E, 0x3A, 0x8E]; // purple
pub const GROUP_COLOR: [u8; 3] = [0x8E, 0x3A, 0x3A]; // burgundy
pub const MATRIX_COLOR: [u8; 3] = [0x2E, 0x7D, 0x4F]; // green
pub const CG_COLOR: [u8; 3] = [0x6B, 0x5D, 0x35]; // yellow

impl ChannelId {
    /// This channel's strip colour on the desk (8-bit RGB).
    pub fn type_color(&self) -> [u8; 3] {
        match self {
            ChannelId::Input(_) => INPUT_COLOR,
            ChannelId::Aux(_) => AUX_COLOR,
            ChannelId::Group(_) | ChannelId::Master(_) => GROUP_COLOR,
            ChannelId::Matrix(_) | ChannelId::GraphicEq(_) | ChannelId::MatrixInput(_) => {
                MATRIX_COLOR
            }
            ChannelId::ControlGroup(_) => CG_COLOR,
        }
    }

    /// The same colour for LEDs (the sidecar's strips and encoders). The
    /// picker colours are muted UI fills that LEDs show dim and washed out,
    /// so each is set by hand at full strength. Most keep the picker's
    /// hue; matrix green is pure green, because its picker hue reads teal
    /// on the D700.
    pub fn led_color(&self) -> [u8; 3] {
        match self {
            ChannelId::Input(_) => [0, 170, 255],
            ChannelId::Aux(_) => [255, 0, 255],
            ChannelId::Group(_) | ChannelId::Master(_) => [255, 0, 0],
            ChannelId::Matrix(_) | ChannelId::GraphicEq(_) | ChannelId::MatrixInput(_) => {
                [0, 255, 0]
            }
            ChannelId::ControlGroup(_) => [255, 189, 0],
        }
    }
}

impl fmt::Display for ChannelId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChannelId::Input(n) => write!(f, "Input {n}"),
            ChannelId::Aux(n) => write!(f, "Aux {n}"),
            ChannelId::Group(n) => write!(f, "Group {n}"),
            ChannelId::Matrix(n) => write!(f, "Matrix {n}"),
            ChannelId::ControlGroup(n) => write!(f, "CG {n}"),
            ChannelId::GraphicEq(n) => write!(f, "GEQ {n}"),
            ChannelId::MatrixInput(n) => write!(f, "MtxIn {n}"),
            // A desk has one master; number any others.
            ChannelId::Master(1) => write!(f, "Master"),
            ChannelId::Master(n) => write!(f, "Master {n}"),
        }
    }
}
