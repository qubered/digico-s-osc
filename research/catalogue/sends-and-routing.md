# Sends and routing

[All controls](README.md) · [Protocol notes](../../docs/protocol.md)

<a name="control-send-enabled"></a>

# Aux Send On / Group Assign

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L51) · [Pad](../sources/hijack/src/model/parameter.rs#L407) · [Companion](../sources/repo/src/constants.js#L888) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/send-enabled/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Enable an input send. An assignment can change a live mix immediately. Verify destination type and slot before enabling.

**Scope in the model** · `Input_Channels`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/send/{send}/enabled` | `,T` or `,F` | true/false  |
| GP · Companion | `/channel/{channel}/send/{send}/enabled` | `,T / ,F` | bool |
| iPad | `/{family}/{n}/Aux_Send/{send}/send_on` | `,f` 32-bit float | 0 / 1 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** HiJack uses a bus slot. Companion uses a destination OSC number. Verify before writing. Send on/off or group assignment, depending on destination.

**Address difference.** The Companion example is `/channel/2/send/72/enabled`. This assumes slot 3 corresponds to GP strip 72. Confirm with a manual send movement.

## Worked messages

Input 2 · destination slot 3. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/send/3/enabled  ,
RX  /channel/2/send/3/enabled  ,T

Set example
TX  /channel/2/send/3/enabled  ,T
```


### iPad

```text
TX  /Input_Channels/2/Aux_Send/3/send_on/?  ,
RX  /Input_Channels/2/Aux_Send/3/send_on  ,f  1.0

Set example
TX  /Input_Channels/2/Aux_Send/3/send_on  ,f  1.0
```

GP uses a type-only true or false tag here. Pad writes use floats 1.0 and 0.0. Companion can also use integer or text booleans.

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `SendEnabled` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-send-level"></a>

# Aux Send Level

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L52) · [Pad](../sources/hijack/src/model/parameter.rs#L405) · [Companion](../sources/repo/src/constants.js#L872) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/send-level/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set one input’s contribution to a bus in dB. The input fader and the destination output fader are separate controls.

**Scope in the model** · `Input_Channels`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/send/{send}/level` | `,f` 32-bit float | -150. ~ +10. dB |
| GP · Companion | `/channel/{channel}/send/{send}/level` | `,f` | -90 … 10 dB · step 0.5 |
| iPad | `/{family}/{n}/Aux_Send/{send}/send_level` | `,f` 32-bit float | dB |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** HiJack uses a bus slot. Companion uses a destination OSC number. Verify before writing. Code allows +10 dB. HELP and the reported export stop at 0 dB. Module displays −90 as −inf.

**Address difference.** The Companion example is `/channel/2/send/72/level`. This assumes slot 3 corresponds to GP strip 72. Confirm with a manual send movement.

## Worked messages

Input 2 · destination slot 3. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/send/3/level  ,
RX  /channel/2/send/3/level  ,f  -18.0

Set example
TX  /channel/2/send/3/level  ,f  -18.0
```


### iPad

```text
TX  /Input_Channels/2/Aux_Send/3/send_level/?  ,
RX  /Input_Channels/2/Aux_Send/3/send_level  ,f  -18.0

Set example
TX  /Input_Channels/2/Aux_Send/3/send_level  ,f  -18.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `SendLevel` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-send-pan"></a>

# Aux Send Pan / Balance

[GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L53) · [Pad](../sources/hijack/src/model/parameter.rs#L406) · [Companion](../sources/repo/src/constants.js#L897) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/send-pan/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Position a send in a stereo destination. Convert the signed pan to Pad’s unit interval. Check for a pan link to the main mix.

**Scope in the model** · `Input_Channels`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| GP · HiJack | `/channel/{channel}/send/{send}/pan` | `,f` 32-bit float | -1. ~ +1.  |
| GP · Companion | `/channel/{channel}/send/{send}/pan` | `,f` | -1 … 1  · step 0.01 |
| iPad | `/{family}/{n}/Aux_Send/{send}/send_pan` | `,f` 32-bit float | 0 … 1, centre 0.5 |

Both codecs expose this control. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** HiJack uses a bus slot. Companion uses a destination OSC number. Verify before writing.

**Address difference.** The Companion example is `/channel/2/send/72/pan`. This assumes slot 3 corresponds to GP strip 72. Confirm with a manual send movement.

## Worked messages

Input 2 · destination slot 3. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### General OSC

```text
TX  /channel/2/send/3/pan  ,
RX  /channel/2/send/3/pan  ,f  0.0

Set example
TX  /channel/2/send/3/pan  ,f  0.0
```


### iPad

```text
TX  /Input_Channels/2/Aux_Send/3/send_pan/?  ,
RX  /Input_Channels/2/Aux_Send/3/send_pan  ,f  0.5

Set example
TX  /Input_Channels/2/Aux_Send/3/send_pan  ,f  0.5
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `SendPan` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-group-send-on"></a>

# Group assignment

[Pad](../sources/hijack/src/model/parameter.rs#L410) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/group-send-on/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Assign an input to a group. The group destination is a routing switch rather than a continuously variable send.

**Scope in the model** · `Input_Channels`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/Group_Send/{group}/send_on` | `,f` 32-bit float | 0 / 1 |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** 17 is reserved by the parser. Check session numbering.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/Group_Send/4/send_on/?  ,
RX  /Input_Channels/2/Group_Send/4/send_on  ,f  1.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `GroupSendOn` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-master-bus-on"></a>

# Master assignment

[Pad](../sources/hijack/src/model/parameter.rs#L411) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/master-bus-on/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Inspect the input-to-master assignment. The reserved group slot is specific to the implementation. This does not control master volume.

**Scope in the model** · `Input_Channels`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/Group_Send/17/send_on` | `,f` 32-bit float | 0 / 1 |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Group_Send/17 is master assignment in code. Master strip 120 has no Pad mapping. Verify on expanded desks.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/Group_Send/17/send_on/?  ,
RX  /Input_Channels/2/Group_Send/17/send_on  ,f  1.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `MasterBusOn` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-cg-level"></a>

# CG level membership

[Pad](../sources/hijack/src/model/parameter.rs#L418) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/cg-level/)

Exact trace matches for this family of paths: 19 queries and 20 reports. First matching lines: [261](../sources/hijack/Documentation/iPad_handshake.txt#L261) / [343](../sources/hijack/Documentation/iPad_handshake.txt#L343).

Inspect level membership as an integer mask. Preserve the complete mask. Do not overwrite unrelated memberships when bit assignments are unknown.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/CGs_level` | `,i` 32-bit integer | membership mask |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Bit positions are not established here.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/CGs_level/?  ,
RX  /Input_Channels/2/CGs_level  ,i  0
```

## Evidence

The transcript includes this suffix for `Input_Channels`. Look up `CgLevel` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-cg-mute"></a>

# CG mute membership

[Pad](../sources/hijack/src/model/parameter.rs#L419) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/cg-mute/)

Exact trace matches for this family of paths: 10 queries and 10 reports. First matching lines: [263](../sources/hijack/Documentation/iPad_handshake.txt#L263) / [362](../sources/hijack/Documentation/iPad_handshake.txt#L362).

Inspect mute membership as an integer mask. Keep it distinct from level membership and the strip mute switch.

**Scope in the model** · `Input_Channels`, `Aux_Outputs`, `Group_Outputs`, `Matrix_Outputs`.

> [!CAUTION]
> Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/CGs_mute` | `,i` 32-bit integer | membership mask |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

**Source notes.** Bit positions are not established here.

## Worked messages

Input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Input_Channels/2/CGs_mute/?  ,
RX  /Input_Channels/2/CGs_mute  ,i  0
```

## Evidence

The transcript includes this suffix for `Input_Channels`. Look up `CgMute` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-matrix-send-level"></a>

# Matrix Send Level

[Pad](../sources/hijack/src/model/parameter.rs#L422) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/matrix-send-level/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Set one matrix input’s contribution to a matrix output in dB. The first index selects the source and the second selects the destination.

**Scope in the model** · `Matrix_Inputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/Matrix_Send/{matrix}/send_level` | `,f` 32-bit float | dB |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Matrix input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Matrix_Inputs/2/Matrix_Send/5/send_level/?  ,
RX  /Matrix_Inputs/2/Matrix_Send/5/send_level  ,f  -12.0

Set example
TX  /Matrix_Inputs/2/Matrix_Send/5/send_level  ,f  -12.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `MatrixSendLevel` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).

<a name="control-matrix-send-on"></a>

# Matrix Send On

[Pad](../sources/hijack/src/model/parameter.rs#L423) · [Live page](https://qubered.github.io/digico-s-osc/docs/routes/matrix-send-on/)

Exact trace matches for this family of paths: 0 queries and 0 reports. First matching lines: — / —.

Enable a crosspoint between a matrix input and a matrix output. Check both channel labels before applying a route.

**Scope in the model** · `Matrix_Inputs`.

## Address and payload

| Interface | Template | Type | Range or encoding |
|---|---|---|---|
| iPad | `/{family}/{n}/Matrix_Send/{matrix}/send_on` | `,f` 32-bit float | 0 / 1 |

The pinned GP encoder has no corresponding path. Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](https://qubered.github.io/digico-s-osc/docs/addressing/).

## Worked messages

Matrix input 2. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](https://qubered.github.io/digico-s-osc/docs/wire/).

### iPad

```text
TX  /Matrix_Inputs/2/Matrix_Send/5/send_on/?  ,
RX  /Matrix_Inputs/2/Matrix_Send/5/send_on  ,f  1.0

Set example
TX  /Matrix_Inputs/2/Matrix_Send/5/send_on  ,f  1.0
```

## Evidence

No exact report for this template was identified in the short transcript. Support here comes from the source mapping. Look up `MatrixSendOn` in the [crosswalk](../../maps/Crosswalk.csv) or inspect the [parameter model](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/model/parameter.rs) and [Pad decoder](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_parse.rs). [Verification limits](https://qubered.github.io/digico-s-osc/docs/testing/).
