# Downloads and data model

## Offline references

- [Combined interactive reference](/explorer/) with strip selectors, copy buttons, session tables and a decoded meter inspector
- [Combined JSON](/files/S-Series-v2.json) for client implementations
- [Parameter crosswalk](/files/Crosswalk.csv) with all 74 control families
- [Session messages](/files/Session.csv) with 46 entries, including variants
- [Redacted S21 trace](/files/S21-trace.csv) with 444 nonblank messages in original order

## Original Companion exports

[Offline explorer](/companion/) · [JSON](/files/DiGiCo-S.json) · [63 templates](/files/Templates.csv) · [48/16 CSV](/files/standard_48_16.csv) · [60/24 CSV](/files/expanded_60_24.csv)

The two expanded lists contain 16,275 and 22,667 **candidate** addresses. They enumerate Companion selectors without hardware applicability tests. Do not replay these files against a console.

## Read the combined JSON

| Key | Interpretation |
|---|---|
| `parameters` | Companion definitions, including access, native ranges, step and optional display conversion |
| `layouts` | Selectable channels and destinations under the two Companion layouts |
| `crosswalk` | Logical key, eligible Pad families, source templates, Pad tags and source evidence |
| `session` | Query, feedback, trigger, trace-only and diagram-only records |
| `indices` | Band permutations, control group base and graphic EQ span |
| `meterRegistrations` and `meterSample` | Captured requests and the earlier sample, kept separate |
| `traceCheck` and `routing` | Classification totals and conversion notes |

Within a row, `gp_id` joins to `parameters[].id`. Missing routes are empty strings. Select `ipad_first` for the low or single compressor band when present, then append `/?` for queries. The prebuilt `ipad_query` and `ipad_feedback` fields use the general template. Substitute the effective path first.

## Source and licences

[Research archive](https://github.com/qubered/digico-s-osc/tree/main/research) · [Companion notice](/files/Companion-MIT.txt) · [HiJack notice](/files/S21_HiJack-MIT.txt) · [Evidence and revisions](/docs/testing/)
