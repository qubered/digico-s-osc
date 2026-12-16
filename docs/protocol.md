# S-Series protocol notes

[Reference index](../README.md) · [Session table](../maps/Session.csv) · [Address crosswalk](../maps/Crosswalk.csv)

## Establish the two links

Configure general OSC under Extensions → OSC Control and the Pad controller under Extensions → iPad. For each link match the console's receive port to the client's destination and the console's send port to the client's bound listener. Start listening before the first UDP request. Companion's GP defaults are 8000 to the console and 9000 to the client. Use the configured Pad ports independently.

Companion sends a GP ping every three seconds, requests a resend on connection and defaults to a 60-second refresh. A dump can omit values. Treat unreported controls as unknown and request missing values individually. HiJack parses the GP channel-count reply in the order inputs, auxes, groups, control groups, matrices, master.

HiJack mode 1 uses GP alone. Mode 2 adds a direct Pad link. Mode 3 forwards between an actual iPad and the console, with the iPad initiating the handshake. The application generally prefers GP for writes and falls back to Pad when no GP mapping exists.

## Direct Pad handshake

HiJack sends these nine requests in order with no arguments.

```text
/Snapshots/Current_Snapshot/?
/Console/Name/?
/Console/Session/Filename/?
/Console/Channels/?
/Console/Input_Channels/modes/?
/Console/Aux_Outputs/modes/?
/Console/Aux_Outputs/types/?
/Console/Group_Outputs/modes/?
/Console/Multis/?
```

1. Collect configuration replies for five seconds. Counts can arrive separately. Mode 1 means mono and 2 means stereo. In the bus types array 1 means aux and 0 means group.
2. Send `/Layout/Layout/Banks/?`. Collect banks and late configuration for another five seconds. Each bank contains side, number, label, two unidentified fields and a sequence of family/index pairs or zero for empty positions.
3. Send `/Meters/clear` with no arguments. The waits are HiJack implementation choices. Check for real replies before declaring the connection healthy.
4. Seed visible controls with individual requests. The captured app also asks for `/Snapshots/Surface_Snapshot/?`, repeats a few queries and registers meters. The direct handshake does not reproduce every app request.

## Read and reconcile values

| Operation | HiJack GP | Pad |
| --- | --- | --- |
| Query input 2 fader | `/channel/2/fader` with no arguments | `/Input_Channels/2/fader/?` with no arguments |
| Fader response | `/channel/2/fader` | `/Input_Channels/2/fader` |
| Low EQ gain | `/channel/2/eq/0/gain` | `/Input_Channels/2/EQ/eq_gain_4` |
| Mid compressor threshold | `/channel/2/dyn1/1/threshold` | `/Input_Channels/2/Dynamics/comp_thresh_3` |
| Control group 1 mute | `/channel/110/mute` | `/Control_Groups/0/mute` |

Use the original case on Pad. The receiver accepts standard OSC and has a fallback for NUL-terminated, four-byte-padded paths with optional text. Preserve raw packets when text could contain spaces. The transcript does not preserve the original type tags.

- Pad levels use dB. Pad pan is (signed pan + 1) / 2. Reverse it with 2 × Pad − 1. This also applies to send pan.
- Pad toggles transmit float 0 or 1. The decoder accepts booleans, integers and finite floats. Enum fields use integers. Names use strings. GP boolean encoding can vary with console settings.
- In the crosswalk, resolve `ipad_first` before constructing queries and feedback for low-band compressor controls. Other bands map low/mid/high to 1/3/2. EQ low to high maps to 4/3/2/1. Graphic EQ has 32 one-based bands.
- Key the state cache by logical strip, parameter and band or send. Apply received values after conversion. HiJack compares recent sends for 500 ms with float tolerance 0.01 to screen echoes. Avoid retransmitting feedback. React to configuration changes and snapshot changes separately.

## Metering

[Trace line 22](../maps/S21-trace.csv) contains one packet of slot/value pairs for slots 0–9, all reading 127. It predates the clear at line 51. Lines 428–437 show requests such as `/Input_Channels/1/Channel_Input/post_meter 0 1`. The first number looks like a slot and the second is always 1. Input 10 uses 10, leaving a gap at 9.

The parser accepts numeric pairs on `/Meters/values`. The direct state loop discards them and the proxy forwards them without routine capture. A meter client needs a separate stream consumer. Track registrations by session and preserve raw values. The packet does not establish the dB conversion, update rate, tap point, second argument semantics or permanent slot mapping. Use the explorer's Metering tab to inspect decoded pairs offline.
