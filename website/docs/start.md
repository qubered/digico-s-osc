# Connect an S21 or S31

Start with a single known input on a test session. You need the desk IP, the controller IP and the two UDP port numbers for each interface. The site constructs examples locally. It never connects to a desk.

## Pick the interface

| Task | Start with | Reason |
|---|---|---|
| Read faders, mute, EQ and sends | General OSC (GP) | Simple empty-value queries and a state dump |
| Inspect preamps, inserts, matrix crosspoints or graphic EQ | iPad (Pad) | These paths appear only in the Pad codec here |
| Discover layout banks and bus roles | Pad | The handshake returns bank records and bus type arrays |
| Follow snapshots | Pad current snapshot plus GP reports | Separate observation from recall |
| Investigate meters | Pad | The transcript records registrations and one raw frame |

The two surfaces have separate controller settings. The console can enable one iPad controller at a time. GP and Pad can coexist when the console receive ports are different. See [multiple clients and shared state](/docs/multi-client/) for the evidence and limits. The iPad protocol uses OSC messages with different names and conventions. SD and Quantum command sets are outside this guide.

## First GP read

1. In **Extensions → OSC Control**, enable OSC. Match the desk's receive port to the destination in your sender. Companion starts with UDP 8000. That is an application default.
2. Add the controller's LAN address. Set its send port to the port your client listens on, for example 9000. Enable send and receive. Check which controller is active before replacing an existing one.
3. Bind the local socket first. Send the empty ping below and look for pong from the desk IP. The pong payload is immaterial to this check.
4. Query input 2's fader. Compare the reply with the displayed dB value. If the HiJack spelling is silent, try the Companion spelling separately.

```text
TX  /console/ping  ,
RX  /console/pong
TX  /channel/2/fader  ,
RX  /channel/2/fader  ,f  -12.0
```

The example assumes native units and a default command table. If you edited the OSC commands on the console, export the active table and compare address and scaling. The [Python reader](/docs/examples/) can run this test without setting a parameter.

## First Pad read

Configure the controller under **Extensions → iPad**. Use the actual Pad ports, with the receive and destination directions crossed as above. Coordinate with anyone using the existing iPad controller. Use an isolated session for a direct connection. In HiJack proxy mode, the physical app initiates the exchange and the proxy forwards both directions.

Start the listener, follow the [handshake](/docs/session/handshake/), then request one visible control.

```text
TX  /Input_Channels/2/fader/?  ,
RX  /Input_Channels/2/fader  ,f  -12.0
```

A trailing `/?` is a literal part of the Pad query. Preserve case and underscores. The response omits that suffix.

## Before sending values

Confirm the target strip by name and a manual move. Check levels, routing and the selected snapshot in a session where outputs are secured. A packet with no arguments can execute next or previous snapshot. Do not bulk-send a list of addresses. Never use phantom power, insert bypass or snapshot recall as a connectivity test.

## If nothing arrives

| Observation | Next check |
|---|---|
| No UDP reaches the client | Controller IP, interface, subnet, firewall, active controller and crossed ports |
| Ping works but values do not | Command spelling, enabled directions and whether the channel exists |
| Reply reaches the host but the client is empty | Bound port, bundle parsing, case, tag support and source filter |
| Levels look like fractions | Normalisation and the difference between pan and level |
| A different bus moves | Stop writing. Re-read layout, types and send slot mapping |
| Connection looks healthy but values are missing | Query known controls independently. A dump can omit channels |

Continue with [wire format](/docs/wire/) or use the [route index](/reference/).
