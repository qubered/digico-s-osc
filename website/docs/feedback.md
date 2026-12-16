# Feedback and state

Treat a report as a measurement at a point in time. UDP does not promise delivery, a unique reply or ordering. The selected sources provide no transaction identifier linking an arbitrary report to an earlier write.

## Start with unknown state

1. Bind both listeners and give the connection a local session ID. Clear old pending writes, meter registrations and snapshot state.
2. Establish GP liveness with ping and pong. Run the [Pad handshake](/docs/session/handshake/) where available. Do not mark a session ready solely because a timer completed.
3. Request a GP dump with `/console/resend`. Drain the receive queue promptly. Start Pad reads for visible controls after configuration. The recorded app first requests faders across several families.
4. Track which required controls actually arrived. Send individual reads for gaps, with a bounded retry count. A missing reply does not imply zero, false or a deleted channel.
5. Apply configuration pushes even after startup. Rebuild the bus map and invalidate stale crosspoints when layout or output types change.

Companion uses a three-second GP ping and a default 60-second refresh. These are client choices. Avoid overlapping dumps. The [field notes](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/Documentation/OSC_FIELD_NOTES.md) describe a dump missing most of control group 1.

## Merge the two streams

A useful logical key is (session, family, strip, parameter, band, destination). Store the raw address, type, received value, converted value, interface and monotonic receipt time. Never merge unidentified bus numbers by guessing.

```text
GP   /channel/2/eq/0/gain               ,f  -3.0
Pad  /Input_Channels/2/EQ/eq_gain_4     ,f  -3.0
Key  input 2 · EQ gain · low band

GP   /channel/2/pan                     ,f  -0.5
Pad  /Input_Channels/2/Panner/pan       ,f   0.25
Key  input 2 · pan · signed value -0.5
```

Use the first typed value for ordinary Pad parameters. Keep all arguments for configuration arrays, banks and meters. Distinguish a no-argument query from false. Never feed a received report back to both interfaces as a new command.

## Recognise echoes and manual moves

HiJack records successful sends and compares address and value within 500 ms. Its float tolerance is 0.01. An echo can still update the display. Suppress side effects such as re-emitting linked faders. These thresholds can conceal small moves, especially for short timing parameters. Tune by unit and record the reason when suppressing a change.

If feedback disagrees with a pending write, display the desk’s current state and investigate. Do not keep forcing stale UI values. Define a single writer per control while dragging, stop on disconnect and refresh unknown state before allowing relative changes.

## Snapshot transitions

Watch `/Snapshots/Current_Snapshot` for a changed integer. Coalesce repeated reports and treat the ensuing burst as a recall. Pause write-back automation, refresh required controls and resume after reconciliation. The GP fire path can carry reports as well as recall commands. Reading the current Pad snapshot is the safer observation method.

The transcript includes `Channel_Input/main_alt_in/?` followed by `Channel_Input/main/alt_in`. Preserve both spellings in diagnostics. The pinned decoder only recognises the underscore form. [See trace variants](/docs/session/variants/).
