# replay_analyst

Battle of Britain Replay Lab fight analysis, part B. Reads a facts JSON written by the C++ tool `replaylab-facts`
(part A, `~/bob/SRC/replaylab`), asks the model through `iq_llm`, writes a sectioned analysis. No UI, no key
handling: `iq_llm` alone reads the Online/Local setting (`analysis.toml`, env `SGW_LLM`) and the key.

## Command-line contract

Two steps, both headless:

    replaylab-facts FILE.acmi [--from S] [--to S] [--out FILE.facts.json]     # part A: JSON to stdout or --out
    replay-analyst FILE.facts.json [--out FILE.analysis.json] [--txt FILE.txt] [--force] [--keep-unsupported] [--print] [--no-cache]

`replaylab-facts` is deterministic (same recording and options = same bytes); `--from`/`--to` limit the analysis
window (seconds on the recording clock) and are the way to keep a long recording's facts small.

`replay-analyst` stdout lines for the window (one per line): `STATUS asking`, optionally `STATUS cached` (answer came
from the cache, no model call), then `RESULT <path of the cache json>` (`RESULT -` with `--no-cache` and no `--out`)
or `ERROR <one plain sentence with the settings hint>`. Exit 0 (result) / 1 (error) / 2 (usage). `--print` also
prints the readable text; `--txt` writes it; `--out` writes the result JSON. `--force` asks again despite a cache
hit; `--keep-unsupported` keeps sentences with unsupported specifics (flagged) instead of removing them. Technical detail never
reaches stdout. A facts file that is not JSON, has no `"schema": 1`, has no `combatants` list, or has a section of
the wrong JSON type is refused with one plain sentence (`ERROR The facts file has schema 2; this version reads
schema 1.`) before any model call.

## Files

* Cache: `FILE.analysis.<hash16>.json` next to the facts file (`FILE.facts.json` -> `FILE`), hash over facts +
  framework + reference + culture file + prompt version (`ra-3`) + model id (`online:<model>` or `local:<model>`).
  Rewritten only with `--force`. A used-list `replay_analyst_used.json` (last 18 culture entry names) sits in the
  same folder and drives rotation.
* Data (read at run time, never embedded): the `flight` topic of the shared book crate `iq_books`, kept in the repo
  as `data/books/flight/` (copied from `~/sgw/out/books_distilled/flight/`; only these three files): `framework.md`
  (required; it goes whole into the prompt), `reference.md` (optional; the `## ` sections that the fight's facts
  point to, see `prompt::reference_keys`, within `prompt::REFERENCE_CAP_TOKENS` = 3,000 tokens, about 10,500
  characters) and `culture.md` (optional; none = no culture layer). The book text together (framework, reference
  sections, culture entries) stays within `iq_books::background_share`, 45 % of the model's prompt budget; when it
  does not fit, reference sections go first, then framework sections, then culture entries. Folder: env
  `REPLAY_ANALYST_DATA` (the folder itself; it wins, e.g. for the flight sim's gate scripts), else `iq_books`' lookup
  for `flight`: `$SGW_BOOKS_DIR/flight`, else the first with a `framework.md` of `<exe dir>/data/books/flight`,
  `<exe dir>/../data/books/flight`, `<exe dir>/../share/sgw/books/flight`. Packaging: `tools/books/stage_books.sh
  <bin dir>` copies the books (flight included) to `<bin dir>/data/books/<topic>`. No framework anywhere: `ERROR The
  air-combat analysis framework file is missing, ...` naming the expected file, before any model call.
* Result JSON: `schema`, `prompt_version`, `written_by`, `model`, `hash`, `recording`, `culture_used`, `reference_sections`, `prompt_cut`,
  `attempts`, `analysis{what_happened, decisive_moment{moment, phase_id, first_error, cause_chain[], root_cause},
  did_well[{side, points[]}], practise[3], closing{remark, references[<=2]}, cannot_tell}`,
  `check{status ok|stripped|flagged, numbers_checked, unsupported[{field, what, sentence, removed}]}`.

## The facts schema (`replaylab-fight-facts-1`)

The authority is `~/bob/SRC/replaylab/fight_facts.schema.json` (JSON Schema draft 7); conventions, the choices the
design left open and the detector thresholds are in the header comment of `fight_facts.h` next to it. In short:

* Units are in the key names: `_m` metres, `_s` seconds on the recording clock, `_deg` degrees, `_ms` metres per
  second, `_degs` degrees per second, `max_g` g; energy (`e_m_*`, `energy_m`, `energy_loss_m`) is metres of specific
  energy height (alt + tas^2/2g). `t`, `t0`, `t1`, `t_end` are seconds.
* Anything the recording cannot show is the string `"UNKNOWN"` (never null, never 0): fuel, ammunition, damage
  state, kill confirmation, the target of a burst with no hit and nothing on the gun line, flight/role outside a
  formation, approach geometry before the window.
* Ids are the recording's object ids (lower-case hex: `1300`, `16ff`); formations `F1..`, engagements `E1..`,
  phases `P1..` (sorted by t0, kind, ids). `between` lists are in ascending id order, so `*_first_minus_second` is
  `between[0]` minus `between[1]`.

All twelve top-level sections are required by the schema and all are read:

| Section | Content |
|---|---|
| `schema` | `1` (the reader refuses other numbers) |
| `recording` | `file, game (bob/ma/UNKNOWN), date, duration_s, player_id` |
| `window` | `from_s, to_s`: the analysed window |
| `combatants[]` | `id, call, side (RAF/Luftwaffe/Blue/Red/UNKNOWN), aircraft, type_role (fighter/bomber/UNKNOWN), flight (F.. or UNKNOWN), role (leader/wingman/UNKNOWN), player, fuel_pct_end (always UNKNOWN), first_s, last_s, removed_at_s` |
| `formations[]` | `id, kind (pair, vic, echelon_or_line, four, formation, large_formation), side, aircraft, type_role, members[], lead, size, spacing_m_median, heading_deg, t0, t1` |
| `engagements[]` | `id, t0, t1, combatants[], start_state{id: {alt_m, tas_ms, energy_m, ata_to_nearest_opponent_deg}}, advantage_at_start{altitude, speed, energy, position}` (a side, `even` or UNKNOWN), `events[{t, what, ref, ...}]` |
| `phases[]` | `id, t0, t1, kind, between[], confidence (high/low)` plus the kind's members: **merge** `range_m_start, closure_ms, range_min_m, t_closest_s, geometry, heading_diff_deg, alt_m, alt_diff_m_first_minus_second, tas_ms{id}, note`; **turn_fight** `turn_rate_degs{id}, turn_direction{id}, rotation, ata_deg_start{id}, ata_deg_end{id}, who_has_angles, angles_gained_by, range_m_end, aspect_deg_median, alt_diff_m_median_first_minus_second`; **energy_fight** `e_m_start/e_m_merge/e_m_end{id}, advantage_at_merge, delta_m_merge/end_first_minus_second, evolution, t_merge_s`; **intercept** `attacker, attacker_side, target_unit, target_size, closest_member, approach_sector, bearing_from_unit_nose_deg, altitude_vs_unit, altitude_diff_m, closest_m, t_closest_s, hits_on_unit, unit_members_hit, escorts_at_start[], escort_within_60s_before`; **escort** `escort, unit, mean_distance_m, fraction_within_3km` |
| `shots[]` | one burst each: `t, t_end, shooter, target, target_source (hit_event, inferred_geometry, inferred_nearest_to_gunner, UNKNOWN), rounds_fired (recorded sample, or UNKNOWN), hits, hits_by_target{id}, range_m, ata_deg, angle_off_deg, deflection_deg, result (hit, no_hit_recorded)` |
| `outcomes[]` | `t, event (damage, removed_after_hits, removed, self_hit, sim_message), object, by, detail, confidence (low), cause (UNKNOWN), text`; the recording has no kill event |
| `telemetry_summary` | `{id: {max_g, min_ias_ms, alt_m[min, max], energy_loss_m}}` |
| `flags[]` | detector remarks (plain sentences) |
| `unknown[]` | what the recording cannot show at all |

### How the crate uses it

* Transcript (`facts::render`): every section in the order above, one line per record, every field shown;
  `"UNKNOWN"`, null and missing fields are the word UNKNOWN; a missing section is named at the top and shown as
  UNKNOWN. Ids are labelled where they are used (`1300 (Bf 109)`, `16ff (Spitfire, player)`,
  `F2 (pair of 2 Do 17, Luftwaffe)`). Derived numbers are marked `(derived)`: section counts (combatants per side,
  phases per kind, bursts per result, rounds and hits summed, outcomes per event), the player's bursts / hits scored
  / hits taken, durations `t1 - t0`, and "who is ahead by how much" for two-aircraft energy maps. Low-confidence
  phases and outcomes carry a "do not over-interpret" note. Prompt order: 1 FACTS, 2 FRAMEWORK, 3 REFERENCE,
  4 CULTURE, 5 QUESTIONS. Telemetry is the first thing cut when the prompt is over the model's budget, then reference
  sections, then framework sections from the end, then culture entries; phases and shots are never thinned.
* Situation tags (`facts::situation_tags`, matched against culture entry tags): merge (merge phase or head-on),
  turn fight, energy (energy_fight), low energy (a flag says so, the player was over 150 m lower at a merge or
  phase end, an engagement began with the other side ahead in energy, or the player lost 500 m or more in a fight),
  intercept, escort (escort phase or escorts at an intercept), bomber (a bomber present), missed deflection (a
  burst with no hit at 15 degrees of deflection or more), kill (`removed_after_hits`), formation break and surprise
  (flag words), overextension (flag words).
* Sides and aircraft for the culture selection: the combatants' known values (UNKNOWN left out).

## Culture file format

One line per entry: `12. **Name** -- text ... `tags: a, b, c`. Tie: ...` (the other games' format). An entry fits when
its text names a side or aircraft type of the fight (3 points each) or one of its tags matches a situation tag derived
from the facts (2 points each). At most 6; entries on the used-list come last.

## Consistency check

Every number (also `4,300`, `4.3 km`, clock `7:11`) and every aircraft type from a fixed vocabulary stated in any
string of the analysis must be supported by the facts; the closing remark may also use numbers and names from the
culture entries that were offered.

* Supported numbers carry a unit kind taken from the key name (above); id-keyed maps inherit it (`tas_ms{id}` are
  speeds). Numbers inside strings (flags) take the kind of the unit written after them. Also supported: list
  lengths, differences within two-to-eight-entry maps and arrays of one kind, `t1 - t0`, `t_end - t`, the
  transcript's derived numbers, and absolute values (146 m lower for `-146`).
* A stated number with a unit is converted to the schema's unit and must match a fact of the same kind: m, km, ft;
  s, min, clock times; deg, degrees, `°` (also matches a turn rate); deg/s and "degrees per second"; m/s, km/h, mph,
  knots; g; %; counted words (rounds, hits, bursts, shots, aircraft, times ...). A number without a unit may match
  any fact; bare integers up to 4 are counts and pass. Rounding is accepted to the stated decimals, to the integer,
  and to the nearest 10 or 100 for numbers written that way.
* Aircraft ids (`1300`, `16ff`) are names, not numbers, unless a measuring unit follows (`1300 m` is checked).
  Type designations (`Bf 109`, `Bf-109`, `Do 17s`, `the 109`) are names. Me 109 / Me 110 / Messerschmitt / Heinkel /
  Dornier / Junkers / Stuka map to the fact names. A type written next to an id (`1300 (Spitfire)`) must be that
  aircraft's type.

Unsupported sentences are removed (default) or kept and flagged (`--keep-unsupported`); both are listed in `check`.

## Tests

`cargo test -p replay_analyst`: offline only, with an in-process fake model (trait `Llm`). Fixtures in
`tests/fixtures`: three synthetic schema-1 files (a 2-v-2 fight, an escort/intercept, a fight full of UNKNOWNs; all
valid against the schema), a synthetic framework and culture file (`air-combat/`), and `real/`: unmodified `replaylab-facts` output for
three recorded sessions (flight-20261202-113716 Spitfire v Bf 109 dogfight, flight-20261202-210108 Spitfires v a
30-bomber raid, flight-20261205-205633 Hurricane v a Do 17 pair; whole recordings, 3 to 45 KB, so no window was
needed). The real fixtures are rendered and key values asserted; a fake debrief citing them passes the check and the
same debrief with one invented number is flagged. The book tests read the repo's `data/books/flight`: the folder
lookup (`SGW_BOOKS_DIR`, beside the binary, the `REPLAY_ANALYST_DATA` override), the reference sections each real
fixture gets within the cap and the 45 % share, and the missing-books error (also from the binary itself, with a
scratch HOME, `SGW_OFF=1` and no key; it stops before any model).

Not verified: any live model (Online or Local), the packaged binary's book lookup inside the flight sim's image, the
Replay Lab window calling the CLI, and recordings from the other game (`game: "ma"`, sides Blue/Red).
