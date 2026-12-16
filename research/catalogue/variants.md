# Trace and diagram variants

These observations do not form another phase of the direct handshake. Retain the original spelling when logging. The diagram-only entries have no matching encoder. Never send them to discover what they do.

TX means client to desk. RX means desk to client. Each block uses decoded notation. The comma alone means an empty OSC argument list.

<a id="message-32"></a>

## TX `/Snapshots/Surface_Snapshot/?`

**Arguments** · none. Captured app only. Omitted from direct handshake.

Recorded at [transcript line 9](../../maps/S21-trace.csv).

```text
/Snapshots/Surface_Snapshot/?  ,
```

<a id="message-33"></a>

## RX `/Snapshots/Surface_Snapshot`

**Arguments** · 0 observed. Not decoded by the snapshot handler.

Recorded at [transcript line 13](../../maps/S21-trace.csv). The text preserves values without OSC tags.

```text
/Snapshots/Surface_Snapshot 0
```

<a id="message-34"></a>

## RX `/Input_Channels/{n}/Channel_Input/main/alt_in`

**Arguments** · 0 observed. Captured spelling differs from parser and query.

<a id="message-35"></a>

## TX `/Input_Channels/5/Cgs_level/?`

**Arguments** · none. Single case variant in transcript. Prefer CGs_level.

Recorded at [transcript line 442](../../maps/S21-trace.csv).

```text
/Input_Channels/5/Cgs_level/?  ,
```

<a id="message-36"></a>

## TX? `/Input_Channels/{n}/EQ/flatten`

**Arguments** · unknown. Diagram only. No encoder or confirmation. Do not assume a query is safe.

<a id="message-37"></a>

## TX? `/Group_Outputs/{n}/Group_Send/{group}/group`

**Arguments** · unknown. Diagram only. No matching S21_HiJack parameter.


## Related material

[Feedback state](https://qubered.github.io/digico-s-osc/docs/feedback/) · [Meter analysis](https://qubered.github.io/digico-s-osc/docs/meters/) · [Source checks](https://qubered.github.io/digico-s-osc/docs/testing/) · [Session CSV](../../maps/Session.csv)
