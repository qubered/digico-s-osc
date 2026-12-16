# EQ and filters

[All controls](README.md) · [Protocol notes](../../docs/protocol.md)

<a name="control-eq-enabled"></a>

# EQ Enabled

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L18) · [Pad](../sources/hijack/src/model/parameter.rs#L286) · [Companion](../sources/repo/src/constants.js#L416) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/eq-enabled/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Bypass or enable the equaliser as a whole. Filter and dynamic-band switches have their own state.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/enabled` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/eq/enabled` | `,T / ,F` | bool |
| iPad | `/{family}/{n}/EQ/eq_in` | `,f` 32-bit float | 0 / 1 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/enabled  ,
RX  /channel/2/eq/enabled  ,T

Set example
TX  /channel/2/eq/enabled  ,T
```


### iPad

```text
TX  /Input_Channels/2/EQ/eq_in/?  ,
RX  /Input_Channels/2/EQ/eq_in  ,f  1.0

Set example
TX  /Input_Channels/2/EQ/eq_in  ,f  1.0
```

GP uses a type-only true or false tag here. Pad writes use floats 1.0 and 0.0. Companion can also use integer or text booleans.

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `EqEnabled` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-highpass-enabled"></a>

# EQ Highpass Enabled

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L14) · [Pad](../sources/hijack/src/model/parameter.rs#L287) · [Companion](../sources/repo/src/constants.js#L438) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/highpass-enabled/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Enable the low-cut filter. Pad calls this lo_filter because it removes low frequencies.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/highpass/enabled` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/eq/highpass/enabled` | `,T / ,F` | bool |
| iPad | `/{family}/{n}/Filters/lo_filter_in` | `,f` 32-bit float | 0 / 1 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/highpass/enabled  ,
RX  /channel/2/eq/highpass/enabled  ,T

Set example
TX  /channel/2/eq/highpass/enabled  ,T
```


### iPad

```text
TX  /Input_Channels/2/Filters/lo_filter_in/?  ,
RX  /Input_Channels/2/Filters/lo_filter_in  ,f  1.0

Set example
TX  /Input_Channels/2/Filters/lo_filter_in  ,f  1.0
```

GP uses a type-only true or false tag here. Pad writes use floats 1.0 and 0.0. Companion can also use integer or text booleans.

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `HighpassEnabled` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-highpass-frequency"></a>

# EQ Highpass Frequency

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L15) · [Pad](../sources/hijack/src/model/parameter.rs#L288) · [Companion](../sources/repo/src/constants.js#L425) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/highpass-frequency/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set the low-cut corner in Hz. A 100 Hz setting is sent as 100, independent of the enable switch.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/highpass/frequency` | `,f` 32-bit float | 20 ~ 20000 Hz |
| GP · Companion | `/channel/{channel}/eq/highpass/frequency` | `,f` | 20 … 20000 Hz · step 1 |
| iPad | `/{family}/{n}/Filters/lo_filter_freq` | `,f` 32-bit float | 20 ~ 20000 Hz |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/highpass/frequency  ,
RX  /channel/2/eq/highpass/frequency  ,f  100.0

Set example
TX  /channel/2/eq/highpass/frequency  ,f  100.0
```


### iPad

```text
TX  /Input_Channels/2/Filters/lo_filter_freq/?  ,
RX  /Input_Channels/2/Filters/lo_filter_freq  ,f  100.0

Set example
TX  /Input_Channels/2/Filters/lo_filter_freq  ,f  100.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `HighpassFrequency` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-lowpass-enabled"></a>

# EQ Lowpass Enabled

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L16) · [Pad](../sources/hijack/src/model/parameter.rs#L289) · [Companion](../sources/repo/src/constants.js#L460) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/lowpass-enabled/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Enable the high-cut filter. Pad calls it hi_filter. Do not exchange it with the low-cut filter.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/lowpass/enabled` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/eq/lowpass/enabled` | `,T / ,F` | bool |
| iPad | `/{family}/{n}/Filters/hi_filter_in` | `,f` 32-bit float | 0 / 1 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/lowpass/enabled  ,
RX  /channel/2/eq/lowpass/enabled  ,T

Set example
TX  /channel/2/eq/lowpass/enabled  ,T
```


### iPad

```text
TX  /Input_Channels/2/Filters/hi_filter_in/?  ,
RX  /Input_Channels/2/Filters/hi_filter_in  ,f  1.0

Set example
TX  /Input_Channels/2/Filters/hi_filter_in  ,f  1.0
```

GP uses a type-only true or false tag here. Pad writes use floats 1.0 and 0.0. Companion can also use integer or text booleans.

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `LowpassEnabled` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-lowpass-frequency"></a>

# EQ Lowpass Frequency

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L17) · [Pad](../sources/hijack/src/model/parameter.rs#L290) · [Companion](../sources/repo/src/constants.js#L447) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/lowpass-frequency/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set the high-cut corner in Hz. A display value of 12 kHz requires 12000 Hz on the wire.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/lowpass/frequency` | `,f` 32-bit float | 20 ~ 20000 Hz |
| GP · Companion | `/channel/{channel}/eq/lowpass/frequency` | `,f` | 20 … 20000 Hz · step 1 |
| iPad | `/{family}/{n}/Filters/hi_filter_freq` | `,f` 32-bit float | 20 ~ 20000 Hz |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/lowpass/frequency  ,
RX  /channel/2/eq/lowpass/frequency  ,f  12000.0

Set example
TX  /channel/2/eq/lowpass/frequency  ,f  12000.0
```


### iPad

```text
TX  /Input_Channels/2/Filters/hi_filter_freq/?  ,
RX  /Input_Channels/2/Filters/hi_filter_freq  ,f  12000.0

Set example
TX  /Input_Channels/2/Filters/hi_filter_freq  ,f  12000.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `LowpassFrequency` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-eq-band-frequency"></a>

# EQ Band Frequency

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L19) · [Pad](../sources/hijack/src/model/parameter.rs#L294) · [Companion](../sources/repo/src/constants.js#L469) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/eq-band-frequency/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Move the selected band’s centre or corner frequency. The selected curve determines how the frequency affects the response.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/{band}/frequency` | `,f` 32-bit float | 20 ~ 20000 Hz |
| GP · Companion | `/channel/{channel}/eq/{band}/frequency` | `,f` | 20 … 20000 Hz · step 1 |
| iPad | `/{family}/{n}/EQ/eq_freq_{eq}` | `,f` 32-bit float | 20 ~ 20000 Hz |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** EQ low → high uses 4, 3, 2, 1.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low | `/channel/2/eq/0/frequency` | `/Input_Channels/2/EQ/eq_freq_4` |
| Low mid | `/channel/2/eq/1/frequency` | `/Input_Channels/2/EQ/eq_freq_3` |
| High mid | `/channel/2/eq/2/frequency` | `/Input_Channels/2/EQ/eq_freq_2` |
| High | `/channel/2/eq/3/frequency` | `/Input_Channels/2/EQ/eq_freq_1` |

## Worked messages

Input 2 · low EQ band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/0/frequency  ,
RX  /channel/2/eq/0/frequency  ,f  1000.0

Set example
TX  /channel/2/eq/0/frequency  ,f  1000.0
```


### iPad

```text
TX  /Input_Channels/2/EQ/eq_freq_4/?  ,
RX  /Input_Channels/2/EQ/eq_freq_4  ,f  1000.0

Set example
TX  /Input_Channels/2/EQ/eq_freq_4  ,f  1000.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `EqBandFrequency` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-eq-band-gain"></a>

# EQ Band Gain

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L20) · [Pad](../sources/hijack/src/model/parameter.rs#L298) · [Companion](../sources/repo/src/constants.js#L482) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/eq-band-gain/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Apply boost or cut in dB to one band. The source table supports ±18 dB. Check band numbering with a small cut on an isolated channel.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/{band}/gain` | `,f` 32-bit float | -18. ~ +18. dB |
| GP · Companion | `/channel/{channel}/eq/{band}/gain` | `,f` | -18 … 18 dB · step 0.5 |
| iPad | `/{family}/{n}/EQ/eq_gain_{eq}` | `,f` 32-bit float | -18. ~ +18. dB |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** EQ low → high uses 4, 3, 2, 1. ±18 dB is a correction of the reported 18…18 export.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low | `/channel/2/eq/0/gain` | `/Input_Channels/2/EQ/eq_gain_4` |
| Low mid | `/channel/2/eq/1/gain` | `/Input_Channels/2/EQ/eq_gain_3` |
| High mid | `/channel/2/eq/2/gain` | `/Input_Channels/2/EQ/eq_gain_2` |
| High | `/channel/2/eq/3/gain` | `/Input_Channels/2/EQ/eq_gain_1` |

## Worked messages

Input 2 · low EQ band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/0/gain  ,
RX  /channel/2/eq/0/gain  ,f  -3.0

Set example
TX  /channel/2/eq/0/gain  ,f  -3.0
```


### iPad

```text
TX  /Input_Channels/2/EQ/eq_gain_4/?  ,
RX  /Input_Channels/2/EQ/eq_gain_4  ,f  -3.0

Set example
TX  /Input_Channels/2/EQ/eq_gain_4  ,f  -3.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `EqBandGain` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-eq-band-q"></a>

# EQ Band Q

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L21) · [Pad](../sources/hijack/src/model/parameter.rs#L302) · [Companion](../sources/repo/src/constants.js#L497) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/eq-band-q/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set the band’s Q. Higher Q gives a narrower bell. Preserve the capital Q in the Pad address.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/{band}/q` | `,f` 32-bit float | 0.1 ~ 20.  |
| GP · Companion | `/channel/{channel}/eq/{band}/q` | `,f` | 0.1 … 20  · step 0.1 |
| iPad | `/{family}/{n}/EQ/eq_Q_{eq}` | `,f` 32-bit float | 0.1 ~ 20. |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** EQ low → high uses 4, 3, 2, 1.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low | `/channel/2/eq/0/q` | `/Input_Channels/2/EQ/eq_Q_4` |
| Low mid | `/channel/2/eq/1/q` | `/Input_Channels/2/EQ/eq_Q_3` |
| High mid | `/channel/2/eq/2/q` | `/Input_Channels/2/EQ/eq_Q_2` |
| High | `/channel/2/eq/3/q` | `/Input_Channels/2/EQ/eq_Q_1` |

## Worked messages

Input 2 · low EQ band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/0/q  ,
RX  /channel/2/eq/0/q  ,f  1.0

Set example
TX  /channel/2/eq/0/q  ,f  1.0
```


### iPad

```text
TX  /Input_Channels/2/EQ/eq_Q_4/?  ,
RX  /Input_Channels/2/EQ/eq_Q_4  ,f  1.0

Set example
TX  /Input_Channels/2/EQ/eq_Q_4  ,f  1.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `EqBandQ` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-eq-band-dyn-enabled"></a>

# EQ Band Dynamic Enabled

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L22) · [Pad](../sources/hijack/src/model/parameter.rs#L310) · [Companion](../sources/repo/src/constants.js#L562) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/eq-band-dyn-enabled/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Enable dynamic processing for one EQ band. The parent EQ and the per-band switch are independent state fields.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/{band}/dyn/enabled` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/eq/{band}/dyn/enabled` | `,T / ,F` | bool |
| iPad | `/{family}/{n}/EQ/dynamic_eq_on_{eq}` | `,f` 32-bit float | 0 / 1 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** EQ low → high uses 4, 3, 2, 1.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low | `/channel/2/eq/0/dyn/enabled` | `/Input_Channels/2/EQ/dynamic_eq_on_4` |
| Low mid | `/channel/2/eq/1/dyn/enabled` | `/Input_Channels/2/EQ/dynamic_eq_on_3` |
| High mid | `/channel/2/eq/2/dyn/enabled` | `/Input_Channels/2/EQ/dynamic_eq_on_2` |
| High | `/channel/2/eq/3/dyn/enabled` | `/Input_Channels/2/EQ/dynamic_eq_on_1` |

## Worked messages

Input 2 · low EQ band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/0/dyn/enabled  ,
RX  /channel/2/eq/0/dyn/enabled  ,T

Set example
TX  /channel/2/eq/0/dyn/enabled  ,T
```


### iPad

```text
TX  /Input_Channels/2/EQ/dynamic_eq_on_4/?  ,
RX  /Input_Channels/2/EQ/dynamic_eq_on_4  ,f  1.0

Set example
TX  /Input_Channels/2/EQ/dynamic_eq_on_4  ,f  1.0
```

GP uses a type-only true or false tag here. Pad writes use floats 1.0 and 0.0. Companion can also use integer or text booleans.

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `EqBandDynEnabled` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-eq-band-dyn-threshold"></a>

# EQ Band Dynamic Threshold

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L23) · [Pad](../sources/hijack/src/model/parameter.rs#L314) · [Companion](../sources/repo/src/constants.js#L509) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/eq-band-dyn-threshold/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set the level at which the dynamic EQ responds. Interpret it together with the over/under setting.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/{band}/dyn/threshold` | `,f` 32-bit float | -60. ~ 0. dB |
| GP · Companion | `/channel/{channel}/eq/{band}/dyn/threshold` | `,f` | -60 … 0 dB · step 0.5 |
| iPad | `/{family}/{n}/EQ/eq_thresh_{eq}` | `,f` 32-bit float | -60. ~ 0. dB |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** EQ low → high uses 4, 3, 2, 1.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low | `/channel/2/eq/0/dyn/threshold` | `/Input_Channels/2/EQ/eq_thresh_4` |
| Low mid | `/channel/2/eq/1/dyn/threshold` | `/Input_Channels/2/EQ/eq_thresh_3` |
| High mid | `/channel/2/eq/2/dyn/threshold` | `/Input_Channels/2/EQ/eq_thresh_2` |
| High | `/channel/2/eq/3/dyn/threshold` | `/Input_Channels/2/EQ/eq_thresh_1` |

## Worked messages

Input 2 · low EQ band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/0/dyn/threshold  ,
RX  /channel/2/eq/0/dyn/threshold  ,f  -24.0

Set example
TX  /channel/2/eq/0/dyn/threshold  ,f  -24.0
```


### iPad

```text
TX  /Input_Channels/2/EQ/eq_thresh_4/?  ,
RX  /Input_Channels/2/EQ/eq_thresh_4  ,f  -24.0

Set example
TX  /Input_Channels/2/EQ/eq_thresh_4  ,f  -24.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `EqBandDynThreshold` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-eq-band-dyn-ratio"></a>

# EQ Band Dynamic Ratio

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L24) · [Pad](../sources/hijack/src/model/parameter.rs#L318) · [Companion](../sources/repo/src/constants.js#L522) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/eq-band-dyn-ratio/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set the strength of dynamic gain change. Keep this ratio separate from the main compressor.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/{band}/dyn/ratio` | `,f` 32-bit float | 1. ~ 10.  |
| GP · Companion | `/channel/{channel}/eq/{band}/dyn/ratio` | `,f` | 1 … 10  · step 0.1 |
| iPad | `/{family}/{n}/EQ/eq_ratio_{eq}` | `,f` 32-bit float | 1. ~ 10. |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** EQ low → high uses 4, 3, 2, 1.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low | `/channel/2/eq/0/dyn/ratio` | `/Input_Channels/2/EQ/eq_ratio_4` |
| Low mid | `/channel/2/eq/1/dyn/ratio` | `/Input_Channels/2/EQ/eq_ratio_3` |
| High mid | `/channel/2/eq/2/dyn/ratio` | `/Input_Channels/2/EQ/eq_ratio_2` |
| High | `/channel/2/eq/3/dyn/ratio` | `/Input_Channels/2/EQ/eq_ratio_1` |

## Worked messages

Input 2 · low EQ band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/0/dyn/ratio  ,
RX  /channel/2/eq/0/dyn/ratio  ,f  4.0

Set example
TX  /channel/2/eq/0/dyn/ratio  ,f  4.0
```


### iPad

```text
TX  /Input_Channels/2/EQ/eq_ratio_4/?  ,
RX  /Input_Channels/2/EQ/eq_ratio_4  ,f  4.0

Set example
TX  /Input_Channels/2/EQ/eq_ratio_4  ,f  4.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `EqBandDynRatio` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-eq-band-dyn-attack"></a>

# EQ Band Dynamic Attack

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L25) · [Pad](../sources/hijack/src/model/parameter.rs#L322) · [Companion](../sources/repo/src/constants.js#L534) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/eq-band-dyn-attack/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set the time for the dynamic EQ to respond. A 5 ms attack is 0.005 seconds.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/{band}/dyn/attack` | `,f` 32-bit float | 0.0005 ~ 0.1 s |
| GP · Companion | `/channel/{channel}/eq/{band}/dyn/attack` | `,f` | 0.0005 … 0.1 s · step 0.0005 |
| iPad | `/{family}/{n}/EQ/eq_attack_{eq}` | `,f` 32-bit float | 0.0005 ~ 0.1 s |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** EQ low → high uses 4, 3, 2, 1.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low | `/channel/2/eq/0/dyn/attack` | `/Input_Channels/2/EQ/eq_attack_4` |
| Low mid | `/channel/2/eq/1/dyn/attack` | `/Input_Channels/2/EQ/eq_attack_3` |
| High mid | `/channel/2/eq/2/dyn/attack` | `/Input_Channels/2/EQ/eq_attack_2` |
| High | `/channel/2/eq/3/dyn/attack` | `/Input_Channels/2/EQ/eq_attack_1` |

## Worked messages

Input 2 · low EQ band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/0/dyn/attack  ,
RX  /channel/2/eq/0/dyn/attack  ,f  0.005

Set example
TX  /channel/2/eq/0/dyn/attack  ,f  0.005
```


### iPad

```text
TX  /Input_Channels/2/EQ/eq_attack_4/?  ,
RX  /Input_Channels/2/EQ/eq_attack_4  ,f  0.005

Set example
TX  /Input_Channels/2/EQ/eq_attack_4  ,f  0.005
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `EqBandDynAttack` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-eq-band-dyn-release"></a>

# EQ Band Dynamic Release

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L26) · [Pad](../sources/hijack/src/model/parameter.rs#L326) · [Companion](../sources/repo/src/constants.js#L548) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/eq-band-dyn-release/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set the recovery time after the dynamic EQ condition clears. A 250 ms release is 0.25 seconds.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/eq/{band}/dyn/release` | `,f` 32-bit float | 0.010 ~ 10. s |
| GP · Companion | `/channel/{channel}/eq/{band}/dyn/release` | `,f` | 0.01 … 10 s · step 0.01 |
| iPad | `/{family}/{n}/EQ/eq_release_{eq}` | `,f` 32-bit float | 0.010 ~ 10. s |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** EQ low → high uses 4, 3, 2, 1.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low | `/channel/2/eq/0/dyn/release` | `/Input_Channels/2/EQ/eq_release_4` |
| Low mid | `/channel/2/eq/1/dyn/release` | `/Input_Channels/2/EQ/eq_release_3` |
| High mid | `/channel/2/eq/2/dyn/release` | `/Input_Channels/2/EQ/eq_release_2` |
| High | `/channel/2/eq/3/dyn/release` | `/Input_Channels/2/EQ/eq_release_1` |

## Worked messages

Input 2 · low EQ band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/eq/0/dyn/release  ,
RX  /channel/2/eq/0/dyn/release  ,f  0.05

Set example
TX  /channel/2/eq/0/dyn/release  ,f  0.05
```


### iPad

```text
TX  /Input_Channels/2/EQ/eq_release_4/?  ,
RX  /Input_Channels/2/EQ/eq_release_4  ,f  0.05

Set example
TX  /Input_Channels/2/EQ/eq_release_4  ,f  0.05
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `EqBandDynRelease` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-eq-band-curve"></a>

# EQ band curve

[Pad](../sources/hijack/src/model/parameter.rs#L306) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/eq-band-curve/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Choose the curve of one EQ band. The diagram gives two numeric options. Confirm their meaning for each band and firmware.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/EQ/eq_curve_{eq}` | `,i` 32-bit integer | 0 / 1 |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** EQ low → high uses 4, 3, 2, 1.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low | — | `/Input_Channels/2/EQ/eq_curve_4` |
| Low mid | — | `/Input_Channels/2/EQ/eq_curve_3` |
| High mid | — | `/Input_Channels/2/EQ/eq_curve_2` |
| High | — | `/Input_Channels/2/EQ/eq_curve_1` |

## Worked messages

Input 2 · low EQ band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/EQ/eq_curve_4/?  ,
RX  /Input_Channels/2/EQ/eq_curve_4  ,i  0

Set example
TX  /Input_Channels/2/EQ/eq_curve_4  ,i  0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `EqBandCurve` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-eq-band-dyn-over-under"></a>

# Dynamic EQ over / under

[Pad](../sources/hijack/src/model/parameter.rs#L330) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/eq-band-dyn-over-under/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Select which side of the threshold activates the band. The bit-to-direction mapping needs a desk observation.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/EQ/eq_over-under_{eq}` | `,i` 32-bit integer | 0 / 1 |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** EQ low → high uses 4, 3, 2, 1.

## Band lookup for input 2

| Band | GP | iPad |
|---|---|---|
| Low | — | `/Input_Channels/2/EQ/eq_over-under_4` |
| Low mid | — | `/Input_Channels/2/EQ/eq_over-under_3` |
| High mid | — | `/Input_Channels/2/EQ/eq_over-under_2` |
| High | — | `/Input_Channels/2/EQ/eq_over-under_1` |

## Worked messages

Input 2 · low EQ band. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/EQ/eq_over-under_4/?  ,
RX  /Input_Channels/2/EQ/eq_over-under_4  ,i  1

Set example
TX  /Input_Channels/2/EQ/eq_over-under_4  ,i  1
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `EqBandDynOverUnder` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).
