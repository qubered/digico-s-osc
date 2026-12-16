# Feedback and meter messages

The recorded iPad requests faders and visible strip state after startup. HiJack’s direct handshake stops at the clear. Use a separate consumer for high-rate meter frames.

TX means client to desk. RX means desk to client. Each block uses decoded notation. The comma alone means an empty OSC argument list.

<a id="message-28"></a>

## TX `/{family}/{n}/{suffix}/?`

**Arguments** · none. Generic Pad query. Captured app polls faders then visible strip controls. Direct handshake ends after clear.


```text
/Input_Channels/2/fader/?  ,
```

<a id="message-29"></a>

## RX `/{family}/{n}/{suffix}`

**Arguments** · first typed value. Same address without /?. Snapshot changes and runtime config are separate events.


```text
/Input_Channels/2/fader  ,f  -12.0
```

<a id="message-30"></a>

## TX `/Input_Channels/{n}/Channel_Input/post_meter`

**Arguments** · slot, 1. Capture only. Argument tags and second field meaning unknown. Not emitted by direct handshake.


```text
/Input_Channels/1/Channel_Input/post_meter  0 1
```

<a id="message-31"></a>

## RX `/Meters/values`

**Arguments** · repeated slot, raw value. May arrive before clear. Parser accepts numeric pairs. No proven calibration or slot lifetime.

Recorded at [transcript line 22](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Meters/values 0 127 1 127 2 127 3 127 4 127 5 127 6 127 7 127 8 127 9 127
```


## Related material

[Feedback state](https://qubered.github.io/digico-s-osc/docs/feedback/) · [Meter analysis](https://qubered.github.io/digico-s-osc/docs/meters/) · [Source checks](https://qubered.github.io/digico-s-osc/docs/testing/) · [Session CSV](../../maps/Session.csv)
