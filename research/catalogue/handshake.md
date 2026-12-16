# Connection handshake

Bind the receive socket first. Send the nine configuration queries in table order, then collect replies for five seconds. Ask for layout banks and allow another five seconds for banks and late configuration. Finish with a best-effort meter clear. HiJack chooses those waits. A timeout alone does not prove connectivity.

TX means client to desk. RX means desk to client. Each block uses decoded notation. The comma alone means an empty OSC argument list.

## Connection order

```text
/Snapshots/Current_Snapshot/?  ,
/Console/Name/?  ,
/Console/Session/Filename/?  ,
/Console/Channels/?  ,
/Console/Input_Channels/modes/?  ,
/Console/Aux_Outputs/modes/?  ,
/Console/Aux_Outputs/types/?  ,
/Console/Group_Outputs/modes/?  ,
/Console/Multis/?  ,
[collect configuration for 5 seconds]
/Layout/Layout/Banks/?  ,
[collect banks for 5 seconds]
/Meters/clear  ,
```

The captured app also repeats some requests and asks for [Surface Snapshot](https://qubered.github.io/digico-s-osc/docs/session/variants/). A layout record starts with side, bank, label and two unknown fields. Decode a zero as an empty strip and a family plus number as an occupied strip. Some families such as Solo_Outputs are ignored by the model.

<a id="message-0"></a>

## TX `/Snapshots/Current_Snapshot/?`

**Arguments** · none. Request 1 of 9, back-to-back

Recorded at [transcript line 1](../../maps/S21-trace.csv).

```text
/Snapshots/Current_Snapshot/?  ,
```

<a id="message-1"></a>

## TX `/Console/Name/?`

**Arguments** · none. Request 2 of 9, back-to-back

Recorded at [transcript line 2](../../maps/S21-trace.csv).

```text
/Console/Name/?  ,
```

<a id="message-2"></a>

## TX `/Console/Session/Filename/?`

**Arguments** · none. Request 3 of 9, back-to-back

Recorded at [transcript line 8](../../maps/S21-trace.csv).

```text
/Console/Session/Filename/?  ,
```

<a id="message-3"></a>

## TX `/Console/Channels/?`

**Arguments** · none. Request 4 of 9, back-to-back

Recorded at [transcript line 10](../../maps/S21-trace.csv).

```text
/Console/Channels/?  ,
```

<a id="message-4"></a>

## TX `/Console/Input_Channels/modes/?`

**Arguments** · none. Request 5 of 9, back-to-back

Recorded at [transcript line 16](../../maps/S21-trace.csv).

```text
/Console/Input_Channels/modes/?  ,
```

<a id="message-5"></a>

## TX `/Console/Aux_Outputs/modes/?`

**Arguments** · none. Request 6 of 9, back-to-back

Recorded at [transcript line 11](../../maps/S21-trace.csv).

```text
/Console/Aux_Outputs/modes/?  ,
```

<a id="message-6"></a>

## TX `/Console/Aux_Outputs/types/?`

**Arguments** · none. Request 7 of 9, back-to-back

Recorded at [transcript line 15](../../maps/S21-trace.csv).

```text
/Console/Aux_Outputs/types/?  ,
```

<a id="message-7"></a>

## TX `/Console/Group_Outputs/modes/?`

**Arguments** · none. Request 8 of 9, back-to-back

Recorded at [transcript line 18](../../maps/S21-trace.csv).

```text
/Console/Group_Outputs/modes/?  ,
```

<a id="message-8"></a>

## TX `/Console/Multis/?`

**Arguments** · none. Request 9 of 9, back-to-back

Recorded at [transcript line 19](../../maps/S21-trace.csv).

```text
/Console/Multis/?  ,
```

<a id="message-9"></a>

## RX `/Snapshots/Current_Snapshot`

**Arguments** · integer index. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 4](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Snapshots/Current_Snapshot 0
```

<a id="message-10"></a>

## RX `/Console/Name`

**Arguments** · string, model and serial split at first space. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 5](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Name S21 [serial omitted]
```

<a id="message-11"></a>

## RX `/Console/Session/Filename`

**Arguments** · optional string. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 24](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Session/Filename
```

<a id="message-12"></a>

## RX `/Console/Multis`

**Arguments** · integer. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 33](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Multis 0
```

<a id="message-13"></a>

## RX `/Console/Aux_Outputs/types`

**Arguments** · per slot, 1 aux or 0 group. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 32](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Aux_Outputs/types 1 1 1 1 1 1 1 1 0 0 0 0 0 0 0 0 0
```

<a id="message-14"></a>

## RX `/Console/Input_Channels/modes`

**Arguments** · per slot, 1 mono or 2 stereo. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 30](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Input_Channels/modes 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1
```

<a id="message-15"></a>

## RX `/Console/Aux_Outputs/modes`

**Arguments** · per slot, 1 mono or 2 stereo. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 31](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Aux_Outputs/modes 1 1 1 1 2 2 2 2 1 1 1 1 2 2 2 2 2
```

<a id="message-16"></a>

## RX `/Console/Group_Outputs/modes`

**Arguments** · per slot, 1 mono or 2 stereo. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 28](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Group_Outputs/modes 1 1 1 1 2 2 2 2 1 1 1 1 2 2 2 2 2
```

<a id="message-17"></a>

## RX `/Console/Input_Channels`

**Arguments** · count. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 23](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Input_Channels 48
```

<a id="message-18"></a>

## RX `/Console/Aux_Outputs`

**Arguments** · count. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 35](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Aux_Outputs 17
```

<a id="message-19"></a>

## RX `/Console/Group_Outputs`

**Arguments** · count. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 27](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Group_Outputs 17
```

<a id="message-20"></a>

## RX `/Console/Matrix_Outputs`

**Arguments** · count. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 26](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Matrix_Outputs 8
```

<a id="message-21"></a>

## RX `/Console/Control_Groups`

**Arguments** · count. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 21](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Control_Groups 10
```

<a id="message-22"></a>

## RX `/Console/Graphic_EQ`

**Arguments** · count. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 25](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Graphic_EQ 16
```

<a id="message-23"></a>

## RX `/Console/Matrix_Inputs`

**Arguments** · count. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 29](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Matrix_Inputs 10
```

<a id="message-24"></a>

## RX `/Console/Talkback_Outputs`

**Arguments** · count. Collect for 5 s. Counts may arrive together after /Console/Channels/?.

Recorded at [transcript line 34](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Console/Talkback_Outputs 0
```

<a id="message-25"></a>

## TX `/Layout/Layout/Banks/?`

**Arguments** · none. After configuration window

Recorded at [transcript line 38](../../maps/S21-trace.csv).

```text
/Layout/Layout/Banks/?  ,
```

<a id="message-26"></a>

## RX `/Layout/Layout/Banks`

**Arguments** · side, bank number, label, two unknown fields, repeated family and index or 0 for empty. Collect for another 5 s. Accept late config. Ten bank records. Preserve variable-length tails. Right bank 5 has nine trailing zeros in the transcript.

Recorded at [transcript line 40](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Layout/Layout/Banks Left 1 L 0 0 Input_Channels 1 Input_Channels 2 Input_Channels 3 Input_Channels 4 Input_Channels 5 Input_Channels 6 Input_Channels 7 Input_Channels 8 Input_Channels 9 Input_Channels 10
```

<a id="message-27"></a>

## TX `/Meters/clear`

**Arguments** · none. Best effort. A completed timer alone does not confirm connectivity.

Recorded at [transcript line 51](../../maps/S21-trace.csv).

```text
/Meters/clear  ,
```


## Related material

[Feedback state](https://qubered.github.io/digico-s-osc/docs/feedback/) · [Meter analysis](https://qubered.github.io/digico-s-osc/docs/meters/) · [Source checks](https://qubered.github.io/digico-s-osc/docs/testing/) · [Session CSV](../../maps/Session.csv)
