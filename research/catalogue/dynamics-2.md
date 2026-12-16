# Dynamics 2

[All controls](README.md) · [Protocol notes](../../docs/protocol.md)

<a name="control-dyn2-enabled"></a>

# Dyn 2 Enabled

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L38) · [Pad](../sources/hijack/src/model/parameter.rs#L388) · [Companion](../sources/repo/src/constants.js#L709) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-enabled/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Engage the second dynamics stage. Query the mode before presenting gate, duck or compressor controls.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/enabled` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/dyn2/enabled` | `,T / ,F` | bool |
| iPad | `/{family}/{n}/Dynamics/gate_in` | `,f` 32-bit float | 0 / 1 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/enabled  ,
RX  /channel/2/dyn2/enabled  ,T

Set example
TX  /channel/2/dyn2/enabled  ,T
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/gate_in/?  ,
RX  /Input_Channels/2/Dynamics/gate_in  ,f  1.0

Set example
TX  /Input_Channels/2/Dynamics/gate_in  ,f  1.0
```

GP uses a type-only true or false tag here. Pad writes use floats 1.0 and 0.0. Companion can also use integer or text booleans.

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Enabled` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-mode"></a>

# Dyn 2 Mode

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L39) · [Pad](../sources/hijack/src/model/parameter.rs#L389) · [Companion](../sources/repo/src/constants.js#L718) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-mode/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Select the processor mode. Keep the numeric value until gate, duck and compressor assignments are verified on the target firmware.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/mode` | `,i` 32-bit integer | 0/1/2  |
| GP · Companion | `/channel/{channel}/dyn2/mode` | `,i` | 0 … 10  · step 1 |
| iPad | `/{family}/{n}/Dynamics/gate-duck-comp` | `,i` 32-bit integer | 0/1/2 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.**  0–10 is a module assumption. No enum names supplied.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/mode  ,
RX  /channel/2/dyn2/mode  ,i  0

Set example
TX  /channel/2/dyn2/mode  ,i  0
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/gate-duck-comp/?  ,
RX  /Input_Channels/2/Dynamics/gate-duck-comp  ,i  0

Set example
TX  /Input_Channels/2/Dynamics/gate-duck-comp  ,i  0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Mode` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-threshold"></a>

# Dyn 2 Threshold

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L40) · [Pad](../sources/hijack/src/model/parameter.rs#L390) · [Companion](../sources/repo/src/constants.js#L743) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-threshold/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set the level at which the detector responds. Its effect depends on the current processor mode.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/threshold` | `,f` 32-bit float | -60. ~ 0. dB |
| GP · Companion | `/channel/{channel}/dyn2/threshold` | `,f` | -60 … 0 dB · step 0.5 |
| iPad | `/{family}/{n}/Dynamics/gate_thresh` | `,f` 32-bit float | -60. ~ 0. dB |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/threshold  ,
RX  /channel/2/dyn2/threshold  ,f  -24.0

Set example
TX  /channel/2/dyn2/threshold  ,f  -24.0
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/gate_thresh/?  ,
RX  /Input_Channels/2/Dynamics/gate_thresh  ,f  -24.0

Set example
TX  /Input_Channels/2/Dynamics/gate_thresh  ,f  -24.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Threshold` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-knee"></a>

# Dyn 2 Knee

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L41) · [Companion](../sources/repo/src/constants.js#L823) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-knee/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Select the knee code for the second processor. Verify that the selected mode exposes this control.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/knee` | `,i` 32-bit integer | 0/1/2  |
| GP · Companion | `/channel/{channel}/dyn2/knee` | `,i` | 0 … 10  · step 1 |

The pinned Pad encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.**  0–10 is a module assumption. No enum names supplied.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/knee  ,
RX  /channel/2/dyn2/knee  ,i  1

Set example
TX  /channel/2/dyn2/knee  ,i  1
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Knee` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-ratio"></a>

# Dyn 2 Ratio

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L42) · [Companion](../sources/repo/src/constants.js#L769) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-ratio/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set the compression ratio for a mode that supports it. This GP key has no corresponding Pad encoder in the pinned source.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/ratio` | `,f` 32-bit float | 1. ~ 50.  |
| GP · Companion | `/channel/{channel}/dyn2/ratio` | `,f` | 1 … 50  · step 0.1 |

The pinned Pad encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/ratio  ,
RX  /channel/2/dyn2/ratio  ,f  4.0

Set example
TX  /channel/2/dyn2/ratio  ,f  4.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Ratio` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-range"></a>

# Dyn 2 Range

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L43) · [Pad](../sources/hijack/src/model/parameter.rs#L394) · [Companion](../sources/repo/src/constants.js#L756) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-range/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set gate or duck attenuation in dB. A negative value describes a reduction, independent of the threshold.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/range` | `,f` 32-bit float | -90. ~ 0. dB |
| GP · Companion | `/channel/{channel}/dyn2/range` | `,f` | -90 … 0 dB · step 0.5 |
| iPad | `/{family}/{n}/Dynamics/gate_range` | `,f` 32-bit float | -90. ~ 0. dB |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/range  ,
RX  /channel/2/dyn2/range  ,f  -30.0

Set example
TX  /channel/2/dyn2/range  ,f  -30.0
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/gate_range/?  ,
RX  /Input_Channels/2/Dynamics/gate_range  ,f  -30.0

Set example
TX  /Input_Channels/2/Dynamics/gate_range  ,f  -30.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Range` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-attack"></a>

# Dyn 2 Attack

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L44) · [Pad](../sources/hijack/src/model/parameter.rs#L391) · [Companion](../sources/repo/src/constants.js#L781) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-attack/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set the time the processor takes to respond to the detector. Send seconds.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/attack` | `,f` 32-bit float | 0.0005 ~ 0.1 s |
| GP · Companion | `/channel/{channel}/dyn2/attack` | `,f` | 0.0005 … 0.1 s · step 0.0005 |
| iPad | `/{family}/{n}/Dynamics/gate_attack` | `,f` 32-bit float | 0.0005 ~ 0.1 s |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/attack  ,
RX  /channel/2/dyn2/attack  ,f  0.005

Set example
TX  /channel/2/dyn2/attack  ,f  0.005
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/gate_attack/?  ,
RX  /Input_Channels/2/Dynamics/gate_attack  ,f  0.005

Set example
TX  /Input_Channels/2/Dynamics/gate_attack  ,f  0.005
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Attack` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-hold"></a>

# Dyn 2 Hold

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L45) · [Pad](../sources/hijack/src/model/parameter.rs#L392) · [Companion](../sources/repo/src/constants.js#L795) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-hold/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set how long the gate remains open after detection ends. The release interval follows the hold.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/hold` | `,f` 32-bit float | 0.002 ~ 2. s |
| GP · Companion | `/channel/{channel}/dyn2/hold` | `,f` | 0.002 … 2 s · step 0.002 |
| iPad | `/{family}/{n}/Dynamics/gate_hold` | `,f` 32-bit float | 0.002 ~ 2. s |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/hold  ,
RX  /channel/2/dyn2/hold  ,f  0.05

Set example
TX  /channel/2/dyn2/hold  ,f  0.05
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/gate_hold/?  ,
RX  /Input_Channels/2/Dynamics/gate_hold  ,f  0.05

Set example
TX  /Input_Channels/2/Dynamics/gate_hold  ,f  0.05
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Hold` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-release"></a>

# Dyn 2 Release

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L46) · [Pad](../sources/hijack/src/model/parameter.rs#L393) · [Companion](../sources/repo/src/constants.js#L809) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-release/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set the second processor’s recovery time. The GP export and Companion disagree above 100 ms.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/release` | `,f` 32-bit float | 0.005 ~ 5. s |
| GP · Companion | `/channel/{channel}/dyn2/release` | `,f` | 0.005 … 0.1 s · step 0.005 |
| iPad | `/{family}/{n}/Dynamics/gate_release` | `,f` 32-bit float | 0.005 ~ 5. s |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/release  ,
RX  /channel/2/dyn2/release  ,f  0.05

Set example
TX  /channel/2/dyn2/release  ,f  0.05
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/gate_release/?  ,
RX  /Input_Channels/2/Dynamics/gate_release  ,f  0.05

Set example
TX  /Input_Channels/2/Dynamics/gate_release  ,f  0.05
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Release` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-gain"></a>

# Dyn 2 Gain

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L47) · [Companion](../sources/repo/src/constants.js#L730) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-gain/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set the second processor’s make-up gain in dB. Read mode first because controls vary by processor.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/gain` | `,f` 32-bit float | 0. ~ +40. dB |
| GP · Companion | `/channel/{channel}/dyn2/gain` | `,f` | 0 … 40 dB · step 0.5 |

The pinned Pad encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/gain  ,
RX  /channel/2/dyn2/gain  ,f  3.0

Set example
TX  /channel/2/dyn2/gain  ,f  3.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Gain` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-highpass"></a>

# Dyn 2 Highpass Filter

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L48) · [Pad](../sources/hijack/src/model/parameter.rs#L395) · [Companion](../sources/repo/src/constants.js#L857) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-highpass/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Remove low frequencies from the detector signal. This changes key sensitivity without setting the strip EQ.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/highpass` | `,f` 32-bit float | 20 ~ 20000 Hz |
| GP · Companion | `/channel/{channel}/dyn2/highpass` | `,f` | 20 … 20000 Hz · step 1 |
| iPad | `/{family}/{n}/Dynamics/gate_hp` | `,f` 32-bit float | 20 ~ 20000 Hz |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/highpass  ,
RX  /channel/2/dyn2/highpass  ,f  80.0

Set example
TX  /channel/2/dyn2/highpass  ,f  80.0
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/gate_hp/?  ,
RX  /Input_Channels/2/Dynamics/gate_hp  ,f  80.0

Set example
TX  /Input_Channels/2/Dynamics/gate_hp  ,f  80.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Highpass` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-lowpass"></a>

# Dyn 2 Lowpass Filter

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L49) · [Pad](../sources/hijack/src/model/parameter.rs#L396) · [Companion](../sources/repo/src/constants.js#L844) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-lowpass/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Remove high frequencies from the detector signal. Inspect both detector filter values before adjusting.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/lowpass` | `,f` 32-bit float | 20 ~ 20000 Hz |
| GP · Companion | `/channel/{channel}/dyn2/lowpass` | `,f` | 20 … 20000 Hz · step 1 |
| iPad | `/{family}/{n}/Dynamics/gate_lp` | `,f` 32-bit float | 20 ~ 20000 Hz |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/lowpass  ,
RX  /channel/2/dyn2/lowpass  ,f  8000.0

Set example
TX  /channel/2/dyn2/lowpass  ,f  8000.0
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/gate_lp/?  ,
RX  /Input_Channels/2/Dynamics/gate_lp  ,f  8000.0

Set example
TX  /Input_Channels/2/Dynamics/gate_lp  ,f  8000.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Lowpass` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-listen"></a>

# Dyn 2 Listen

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L50) · [Companion](../sources/repo/src/constants.js#L835) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-listen/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Monitor the second dynamics detector. The GP listen and Pad key solo have separate model keys.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn2/listen` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/dyn2/listen` | `,T / ,F` | bool |

The pinned Pad encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn2/listen  ,
RX  /channel/2/dyn2/listen  ,T
```

GP uses a type-only true or false tag here. Companion can also use integer or text booleans.

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2Listen` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn2-key-solo"></a>

# Dyn 2 key solo

[Pad](../sources/hijack/src/model/parameter.rs#L397) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn2-key-solo/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Monitor the dynamics key signal. Keep this separate from channel solo and GP Dyn2Listen until equivalence is demonstrated.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/Dynamics/key_solo` | `,f` 32-bit float | 0 / 1 |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Separate from GP Dyn2Listen.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/Dynamics/key_solo/?  ,
RX  /Input_Channels/2/Dynamics/key_solo  ,f  1.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn2KeySolo` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).
