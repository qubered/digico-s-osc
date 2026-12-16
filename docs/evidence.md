# Evidence and open questions

## Sources

- [Companion 88e73fb](https://github.com/WillieDaWonka/companion-module-digico-s/tree/88e73fb0ecac5ae2c180e32b24c7fc5f09fbd74d) supplies the original GP parameters, selectors, limits, UDP transport and value conversion. All 112 upstream tests passed during the initial review.
- [HiJack ef48bc8](https://github.com/pob31/S21_HiJack/tree/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e) supplies the GP and Pad encoders, parser, channel model, handshake and feedback handling. See src/model/parameter.rs, src/osc/ipad_parse.rs and src/console/ipad_handshake.rs.
- [S21 field notes](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/Documentation/OSC_FIELD_NOTES.md) distinguish hardware observations from inferences. Findings 9 and 10 cover EQ reversal and compressor indexing. Findings 12–17 cover bus counts, matrix and master numbering, dump gaps and GP queries.
- [iPad transcript](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/Documentation/iPad_handshake.txt) records decoded text from one session. [Command diagram](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/Documentation/iPad_commands.png) contributes range hints and two diagram-only commands. SD and Quantum assumptions are excluded.

The extraction classified 182 parameter queries, 198 parameter reports, 10 main/alt spelling variants, 10 meter registrations and 44 other messages. Matching a path does not validate its direction, payload or support across firmware. The CSV retains original line numbers and omits the console serial.

## Differences that affect a driver

| Issue | Evidence and decision |
| --- | --- |
| Fader and name | Companion inserts /input before the leaf. The HiJack export and codec omit it. Field note 14 records /channel/106/fader on a matrix move. Retain both candidates for desk testing. |
| Snapshot navigation | Companion uses /digico/snapshots/next and /previous under the same parent. HiJack inserts /fire before next or previous. These are actions. Never probe them as reads. |
| Send destination | Companion uses a destination OSC number. HiJack uses a slot. Verify by moving one send on a test desk. |
| Bus split | GP 70–93 is a configurable pool. Companion assumes ten auxes and HiJack defaults to eight. The trace reports 17 twice with eight aux and nine group slots. Do not add those counts. Use types and banks. |
| Master | GP 120 is the reported master strip. HiJack reserves Group_Send/17 for master assignment. A verified Pad master strip is missing. |
| Main/alternate input | The app requests Channel_Input/main_alt_in. The transcript shows Channel_Input/main/alt_in on replies. The pinned parser expects the underscore spelling. |
| Ranges | Companion clamps fader and sends at −90 dB. The HiJack GP table lists −150 to +10. DiGiTube bias is 0–100 in Companion code, 0–10 in its help and 0–6 in the other table. Dynamics release maxima differ too. Keep these source-specific. |

## Desk verification plan

Use an isolated session with outputs secured. Record console model, firmware, layout, interface settings and live bus types. Start with passive observation and known parameter reads. Confirm which addresses respond, then compare a single manual movement with both streams. Test each EQ and compressor band independently. Check bus assignments against the displayed labels. Avoid phantom power changes and snapshot triggers during discovery.

For meters, capture traffic before and after changing the visible bank. Exercise one known input at a time, then swap slots. Compare silence and several known signal levels to the desk meter. Record raw tags, timestamps, slot, values and tap point. Repeat across reconnection and stereo channels before choosing a conversion. Preserve uncertainty where a second model or firmware has not been tested.
