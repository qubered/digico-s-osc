# Client examples

## Read a fader with Python

[Download read_fader.py](/read_fader.py). The script uses the Python standard library, binds the return socket first and sends a single read. It accepts a standalone float32 reply from the specified IPv4 address. It never sets a value. Replace the documentation IP and ports with the configured desk values.

```bash
# General OSC, HiJack spelling, input 2
python3 read_fader.py gp 192.0.2.10 8000 9000 2

# Alternative Companion spelling
python3 read_fader.py companion 192.0.2.10 8000 9000 2

# Pad, after startup. These two port numbers are examples only.
python3 read_fader.py pad 192.0.2.10 8100 9100 2
```

This probe does not initiate a Pad session, handle bundles or decode bare text. Use the same listener inside an existing client if its return port is already occupied. A timeout only means the probe did not receive a matching standalone float within three seconds. The result is raw. Check normalisation before displaying dB.

## Build an OSC read in JavaScript

Use Node.js for UDP. A normal browser page cannot directly open a UDP socket. This example prints the exact bytes without sending them.

```js
function oscString(text) {
  const input = Buffer.from(text, 'ascii')
  const padded = Buffer.alloc(Math.ceil((input.length + 1) / 4) * 4)
  input.copy(padded)
  return padded
}
const request = Buffer.concat([
  oscString('/Input_Channels/2/fader/?'),
  oscString(',')
])
console.log(request.toString('hex'))
```

## Use the JSON to build an EQ query

Keep the model index zero-based. In this example the low band becomes Pad band 4. The lookup does not send network traffic.

```python
import json
from pathlib import Path

data = json.loads(Path('S-Series-v2.json').read_text())
eq = next(row for row in data['crosswalk'] if row['key'] == 'EqBandGain')
low = data['indices']['eq'][0]
address = eq['ipad'].format(family='Input_Channels', n=2, eq=low)
assert address == '/Input_Channels/2/EQ/eq_gain_4'
print(address + '/?')
```

## Translate a pan move

Suppose the desk reports `/Input_Channels/2/Panner/pan ,f 0.25`. Store −0.5 in the signed model. If the user later centres the control, send only the selected interface’s write, then reconcile the actual feedback.

```text
GP candidate    /channel/2/pan                 ,f  0.0
Pad candidate   /Input_Channels/2/Panner/pan   ,f  0.5
```

## Build a monitor mix view

1. Read the live bus type array and label. Identify one aux destination. Compare its physical slot with a manual send movement.
2. For each visible input request its [send level](/docs/routes/send-level/) and [enable state](/docs/routes/send-enabled/). Request [pan](/docs/routes/send-pan/) only for an applicable stereo mix.
3. Show missing values as unknown. Change one level on an isolated test mix and verify the intended bus. Keep send on/off separate from input mute.
4. Track the aux output fader separately. Reading the send level alone cannot tell you what reaches the performer.
5. After a snapshot change or reconnect, invalidate stale assignments and re-read visible state. See [feedback handling](/docs/feedback/).
