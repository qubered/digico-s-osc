# Evidence and validation

This reference describes two open-source clients and a decoded S21 transcript. It is independent of DiGiCo. The generated pages have not been verified against a physical desk by this project. The included trace does not establish S31 parity.

## Source hierarchy

| Evidence | What it establishes | Limits |
|---|---|---|
| [Companion 88e73fb](https://github.com/WillieDaWonka/companion-module-digico-s/tree/88e73fb0ecac5ae2c180e32b24c7fc5f09fbd74d) | Command templates, available actions and UI limits | The dropdown can form combinations a strip does not support |
| [HiJack ef48bc8](https://github.com/pob31/S21_HiJack/tree/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e) | Parameter encoders, decoders and connection logic | A generated query does not guarantee a reply |
| [S21 session](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/Documentation/iPad_handshake.txt) | Addresses, decoded arguments and order | One session, text only, no reliable timings or tags |
| [Field notes](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/Documentation/OSC_FIELD_NOTES.md) | Upstream observations of EQ, compressor and matrix mapping | Includes other console families. Use the S21 findings only |
| [Pad diagram](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/Documentation/iPad_commands.png) | Additional range hints and possible routes | Diagram-only entries are unconfirmed |

The trace classifier accounts for 182 parameter queries, 198 reports, 10 alternate-source spelling variants, 10 registrations and 44 other messages. Reports in a route page establish a suffix on the listed families, not every example value.

## Conflicts to test first

- **Fader and name.** HiJack omits the `/input` segment used by Companion. An upstream matrix move produced `/channel/106/fader`. Compare input replies separately.
- **Bus sends.** HiJack uses slots and Companion uses GP destination numbers. See [channel numbering](/docs/addressing/).
- **Snapshots.** HiJack inserts `/fire` before next and previous. Both spellings are triggers. Verify in a disposable show.
- **Ranges.** DiGiTube bias, delay and dynamics timing, polarity, fader floor and send limits should be tested against the active command export. Never assume Companion’s step is console resolution.
- **Meters.** Validate registration and scale separately. The first recorded frame precedes the clear.
- **Unsupported functions.** This corpus does not establish save-session, snapshot editing, a complete meter subscription API or a Pad master strip. The feature set of the official app is broader than the routes documented here.

## Record a repeatable observation

Use one control on one strip. Log the untouched state, request, reply, one manual change, corresponding feedback and restored state. Preserve the original spelling and whether the packet was a bundle. Capture only the relevant traffic and remove session names, serials and identifying labels before sharing.

```text
Model / firmware / channel mode
Controller type / OSC command set / normalisation
Strip label (redacted) / family / physical number / wire index
Direction / timestamp / path / type tags / arguments
Expected desk state / observed state / repeat count
Conflicting interpretations / restoration verified
```

The original Companion test run passed 112 tests. The repository’s rebuild checks the generated GP address lookup and codec round trips, classifies the transcript and compares the output files. Browser tests cover the offline explorer. These tests establish internal consistency, not hardware compatibility.
