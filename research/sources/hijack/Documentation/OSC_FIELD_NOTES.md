# S21 field notes extracted from S21_HiJack

### 9. S21: EQ band indices run backwards on the Pad wire — MEASURED

**Claim.** The S21 numbers its four parametric EQ bands in the reverse of the internal /
GP-OSC order. Internal band `b` is wire band `5 - b`: 1↔4, 2↔3. The mapping is its own
inverse, so one function converts in both directions.

**Source and attribution.** Measured by the project operator on their own S21, by comparing
the Pad-surface value against the GP-OSC value for the same band on a live desk.

**Status.** **Confirmed on hardware.** Recorded here as the deliberate contrast to findings
5, 6 and 7: this is what an established finding looks like, and it is the reason the
SD/Quantum assumptions are held to a different standard rather than quietly promoted.

**Firmware / console.** DiGiCo S21, the operator's own desk. Exact firmware version not
recorded at the time — a gap worth closing, and a reason the template below asks for it.

**Consequence if unhandled.** Without the reversal, iPad-sourced EQ updates land on the
mirror-image band, and in Mode 3 they collide with the correctly-decoded GP-OSC mirror
writes — one edit corrupts two bands at once.

**Code that relies on it.**

- `src/model/parameter.rs` — `pad_eq_band_map(band, reversed)`; all ten `EqBand*` arms of
  `to_pad_suffix` and their `parse_pad_eq_suffix` counterparts.
- `src/model/family.rs` — `PadQuirks::S21.eq_bands_reversed = true`.

**Known limit.** The `5 - band` arithmetic is only meaningful on a four-band strip, so a
reversed index outside 1..=4 is rejected rather than mapped to nonsense. That costs nothing
today because reversal is an S21 artifact and no S-series channel has more than four bands.
Should a probe ever find an eight-band console that *also* reverses, `pad_eq_band_map` needs
the strip width passed in so it can use `width + 1 - band`.

---

### 10. S21: multiband Dynamics 1 Mid and High are swapped on the Pad wire — MEASURED

**Claim.** The S21 multiband compressor numbers its three bands Low = 1, **High = 2, Mid =
3** — swapping Mid and High relative to the internal / GP-OSC order (1 = Low, 2 = Mid,
3 = High). Band 1 is unaffected. The swap is its own inverse.

**Source and attribution.** Measured by the project operator on their own S21: Pad
`comp_thresh_3` and GP `dyn1/1` (internal band 2, Mid) carry the same value, as do Pad
`comp_thresh_2` and GP `dyn1/2` (internal band 3, High).

**Status.** **Confirmed on hardware** — a direct cross-surface comparison on a live desk,
which is the strongest form of evidence available to this project.

**Firmware / console.** DiGiCo S21, the operator's own desk. Firmware version not recorded.

**Consequence if unhandled.** iPad-sourced multiband updates land on the swapped band and
collide with the correct GP-OSC mirror writes, collapsing bands 2↔3.

**Code that relies on it.**

- `src/model/parameter.rs` — `pad_dyn1_band_map(band, swapped)`; the `Dyn1*` arms of
  `to_pad_suffix` and `parse_pad_dyn1_suffix`.
- `src/model/family.rs` — `PadQuirks::S21.dyn1_mid_high_swapped = true`.

**Scope note.** The band-1 *bare path* convention (`comp_thresh` with no index) is
deliberately **not** quirk-parameterized — it is a path-shape question, not an index
mapping, and multiband dynamics are marked `Unsupported` on non-S families until a hardware
probe settles the real SD/Quantum shape.

---

### 12. An S21 volunteers the aux and group counts alongside the "modes" reply

**Claim.** The handshake's `BASE_QUERIES` ask `/Console/Aux_Outputs/modes/?` and
`/Console/Group_Outputs/modes/?` — the *modes* of those buses. It never asks either bus for
its *count*. An S21 nonetheless answers with the count message as well, and that is the only
reason `config.aux_output_count` and `config.group_output_count` are ever populated on the
Pad surface. The query set was captured from a real iPad session, so this courtesy was baked
in from the start without anyone noticing it was load-bearing.

**Source and attribution.** Found by inspection during Phase 2a of the SD/Quantum work
(13 Aug 2026), while writing `mock_pad_console`: the mock had to volunteer the counts
unasked in order for the app to learn them, which is what exposed the dependency. The
underlying S21 behaviour is evidenced by the captured handshake and by the fact that the
S-series path has always reported correct bus counts.

**Status.** Confirmed on hardware for the S21 (implicitly — the counts do arrive). **Unknown
for SD and Quantum**: there is no reason a different console generation must repeat an
undocumented courtesy.

**Firmware / console.** S21, firmware not recorded.

**Date.** 13 Aug 2026.

**Code that relies on it.** Nothing, now — `HandshakeOptions::PAD_ONLY_COUNT_QUERIES` asks
for `/Console/Aux_Outputs/?` and `/Console/Group_Outputs/?` outright, so the Pad path no
longer depends on the courtesy. The S-series default query set is deliberately unchanged
and still relies on it, because that path is hardware-verified and its regression run is
outstanding.

**Consequence if wrong.** Before the fix, a console that answered only what was asked would
leave both counts at their defaults: the app would mirror, scope and enumerate the wrong
number of aux and group buses, with no error anywhere — the counts would simply look
plausible and be wrong. Worth an explicit check in the first hardware session: confirm the
reported aux/group counts match the desk.

---

### 13. An S21 reports its whole mix-bus pool as both the aux and the group count

**Claim.** On the iPad protocol, `/Console/Aux_Outputs` and `/Console/Group_Outputs` both
carry the size of the shared mix-bus pool, not the number of buses of each type. The split
comes from `/Console/Aux_Outputs/types` (1 = aux, 0 = group). The captured desk answers
`17` and `17` with types `1×8, 0×9`, and the iPad then queries `Aux_Outputs` 1–8 and
`Group_Outputs` 9–17. This refines finding 12: the counts arrive, but they are the pool.

**Source and attribution.** Inferred from the captured iPad handshake
(`Documentation/iPad_handshake.txt`) during the 2026-09-28 audit (M10). Not measured
against a desk with a different split.

**Status.** Inferred from a capture (not confirmed on hardware).

**Firmware / console.** S21, firmware not recorded.

**Date.** 28 Sep 2026.

**Code that relies on it.** `src/console/ipad_handshake.rs` — `reconcile_bus_counts`: once
the types are known and either count equals the pool size, the aux and group counts are
taken from the types. A console that reports per-type counts is left as reported.

**Consequence if wrong.** If a desk does report per-type counts that happen to equal the
pool size (a pool that is all aux, say), the result is the same; otherwise the aux/group
counts shown and scoped would be wrong. Worth checking in the next hardware session: change
an aux to a group on the desk and compare the reported counts and types.

### 14. GP OSC matrix outputs are channels 100–107, not the 120–127 our channel table said

**Claim.** On the general-purpose OSC surface an S21 addresses matrix output *n* as
channel `99 + n`: moving Matrix 7's fader sends `/channel/106/fader` and
`/channel/106/total/gain`. Nothing arrives on 120–127.

**The table was wrong.** `Documentation/DiGiCo S OSC Commandset_channelNumbers.csv` listed
matrices at 120–127 from the project's first commit (`787d70c`), and the app's numbering was
built from it. The operator believes the file was altered at some point after it was taken
from the desk's command list, and corrected it to 100–107 on 19 Nov 2026.

**Source and attribution.** Measured by the operator on their own S21+ (19 Nov 2026), while
trying to learn a matrix fader onto the D700 sidecar: learn caught inputs, auxes, groups and
CGs but never a matrix, and the OSC log showed the matrix moves arriving on channel 106. In
the same session the control groups arrived on 110–119 as documented. Only Matrix 7 was
checked directly; the 100 base follows from it. The operator notes that the GP OSC numbers
are fixed: they don't move with the channel count, so the extended-channel S21+ numbers its
matrices like a standard S21.

**Status.** Confirmed on hardware (Matrix 7 → 106; CGs at 110–119).

**Firmware / console.** S21+ (extended channel count), firmware not recorded. Session with
10 auxes, 14 groups, 8 matrices, 10 CGs, 1 master.

**Date.** 19 Nov 2026.

**Code that relies on it.** `src/model/channel.rs` — `to_gp_osc_number_with_config` and
`from_gp_osc_number_with_config` (Matrix *n* ↔ `99 + n`, 100–107); the mock console
(`src/bin/mock_console.rs`) numbers its matrices the same way.

**Consequence if wrong.** Before the fix every matrix message was lost both ways: inbound
moves decoded to no channel and were dropped (never mirrored, never learned), and writes to
matrices (snapshot recall, gangs, macros, the sidecar) went to 120–127, where nothing
listens. If the base differs on another session layout or console, the same symptom comes
back. Worth confirming Matrix 1 (100) and Matrix 8 (107) on the next hardware session, and
whether the master bus has a number of its own.

### 15. The GP OSC master bus is channel 120

**Claim.** On the general-purpose OSC surface an S21 addresses its master bus as channel
120, straight after the control groups (110–119). It is not one of the group buses in the
70–93 pool.

**Source and attribution.** Stated by the operator from their own S21+ (8 Dec 2026), in
answer to the question finding 14 left open. That day's show file had been checked first:
its full captures hold every input, aux, group, matrix and control group the desk reports,
and nothing for the master, although `/console/channel/counts` says the desk has one.

**Status.** Stated by the operator from their desk; how it was measured is not recorded.
Which parameters the desk sends for channel 120 has not been recorded either.

**Firmware / console.** S21+ (extended channel count), firmware not recorded. Session with
10 auxes, 14 groups, 8 matrices, 10 CGs, 1 master.

**Date.** 8 Dec 2026.

**Code that relies on it.** `src/model/channel.rs` — `ChannelId::Master` and `GP_MASTER`
(`Master(1)` ↔ 120, both ways). The master is treated as a group for which parameters apply
to it (`ParameterPath::available_for_channel`, `ParameterSection::applicable_to`): an
assumption, until what the desk sends for 120 is recorded. It is GP OSC only: its address on
the iPad protocol isn't known, so `ipad_encode` sends nothing for it and
`ConsoleConfig::addressable_master_count` is 0 on a console without the GP surface. The mock
console answers on 120 too.

**Consequence if wrong.** The master's messages would be lost inbound, as they all were
before 8 Dec 2026, and its writes (snapshot recall, gangs, macros, the sidecar) would go to
a channel that is not the master. A message on a number no channel has is logged once per
connection ("GP OSC message not understood", `UnplacedReport` in
`src/console/connection.rs`), so a wrong number shows up in the log.

### 16. A full dump can leave a channel out: Control Group 1 arrived with its mute alone

**Claim.** After `/console/resend`, an S21+ sent the name, fader, mute and solo of Control
Groups 2–10 and nothing of the kind for Control Group 1 (channel 110). Live changes on 110
do arrive: moving CG 1's fader sent its value.

**Source and attribution.** Read by the project from the operator's show file of 8 Dec
2026: its two full captures (12,253 values each) hold every value of 60 inputs, 10 auxes,
14 groups, 8 matrices and CGs 2–10, and for CG 1 only its mute. The desk had been asked
for a dump at least twice in that session. The operator then confirmed that moving CG 1's
fader on the desk made its value appear.

**Status.** Observed in one session, cause unknown. Whether the desk omits channel 110 from
the dump or sends it in a form the app rejects is not settled: until 8 Dec 2026 a message
the parser couldn't place was dropped without a log line. The mute that did arrive is more
likely a live change (a desk snapshot recalling CG mutes) than part of the dump.

**Firmware / console.** S21+ (extended channel count), firmware not recorded. Session with
10 auxes, 14 groups, 8 matrices, 10 CGs, 1 master.

**Date.** 8 Dec 2026.

**Code that relies on it.** `src/console/dump_gaps.rs` — `missing_after_dump` compares each
channel with the others of its type once a dump has ended, and
`ask_for_dump_gaps` in `src/console/connection.rs` queries what is missing (finding 17).
Nothing is specific to CG 1.

**Consequence if wrong.** If dumps are in fact complete, nothing is missing and nothing is
asked. If the gap is larger than seen here, the queries stop at `GAP_QUERY_LIMIT`.

### 17. A GP OSC address sent without a value is a query

**Claim.** An S21 answers a parameter's GP OSC address sent with no argument
(`/channel/110/name`) with that parameter's current value, on the same address.

**Source and attribution.** The desk's own OSC Command Help screen, photographed in
`Documentation/GP_OSC_help.jpeg`: "In order to query a value from the console, send the OSC
command without parameters." `/console/channel/counts` is known to work this way.

**Status.** Documented. Not yet confirmed on hardware for a channel parameter: in particular
whether the desk answers for a channel its dump left out (finding 16), and whether an
argument-less message to a switch (mute, solo) is only ever a query.

**Firmware / console.** S21, firmware not recorded (the photograph is undated).

**Date.** Recorded 8 Dec 2026.

**Code that relies on it.** `src/osc/encode.rs` — `encode_parameter_query`;
`src/console/connection.rs` — `ask_for_dump_gaps` sends the queries, paced, and
`report_dump_gaps` logs how many the desk answered.

**Consequence if wrong.** If the desk doesn't answer, the values a dump left out stay
unknown until that control is moved, as before, and the log says which ("The desk did not
supply these values when asked"). If a desk treated an argument-less switch as a toggle,
asking for a missing mute or solo would flip it: check the first time this runs on
hardware.

---

