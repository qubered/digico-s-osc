# S-Series protocol research archive

**Start with [Multiple iPads and shared console state](../website/docs/multi-client.md)** or its [published version](https://qubered.github.io/digico-s-osc/docs/multi-client/). It separates desk behaviour, one-client observations, implementation details and hypotheses that still require measurements. No multi-client control service is part of this repository.

## Evidence by question

| Question | Evidence in this checkout |
|---|---|
| How do I address a control? | [Browsable catalogue of 74 control families and 46 session entries](catalogue/README.md), [machine-readable map](../maps/S-Series-v2.json) |
| What does the iPad actually send? | [Redacted transcript with original line numbers](sources/hijack/Documentation/iPad_handshake.txt), [CSV](../maps/S21-trace.csv), [message counts, banks, query and reply lines](trace-analysis.json) |
| Which controls are GP-only or Pad-only? | [Crosswalk](../maps/Crosswalk.csv), [model and suffix definitions](sources/hijack/src/model/parameter.rs), [Pad diagram](sources/hijack/Documentation/iPad_commands.png) |
| What does the GP desk export say? | [Parameter and family table](sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv), [channel table](sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_channelNumbers.csv), [console help photo](sources/hijack/Documentation/GP_OSC_help.jpeg) |
| Why are there conflicting defaults? | [Evidence log](../docs/evidence.md), [S21 field notes](sources/hijack/Documentation/OSC_FIELD_NOTES.md), [Companion instructions](sources/repo/companion/HELP.md) |
| How is a controller initialised? | [Connection order](catalogue/handshake.md), [handshake source](sources/hijack/src/console/ipad_handshake.rs), [UDP decoding](sources/hijack/src/osc/mod.rs) |
| Which traffic reaches the mirror? | [Direct and proxy receive paths](sources/hijack/src/console/ipad_connection.rs), [echo tracking](sources/hijack/src/console/console_tx.rs), [state updates](sources/hijack/src/console/inbound.rs) |
| Can the meter readings be converted to dB? | [Calibration limits and test method](../website/docs/meters.md). The text shows only one frame before the clear. |
| What should a second session test? | [Capture worksheet](capture-worksheet.md) and [multi-client test cases](../website/docs/multi-client.md#experiments-still-needed) |
| Where are the code examples? | [Client examples](../website/docs/examples.md), [Python probe](../website/static/read_fader.py), [local UDP test](../website/scripts/loopback.py) |

## What the original sources establish

The [S-Series user guide, Issue J, PDF pp. 57–59](https://digico.biz/wp-content/uploads/2020/02/S-Series_User_Guide_Issue_J-1.pdf#page=57) permits several stored tablet entries and a single enabled iPad controller. An independent GP controller can operate alongside it with different desk receive ports. The [V3.0.11 release notes, PDF p. 12](https://digico.biz/wp-content/uploads/2022/09/S21_S31-Release-Notes-V3.0.11.pdf#page=12) describe the GP controller limit. Check the target firmware before generalising.

The GP help image adds three important qualifications. Commands can be renamed or disabled individually. Their numeric normalisation and boolean inversion can change interpretation. The photographed text describes 14 groups but prints 80–91, which spans only 12 numbers. The two implementations use 93 as the upper end of the upgraded pool. Record a live export and observe the actual type array before assigning buses. The help also uses mixed case in its EQ example. Preserve captured spelling and do not infer that every device accepts arbitrary case.

The [official iPad feature list](https://digico.biz/apps/s-series-app/) describes user-visible controls such as metering, graphic EQ, preamps, snapshot management and session saving. A feature listing does not identify an OSC path. The pinned clients do not establish every advertised action. Session saving, full snapshot editing, mask bit assignments and calibrated meters remain unresolved.

### Earlier Mixing Station feasibility question

[Mixing Station’s DiGiCo guide](https://mixingstation.app/docs/mixers/digico/sd-quantum/) describes SD and Quantum setup. It does not establish S21/S31 compatibility. The [API overview](https://mixingstation.app/ms-docs/print_page/) concerns external access to supported mixers. We found no documented method there to install a new S-Series driver by importing this map. This is a finding about the reviewed documentation, not proof that an integration is impossible. The source map can inform a controller, but it cannot establish independent native iPad sessions or guarantee reliable concurrent edits.

## Reproduce and audit

Run these commands from the repository root with Python 3.10+, Node.js 22.20+ and Bash. No package download is needed for the first four commands.

```sh
python3 tools/archive_sources.py
./tools/rebuild.sh
python3 tools/trace_audit.py
python3 tools/catalogue.py
```

The first command checks all 35 archived inputs against the [SHA-256 manifest](sources/manifest.json). Each record links the pinned Git blob and states whether it was excerpted or redacted. The second rebuilds all maps in a temporary directory. The third decodes the transcript into the saved analysis. The fourth rebuilds the GitHub catalogue and checks its source links and trace totals. It also regenerates ignored Docusaurus inputs.

To compare against the original remote revisions, run `UPSTREAM=1 ./tools/rebuild.sh`. To regenerate the input snapshot during maintenance, point `python3 tools/archive_sources.py /path/to/checkouts` at a parent containing Git checkouts called `repo` and `hijack` with both pinned commits present. Review new inputs for identifiers and source terms before publishing. Rebuild intentional changes with `./tools/rebuild.sh --write`, `python3 tools/trace_audit.py --write` and `python3 tools/catalogue.py --write`. Inspect the diff. The [site build](../website/README.md) is a separate step.

## Scope and attribution

The archive contains research inputs and selected implementation excerpts, not complete compilable copies of either upstream application. The transcript removes the serial while retaining blank lines. It is decoded text, not a packet capture. We have no independently recorded S31 session, two-tablet run, raw datagram timing or calibrated audio measurements. The image and chart sources are included as research evidence. Third-party manuals are linked at the relevant pages.

- [Companion 88e73fb](https://github.com/WillieDaWonka/companion-module-digico-s/tree/88e73fb0ecac5ae2c180e32b24c7fc5f09fbd74d) · [MIT notice](../licenses/Companion-MIT.txt)
- [S21_HiJack ef48bc8](https://github.com/pob31/S21_HiJack/tree/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e) · [MIT notice](../licenses/S21_HiJack-MIT.txt)

Only the selected S-Series findings from the upstream field notes are reproduced. Peer IP filtering, queue sizes, echo suppression thresholds and retry timing are client choices. The source snapshot is separate from the static website deployment.
