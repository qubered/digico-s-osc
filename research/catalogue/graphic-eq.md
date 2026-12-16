# Graphic EQ

[All controls](README.md) · [Protocol notes](../../docs/protocol.md)

<a name="control-geq-band-gain"></a>

# Graphic EQ band gain

[Pad](../sources/hijack/src/model/parameter.rs#L426) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/geq-band-gain/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set gain in dB for one of 32 graphic EQ bands. The graphic unit number and band number are independent. No frequency table is assumed.

**Scope in the model** · `Graphic_EQ`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/geq_gain_{geq}` | `,f` 32-bit float | −12 … +12 dB |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Graphic EQ 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Graphic_EQ/2/geq_gain_12/?  ,
RX  /Graphic_EQ/2/geq_gain_12  ,f  -2.0

Set example
TX  /Graphic_EQ/2/geq_gain_12  ,f  -2.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `GeqBandGain` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-geq-enabled"></a>

# Graphic EQ enable

[Pad](../sources/hijack/src/model/parameter.rs#L427) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/geq-enabled/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Bypass or enable a graphic EQ unit. The individual gain settings should remain separate from the unit switch.

**Scope in the model** · `Graphic_EQ`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/geq_in` | `,f` 32-bit float | 0 / 1 |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Graphic EQ 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Graphic_EQ/2/geq_in/?  ,
RX  /Graphic_EQ/2/geq_in  ,f  1.0

Set example
TX  /Graphic_EQ/2/geq_in  ,f  1.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `GeqEnabled` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).
