# Multiple iPads and shared console state

**Research question.** When two people use different banks, can each see the right labels, controls and meters while both operate the same desk? The strongest evidence here is for one console and one iPad. The other cases below are testable hypotheses. This project contains a reference and offline analysis only.

## What the desk allows

The [DiGiCo S-Series user guide, Issue J, PDF pages 57–59](https://digico.biz/wp-content/uploads/2020/02/S-Series_User_Guide_Issue_J-1.pdf#page=57) distinguishes adding a controller from enabling it. You can store several iPads but enable only one at a time. An OSC Control device can be active alongside the iPad when their **console receive ports differ**. The [V3.0.11 release notes, section 1.5](https://digico.biz/wp-content/uploads/2022/09/S21_S31-Release-Notes-V3.0.11.pdf#page=12) also identify a single active GP controller.

These settings describe the console UI. They do not establish whether the console checks a sender's source port, which messages maintain an association or whether the app accepts a changed reply endpoint. The transcript has neither IP headers nor port numbers. Record these separately on the firmware and app version under test.

## Four endpoint roles

The [upstream setup defaults](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/ui/setup_tab.rs#L233-L244) give a concrete example. These numbers are application defaults, not required console ports. In the diagram, horizontal direction denotes the direction of the datagram.

```text
iPad sends       → app-facing listener :9022
desk-facing :8021 → console receiver    :8022

console sends    → desk-facing listener :8021
app-facing :9022 → iPad receiver         :9021
```

| Role | Pinned HiJack variable | What it means |
|---|---|---|
| Console destination | `console_ipad_addr` | Desk IP and its configured receive port |
| Console-facing local bind | `local_console_addr` | Local endpoint to which the desk sends |
| App-facing local bind | `ipad_listen_addr` | Local endpoint the app targets |
| App destination | `ipad_target` | One explicitly configured iPad IP and receive port |

Read [the setup call](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/ui/setup_tab.rs#L2709-L2724) with [the two socket bindings](https://github.com/qubered/digico-s-osc/blob/main/research/sources/hijack/src/console/ipad_connection.rs#L105-L227). Each direction checks the expected peer IP and sends from the opposite bound socket to a configured destination. The response destination need not equal the source port of the most recent request. There is one configured app target. This is evidence for a single connected app, not a multi-iPad test.

## The captured connection, in order

[Decoded transcript](https://github.com/qubered/digico-s-osc/blob/main/research/sources/hijack/Documentation/iPad_handshake.txt) · [Per-address audit and decoded banks](https://github.com/qubered/digico-s-osc/blob/main/research/trace-analysis.json)

| Source lines | App messages | Desk messages | Observation |
|---|---:|---:|---|
| 1–37 | 12 | 19 | Snapshot, identity, session, counts, modes, types and an early meter frame |
| 38–52 | 2 | 10 | Bank request, ten bank records and a meter clear |
| 53–135 | 83 | 0 | Distinct fader queries across five strip families |
| 136–245 | 0 | 108 | Same 83 paths, with 25 paths reported twice |
| 246–335 | 90 | 0 | Names and strip controls for inputs 1–10 |
| 336–427 | 0 | 90 | Visible strip reports, including the alternate-input spelling change |
| 428–437 | 10 | 0 | Post-meter registrations for inputs 1–10 |
| 438–458 | 10 | 10 | Level membership queries and reports |
| **Total** | **207** | **237** | **444 decoded messages** |

The rows describe this text file. They do not imply timing, a packet per line or a required wait between phases. The first fader queried is input 1. The first fader reported is input 10. Matching by arrival position would attach the wrong value to the wrong strip. Even matching by address cannot identify the requesting client. Two same-path queries carry no visible transaction ID. The repeated reports do not tell us whether the desk duplicated a response, emitted an independent update or the transcription repeated traffic.

### Two data-model traps

- **Variable bank lengths.** Nine bank records decode to ten slots. Right bank 5 has only nine trailing zero tokens after the two unidentified fields. Preserve the raw record and missing position separately. This could be a transcription omission. It does not prove a nine-wide bank.
- **Group indices versus counts.** The captured types array implies nine group positions, but the app queries Group_Outputs 9–17 and receives replies through 17. HiJack can reduce the group count to nine, while its [channel bounds check](https://github.com/qubered/digico-s-osc/blob/main/research/sources/hijack/src/model/channel.rs#L230-L255) compares the literal Pad index with that count. If those values coexist, 10–17 fail the check even though they appear in the trace. Observe the wire slot, type array and ordinal separately. A dropped mirror update does not prove a missing desk response.

## Which state could be shared?

The scope column is a working interpretation for experimental design. No two-client capture was used to establish it.

| Message or action | Likely scope | Failure to look for |
|---|---|---|
| Name, fader, mute, EQ, send | Physical strip or crosspoint | A second client shows an old value or applies feedback as another write |
| Console name, session filename, types and modes | Desk or session | One client retains old routing after loading a new show |
| Layout bank contents | Desk layout description | A bank record is mistaken for an instruction to open that bank on all screens |
| Visible bank, selected strip, navigation | Potentially app-local | A swipe on one tablet changes the other's selection |
| `/?` read | Client interest in a shared parameter | A reply is sent only to the last reader, or doubles as a falsely attributed acknowledgement |
| Solo and key listen | Treat as shared monitoring until tested | Viewing an aux changes another operator's headphones |
| Snapshot fire, next or previous | Desk-wide, event-like | Two recipients feed the same trigger back and advance twice |
| `/Meters/clear` | Unknown, potentially whole Pad association | A late join blanks meters on a working tablet |
| `post_meter` and `/Meters/values` | Possible mapping scoped to an association | Two screens interpret the same numeric slot as different channels |
| Unknown paths, bare queries and bundles | Unclassified | Re-encoding loses ordering, tag detail or an app-specific message |

The [official app description](https://digico.biz/apps/s-series-app/) mentions optional solo on aux selection. Record that preference before interpreting navigation as local. A bank change and the same change with automatic solo enabled are two different experiments.

## Worked ambiguity cases

### A late join while someone is mixing

Tablet A is on inputs 1–10. B starts up while A is changing input 2. The captured startup includes queries for controls outside the visible bank, a clear and fresh meter registrations. A query from B is not evidence that A changed a parameter. A repeated startup value is not necessarily newer than a live report. Check whether A loses labels, meters or a pending edit when B enters. Compare the desk's final displayed value with both clients after traffic settles.

### Two slots numbered zero

Suppose A displays input 1 in slot 0 and B displays input 11 in slot 0. A hypothetical frame `/Meters/values 0 96` contains neither input number nor client identity. The raw pair alone cannot identify the source. Inspect what a single real app sends when switching between those banks. Determine whether the first registration is replaced, whether a clear precedes every bank switch, and whether multiple slots can reference one source. Record remaining slots and registration lifetime. Do not assign meaning to 96 or 127 without calibration. See [metering](/docs/meters/).

### Two writes and an echo

A moves a fader to −12, B moves it to −6, then a desk report arrives at −12. These values are illustrative. The last report could be old feedback, a physical desk move or the actual final value. The [HiJack sent log](https://github.com/qubered/digico-s-osc/blob/main/research/sources/hijack/src/console/console_tx.rs#L24-L111) uses a 500 ms window and a 0.01 float tolerance for engine writes. It does not identify a particular person's gesture. Compare a fresh read with the physical display and record receipt order separately from user action order. A missing echo cannot prove rejection.

## Where logs can mislead

- The [Mode 3 receive loop](https://github.com/qubered/digico-s-osc/blob/main/research/sources/hijack/src/console/ipad_connection.rs#L367-L469) forwards the datagram before optional decoding. It skips capture for a leading `/Meters/values` path, and the mirror ignores meter state. A bundle with a meter child begins with a bundle header instead.
- The capture queue holds 2,048 items. Overflow drops the log or mirror copy. A successful UDP send cannot establish arrival at the other end. Compare observations at both endpoints before diagnosing loss.
- The direct Pad receiver accepts a padded-address fallback. The proxy can log a bare path without decoding a value. The [tolerant decoder](https://github.com/qubered/digico-s-osc/blob/main/research/sources/hijack/src/osc/mod.rs#L127-L249) also retries some unaligned typed datagrams with padding. Preserve original length, type tags, nested bundle order and timetags in the research record.
- Both directions can update the mirror. An app-originated position in that mirror is evidence of intent, not confirmation that the console applied the move. A silent interface after backgrounding is not an explicit logout.

## Experiments still needed

Begin with one authorised test desk and one app, outputs secured. Use independent recordings for each tablet before comparing any shared setup. The one-enabled-controller restriction means there is no direct two-iPad baseline in this repository.

| Test | Change one thing | Record the deciding observation |
|---|---|---|
| Cold start and idle | Leave the app untouched after connection | Packet sizes, endpoints, time to first state and repeated paths over time. Do not assume GP ping is a Pad heartbeat |
| Navigation | Switch A from 1–10 to 11–20, then back | Requests, clear order, re-registration, messages for off-screen changes |
| Equivalent devices | Repeat the same action with B alone | Per-device identity, app version, source ports, layout width and slot use |
| Late join | Introduce B during stable metering when a test environment permits | Whether A's numbers, bank, solo or meter source changes |
| Simultaneous editing | Compare different controls, then one control on an isolated strip | Final desk state, convergence of each display, duplicate effects and any oscillation |
| Background and reconnect | Sleep and resume one app, then separately restart the desk session | Which side initiates refresh, whether old values return, whether the other screen remains current |
| Recall or layout change | Load a disposable test session with known labels and bus types | Identity change, bank invalidation, stale reports from the old layout and recovery time |
| Format changes | Compare mono and stereo, S21 and S31, standard and expanded layouts | Actual array lengths, slot bounds, family names and index differences |

Use the [capture worksheet](https://github.com/qubered/digico-s-osc/blob/main/research/capture-worksheet.md). Treat a run as inconclusive if the console display, the app views or the packet chronology are missing. This research does not specify or implement a bridge.
