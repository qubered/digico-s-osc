# Capture worksheet

Make one copy per run. Keep original packet captures private until reviewed for IPs, identifiers, show names, labels and unrelated traffic. Public examples should use stable aliases such as Desk, A and B. Do not substitute invented type tags for missing evidence.

## Run conditions

| Field | Record |
|---|---|
| Run ID, UTC date, observer, test question | |
| Console model, firmware, 48/16 or 60/24, session alias | |
| App build, iPadOS version, device A and B aliases | |
| GP and Pad receive ports, controller destinations, enabled directions | |
| Edited OSC command table, normalisation, inversion, gain mode | |
| Physical strip and bus label aliases, type array, bank, selected aux | |
| Solo on aux select, stereo linking, other active controllers | |
| Capture locations, clock alignment method and maximum uncertainty | |
| Output isolation, initial state, restoration check | |

## Event ledger

Use one row per decoded element. Give bundle children the same datagram ID and different element indices. Preserve the wire address even when an alias resolves to the same logical key.

| Time relative to start | Observation point | Source and destination aliases + UDP ports | Datagram / child | Bytes, tags, timetag | Path and raw args | Action or observation |
|---|---|---|---|---|---|---|
| | | | | | | |

Separate a user gesture, attempted send, observed reception, desk display change and each screen repaint. Record transport loss and logger overflow separately. Report the length and hash of unknown traffic instead of publishing sensitive bytes.

## View and meter ownership

| Event | Desk display | A bank, strip, slot and raw value | B bank, strip, slot and raw value | Clear or registration since previous event | Evidence |
|---|---|---|---|---|---|
| Before | | | | | |
| During | | | | | |
| Settled | | | | | |
| Reconnected | | | | | |

## Interpretation

- Expected observation and alternative explanation
- Exact evidence that supports or contradicts each interpretation
- Repetitions, missing records, time to convergence and remaining ambiguity
- Result per firmware and app combination, including any unsupported or untested combination
- Redactions applied and links to reviewed excerpts
- State restored and checked by the operator

Pass criteria depend on the experiment. For independent bank navigation, compare the actual source behind each meter as well as the label. For a shared control, require agreement with the physical desk after the edit, without repeated side effects. For an event such as a recall, count physical effects separately from duplicated reports.
