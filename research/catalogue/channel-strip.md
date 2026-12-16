# Channel strip

[All controls](README.md) · [Protocol notes](../../docs/protocol.md)

<a name="control-name"></a>

# Channel Name

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L2) · [Pad](../sources/hijack/src/model/parameter.rs#L256) · [Companion](../sources/repo/src/constants.js#L341) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/name/)

Exact trace matches for this family of paths: 10 queries and 10 reports. First matching lines: [246](../sources/hijack/Documentation/iPad_handshake.txt#L246) / [338](../sources/hijack/Documentation/iPad_handshake.txt#L338).

Label a strip. Keep the entire OSC string as one value, including spaces. Use the family and index as the identifier because labels may repeat.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`, `Control_Groups`, `Graphic_EQ`, `Matrix_Inputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/name` | `,s` OSC string | text  |
| GP · Companion | `/channel/{channel}/input/name` | `,s` | string |
| iPad | `/{family}/{n}/Channel_Input/name` | `,s` OSC string | string |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Companion inserts /input before name.

**Address difference.** The Companion example is `/channel/2/input/name`. Test the read on the intended firmware before choosing a spelling.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/name  ,
RX  /channel/2/name  ,s  "Vox 2"

Set example
TX  /channel/2/name  ,s  "Vox 2"
```


### iPad

```text
TX  /Input_Channels/2/Channel_Input/name/?  ,
RX  /Input_Channels/2/Channel_Input/name  ,s  "Vox 2"

Set example
TX  /Input_Channels/2/Channel_Input/name  ,s  "Vox 2"
```

## Evidence

The transcript includes this suffix for `Input_Channels`. Look up `Name` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-fader"></a>

# Fader Level

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L57) · [Pad](../sources/hijack/src/model/parameter.rs#L257) · [Companion](../sources/repo/src/constants.js#L352) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/fader/)

Exact trace matches for this family of paths: 93 queries and 118 reports. First matching lines: [53](../sources/hijack/Documentation/iPad_handshake.txt#L53) / [137](../sources/hijack/Documentation/iPad_handshake.txt#L137).

Control the strip level in dB. A value of 0 dB is unity. The capture includes −150 at the bottom of travel. Do not map the knob position linearly to dB without measuring the taper.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`, `Control_Groups`, `Graphic_EQ`, `Matrix_Inputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/fader` | `,f` 32-bit float | -150. ~ +10. dB |
| GP · Companion | `/channel/{channel}/input/fader` | `,f` | -90 … 10 dB · step 0.5 |
| iPad | `/{family}/{n}/fader` | `,f` 32-bit float | dB, −150 captured |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Companion inserts /input before fader. Field note 14 records /channel/106/fader. Module clamps at −90 dB and displays −inf. Source reports a desk floor of −150 dB. Check normalisation.

**Address difference.** The Companion example is `/channel/2/input/fader`. Test the read on the intended firmware before choosing a spelling.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/fader  ,
RX  /channel/2/fader  ,f  -12.0

Set example
TX  /channel/2/fader  ,f  -12.0
```


### iPad

```text
TX  /Input_Channels/2/fader/?  ,
RX  /Input_Channels/2/fader  ,f  -12.0

Set example
TX  /Input_Channels/2/fader  ,f  -12.0
```

## Evidence

The transcript includes this suffix for `Aux_Outputs`, `Control_Groups`, `Group_Outputs`, `Input_Channels`, `Matrix_Outputs`. Look up `Fader` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-mute"></a>

# Mute

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L55) · [Pad](../sources/hijack/src/model/parameter.rs#L258) · [Companion](../sources/repo/src/constants.js#L396) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/mute/)

Exact trace matches for this family of paths: 10 queries and 10 reports. First matching lines: [258](../sources/hijack/Documentation/iPad_handshake.txt#L258) / [368](../sources/hijack/Documentation/iPad_handshake.txt#L368).

Read the local mute switch. A false value alone cannot prove that audio is passing through groups, routing or downstream mutes.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`, `Control_Groups`, `Graphic_EQ`, `Matrix_Inputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/mute` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/mute` | `,T / ,F` | bool |
| iPad | `/{family}/{n}/mute` | `,f` 32-bit float | 0 / 1 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/mute  ,
RX  /channel/2/mute  ,T

Set example
TX  /channel/2/mute  ,T
```


### iPad

```text
TX  /Input_Channels/2/mute/?  ,
RX  /Input_Channels/2/mute  ,f  1.0

Set example
TX  /Input_Channels/2/mute  ,f  1.0
```

GP uses a type-only true or false tag here. Pad writes use floats 1.0 and 0.0. Companion can also use integer or text booleans.

## Evidence

The transcript includes this suffix for `Input_Channels`. Look up `Mute` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-solo"></a>

# Solo

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L56) · [Pad](../sources/hijack/src/model/parameter.rs#L259) · [Companion](../sources/repo/src/constants.js#L405) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/solo/)

Exact trace matches for this family of paths: 10 queries and 10 reports. First matching lines: [259](../sources/hijack/Documentation/iPad_handshake.txt#L259) / [369](../sources/hijack/Documentation/iPad_handshake.txt#L369).

Select a strip for monitoring. Solo can change what the engineer hears. Observe the active solo mode before changing it.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`, `Control_Groups`, `Graphic_EQ`, `Matrix_Inputs`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/solo` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/solo` | `,T / ,F` | bool |
| iPad | `/{family}/{n}/solo` | `,f` 32-bit float | 0 / 1 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/solo  ,
RX  /channel/2/solo  ,T
```


### iPad

```text
TX  /Input_Channels/2/solo/?  ,
RX  /Input_Channels/2/solo  ,f  1.0
```

GP uses a type-only true or false tag here. Pad writes use floats 1.0 and 0.0. Companion can also use integer or text booleans.

## Evidence

The transcript includes this suffix for `Input_Channels`. Look up `Solo` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-pan"></a>

# Pan

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L54) · [Pad](../sources/hijack/src/model/parameter.rs#L260) · [Companion](../sources/repo/src/constants.js#L383) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/pan/)

Exact trace matches for this family of paths: 10 queries and 10 reports. First matching lines: [257](../sources/hijack/Documentation/iPad_handshake.txt#L257) / [339](../sources/hijack/Documentation/iPad_handshake.txt#L339).

Position an input in the stereo field. Centre is 0 on signed GP and 0.5 on Pad. Convert before comparing feedback from the two links.

**Scope in the model** · `Input_Channels`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/pan` | `,f` 32-bit float | -1. ~ +1.  |
| GP · Companion | `/channel/{channel}/pan` | `,f` | -1 … 1  · step 0.01 |
| iPad | `/{family}/{n}/Panner/pan` | `,f` 32-bit float | 0 … 1, centre 0.5 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/pan  ,
RX  /channel/2/pan  ,f  0.0

Set example
TX  /channel/2/pan  ,f  0.0
```


### iPad

```text
TX  /Input_Channels/2/Panner/pan/?  ,
RX  /Input_Channels/2/Panner/pan  ,f  0.5

Set example
TX  /Input_Channels/2/Panner/pan  ,f  0.5
```

## Evidence

The transcript includes this suffix for `Input_Channels`. Look up `Pan` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-total-gain"></a>

# Total Channel Gain

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L3) · [Companion](../sources/repo/src/constants.js#L370) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/total-gain/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Observe a derived gain value. This is neither a preamp gain control nor a sampled audio meter. Keep it separate from the input gain and fader.

**Scope in the model** · `Input_Channels`.

> [!CAUTION]
> Read-only feedback. Do not send a value.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/total/gain` | `,f` 32-bit float | -20. ~ +60. dB |
| GP · Companion | `/channel/{channel}/total/gain` | `,f` | -150 … 30 dB · step 0.5 |

The pinned Pad encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.**  Feedback and query only. No gain write.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/total/gain  ,
RX  /channel/2/total/gain  ,f  3.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `TotalGain` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).
