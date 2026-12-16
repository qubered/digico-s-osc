# Dynamics 1

[All controls](README.md) · [Protocol notes](../../docs/protocol.md)

<a name="control-dyn1-enabled"></a>

# Dyn 1 Enabled

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L28) · [Pad](../sources/hijack/src/model/parameter.rs#L336) · [Companion](../sources/repo/src/constants.js#L573) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn1-enabled/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Engage the first dynamics processor. Keep mode and the stored band parameters when bypassing.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn1/enabled` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/dyn1/enabled` | `,T / ,F` | bool |
| iPad | `/{family}/{n}/Dynamics/comp_in` | `,f` 32-bit float | 0 / 1 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn1/enabled  ,
RX  /channel/2/dyn1/enabled  ,T

Set example
TX  /channel/2/dyn1/enabled  ,T
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/comp_in/?  ,
RX  /Input_Channels/2/Dynamics/comp_in  ,f  1.0

Set example
TX  /Input_Channels/2/Dynamics/comp_in  ,f  1.0
```

GP uses a type-only true or false tag here. Pad writes use floats 1.0 and 0.0. Companion can also use integer or text booleans.

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn1Enabled` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn1-mode"></a>

# Dyn 1 Mode

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L27) · [Companion](../sources/repo/src/constants.js#L582) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn1-mode/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Read the first processor’s mode code. The Pad multiband/de-esser selector has its own key. Do not substitute one code for the other.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn1/mode` | `,i` 32-bit integer | 0/1  |
| GP · Companion | `/channel/{channel}/dyn1/mode` | `,i` | 0 … 10  · step 1 |

The pinned Pad encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.**  0–10 is a module assumption. No enum names supplied.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn1/mode  ,
RX  /channel/2/dyn1/mode  ,i  0

Set example
TX  /channel/2/dyn1/mode  ,i  0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn1Mode` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn1-threshold"></a>

# Dyn 1 Threshold

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L29) · [Pad](../sources/hijack/src/model/parameter.rs#L350) · [Companion](../sources/repo/src/constants.js#L620) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn1-threshold/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set compression onset in dB for a single band. Check the active mode before addressing mid or high.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn1/{band}/threshold` | `,f` 32-bit float | -60. ~ 0. dB |
| GP · Companion | `/channel/{channel}/dyn1/{band}/threshold` | `,f` | -60 … 0 dB · step 0.5 |
| iPad | `/{family}/{n}/Dynamics/comp_thresh_{dyn}` | `,f` 32-bit float | -60. ~ 0. dB |
| iPad · low / single | `/{family}/{n}/Dynamics/comp_thresh` | `,f` | same as above |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Low/single has no suffix. Mid uses 3 and high uses 2.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low / single | `/channel/2/dyn1/0/threshold` | `/Input_Channels/2/Dynamics/comp_thresh` |
| Mid | `/channel/2/dyn1/1/threshold` | `/Input_Channels/2/Dynamics/comp_thresh_3` |
| High | `/channel/2/dyn1/2/threshold` | `/Input_Channels/2/Dynamics/comp_thresh_2` |

## Worked messages

Input 2 · low or single band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn1/0/threshold  ,
RX  /channel/2/dyn1/0/threshold  ,f  -24.0

Set example
TX  /channel/2/dyn1/0/threshold  ,f  -24.0
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/comp_thresh/?  ,
RX  /Input_Channels/2/Dynamics/comp_thresh  ,f  -24.0

Set example
TX  /Input_Channels/2/Dynamics/comp_thresh  ,f  -24.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn1Threshold` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn1-knee"></a>

# Dyn 1 Knee

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L30) · [Pad](../sources/hijack/src/model/parameter.rs#L355) · [Companion](../sources/repo/src/constants.js#L686) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn1-knee/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Choose how abruptly compression begins. The export names three integer codes but does not establish their labels.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn1/{band}/knee` | `,i` 32-bit integer | 0/1/2  |
| GP · Companion | `/channel/{channel}/dyn1/{band}/knee` | `,i` | 0 … 10  · step 1 |
| iPad | `/{family}/{n}/Dynamics/comp_knee_{dyn}` | `,i` 32-bit integer | 0/1/2 |
| iPad · low / single | `/{family}/{n}/Dynamics/comp_knee` | `,i` | same as above |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Low/single has no suffix. Mid uses 3 and high uses 2. 0–10 is a module assumption. No enum names supplied.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low / single | `/channel/2/dyn1/0/knee` | `/Input_Channels/2/Dynamics/comp_knee` |
| Mid | `/channel/2/dyn1/1/knee` | `/Input_Channels/2/Dynamics/comp_knee_3` |
| High | `/channel/2/dyn1/2/knee` | `/Input_Channels/2/Dynamics/comp_knee_2` |

## Worked messages

Input 2 · low or single band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn1/0/knee  ,
RX  /channel/2/dyn1/0/knee  ,i  1

Set example
TX  /channel/2/dyn1/0/knee  ,i  1
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/comp_knee/?  ,
RX  /Input_Channels/2/Dynamics/comp_knee  ,i  1

Set example
TX  /Input_Channels/2/Dynamics/comp_knee  ,i  1
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn1Knee` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn1-ratio"></a>

# Dyn 1 Ratio

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L31) · [Pad](../sources/hijack/src/model/parameter.rs#L360) · [Companion](../sources/repo/src/constants.js#L633) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn1-ratio/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set compression ratio. A value of 4 represents 4 to 1. Avoid formatting the number as text.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn1/{band}/ratio` | `,f` 32-bit float | 1. ~ 50.  |
| GP · Companion | `/channel/{channel}/dyn1/{band}/ratio` | `,f` | 1 … 50  · step 0.1 |
| iPad | `/{family}/{n}/Dynamics/comp_ratio_{dyn}` | `,f` 32-bit float | 1. ~ 50. |
| iPad · low / single | `/{family}/{n}/Dynamics/comp_ratio` | `,f` | same as above |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Low/single has no suffix. Mid uses 3 and high uses 2.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low / single | `/channel/2/dyn1/0/ratio` | `/Input_Channels/2/Dynamics/comp_ratio` |
| Mid | `/channel/2/dyn1/1/ratio` | `/Input_Channels/2/Dynamics/comp_ratio_3` |
| High | `/channel/2/dyn1/2/ratio` | `/Input_Channels/2/Dynamics/comp_ratio_2` |

## Worked messages

Input 2 · low or single band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn1/0/ratio  ,
RX  /channel/2/dyn1/0/ratio  ,f  4.0

Set example
TX  /channel/2/dyn1/0/ratio  ,f  4.0
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/comp_ratio/?  ,
RX  /Input_Channels/2/Dynamics/comp_ratio  ,f  4.0

Set example
TX  /Input_Channels/2/Dynamics/comp_ratio  ,f  4.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn1Ratio` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn1-attack"></a>

# Dyn 1 Attack

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L32) · [Pad](../sources/hijack/src/model/parameter.rs#L365) · [Companion](../sources/repo/src/constants.js#L658) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn1-attack/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set compressor attack in seconds. A 10 ms attack is 0.01 on the wire.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn1/{band}/attack` | `,f` 32-bit float | 0.0005 ~ 0.1 s |
| GP · Companion | `/channel/{channel}/dyn1/{band}/attack` | `,f` | 0.0005 … 0.1 s · step 0.0005 |
| iPad | `/{family}/{n}/Dynamics/comp_attack_{dyn}` | `,f` 32-bit float | 0.0005 ~ 0.1 s |
| iPad · low / single | `/{family}/{n}/Dynamics/comp_attack` | `,f` | same as above |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Low/single has no suffix. Mid uses 3 and high uses 2.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low / single | `/channel/2/dyn1/0/attack` | `/Input_Channels/2/Dynamics/comp_attack` |
| Mid | `/channel/2/dyn1/1/attack` | `/Input_Channels/2/Dynamics/comp_attack_3` |
| High | `/channel/2/dyn1/2/attack` | `/Input_Channels/2/Dynamics/comp_attack_2` |

## Worked messages

Input 2 · low or single band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn1/0/attack  ,
RX  /channel/2/dyn1/0/attack  ,f  0.005

Set example
TX  /channel/2/dyn1/0/attack  ,f  0.005
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/comp_attack/?  ,
RX  /Input_Channels/2/Dynamics/comp_attack  ,f  0.005

Set example
TX  /Input_Channels/2/Dynamics/comp_attack  ,f  0.005
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn1Attack` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn1-release"></a>

# Dyn 1 Release

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L33) · [Pad](../sources/hijack/src/model/parameter.rs#L370) · [Companion](../sources/repo/src/constants.js#L672) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn1-release/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set compressor recovery in seconds. The export permits up to 5 s while Companion clamps to 0.1 s. Check the live range.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn1/{band}/release` | `,f` 32-bit float | 0.005 ~ 5. s |
| GP · Companion | `/channel/{channel}/dyn1/{band}/release` | `,f` | 0.005 … 0.1 s · step 0.005 |
| iPad | `/{family}/{n}/Dynamics/comp_release_{dyn}` | `,f` 32-bit float | 0.005 ~ 5. s |
| iPad · low / single | `/{family}/{n}/Dynamics/comp_release` | `,f` | same as above |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Low/single has no suffix. Mid uses 3 and high uses 2.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low / single | `/channel/2/dyn1/0/release` | `/Input_Channels/2/Dynamics/comp_release` |
| Mid | `/channel/2/dyn1/1/release` | `/Input_Channels/2/Dynamics/comp_release_3` |
| High | `/channel/2/dyn1/2/release` | `/Input_Channels/2/Dynamics/comp_release_2` |

## Worked messages

Input 2 · low or single band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn1/0/release  ,
RX  /channel/2/dyn1/0/release  ,f  0.05

Set example
TX  /channel/2/dyn1/0/release  ,f  0.05
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/comp_release/?  ,
RX  /Input_Channels/2/Dynamics/comp_release  ,f  0.05

Set example
TX  /Input_Channels/2/Dynamics/comp_release  ,f  0.05
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn1Release` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn1-gain"></a>

# Dyn 1 Makeup Gain

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L34) · [Pad](../sources/hijack/src/model/parameter.rs#L375) · [Companion](../sources/repo/src/constants.js#L645) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn1-gain/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set compressor make-up gain. The Pad suffix changes from comp_gain to comp_auto-gain for the other bands. Verify the resulting control in the selected mode.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn1/{band}/gain` | `,f` 32-bit float | 0. ~ +40. dB |
| GP · Companion | `/channel/{channel}/dyn1/{band}/gain` | `,f` | 0 … 40 dB · step 0.5 |
| iPad | `/{family}/{n}/Dynamics/comp_auto-gain_{dyn}` | `,f` 32-bit float | 0. ~ +40. dB |
| iPad · low / single | `/{family}/{n}/Dynamics/comp_gain` | `,f` | same as above |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Band 1 uses comp_gain. Other bands use comp_auto-gain_N. Low/single has no suffix. Mid uses 3 and high uses 2.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low / single | `/channel/2/dyn1/0/gain` | `/Input_Channels/2/Dynamics/comp_gain` |
| Mid | `/channel/2/dyn1/1/gain` | `/Input_Channels/2/Dynamics/comp_auto-gain_3` |
| High | `/channel/2/dyn1/2/gain` | `/Input_Channels/2/Dynamics/comp_auto-gain_2` |

## Worked messages

Input 2 · low or single band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn1/0/gain  ,
RX  /channel/2/dyn1/0/gain  ,f  3.0

Set example
TX  /channel/2/dyn1/0/gain  ,f  3.0
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/comp_gain/?  ,
RX  /Input_Channels/2/Dynamics/comp_gain  ,f  3.0

Set example
TX  /Input_Channels/2/Dynamics/comp_gain  ,f  3.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn1Gain` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn1-listen"></a>

# Dyn 1 Listen

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L37) · [Pad](../sources/hijack/src/model/parameter.rs#L380) · [Companion](../sources/repo/src/constants.js#L698) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn1-listen/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Monitor an individual band. Even the low band uses a numbered listen suffix. Check the monitor path before engaging.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn1/{band}/listen` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/dyn1/{band}/listen` | `,T / ,F` | bool |
| iPad | `/{family}/{n}/Dynamics/comp_listen_{dyn}` | `,f` 32-bit float | 0 / 1 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** All bands use a suffix, including _1.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low / single | `/channel/2/dyn1/0/listen` | `/Input_Channels/2/Dynamics/comp_listen_1` |
| Mid | `/channel/2/dyn1/1/listen` | `/Input_Channels/2/Dynamics/comp_listen_3` |
| High | `/channel/2/dyn1/2/listen` | `/Input_Channels/2/Dynamics/comp_listen_2` |

## Worked messages

Input 2 · low or single band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn1/0/listen  ,
RX  /channel/2/dyn1/0/listen  ,T
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/comp_listen_1/?  ,
RX  /Input_Channels/2/Dynamics/comp_listen_1  ,f  1.0
```

GP uses a type-only true or false tag here. Pad writes use floats 1.0 and 0.0. Companion can also use integer or text booleans.

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn1Listen` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn1-crossover-high"></a>

# Dyn 1 HP crossover

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L35) · [Pad](../sources/hijack/src/model/parameter.rs#L384) · [Companion](../sources/repo/src/constants.js#L607) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn1-crossover-high/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Inspect the high-pass crossover frequency in Hz. HiJack emits the fixed suffix _1. Confirm the active multiband mode.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn1/crossover_high` | `,f` 32-bit float | 20 ~ 20000 Hz |
| GP · Companion | `/channel/{channel}/dyn1/crossover_high` | `,f` | 20 … 20000 Hz · step 1 |
| iPad | `/{family}/{n}/Dynamics/comp_HP_crossover_1` | `,f` 32-bit float | 20 ~ 20000 Hz |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn1/crossover_high  ,
RX  /channel/2/dyn1/crossover_high  ,f  3000.0

Set example
TX  /channel/2/dyn1/crossover_high  ,f  3000.0
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/comp_HP_crossover_1/?  ,
RX  /Input_Channels/2/Dynamics/comp_HP_crossover_1  ,f  3000.0

Set example
TX  /Input_Channels/2/Dynamics/comp_HP_crossover_1  ,f  3000.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn1CrossoverHigh` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn1-crossover-low"></a>

# Dyn 1 LP crossover

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L36) · [Pad](../sources/hijack/src/model/parameter.rs#L385) · [Companion](../sources/repo/src/constants.js#L594) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn1-crossover-low/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Inspect the low-pass crossover frequency in Hz. Keep the fixed _1 suffix for HiJack queries.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/dyn1/crossover_low` | `,f` 32-bit float | 20 ~ 20000 Hz |
| GP · Companion | `/channel/{channel}/dyn1/crossover_low` | `,f` | 20 … 20000 Hz · step 1 |
| iPad | `/{family}/{n}/Dynamics/comp_LP_crossover_1` | `,f` 32-bit float | 20 ~ 20000 Hz |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/dyn1/crossover_low  ,
RX  /channel/2/dyn1/crossover_low  ,f  200.0

Set example
TX  /channel/2/dyn1/crossover_low  ,f  200.0
```


### iPad

```text
TX  /Input_Channels/2/Dynamics/comp_LP_crossover_1/?  ,
RX  /Input_Channels/2/Dynamics/comp_LP_crossover_1  ,f  200.0

Set example
TX  /Input_Channels/2/Dynamics/comp_LP_crossover_1  ,f  200.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn1CrossoverLow` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-dyn1-multiband-deesser"></a>

# Dyn 1 multiband / de-esser

[Pad](../sources/hijack/src/model/parameter.rs#L338) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/dyn1-multiband-deesser/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Choose between the processor variants exposed on Pad. Preserve the spelling desser in the address. The meaning of each code needs confirmation.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/Dynamics/comp-multiband-desser` | `,i` 32-bit integer | 0 / 1 |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/Dynamics/comp-multiband-desser/?  ,
RX  /Input_Channels/2/Dynamics/comp-multiband-desser  ,i  1

Set example
TX  /Input_Channels/2/Dynamics/comp-multiband-desser  ,i  1
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `Dyn1MultibandDeesser` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).
