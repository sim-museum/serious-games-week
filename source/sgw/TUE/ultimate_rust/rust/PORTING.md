# Porting scripts/sim to Rust (vu_sim)

Spec 6.6 stage 1: `vu_sim` reproduces the GDScript sim **bit for bit, tick for tick** (seed + inputs in, the same
state out at every 120 Hz step). A port that is "close" is wrong: one differing bit changes a later random draw and
the game diverges. Every rule below comes from Godot 4.7.2's own source (`~/sgw/TUE/godot_ref`) and is checked
against Godot itself by the corpora in `tools/godot/corpus/`.

## Numbers

| GDScript | Rust | note |
|---|---|---|
| `float` | `f64` | |
| `int` | `i64` | `/` and `%` truncate like C (Rust's do too); `posmod` is `vu_gd::posmod` |
| `Vector3`, `Vector2` | `vu_gd::Vec3`, `Vec2` | components are **f32**; all their methods compute in f32 |
| `v.x` read | `v.x as f64` | widening |
| `v.x = f` | `v.x = f as f32` | narrowing |
| `Vector3(a, b, c)` | `Vec3::new(a, b, c)` | each f64 narrowed; `Vec3::f32(..)` when the parts are already f32 |
| `v * f`, `f * v`, `v / f` | the same | the f64 scalar is narrowed **first**, then multiplied in f32 |
| `v.length()`, `.dot()`, `.distance_to()` ... | the same | return f64 (the f32 result widened) |
| `maxf minf clampf signf absf lerpf move_toward smoothstep wrapf snappedf deg_to_rad` | `vu_gd::` same names | Godot's macros: NOT `f64::max` (NaN order differs) |
| `maxi mini clampi absi` | `vu_gd::` | |
| `sin cos atan2 asin sqrt exp pow log` on floats | `f64::sin` etc. | glibc libm on both sides: identical (checked) |
| `int(x)` | `vu_gd::int(x)` / `x as i64` | truncation |
| `round(x)`, `roundi(x)` | `x.round()`, `vu_gd::roundi` | half away from zero |
| `RandomNumberGenerator` | `vu_gd::GdRng` | `randf randf_range randfn randi randi_range`: exact streams |
| `arr.sort_custom(f)` | `vu_gd::sort::sort_custom` / `Arr::sort_custom` | Godot's introsort is **unstable**; never `slice::sort*` |

**Keep the order of operations exactly as written.** `a * b * c` is `(a * b) * c`; with vectors each `*` narrows
again, so `v * q * k` is not `v * (q * k)`. Do not simplify, fold, hoist or reorder arithmetic, not even
`x / 2.0` into `x * 0.5`. Constants written as expressions (`PLANT_FROM_SPEED / PLANT_S / STOP`) are written the same
way in Rust.

## Values and objects

- `Dictionary` -> `var::Dict`, untyped `Array` -> `var::Arr`, a value in either -> `var::Var`. These have Godot's
  **reference semantics**: `var a := b` (b an Array/Dictionary) makes `a` the same object; `.clone()` of an `Arr`/
  `Dict` is that same sharing (an `Rc` clone). A real copy is `.duplicate(deep)`.
- Dictionaries keep insertion order; `erase` keeps the others' order (`shift_remove`). Iterate with `.items()`/`.keys()`.
- `d.get("k", default)` -> `d.get("k", default)`; `d["k"]` / `d.k` -> `d.at("k")` (missing key panics, like Godot's error).
- `if x:` on a Variant -> `x.truthy()` (Godot's booleanize). Typed reads: `.f() .i() .b() .s() .v3() .p() .rel()`.
- `dict!{"a" => 1.0, "b" => v}` and `arr![x, y]` build literals.
- Typed arrays (`Array[int]`, `Array[String]`) may be `Vec<T>`, but they are references in Godot too: if the script
  aliases one and mutates it through the alias, mutate the original.
- `PackedVector3Array` is a value type (copied on assignment): `Vec<Vec3>`.
- A `PlayerState` is `PId` (index into the match's player arena); nullable ones are `Option<PId>`. Compare players by id.
- `ThrowSolver.Release` -> `Shared<Release>` (`Rc<RefCell<_>>`), `DiscFlight.State` objects passed around by
  reference -> `Shared<State>`; a field holding one that is only ever read can be a plain value.
- Script `static var`s -> `thread_local!` cells in the module (see `field.rs`, `disc_flight.rs`).

## Behaviour

- Environment variables (`ULT_*`) are read at the same moment the script reads them, with the same defaults.
- Wall-clock reads (`Time.get_ticks_*`) only feed statistics and the threaded AI's delay; the comparison runs with
  `async_ai = false`. Port them (std::time) but never let them reach a decision in the synchronous path.
- `print`/`printerr` debug lines may be dropped unless a test reads them.
- String formatting with `%` that reaches state the view or a test reads must match Godot's output exactly.
- Keep function names (snake_case as in the script; leading `_` dropped, or kept as `_name` -> `name_`), so a
  divergence found in a trace points at the same function in both.
- One Rust file per script; `match.gd` is split into several files of `impl Match` blocks by section.

## Verification

- `tools/godot/*_corpus.gd` write Godot's own outputs as bit patterns; `crates/*/tests/*_corpus.rs` recompute and
  compare. Each new module brings its corpus, and each corpus test has been seen to fail on a deliberate change.
- `tools/godot/sim_trace.gd SEED TICKS OUT [MODE]` is the whole sim's oracle; the Rust sim writes the same records
  (format in that file's header). The first differing tick, and which of the 7 RNG states moved first, locate a fault.

## Committing

The repo's `info/exclude` ignores every `tests/` directory (the GDScript tests are local-only). Rust test files
under `crates/*/tests/` must be added with `git add -f`; check `git show --stat HEAD`. Never add the root `tests/`.

## Property setters

A GDScript property with a `set(v):` block (`human_bid` sets `human.hbid`) is a field plus a `set_<name>` method in
Rust. Anything that assigns it from outside the sim (a driver, the view, a trace mode) must call `set_<name>`; a plain
field write skips the side effect and the trace diverges only when the side effect is read (found with the scripted
human in seats mode: `hbid` gates a layout-dive chance).
