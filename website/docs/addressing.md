# Channel and band numbers

Keep logical channel identity separate from the number printed in an OSC path. A bus can change type without changing its GP slot. Pad layout records can carry absolute bus positions where a client model expects ordinals.

## Channel families

| Logical object | GP channel | Pad prefix or example |
|---|---|---|
| Input n | 1–48 or 1–60 | `/Input_Channels/2` |
| Mix bus slot n | 69 + n, up to 85 or 93 | `/Aux_Outputs/3` or `/Group_Outputs/9` in the capture |
| Matrix output n | 99 + n | `/Matrix_Outputs/7` |
| Control group n | 109 + n | `/Control_Groups/0` for CG 1 |
| Master strip | 120 | No confirmed Pad strip mapping |
| Graphic EQ unit | No GP channel here | `/Graphic_EQ/3/geq_gain_12` |
| Matrix input | No GP channel here | `/Matrix_Inputs/2/Matrix_Send/5/send_level` |

The capture reports 48 inputs, 8 matrix outputs, 10 matrix inputs, 10 control groups and 16 graphic EQ units. Treat these as session data. A selected family in an encoder does not establish every parameter on its hardware strip.

## Resolve the mixed bus pool

The S21 trace reports both Aux_Outputs and Group_Outputs as 17. The types array has eight ones followed by nine zeros. The app then requests Aux_Outputs 1–8 and Group_Outputs 9–17. This is evidence for a shared pool in that session. Do not add the two counts. Compare modes (1 mono, 2 stereo), types and actual bank entries. The standard 16-bus GP model and the 17-slot Pad capture are different views.

For a types array `[1, 0, 1, 0]`, the second aux occupies slot 3 and therefore GP channel 72. This example illustrates a lookup. It does not establish a corresponding Pad ordinal.

```python
def bus_slot(types, is_aux, ordinal):
    if any(t not in (0, 1) for t in types):
        raise ValueError("unknown bus type")
    slots = [i for i, t in enumerate(types, 1) if t == int(is_aux)]
    if not 1 <= ordinal <= len(slots):
        raise ValueError("bus missing")
    return slots[ordinal - 1]
```

## Send slot versus destination

For input 2 and send slot 3 the implementations differ.

| Implementation | Example level address |
|---|---|
| HiJack GP | `/channel/2/send/3/level` |
| Companion assuming destination 72 | `/channel/2/send/72/level` |
| HiJack Pad | `/Input_Channels/2/Aux_Send/3/send_level` |

Observe a manual send change and record the report on each link. Never send both variants to “make sure”. A group assignment uses `Group_Send/{group}/send_on`. The model reserves 17 for master assignment. Verify on the actual layout before exposing that switch. Master assignment and master fader are different objects.

## EQ and compressor indices

| EQ position | GP default | Pad suffix |
|---|---|---|
| Low | 0 | 4 |
| Low mid | 1 | 3 |
| High mid | 2 | 2 |
| High | 3 | 1 |

Companion also offers one-based GP indices. The default Pad EQ mapping is 4 − zero-based GP index. It applies to EQ dynamics too. The graphic EQ has its own 1–32 index.

| Dynamics 1 | GP | Pad threshold | Pad listen |
|---|---|---|---|
| Low / single | 0 | `comp_thresh` | `comp_listen_1` |
| Mid | 1 | `comp_thresh_3` | `comp_listen_3` |
| High | 2 | `comp_thresh_2` | `comp_listen_2` |

For threshold, knee, ratio, attack, release and gain use the special low-band path in `ipad_first`. Other gain bands use `comp_auto-gain_3` and `comp_auto-gain_2`. Dynamics 2 is unbanded. See [upstream field notes 9 and 10](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/Documentation/OSC_FIELD_NOTES.md).
