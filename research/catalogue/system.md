# GP system and snapshots

Keep system traffic separate from parameter reads. Snapshot fire takes an integer and can change the entire mix. Next and previous execute without values. Do not issue them as connection probes.

TX means client to desk. RX means desk to client. Each block uses decoded notation. The comma alone means an empty OSC argument list.

## Snapshot precautions

The Companion UI accepts recall numbers 0–1000. That limit does not guarantee that a snapshot exists. Observe the current snapshot on Pad and confirm desk numbering first. The following example is descriptive only. Use a test session with outputs secured. No create, update or delete command is established here.

<a id="message-38"></a>

## TX/RX `/digico/snapshots/fire`

**Arguments** · integer. HiJack GP codec


```text
/digico/snapshots/fire  ,i  7
```

<a id="message-39"></a>

## TX `/digico/snapshots/fire/next`

**Arguments** · none. Companion /digico/snapshots/next


```text
/digico/snapshots/fire/next  ,
```

<a id="message-40"></a>

## TX `/digico/snapshots/fire/previous`

**Arguments** · none. Companion /digico/snapshots/previous


```text
/digico/snapshots/fire/previous  ,
```

<a id="message-41"></a>

## TX/RX `/console/ping`

**Arguments** · none. HiJack GP codec


```text
/console/ping  ,
```

<a id="message-42"></a>

## TX `/console/resend`

**Arguments** · none. HiJack GP codec


```text
/console/resend  ,
```

<a id="message-43"></a>

## TX/RX `/console/pong`

**Arguments** · none. HiJack GP codec


```text
/console/pong  ,
```

<a id="message-44"></a>

## TX/RX `/console/channel/counts`

**Arguments** · empty query → inputs, aux, groups, CG, matrices, master. HiJack GP codec


```text
/console/channel/counts  ,
Illustrative RX  /console/channel/counts  ,iiiiii  48 8 8 10 8 1
```

<a id="message-45"></a>

## RX `/console/channel/counts/{type}`

**Arguments** · integer. Legacy parser compatibility


```text
/console/channel/counts/{type}  ,i  48
```


## Related material

[Feedback state](https://qubered.github.io/digico-s-osc/docs/feedback/) · [Meter analysis](https://qubered.github.io/digico-s-osc/docs/meters/) · [Source checks](https://qubered.github.io/digico-s-osc/docs/testing/) · [Session CSV](../../maps/Session.csv)
