# DiGiCo S-Series OSC reference

A searchable reference for the S21 and S31 general-purpose OSC and iPad interfaces. It combines two independent implementations and an S21 session transcript. The explorer runs offline and sends no console traffic.

**[Read the live documentation](https://qubered.github.io/digico-s-osc/)** · [Search OSC and iPad routes](https://qubered.github.io/digico-s-osc/reference/) · [Build and test locally](website/README.md)

**[Research archive](research/README.md)** · [Multi-client evidence and open questions](website/docs/multi-client.md) · [Browse routes on GitHub](research/catalogue/README.md) · [Capture worksheet](research/capture-worksheet.md)

**Offline access.** Clone or download this repository, then open [maps/S-Series-v2.html](maps/S-Series-v2.html) locally in a browser. Choose a channel family and strip, then copy a parameter address or its iPad query. GitHub's file viewer shows the HTML source.

| Resource | What it covers |
| --- | --- |
| [Protocol notes](docs/protocol.md) | Connection sequence, feedback, address conversions and metering |
| [Evidence and unresolved questions](docs/evidence.md) | Source revisions, disagreements and a desk verification plan |
| [Combined JSON](maps/S-Series-v2.json) | Parameters, layouts, crosswalk, session, index rules and meter samples |
| [Crosswalk](maps/Crosswalk.csv) | 44 shared, 18 iPad-only and 12 GP-only parameter families in these codecs |
| [Session](maps/Session.csv) | 46 entries covering startup, feedback, trace variants and GP system messages |
| [S21 transcript](maps/S21-trace.csv) | 444 nonblank messages in source order, with the serial removed |
| [Original Companion explorer](maps/DiGiCo-S.html) and [JSON](maps/DiGiCo-S.json) | Original command table, defaults and range choices |
| [Templates](maps/Templates.csv) | 61 Companion templates and two receive-only addresses |
| [48/16](maps/standard_48_16.csv) and [60/24](maps/expanded_60_24.csv) | 16,275 and 22,667 candidate GP addresses generated from Companion selectors |

**Hardware status.** The combined reference has been tested offline. Some findings come from upstream S21 hardware observations. No independent desk tests or S31 capture are included. The expanded address lists include inapplicable combinations. Do not replay the lists against a console. An empty argument list can fire a trigger.

## Reproduce the reference

Run these commands from the repository root. Verification uses Python 3.10+ and the standard library. Chrome or Chromium enables the browser checks. Set `CHROME` to its absolute executable path if needed.

```sh
./tools/rebuild.sh
python3 tools/trace_audit.py
python3 tools/catalogue.py
```

The default rebuild uses Bash, Node.js 22.20+ and the archived source inputs. It verifies the source checksums, runs the Companion address lookup and codec checks, extracts the Rust parameter templates, checks the transcript, regenerates the files and compares them byte for byte. No network access, Rust build or npm install is required. To repeat the comparison against the two remote Git revisions, run `UPSTREAM=1 ./tools/rebuild.sh`. Use `./tools/rebuild.sh --write` to update the tracked maps after changing a generator. Review the diff before committing.

The generators depend on the pinned source layout. When updating a pin, review the extraction rules, source links, tests and counts together. Edit the templates and generators in [tools](tools) to make lasting changes.

## Attribution

Derived from [WillieDaWonka/companion-module-digico-s](https://github.com/WillieDaWonka/companion-module-digico-s) and [pob31/S21_HiJack](https://github.com/pob31/S21_HiJack). The [Companion](licenses/Companion-MIT.txt) and [S21_HiJack](licenses/S21_HiJack-MIT.txt) notices accompany the derived material. This is an independent reference. It is not a DiGiCo specification or a Mixing Station driver.
