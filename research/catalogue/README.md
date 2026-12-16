# Route catalogue

Generated from the pinned map and site guides. Every example is illustrative unless the transcript is cited. All addresses are case sensitive.

[Research index](../README.md) · [Live search](https://qubered.github.io/digico-s-osc/reference/) · [Source manifest](../sources/manifest.json)

## Session traffic

- [Connection handshake](handshake.md)
- [Feedback and meter messages](stream.md)
- [GP system and snapshots](system.md)
- [Trace and diagram variants](variants.md)

## Channel strip

| Control | GP export | Pad encoder | First query | First report |
|---|---|---|---|---|
| [Channel Name](channel-strip.md#control-name) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L2) | [Pad](../sources/hijack/src/model/parameter.rs#L256) | [246](../sources/hijack/Documentation/iPad_handshake.txt#L246) | [338](../sources/hijack/Documentation/iPad_handshake.txt#L338) |
| [Fader Level](channel-strip.md#control-fader) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L57) | [Pad](../sources/hijack/src/model/parameter.rs#L257) | [53](../sources/hijack/Documentation/iPad_handshake.txt#L53) | [137](../sources/hijack/Documentation/iPad_handshake.txt#L137) |
| [Mute](channel-strip.md#control-mute) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L55) | [Pad](../sources/hijack/src/model/parameter.rs#L258) | [258](../sources/hijack/Documentation/iPad_handshake.txt#L258) | [368](../sources/hijack/Documentation/iPad_handshake.txt#L368) |
| [Solo](channel-strip.md#control-solo) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L56) | [Pad](../sources/hijack/src/model/parameter.rs#L259) | [259](../sources/hijack/Documentation/iPad_handshake.txt#L259) | [369](../sources/hijack/Documentation/iPad_handshake.txt#L369) |
| [Pan](channel-strip.md#control-pan) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L54) | [Pad](../sources/hijack/src/model/parameter.rs#L260) | [257](../sources/hijack/Documentation/iPad_handshake.txt#L257) | [339](../sources/hijack/Documentation/iPad_handshake.txt#L339) |
| [Total Channel Gain](channel-strip.md#control-total-gain) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L3) | — | — | — |

## Input and inserts

| Control | GP export | Pad encoder | First query | First report |
|---|---|---|---|---|
| [Input Gain Tracking](input-and-inserts.md#control-gain-tracking) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L4) | — | — | — |
| [Input Trim](input-and-inserts.md#control-trim) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L5) | [Pad](../sources/hijack/src/model/parameter.rs#L264) | — | — |
| [Input Balance](input-and-inserts.md#control-balance) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L6) | — | — | — |
| [Input Width](input-and-inserts.md#control-width) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L7) | — | — | — |
| [Input Polarity](input-and-inserts.md#control-polarity) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L13) | [Pad](../sources/hijack/src/model/parameter.rs#L265) | — | — |
| [Input Delay Enabled](input-and-inserts.md#control-delay-enabled) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L8) | [Pad](../sources/hijack/src/model/parameter.rs#L277) | — | — |
| [Input Delay Time](input-and-inserts.md#control-delay-time) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L9) | [Pad](../sources/hijack/src/model/parameter.rs#L278) | — | — |
| [DiGiTube Enabled](input-and-inserts.md#control-digitube-enabled) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L10) | — | — | — |
| [DiGiTube Drive](input-and-inserts.md#control-digitube-drive) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L11) | — | — | — |
| [DiGiTube Bias](input-and-inserts.md#control-digitube-bias) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L12) | — | — | — |
| [Analogue gain](input-and-inserts.md#control-analog-gain) | — | [Pad](../sources/hijack/src/model/parameter.rs#L263) | — | — |
| [Phantom power](input-and-inserts.md#control-phantom) | — | [Pad](../sources/hijack/src/model/parameter.rs#L266) | — | — |
| [Main / alternate input](input-and-inserts.md#control-main-alt-in) | — | [Pad](../sources/hijack/src/model/parameter.rs#L267) | [256](../sources/hijack/Documentation/iPad_handshake.txt#L256) | — |
| [Stereo Mode](input-and-inserts.md#control-stereo-mode) | — | [Pad](../sources/hijack/src/model/parameter.rs#L268) | [262](../sources/hijack/Documentation/iPad_handshake.txt#L262) | [337](../sources/hijack/Documentation/iPad_handshake.txt#L337) |
| [Insert A enable](input-and-inserts.md#control-insert-aenabled) | — | [Pad](../sources/hijack/src/model/parameter.rs#L414) | — | — |
| [Insert B enable](input-and-inserts.md#control-insert-benabled) | — | [Pad](../sources/hijack/src/model/parameter.rs#L415) | — | — |

## EQ and filters

| Control | GP export | Pad encoder | First query | First report |
|---|---|---|---|---|
| [EQ Enabled](eq-and-filters.md#control-eq-enabled) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L18) | [Pad](../sources/hijack/src/model/parameter.rs#L286) | — | — |
| [EQ Highpass Enabled](eq-and-filters.md#control-highpass-enabled) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L14) | [Pad](../sources/hijack/src/model/parameter.rs#L287) | — | — |
| [EQ Highpass Frequency](eq-and-filters.md#control-highpass-frequency) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L15) | [Pad](../sources/hijack/src/model/parameter.rs#L288) | — | — |
| [EQ Lowpass Enabled](eq-and-filters.md#control-lowpass-enabled) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L16) | [Pad](../sources/hijack/src/model/parameter.rs#L289) | — | — |
| [EQ Lowpass Frequency](eq-and-filters.md#control-lowpass-frequency) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L17) | [Pad](../sources/hijack/src/model/parameter.rs#L290) | — | — |
| [EQ Band Frequency](eq-and-filters.md#control-eq-band-frequency) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L19) | [Pad](../sources/hijack/src/model/parameter.rs#L294) | — | — |
| [EQ Band Gain](eq-and-filters.md#control-eq-band-gain) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L20) | [Pad](../sources/hijack/src/model/parameter.rs#L298) | — | — |
| [EQ Band Q](eq-and-filters.md#control-eq-band-q) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L21) | [Pad](../sources/hijack/src/model/parameter.rs#L302) | — | — |
| [EQ Band Dynamic Enabled](eq-and-filters.md#control-eq-band-dyn-enabled) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L22) | [Pad](../sources/hijack/src/model/parameter.rs#L310) | — | — |
| [EQ Band Dynamic Threshold](eq-and-filters.md#control-eq-band-dyn-threshold) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L23) | [Pad](../sources/hijack/src/model/parameter.rs#L314) | — | — |
| [EQ Band Dynamic Ratio](eq-and-filters.md#control-eq-band-dyn-ratio) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L24) | [Pad](../sources/hijack/src/model/parameter.rs#L318) | — | — |
| [EQ Band Dynamic Attack](eq-and-filters.md#control-eq-band-dyn-attack) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L25) | [Pad](../sources/hijack/src/model/parameter.rs#L322) | — | — |
| [EQ Band Dynamic Release](eq-and-filters.md#control-eq-band-dyn-release) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L26) | [Pad](../sources/hijack/src/model/parameter.rs#L326) | — | — |
| [EQ band curve](eq-and-filters.md#control-eq-band-curve) | — | [Pad](../sources/hijack/src/model/parameter.rs#L306) | — | — |
| [Dynamic EQ over / under](eq-and-filters.md#control-eq-band-dyn-over-under) | — | [Pad](../sources/hijack/src/model/parameter.rs#L330) | — | — |

## Dynamics 1

| Control | GP export | Pad encoder | First query | First report |
|---|---|---|---|---|
| [Dyn 1 Enabled](dynamics-1.md#control-dyn1-enabled) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L28) | [Pad](../sources/hijack/src/model/parameter.rs#L336) | — | — |
| [Dyn 1 Mode](dynamics-1.md#control-dyn1-mode) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L27) | — | — | — |
| [Dyn 1 Threshold](dynamics-1.md#control-dyn1-threshold) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L29) | [Pad](../sources/hijack/src/model/parameter.rs#L350) | — | — |
| [Dyn 1 Knee](dynamics-1.md#control-dyn1-knee) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L30) | [Pad](../sources/hijack/src/model/parameter.rs#L355) | — | — |
| [Dyn 1 Ratio](dynamics-1.md#control-dyn1-ratio) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L31) | [Pad](../sources/hijack/src/model/parameter.rs#L360) | — | — |
| [Dyn 1 Attack](dynamics-1.md#control-dyn1-attack) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L32) | [Pad](../sources/hijack/src/model/parameter.rs#L365) | — | — |
| [Dyn 1 Release](dynamics-1.md#control-dyn1-release) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L33) | [Pad](../sources/hijack/src/model/parameter.rs#L370) | — | — |
| [Dyn 1 Makeup Gain](dynamics-1.md#control-dyn1-gain) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L34) | [Pad](../sources/hijack/src/model/parameter.rs#L375) | — | — |
| [Dyn 1 Listen](dynamics-1.md#control-dyn1-listen) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L37) | [Pad](../sources/hijack/src/model/parameter.rs#L380) | — | — |
| [Dyn 1 HP crossover](dynamics-1.md#control-dyn1-crossover-high) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L35) | [Pad](../sources/hijack/src/model/parameter.rs#L384) | — | — |
| [Dyn 1 LP crossover](dynamics-1.md#control-dyn1-crossover-low) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L36) | [Pad](../sources/hijack/src/model/parameter.rs#L385) | — | — |
| [Dyn 1 multiband / de-esser](dynamics-1.md#control-dyn1-multiband-deesser) | — | [Pad](../sources/hijack/src/model/parameter.rs#L338) | — | — |

## Dynamics 2

| Control | GP export | Pad encoder | First query | First report |
|---|---|---|---|---|
| [Dyn 2 Enabled](dynamics-2.md#control-dyn2-enabled) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L38) | [Pad](../sources/hijack/src/model/parameter.rs#L388) | — | — |
| [Dyn 2 Mode](dynamics-2.md#control-dyn2-mode) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L39) | [Pad](../sources/hijack/src/model/parameter.rs#L389) | — | — |
| [Dyn 2 Threshold](dynamics-2.md#control-dyn2-threshold) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L40) | [Pad](../sources/hijack/src/model/parameter.rs#L390) | — | — |
| [Dyn 2 Knee](dynamics-2.md#control-dyn2-knee) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L41) | — | — | — |
| [Dyn 2 Ratio](dynamics-2.md#control-dyn2-ratio) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L42) | — | — | — |
| [Dyn 2 Range](dynamics-2.md#control-dyn2-range) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L43) | [Pad](../sources/hijack/src/model/parameter.rs#L394) | — | — |
| [Dyn 2 Attack](dynamics-2.md#control-dyn2-attack) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L44) | [Pad](../sources/hijack/src/model/parameter.rs#L391) | — | — |
| [Dyn 2 Hold](dynamics-2.md#control-dyn2-hold) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L45) | [Pad](../sources/hijack/src/model/parameter.rs#L392) | — | — |
| [Dyn 2 Release](dynamics-2.md#control-dyn2-release) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L46) | [Pad](../sources/hijack/src/model/parameter.rs#L393) | — | — |
| [Dyn 2 Gain](dynamics-2.md#control-dyn2-gain) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L47) | — | — | — |
| [Dyn 2 Highpass Filter](dynamics-2.md#control-dyn2-highpass) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L48) | [Pad](../sources/hijack/src/model/parameter.rs#L395) | — | — |
| [Dyn 2 Lowpass Filter](dynamics-2.md#control-dyn2-lowpass) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L49) | [Pad](../sources/hijack/src/model/parameter.rs#L396) | — | — |
| [Dyn 2 Listen](dynamics-2.md#control-dyn2-listen) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L50) | — | — | — |
| [Dyn 2 key solo](dynamics-2.md#control-dyn2-key-solo) | — | [Pad](../sources/hijack/src/model/parameter.rs#L397) | — | — |

## Sends and routing

| Control | GP export | Pad encoder | First query | First report |
|---|---|---|---|---|
| [Aux Send On / Group Assign](sends-and-routing.md#control-send-enabled) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L51) | [Pad](../sources/hijack/src/model/parameter.rs#L407) | — | — |
| [Aux Send Level](sends-and-routing.md#control-send-level) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L52) | [Pad](../sources/hijack/src/model/parameter.rs#L405) | — | — |
| [Aux Send Pan / Balance](sends-and-routing.md#control-send-pan) | [GP](../sources/hijack/Documentation/DiGiCo%20S%20OSC%20Commandset_OSCpaths.csv#L53) | [Pad](../sources/hijack/src/model/parameter.rs#L406) | — | — |
| [Group assignment](sends-and-routing.md#control-group-send-on) | — | [Pad](../sources/hijack/src/model/parameter.rs#L410) | — | — |
| [Master assignment](sends-and-routing.md#control-master-bus-on) | — | [Pad](../sources/hijack/src/model/parameter.rs#L411) | — | — |
| [CG level membership](sends-and-routing.md#control-cg-level) | — | [Pad](../sources/hijack/src/model/parameter.rs#L418) | [261](../sources/hijack/Documentation/iPad_handshake.txt#L261) | [343](../sources/hijack/Documentation/iPad_handshake.txt#L343) |
| [CG mute membership](sends-and-routing.md#control-cg-mute) | — | [Pad](../sources/hijack/src/model/parameter.rs#L419) | [263](../sources/hijack/Documentation/iPad_handshake.txt#L263) | [362](../sources/hijack/Documentation/iPad_handshake.txt#L362) |
| [Matrix Send Level](sends-and-routing.md#control-matrix-send-level) | — | [Pad](../sources/hijack/src/model/parameter.rs#L422) | — | — |
| [Matrix Send On](sends-and-routing.md#control-matrix-send-on) | — | [Pad](../sources/hijack/src/model/parameter.rs#L423) | — | — |

## Graphic EQ

| Control | GP export | Pad encoder | First query | First report |
|---|---|---|---|---|
| [Graphic EQ band gain](graphic-eq.md#control-geq-band-gain) | — | [Pad](../sources/hijack/src/model/parameter.rs#L426) | — | — |
| [Graphic EQ enable](graphic-eq.md#control-geq-enabled) | — | [Pad](../sources/hijack/src/model/parameter.rs#L427) | — | — |

## Reading the evidence

The two trace columns link to the earliest exact matches in the redacted transcript. A dash means no matching path in that direction. The 10 main/alt replies and single Cgs_level query are spelling variants, listed separately in [trace variants](variants.md). An outbound query does not by itself demonstrate a reply.
