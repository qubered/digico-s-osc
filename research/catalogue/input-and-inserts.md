# Input and inserts

[All controls](README.md) · [Protocol notes](../../docs/protocol.md)

<a name="control-gain-tracking"></a>

# Input Gain Tracking

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L4) · [Companion](../sources/repo/src/constants.js#L332) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/gain-tracking/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Inspect or enable input gain tracking. Test the response to a shared head-amp move independently of trim.

**Scope in the model** · `Input_Channels`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/input/gain_tracking` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/input/gain_tracking` | `,T / ,F` | bool |

The pinned Pad encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/input/gain_tracking  ,
RX  /channel/2/input/gain_tracking  ,T

Set example
TX  /channel/2/input/gain_tracking  ,T
```

GP uses a type-only true or false tag here. Companion can also use integer or text booleans.

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `GainTracking` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-trim"></a>

# Input Trim

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L5) · [Pad](../sources/hijack/src/model/parameter.rs#L264) · [Companion](../sources/repo/src/constants.js#L223) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/trim/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Adjust digital trim in dB after the input stage. A digital change cannot recover headroom already lost at a clipping analogue preamp.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/input/trim` | `,f` 32-bit float | -40. ~ +40. dB |
| GP · Companion | `/channel/{channel}/input/trim` | `,f` | -40 … 40 dB · step 0.5 |
| iPad | `/{family}/{n}/Channel_Input/trim` | `,f` 32-bit float | -40. ~ +40. dB |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/input/trim  ,
RX  /channel/2/input/trim  ,f  3.0

Set example
TX  /channel/2/input/trim  ,f  3.0
```


### iPad

```text
TX  /Input_Channels/2/Channel_Input/trim/?  ,
RX  /Input_Channels/2/Channel_Input/trim  ,f  3.0

Set example
TX  /Input_Channels/2/Channel_Input/trim  ,f  3.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Trim` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-balance"></a>

# Input Balance

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L6) · [Companion](../sources/repo/src/constants.js#L304) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/balance/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Adjust relative left and right levels. Test with a stereo source. Companion and the exported table disagree on the upper limit.

**Scope in the model** · `Input_Channels`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/input/balance` | `,f` 32-bit float | -1. ~ +1.  |
| GP · Companion | `/channel/{channel}/input/balance` | `,f` | -1 … 2  · step 0.01 |

The pinned Pad encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/input/balance  ,
RX  /channel/2/input/balance  ,f  0.0

Set example
TX  /channel/2/input/balance  ,f  0.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Balance` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-width"></a>

# Input Width

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L7) · [Companion](../sources/repo/src/constants.js#L292) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/width/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Adjust stereo spread. Confirm the neutral point with a known stereo signal before building a width control.

**Scope in the model** · `Input_Channels`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/input/width` | `,f` 32-bit float | -1. ~ +1.  |
| GP · Companion | `/channel/{channel}/input/width` | `,f` | -1 … 1  · step 0.01 |

The pinned Pad encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/input/width  ,
RX  /channel/2/input/width  ,f  0.0

Set example
TX  /channel/2/input/width  ,f  0.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Width` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-polarity"></a>

# Input Polarity

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L13) · [Pad](../sources/hijack/src/model/parameter.rs#L265) · [Companion](../sources/repo/src/constants.js#L316) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/polarity/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Inspect input phase selection. The four codes can depend on channel mode. Companion names only 0 and 1. Preserve the other codes until observed.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/input/polarity` | `,i` 32-bit integer | 0/1/2/3  |
| GP · Companion | `/channel/{channel}/input/polarity` | `,i` | 0 … 1  · step 1 |
| iPad | `/{family}/{n}/Channel_Input/phase` | `,i` 32-bit integer | 0 / 1 / 2 / 3 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Companion exposes only 0 and 1. 0 normal · 1 inverted

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/input/polarity  ,
RX  /channel/2/input/polarity  ,i  1

Set example
TX  /channel/2/input/polarity  ,i  1
```


### iPad

```text
TX  /Input_Channels/2/Channel_Input/phase/?  ,
RX  /Input_Channels/2/Channel_Input/phase  ,i  1

Set example
TX  /Input_Channels/2/Channel_Input/phase  ,i  1
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Polarity` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-delay-enabled"></a>

# Input Delay Enabled

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L8) · [Pad](../sources/hijack/src/model/parameter.rs#L277) · [Companion](../sources/repo/src/constants.js#L250) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/delay-enabled/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Bypass or engage channel delay without replacing its stored delay time.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/input/delay/enabled` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/input/delay/enabled` | `,T / ,F` | bool |
| iPad | `/{family}/{n}/Channel_Delay/delay_on` | `,f` 32-bit float | 0 / 1 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/input/delay/enabled  ,
RX  /channel/2/input/delay/enabled  ,T

Set example
TX  /channel/2/input/delay/enabled  ,T
```


### iPad

```text
TX  /Input_Channels/2/Channel_Delay/delay_on/?  ,
RX  /Input_Channels/2/Channel_Delay/delay_on  ,f  1.0

Set example
TX  /Input_Channels/2/Channel_Delay/delay_on  ,f  1.0
```

GP uses a type-only true or false tag here. Pad writes use floats 1.0 and 0.0. Companion can also use integer or text booleans.

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `DelayEnabled` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-delay-time"></a>

# Input Delay Time

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L9) · [Pad](../sources/hijack/src/model/parameter.rs#L278) · [Companion](../sources/repo/src/constants.js#L236) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/delay-time/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set channel delay in seconds. Divide a millisecond UI value by 1000 before transmission. Read the enable switch separately.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/input/delay/time` | `,f` 32-bit float | 0. ~ 0.682 s |
| GP · Companion | `/channel/{channel}/input/delay/time` | `,f` | 0 … 0.682 s · step 0.001 |
| iPad | `/{family}/{n}/Channel_Delay/delay` | `,f` 32-bit float | 0. ~ 0.682 s |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/input/delay/time  ,
RX  /channel/2/input/delay/time  ,f  0.025

Set example
TX  /channel/2/input/delay/time  ,f  0.025
```


### iPad

```text
TX  /Input_Channels/2/Channel_Delay/delay/?  ,
RX  /Input_Channels/2/Channel_Delay/delay  ,f  0.025

Set example
TX  /Input_Channels/2/Channel_Delay/delay  ,f  0.025
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `DelayTime` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-digitube-enabled"></a>

# DiGiTube Enabled

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L10) · [Companion](../sources/repo/src/constants.js#L259) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/digitube-enabled/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Engage the DiGiTube stage. Recall bias and drive separately to avoid changing the stored sound when bypassing.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/input/digitube/enabled` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/input/digitube/enabled` | `,T / ,F` | bool |

The pinned Pad encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/input/digitube/enabled  ,
RX  /channel/2/input/digitube/enabled  ,T

Set example
TX  /channel/2/input/digitube/enabled  ,T
```

GP uses a type-only true or false tag here. Companion can also use integer or text booleans.

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `DigitubeEnabled` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-digitube-drive"></a>

# DiGiTube Drive

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L11) · [Companion](../sources/repo/src/constants.js#L280) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/digitube-drive/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Control the drive into the coloration stage. The export starts at 0.1 and Companion starts at 0.5. Confirm the effective minimum.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/input/digitube/drive` | `,f` 32-bit float | 0.1 ~ 50.  |
| GP · Companion | `/channel/{channel}/input/digitube/drive` | `,f` | 0.5 … 50  · step 0.5 |

The pinned Pad encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/input/digitube/drive  ,
RX  /channel/2/input/digitube/drive  ,f  2.0

Set example
TX  /channel/2/input/digitube/drive  ,f  2.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `DigitubeDrive` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-digitube-bias"></a>

# DiGiTube Bias

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L12) · [Companion](../sources/repo/src/constants.js#L268) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/digitube-bias/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Select the bias setting. The export lists 0–6, Companion help lists 0–10 and its encoder accepts 0–100. Read the current value before offering a selector.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/input/digitube/bias` | `,i` 32-bit integer | 0 ~ 6  |
| GP · Companion | `/channel/{channel}/input/digitube/bias` | `,i` | 0 … 100  · step 1 |

The pinned Pad encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.**  Code uses 0–100. HELP says 0–10. Actual limits unknown.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/input/digitube/bias  ,
RX  /channel/2/input/digitube/bias  ,i  1

Set example
TX  /channel/2/input/digitube/bias  ,i  1
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `DigitubeBias` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-analog-gain"></a>

# Analogue gain

[Pad](../sources/hijack/src/model/parameter.rs#L263) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/analog-gain/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Read the analogue preamp setting in dB. Shared input sockets may affect other mixes. Verify the patch and gain ownership before writing.

**Scope in the model** · `Input_Channels`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/Channel_Input/analog_gain` | `,f` 32-bit float | −20 … +60 dB |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/Channel_Input/analog_gain/?  ,
RX  /Input_Channels/2/Channel_Input/analog_gain  ,f  20.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `AnalogGain` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-phantom"></a>

# Phantom power

[Pad](../sources/hijack/src/model/parameter.rs#L266) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/phantom/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Inspect the input’s 48 V switch. Changing phantom power can damage unsuitable equipment or create a loud transient. Confirm the socket, equipment and muting procedure on the desk.

**Scope in the model** · `Input_Channels`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/Channel_Input/phantom` | `,f` 32-bit float | 0 / 1 |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/Channel_Input/phantom/?  ,
RX  /Input_Channels/2/Channel_Input/phantom  ,f  0.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Phantom` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-main-alt-in"></a>

# Main / alternate input

[Pad](../sources/hijack/src/model/parameter.rs#L267) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/main-alt-in/)

Exact trace matches for this family of paths: 10 queries and 0 reports. First matching lines: [256](../sources/hijack/Documentation/iPad_handshake.txt#L256) / —.

Inspect the input source selector. The captured query and response use different spellings. Match both to a single state key while retaining the original path.

**Scope in the model** · `Input_Channels`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/Channel_Input/main_alt_in` | `,i` 32-bit integer | unspecified |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Trace replies with Channel_Input/main/alt_in. Parser expects main_alt_in.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/Channel_Input/main_alt_in/?  ,
RX  /Input_Channels/2/Channel_Input/main/alt_in  ,i  0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `MainAltIn` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-stereo-mode"></a>

# Stereo Mode

[Pad](../sources/hijack/src/model/parameter.rs#L268) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/stereo-mode/)

Exact trace matches for this family of paths: 10 queries and 10 reports. First matching lines: [262](../sources/hijack/Documentation/iPad_handshake.txt#L262) / [337](../sources/hijack/Documentation/iPad_handshake.txt#L337).

Inspect the channel format code. Do not treat it as a boolean or assume it matches the configuration modes array.

**Scope in the model** · `Input_Channels`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/Channel_Input/stereo_mode` | `,i` 32-bit integer | unspecified |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/Channel_Input/stereo_mode/?  ,
RX  /Input_Channels/2/Channel_Input/stereo_mode  ,i  0
```

## Evidence

The transcript includes this suffix for `Input_Channels`. Look up `StereoMode` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-insert-aenabled"></a>

# Insert A enable

[Pad](../sources/hijack/src/model/parameter.rs#L414) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/insert-aenabled/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Engage insert A. Check that the return is patched and passing signal before enabling the insert.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/Insert/insert_A_in` | `,f` 32-bit float | 0 / 1 |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/Insert/insert_A_in/?  ,
RX  /Input_Channels/2/Insert/insert_A_in  ,f  1.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `InsertAEnabled` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-insert-benabled"></a>

# Insert B enable

[Pad](../sources/hijack/src/model/parameter.rs#L415) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/insert-benabled/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Engage insert B independently of insert A. An unpatched return can interrupt the signal.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/Insert/insert_B_in` | `,f` 32-bit float | 0 / 1 |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/Insert/insert_B_in/?  ,
RX  /Input_Channels/2/Insert/insert_B_in  ,f  1.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `InsertBEnabled` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).
