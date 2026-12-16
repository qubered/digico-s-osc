# Metering and registration

The captured S21 session establishes a packet shape. It does **not** establish a conversion to dB, an audio tap point or a universal slot-to-strip mapping. Keep meter data in raw units.

## What the capture shows

| Transcript line | Direction | Event |
|---|---|---|
| 22 | Desk to client | One values frame with ten slots, all reading 127 |
| 51 | Client to desk | `/Meters/clear` with no arguments |
| 428–436 | Client to desk | Inputs 1–9 request slots 0–8 |
| 437 | Client to desk | Input 10 requests slot 10 |

```text
/Meters/values 0 127 1 127 2 127 3 127 4 127 5 127 6 127 7 127 8 127 9 127
/Meters/clear
/Input_Channels/1/Channel_Input/post_meter 0 1
/Input_Channels/2/Channel_Input/post_meter 1 1
/Input_Channels/10/Channel_Input/post_meter 10 1
```

The values packet came **before** the clear and registrations. Its slot 9 cannot be assigned to input 10 from this evidence. The second registration argument is always 1. The transcript does not retain type tags. A value of 127 might have a special meaning. No interpretation is confirmed.

## What the code does

HiJack's direct client sends the clear but does not reproduce the captured post_meter sequence. Its parser accepts numeric slot/value pairs. The state loop skips meter updates. The proxy forwards the packets while avoiding the routine capture queue. An empty application log is insufficient evidence that the desk stopped metering.

For a strict test decoder, reject malformed pairs instead of shifting the alignment. This example deliberately rejects fractional indices even though the pinned parser can truncate them.

```python
from math import isfinite

def meter_pairs(args):
    if len(args) % 2:
        raise ValueError("incomplete meter pair")
    result = []
    for i in range(0, len(args), 2):
        slot, value = args[i:i+2]
        if type(slot) not in (float, int) or not 0 <= slot <= 255 or int(slot) != slot:
            raise ValueError("invalid slot")
        if type(value) not in (float, int) or not isfinite(value):
            raise ValueError("invalid reading")
        result.append((int(slot), float(value)))
    return result

assert meter_pairs([2, -3.5, 7, 127]) == [(2, -3.5), (7, 127.0)]
```

[Open the offline inspector](/explorer/) and select **Metering** to try a decoded frame. The [source transcript](/files/S21-trace.csv) contains the full chronology.

## Establish the scale on hardware

1. Record firmware, session, active bank and channel format. Begin with outputs secured and a known internal test source.
2. Record a baseline with no signal. Change one input at a time using known levels and compare readings with the desk display. Preserve raw packet tags and arrival times.
3. Change the fader independently of the input signal to locate the tap. Then change bank, channel position and stereo mode. Check whether slot assignments survive.
4. Repeat after reconnecting. Compare rising and falling levels to distinguish scale from peak hold and decay. Keep unknown and stale slots visually distinct from silence.
5. Fit a conversion only after collecting multiple known points and checking a second run. Record model and firmware alongside it.

Use a bounded buffer for meter frames. Update a latest-value cache independently of the slower parameter UI. Expire registrations on a clear or new session. Keep historical frames out of the next registration epoch.
