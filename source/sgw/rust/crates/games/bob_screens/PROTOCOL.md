# bob-screens protocol, version 1

The contract between Battle of Britain (the C++ client, "BoB") and `bob-screens` (the Rust screen program, "the
screens"). Both sides test against this file. Written for slice 1 (`enddayreview`, `orders`, `debrief`), extended in slice 2 (`rafdirectives`, `lwdirectives`, `intercept`) and
slice 3 (`planresults`, `briefing`, `campdebrief`) and slice 4 (the map dialogs: `squadlist`, `geschwaderlist`, `squadrondetails`, `bases`, with the `update` and `event` messages, section 9), and for SGW item 29 (`weather`, `logbook`, `targetlist`, sections 9.7 to 9.9; sprint 2: `missionfolder`, `hostiles`, `acalloc`, `review`, `mapfilter`, sections 9.10 to 9.14; sprint 3: `loadsave`, `strip`, 9.15 and 9.16; SGW item 40: the map menu in `strip`, 9.16, and `zoomlevel`, 9.17). The design is `doc/261203_2011_bob_ingame_screens_design.md` in the BoB tree (section 2 and section 3).

## 1. Transport

- A Unix-domain stream socket. The screens listen at the path in `BOB_SCREENS_SOCK`; BoB connects as the client.
  The launcher starts the screens first and passes the same `BOB_SCREENS_SOCK` to both.
- NDJSON: one JSON object per line, UTF-8, ended by a single `\n`. A line is at most 1 MiB (1048576 bytes,
  without the newline); a longer line is an error (`too_long`) and the receiver closes the connection.
  Strings escape `"` `\` and every control character below 0x20 (`\n`, `\t`, `\r`, or `\u00XX`). Non-ASCII text
  is sent as plain UTF-8 or as `\uXXXX` escapes (the receiver accepts both).
- Every object is flat at its first level: exactly one "kind" key decides what it is (`hello`, `screen`,
  `result`, `cancel`, `close`, `closed`, `error`, `bye`). Unknown extra keys are ignored by the receiver.
- BoB never blocks on the socket: it polls without waiting, once per frame. The screens answer when the player has
  chosen. Neither side waits for the other to read.
- Numbers are integers unless stated. `id` is a positive integer chosen by BoB, unique per connection, rising.

## 2. hello (both ways, first line each way)

BoB sends first, immediately after `connect`:

```
{"hello":{"from":"bob","version":1,"pid":4242,"seat":0,"screen":0}}
```

| field | type | meaning |
|---|---|---|
| `from` | string | always `"bob"` |
| `version` | int | the highest protocol version BoB speaks (1) |
| `pid` | int | BoB's process id (logging only) |
| `seat` | int, optional | the seat number of this BoB copy (0-based); default 0 |
| `screen` | int, optional | the monitor index of this seat (0-based, as the lobby numbers them: primary first, then left to right). Absent: the screens use their own setting (`--screen`, or `BOB_SCREENS_SCREEN`, else 0). Negative: no full-screen (a plain window; for tests) |

The screens answer with their own hello:

```
{"hello":{"from":"bob-screens","version":1,"screens":["enddayreview","orders","debrief","rafdirectives","lwdirectives","intercept","planresults","briefing","campdebrief","squadlist","geschwaderlist","squadrondetails","bases","weather","logbook","targetlist","missionfolder","hostiles","acalloc","review","mapfilter","loadsave","strip","zoomlevel"]}}
```

| field | type | meaning |
|---|---|---|
| `from` | string | always `"bob-screens"` |
| `version` | int | the protocol version both sides now use: `min(BoB's, the screens' highest)` |
| `screens` | [string] | the capabilities list: the screen names the program can show. BoB asks only for these; a screen not listed is shown by BoB itself. Slice 1 lists three names, slice 2 six, slice 3 nine, slice 4 thirteen, item 29 sixteen, item 29 sprint 2 twenty-one, sprint 3 twenty-three, item 40 twenty-four, PLANMAP-1217 forty-two (`waypoint`, `unitpick`, `targetpick`, `thumbnail`, `pageform` added). Adding a screen name, or an optional field to a `result`, does not change the version: an older program simply does not list the new names |

Version rule: both sides speak version 1 only. If BoB's `version` is below 1, or the first line is not a `hello`,
the screens send an `error` with code `version` (or `protocol`) and close. BoB sends no `screen` before it has
read the screens' hello; if no hello arrives within 2 seconds, or the hello is not valid, BoB closes the socket and
uses its own screens for the rest of the run.

## 3. screen (BoB to the screens): open a screen

```
{"id":17,"screen":"enddayreview","timeout":1800,"data":{...}}
```

| field | type | meaning |
|---|---|---|
| `id` | int | request id |
| `screen` | string | `"enddayreview"`, `"orders"`, `"debrief"`, `"rafdirectives"`, `"lwdirectives"`, `"intercept"`, `"planresults"`, `"briefing"` or `"campdebrief"` |
| `timeout` | int, optional | seconds BoB waits for the reply before it gives up (section 6). 0 or absent: BoB waits without limit. Informational for the screens (they never time out themselves) |
| `data` | object | the screen's data, below |

BoB has at most one screen open at a time. A second `screen` before the first is answered gets an `error`
(code `busy`) for the second `id`; the first stays open.

BoB is paused while a screen is open: the campaign clock is stopped (the map's accelerator is on "paused"), no
game keys are read for the screen, and its own window frame keeps being drawn and its timers and comms keep
running. The screens show the data full-screen on the seat's monitor, in place of the paused game.

Text fields are plain text, already formatted by BoB in the player's units and language (dates, times, heights).
`\n` inside a text field is a line break; paragraphs are separated by a blank line.

### 3.1 `enddayreview` (end-of-day review; design 3.4)

```
{"id":3,"screen":"enddayreview","data":{
  "date":"2 September 1940","side":"raf","final":false,"selected":0,
  "messages":[{"date":"1 September 1940","title":"Raid on Kenley","body":"..."}, ...]}}
```

| field | type | meaning |
|---|---|---|
| `date` | string | the campaign date being reviewed (today's date text) |
| `side` | string | `"raf"` or `"lw"`: the player's side |
| `final` | bool | the war has ended: this is the last review. Slice 1: BoB never sends `true` (it uses its own screen); the field is reserved, default false |
| `selected` | int | index in `messages` shown first |
| `messages` | array | the review messages, newest first, as BoB's list shows them; 1 to 64 entries |
| `messages[].date` | string | the message's date |
| `messages[].title` | string | the message's title |
| `messages[].body` | string | the message's text (all bodies are sent up front) |
| `messages[].picture` | string, optional | reserved (a picture file name); the screens ignore it in slice 1 |

The player may look at any message (up/down, or the list); nothing else can be changed.

Reply: `{"id":3,"result":{"action":"continue"}}` (OK). BoB then does what the picture screen's Continue does
(return to the map after the review, starting the next day).

### 3.2 `orders` (Pilot mode: "Today's orders"; read only)

Sent once at the start of a Pilot-mode campaign, before the map is first shown. (In Pilot mode the computer plans
both sides, so this is a summary of the plan for the player's side, not a form.)

```
{"id":2,"screen":"orders","data":{
  "date":"10 July 1940","time":"05:30","side":"raf","phase":"Convoys","pilot":"Ann",
  "raids":[{"id":"F012","size":12,"target":"Convoy CW 6","time":"07:45","status":"Forming"}, ...],
  "note":""}}
```

| field | type | meaning |
|---|---|---|
| `date` | string | the campaign date |
| `time` | string, optional | the game time ("HH:MM") |
| `side` | string | `"raf"` or `"lw"` |
| `phase` | string | the campaign phase's name (`Convoys`, `Radar`, `Airfields`, `Blitz`), or `""` |
| `pilot` | string | the player's name, or `""` |
| `raids` | array | today's planned flights for the player's side, in BoB's own order; may be empty (0 to 64 entries) |
| `raids[].id` | string | the raid label as BoB shows it (`F012`, `R007`, ...) |
| `raids[].size` | int | aircraft in the flight |
| `raids[].target` | string | the target's name, or `""` |
| `raids[].time` | string | the time over target ("HH:MM"), or `""` |
| `raids[].status` | string | BoB's status word, or `""` |
| `note` | string | one line BoB wants shown (for example "No flights are planned yet."), or `""` |

Reply: `{"id":2,"result":{"action":"continue"}}`. BoB restores the clock rate it had and shows the map.

### 3.3 `debrief` (quick-mission debrief; design 3.2)

Sent after a quick mission's flight, in place of BoB's debrief page.

```
{"id":5,"screen":"debrief","data":{
  "date":"","side":"raf","unit":"56 Squadron",
  "enemy":{"count":"24","type":"Ju 88","formation":"..."},
  "attack":{"time":"15:20","place":"Over Dover","height":"12000 ft"},
  "lost":{"aircraft":"No aircraft","pilots":"No pilots"},
  "diary":"","replay":true,"view":false,"note":""}}
```

| field | type | meaning |
|---|---|---|
| `date` | string | the date line, or `""` (a quick mission has none) |
| `side` | string | `"raf"` or `"lw"` |
| `unit` | string | the flight or squadron's name |
| `enemy.count` | string | how many enemy aircraft were seen (a number or a phrase) |
| `enemy.type` | string | the enemy aircraft types |
| `enemy.formation` | string | the report's "Enemy casualties" line: the player's claims / the raid's losses, by type (e.g. `1/2 Ju 88`); the screens label it so |
| `attack.time` | string | the time of the attack, or `""` |
| `attack.place` | string | the place of the attack, or `""` |
| `attack.height` | string | the height of the attack, or `""` |
| `lost.aircraft` | string | our aircraft lost, as BoB words it |
| `lost.pilots` | string | our pilots lost, as BoB words it |
| `diary` | string | the report's General Report (the pilot's diary text of the flight), or `""`; read only |
| `logbook` | object | optional (FIX-BOB-DEBRIEF-2, item 35): the flight's line in the pilot's Log Book, each a string: `hour` (the attack's time, else the take-off's), `aircraft` (our type), `duty` (Patrol, Intercept, or the raid's mission), `remarks` (damage and how the flight ended, e.g. `Canopy disintegrated.`), `claims` (the player's claims, a number) |
| `replay` | bool | optional, default `false`: the flight's replay can be saved (the page's own Replay item; not in a comms game or after a bad recording) |
| `view` | bool | optional, default `false`: and viewed. BoB sends `false` for now: the game's own playback of a quick mission's replay fails on x86_64 (12-07), so the View half is held back (`BOB_SCREENS_VIEWREPLAY=1` in BoB offers it, for that work) |
| `note` | string | optional: what the last replay action did, e.g. `Replay saved as "Quick mission 2026-12-07 14-30-05".` |
| `analyse` | bool | optional, default `false` (FIX-BOB-DEBRIEF-ANALYSE-1, item 69): BoB offers "Analyse this fight" (action `analyse`): its switch is on (`BOB_DEBRIEF_ANALYSE=1`, the launcher's Settings row "Debrief: Analyse this fight (Replay Lab)", default off) and the flight's Replay Lab recording was kept (`VIDEOS/flight-<stamp>.acmi`). Without the recording BoB sends `false` and the button is not shown |

Reply: `{"id":5,"result":{"action":"ok"}}` (OK). BoB then exits normally (exit status 0), so the launcher comes
back. (`result.diary` is reserved for the later editable diary; BoB ignores it in slice 1.)

With `replay` true (item 21, PO 12-05) `savereplay` is allowed, and with `view` true also `viewreplay` (the page's Replay screen):
- `viewreplay`: BoB plays the flight back in the 3D view (the Replay screen's View). When the playback ends, BoB is on its
  own Replay page, as the original game is, and opens `debrief` again (a new id, same data).
- `savereplay`: BoB keeps the replay as the Replay screen's Save does (`<name>.cam` in the player's replay folder, the Replay
  Lab recording `<name>.acmi` beside it, so the launcher's Replay list shows it). The name is made from the date and time,
  so no keyboard is needed. BoB then opens `debrief` again with `note` saying where it went (or that it could not).

With `analyse` true, `analyse` is allowed too (the button "Analyse this fight", Alt+A, reached by the pad like every button): BoB opens
the Replay Lab window (replaylab-live, placed as the live window is) on the flight's kept recording with the fight analysis panel
showing and its run started (`--analyse`; a window already open on that file gets the command word `ANALYSE_SHOW`), then opens
`debrief` again with `note` ("The Replay Lab window shows this fight with its analysis." or "... could not be opened ..."). The
window is a separate program; the debrief and the game never wait for it or for the model.

### 3.4 `rafdirectives` and `lwdirectives` (the directives; design 3.6 and 3.8)

One data layout for both: a form of labelled settings in sections. `rafdirectives` is the RAF's directives, `lwdirectives`
the Luftwaffe's. Where the game's picture screen is a map dialog (Commander mode), BoB opens its own dialog first and the
plain screen is an alternative to it; in Pilot mode the computer plans, and BoB sends the plan it made as a read-only form.

```
{"id":9,"screen":"rafdirectives","data":{
  "side":"raf","mode":"commander","editable":true,"date":"13 August 1940","title":"RAF directives",
  "intro":"Set the day's patrols. Aircraft counts are squadrons' worth of patrols.",
  "sections":[
    {"title":"Resting squadrons","rows":[
      {"key":"rest_cat","label":"Rest a squadron whose category is below","kind":"choice","value":1,"options":["C","B","A"]},
      {"key":"rest_avail","label":"Rest a squadron with fewer aircraft than","kind":"num","value":6,"min":0,"max":19,"unit":"aircraft"},
      {"key":"gr11_free","label":"11 Group squadrons free to intercept","kind":"info","text":"9"}]},
    {"title":"Sanctioned responses","rows":[
      {"key":"auto_scramble","label":"Scramble automatically","kind":"bool","value":false,"note":"No intercept offers are shown."}]}]}}
```

| field | type | meaning |
|---|---|---|
| `side` | string | `"raf"` or `"lw"`; always `raf` for `rafdirectives` and `lw` for `lwdirectives` |
| `mode` | string | `"commander"` (the player issues the directives) or `"pilot"` (the computer's plan, shown for reading) |
| `editable` | bool | true exactly when `mode` is `commander`. When false every row is read only and the only action is `ok` |
| `date` | string | the campaign date, or `""` |
| `title` | string | the screen's heading |
| `intro` | string | one or two lines of help under the heading, or `""` |
| `sections` | array | 1 to 16 sections, in the order BoB's own dialog groups them |
| `sections[].title` | string | the section's heading |
| `sections[].rows` | array | 1 to 64 rows |
| `rows[].key` | string | identifies the row in the reply; unique in the screen; lower-case letters, digits, `_` and `.`. Required for every kind except `info` |
| `rows[].label` | string | what the row is, in the player's language |
| `rows[].kind` | string | `num`, `choice`, `bool` or `info` |
| `rows[].value` | int or bool | `num`: the value, `min <= value <= max`; `choice`: the index into `options`; `bool`: true or false. Absent for `info` |
| `rows[].min`, `rows[].max` | int | `num` only; `min <= max`. They are BoB's limits as the dialog stands now; a change to another row can move them, so BoB clamps the reply |
| `rows[].step` | int, optional | `num` only; the size of one step, default 1 |
| `rows[].unit` | string, optional | `num` only; text after the number (`"aircraft"`, `"%"`) |
| `rows[].options` | [string] | `choice` only; 2 to 16 entries |
| `rows[].text` | string | `info` only; the value to show |
| `rows[].readonly` | bool, optional | the row is shown but cannot be changed even when `editable` (default false) |
| `rows[].note` | string, optional | one short line of help for the row |

Replies:

- `{"id":9,"result":{"action":"accept","settings":{"rest_cat":1,"rest_avail":6,"auto_scramble":false}}}`: the player
  issued the directives. `settings` holds the value of every row that is not `info` and not `readonly` (numbers and
  choice indexes as integers, bools as true or false). BoB applies them in section and row order through the calls the
  dialog's own controls make, then does what the dialog's OK does (the game builds the day's patrols or raids). A key BoB
  does not know is ignored and logged; a number outside the limits is clamped.
- `{"id":9,"result":{"action":"back"}}`: the player left without issuing (BoB does what the dialog's Cancel does).
- `{"id":9,"result":{"action":"ok"}}`: read-only form (`editable` false) closed.

Allowed actions: `accept` and `back` when `editable`; `ok` when not. After `accept`, BoB shows the planner's result with the
`planresults` screen (3.6): the player confirms it there. In Pilot mode on the campaign's first day the `orders` screen (3.2)
comes first and the read-only plan follows it, in the same way after any other screen BoB has open when the plan is made.

`rafdirectives` rows (keys): `rest_cat`, `rest_avail`, `gr11_radar`, `gr11_convoy`, `gr11_coast`, `gr1012_af`, `gr1012_acfact`,
`gr1012_supply` (patrol counts), `unit_size` (choice: squadron or less, paired squadrons, big wing), `convoy_support`
(choice: none, 30%, 60%, matched), `frontline` (choice: coastal, south London, north London airfields), `sr_sweep`,
`sr_single`, `sr_unesc`, `sr_esc`, `sr_big` (bool: sanctioned responses), `intercept_before` (bool), `auto_scramble` (bool);
and `info` rows for the free squadrons.

`lwdirectives` rows (keys): `quota_morning`, `quota_midday` (num, tenths of the day's aircraft, 0 to 10), `arrival` (choice:
15 minutes apart, 2 minutes apart), `ju87_period` (choice), `escort_ratio` (choice: 1:2, 1:1, 2:1, 3:1), `recon_am`, `recon_escort`
(bool); and, for each target line `L` in `airfields`, `docks`, `radars`, `convoys`, `london`, `factories`, `sweeps`: `L.ju87`,
`L.ju88`, `L.he111`, `L.do17`, `L.bf109`, `L.bf110` (num, aircraft), `L.size` (choice: the raid size, one option per size the game offers, such as `"3 Staffeln"`), `L.tied`, `L.free` (num, tenths of the raid's
escort that is tied and free), `L.second` (num, secondary targets 0 to 5) and `L.strafe` (bool).

### 3.5 `intercept` (RAF intercept offered; design 3.7)

An RAF raid is offered for interception. BoB's own offer dialog is already on its map, with its own countdown; the plain
screen is shown over it. BoB's countdown is the one that counts: when it runs out BoB accepts the offer as its dialog
does, and withdraws the plain screen with `close` and reason `timeout`.

```
{"id":12,"screen":"intercept","timeout":60,"data":{
  "raid":"042","n":1,"of":1,"text":"Raid 042: Intercept?","countdown":60,"dontshow":false}}
```

| field | type | meaning |
|---|---|---|
| `raid` | string | the raid's number as BoB shows it (`"042"`), or `""` |
| `n`, `of` | int | this offer is number `n` of `of` waiting (1 and 1 when there is one); `1 <= n <= of` |
| `text` | string | the line BoB's dialog shows, already in the player's language |
| `countdown` | int | seconds BoB has left, at the moment it sent the screen (0 to 600) |
| `dontshow` | bool | the "do not show offers again" setting as it stands (automatic scrambling) |

Reply: `{"id":12,"result":{"action":"fly","dontshow":false}}`. `action`: `ok` (sanction the intercept), `fly` (sanction it
and fly it with the player's own squadron), `task` (sanction it and open the task screen), `decline`. `dontshow` is
optional; when present BoB sets automatic scrambling to it before it acts. If more offers wait, BoB sends the next one
as a new `intercept` screen after it has acted. When another offer arrives while a screen is open, BoB replaces it: it sends `close`
(reason `fallback`) for the open one and a new `intercept` screen with the new `of`, so the count is never stale (the screens
answer `closed` and show the new one). On `cancel`, an error or a timeout of the request, BoB's own dialog is
what the player uses (it is already there).

### 3.6 `planresults` (what the planner made; slice 3)

Sent after the directives (3.4) are issued: the game's own results dialog (the picture one) is already up and the plain screen
is shown over it. Replaces the slice 2 behaviour in which BoB pressed that dialog's OK for the player: the player now sees the
plan and chooses. It is sent whichever way the directives were issued (from the plain screen or from the game's own dialog),
and also when the planner made nothing (zero rows).

```
{"id":14,"screen":"planresults","data":{
  "side":"raf","date":"13 August 1940","title":"RAF patrols planned",
  "intro":"This is what the planner made from your directives. OK starts these patrols; Back returns to the directives.",
  "columns":["Size","Target"],
  "rows":[["Squadron or less","Kenley"],["Paired squadrons","Biggin Hill"]],
  "note":""}}
```

| field | type | meaning |
|---|---|---|
| `side` | string | `"raf"` or `"lw"` |
| `date` | string | the campaign date, or `""` |
| `title` | string | the heading (`RAF patrols planned`, `Luftwaffe raids planned`) |
| `intro` | string | one or two lines of help, or `""` |
| `columns` | [string] | the column titles, 2 to 5 of them. RAF: size, target. Luftwaffe: size (bombers), type, escort (fighters), target |
| `rows` | [[string]] | 0 to 64 rows; every row has exactly as many cells as `columns`. A Luftwaffe row with secondary targets names them in the target cell, separated by `; ` |
| `note` | string | one line BoB wants shown (the game's "nothing planned" sentence), or `""` |

Reply: `{"id":14,"result":{"action":"ok"}}` BoB presses the results dialog's OK (the game builds the day's patrols or raids).
`{"id":14,"result":{"action":"back"}}`: BoB presses its Cancel, which opens the directives again (and BoB sends a new
`rafdirectives` or `lwdirectives`). Allowed actions: `ok`, `back`. On `cancel`, an error or a timeout, the game's own
results dialog is what the player uses (it is already there).

### 3.7 `briefing` (the briefing and the pilot roster; slice 3)

Sent when the game's briefing page opens (from the map's Brief button, and in a quick mission after the Quick Mission
screen's Fly). The page's own list, pilot buttons and Back / Sim Config / Fly are already up as the fallback. Not sent in a
multiplayer game (the page also has chat and seat claims there).

```
{"id":20,"screen":"briefing","data":{
  "side":"raf","date":"13 August 1940",
  "mission":{"title":"Your mission","text":"Target: Dover\nTime over target: 11:05"},
  "units":[{"unit":"56 Squadron","aircraft":"Hurricane 1A","duty":"Intercept","callsign":"Red","slots":["Flt Lt Smith","Plt Off Jones","Sgt Brown"]}, ...],
  "selected":0,"seat":0}}
```

| field | type | meaning |
|---|---|---|
| `side` | string | `"raf"` or `"lw"` |
| `date` | string | the campaign date, or `""` for a quick mission |
| `mission.title`, `mission.text` | string | the mission heading and its text (target and time; `\n` is a line break). `mission` may be absent |
| `units` | array | 1 to 64 units, in the page's own order |
| `units[].unit` | string | the squadron (RAF) or gruppe and staffel (Luftwaffe) |
| `units[].aircraft` | string | the aircraft type and mark |
| `units[].duty` | string | the unit's duty |
| `units[].callsign` | string | the callsign |
| `units[].slots` | [string] | the unit's pilot slots, 0 to 15 names: the leader's and the second's names, then the callee phrases |
| `selected` | int | index in `units` the page has selected; `0 <= selected < len(units)` |
| `seat` | int | the slot the player sits in now (or 0); below the selected unit's slot count |

Reply: `{"id":20,"result":{"action":"fly","unit":1,"seat":2}}`. `action`: `fly`, `back` or `config` (Sim Config). `unit` and
`seat` are present for `fly` (BoB clamps both to the current counts and ignores them for the others). For `fly` BoB selects
the unit with the page's list-select call and sits the player with the pilot button's call (the one that sets
`MMC.playersquadron`), then runs the page's own menu item: Fly (which refuses, and the page stays, when no squadron is
set), Back or Sim Config. Allowed actions: `fly`, `back`, `config`.

### 3.8 `campdebrief` (campaign mission debrief; slice 3)

Sent after a campaign flight, when the game goes back to the map (the flight's diary entry; there was no debrief page
before). BoB first raises its own combat report dialog over the map, which is the fallback, then sends the screen; the map's
clock is paused while the screen is up and restored after the reply.

`data` is exactly the `debrief` layout (3.3), with `date` set to the date of the flight. Reply: `{"id":21,"result":{"action":"map"}}`
(BoB closes the combat report dialog and the map goes on; `diary` is reserved as in 3.3). Allowed action: `map`, and `analyse` when
`analyse` is true (FIX-BOB-DEBRIEF-ANALYSE-1: as in 3.3; the campaign debrief comes back with `note`, the combat report stays open and
the clock stays paused).
When the flight left no combat report, BoB sends nothing.

## 4. result (the screens to BoB)

```
{"id":17,"result":{"action":"continue"}}
```

`id` echoes the request. `result.action` is a string; `result` may carry more fields: `settings` (an object) for the
directives, `dontshow` (a bool) for `intercept`, `unit` and `seat` (integers) for `briefing`; BoB ignores fields it does not know. The screens send
exactly one `result` per `screen` and then hide their window. A `result` for an unknown or already finished `id`
is ignored by BoB (logged).

Allowed actions: `planresults`: `ok` or `back`. `briefing`: `fly`, `back` or `config`. `campdebrief`: `map` (and `analyse` when offered). `enddayreview`: `continue`. `orders`: `continue`. `debrief`: `ok` (and `savereplay`, `viewreplay`, `analyse` when offered, 3.3). `rafdirectives`, `lwdirectives`: `accept`
or `back` (editable), `ok` (read only). Slice 4 (non-modal): `squadlist`, `geschwaderlist`, `squadrondetails`, `bases`, and item 29's `weather`, `logbook`, `targetlist`, `missionfolder`, `hostiles`, `acalloc`, `review`, `mapfilter`, `loadsave`, `strip`, `zoomlevel` (and every later map screen, PLANMAP-1217's `waypoint`, `unitpick`, `targetpick`, `thumbnail` and `pageform` included): `close` only. `intercept`: `ok`, `fly`, `task` or `decline`. An action BoB does not know
for that screen is treated as an error (section 7): BoB uses its own screen.

## 5. cancel (the screens to BoB)

```
{"id":17,"cancel":true}
```

The player pressed Esc (or pad B) and asks for BoB's own picture screen instead. BoB treats it as a failure of
that screen: it shows its own screen for that request, as in section 7. The screens hide their window after
sending it. The program is not stopped: later screens are shown as usual.

## 6. close and timeout (BoB to the screens)

```
{"id":17,"close":true,"reason":"timeout"}
```

BoB withdraws a screen it has opened. `reason` is one of `timeout` (the request's `timeout` ran out), `exit`
(BoB is quitting), `fallback` (BoB changed its mind, for example the game state moved on), `dialog` (slice 4: the map dialog this screen stands for was closed in the game, or BoB replaced it with another screen: it is not a failure, and BoB shows nothing of its own after it). The screens hide the
window and answer `{"id":17,"closed":true}`; BoB does not wait for that line. After a `close` BoB shows its own
screen for that request (except for `exit`).

Timeout is measured by BoB from the moment it wrote the `screen` line, by its own clock. The screens never time a
screen out. When BoB exits it sends `{"bye":true}` and closes the socket; the screens, on any closed
connection, hide the window; started with `--once` they then exit (the launcher also stops them by pid).

## 7. error (either way)

```
{"id":17,"error":{"code":"bad_data","message":"messages is empty"}}
```

`id` is the request it answers, or absent for an error not about one request (hello, a line that did not parse).
`code` is one of:

| code | sent by | meaning |
|---|---|---|
| `protocol` | both | a line that is not JSON, not an object, or has no known kind; or a hello that is not first |
| `version` | screens | BoB's version is not supported |
| `too_long` | both | a line over 1 MiB |
| `bad_screen` | screens | the screen name is unknown, or not in the `screens` list |
| `bad_data` | screens | `data` is missing a required field or a field has the wrong type |
| `busy` | screens | a screen is already open |
| `bad_data` (slice 2) | screens | also: a directives row with a duplicate or missing `key`, `min > max`, a `value` outside the limits, a `choice` index outside `options`, or `editable` that disagrees with `mode` |
| `unsupported` | screens | an `event` message, or an `update` for a screen that is not `live` (section 9) |
| `bad_event` | BoB | an `event` whose `kind` or fields BoB does not know, or for an id that is not open (BoB ignores it and logs; no reply) |
| `bad_result` | BoB | a `result` with an action not allowed for that screen |
| `internal` | both | anything else; `message` says what |

`message` is a short English sentence for the log. After an `error` about a request, that request is finished:
BoB shows its own screen for it. After `protocol`, `version` or `too_long` the sender closes the connection, and BoB
uses its own screens for the rest of the run. A closed socket at any time is the same: BoB shows its own screen for
a request that is open, and for every later one. BoB never retries a connection.

## 8. Reserved for later slices

Nothing is reserved any more: `update` and `event` are defined in section 9. (A screen that is not `live` still answers `update`
with `unsupported`, and the screens never send `event` for it.)

## 9. Slice 4: the map dialogs (non-modal screens, `update`, `event`)

The campaign map keeps running under these screens, as it does under the game's own map dialogs. Version stays 1: no slice 1 to 3
message changed; the four new screen names are capabilities (section 2), and `update` and `event` are used only for screens that
BoB opens with `"live":true`.

### 9.1 live screens

```
{"id":31,"screen":"squadlist","live":true,"data":{...}}
```

`live` (bool, optional, default false) marks a non-modal screen. A live request carries no `timeout`; the screens never time it
out. A live screen is open until one of three things:

1. the player closes it: `{"id":31,"result":{"action":"close"}}` (the only action; Esc and pad B mean the same, they are never `cancel`);
2. BoB closes it because the map dialog would close (the toolbar button is pressed again, another map dialog is opened, the player
   leaves the map): `{"id":31,"close":true,"reason":"dialog"}`; the screens hide and answer `closed`;
3. the connection ends, as for every screen.

BoB sends the next request (for example the squadron details after a row of the list) only after it has closed the first one with
`close`, reason `dialog`. A live screen is never answered with `cancel`; if the screens cannot show it they send an `error`
(`bad_data`, `busy`) and BoB keeps the game's own dialog, which is on the map beneath anyway.

### 9.2 update (BoB to the screens)

```
{"id":31,"update":{...}}
```

`update` holds a complete new `data` object of the same screen (same fields as the opening `data`). BoB sends it:

- at once after every `event` it has applied (so a changed filter or readiness shows the new table or form), and
- while the screen is open when the shown data changed, at most twice a second (never an identical copy of the last one).

The screens replace their data and keep their place: the table keeps the sort column and direction, the filter and tab choice
follow BoB's values, the cursor stays on the same row `id` (or `key` in a form) if it still exists, else the nearest one; an open
dossier stays open while its row exists. An `update` for an id that is not open is ignored.

### 9.3 event (the screens to BoB)

```
{"id":31,"event":{"kind":"filter","key":"ac","value":1}}
```

`event.kind` is one of:

| kind | fields | meaning |
|---|---|---|
| `filter` | `key` (string), `value` (int: the option index) | a table filter was changed; BoB applies it through the dialog's own handler |
| `tab` | `index` (int) | a tab of a table was chosen (informational; the screens keep the tab themselves; BoB logs it) |
| `open` | `id` (int: the row's `id`) | the player opened a row of a table whose data has `"open":true` |
| `set` | `key` (string), `value` (int or bool: the option index, number or flag, as the form row's `json`) | a row of `squadrondetails` was changed |
| `action` | `key` (string, one of the table's `actions`), `id` (int: the cursor row's `id`) | a row button other than open (item 29: the Target List's Authorize, the Mission Folder's and the Hostiles List's buttons, 9.10 and 9.11; Load/Save, 9.15; the RAF bases' Tote board and airfield dossier, 9.6); BoB runs the game's own button for that row. The screens send it only when the row's `acts` allow the key, and an action with a `confirm` question only on its second press (9.15) |
| `command` | `key` (string, one of the screen's `commands`) | item 40: a command of the map menu (9.16), from its row (Enter, A, a click) or its Alt letter; BoB presses the toolbar's own button. The menu usually gives way to the screen the command opens |
| `point` | `x`, `y` (int: picture pixels, clamped to the picture) | PLANMAP-1217: the map overview (9.37): centre the map there |
| `button` | `key` (string, one of the screen's `buttons`) | item 29 sprint 3: a button of the whole screen, not of a row (9.16: the strip's tape buttons; 9.5: the squadron details' Squadron diary and Airfield; item 40 sprint 3: the dossier's buttons, 9.18, and `gamewin`, 9.8 and 9.15); BoB presses the game's own button. The screen stays open |

BoB applies an event immediately (inside the frame in which it reads it) and answers with an `update` (every kind but `tab`;
`open` is answered with a `close` and the next screen). An event is never answered with `result`. The screens apply a change to their
own picture at once (so the screen feels immediate) and let the next `update` correct it.

**A screen beneath another (item 40 sprint 3, BoB's BOB-SCREENS-STACK-1).** When BoB opens a live screen while another live screen
is open and that screen's game dialog stays open (a dossier from the Mission Folder's Intell, the squadron details from a dossier), it
closes the first one (reason `dialog`) and opens it again, as a new request with its current data, once the second one has ended. The
screens see two ordinary requests; nothing changes on their side.

### 9.4 squadlist (RAF order of battle) and geschwaderlist (Luftwaffe)

One table with filters. `data`:

| field | type | meaning |
|---|---|---|
| `side` | string | `raf` for `squadlist`, `lw` for `geschwaderlist` |
| `title` | string | heading, for example `RAF squadrons` |
| `date` | string, optional | the campaign date |
| `intro` | string, optional | one line under the table |
| `open` | bool | true: a row can be opened (`event` `open`); both screens send true |
| `filters` | [object], 0 to 8 | `key` (string a-z 0-9 _), `label` (string), `options` ([string], 2 to 64), `value` (int, the chosen option index) |
| `tabs` | [object], exactly 1 | `name` (string, empty), `columns`, `rows` as below |
| `tabs[].columns` | [object], 1 to 10 | `key` (string), `label` (string), `num` (bool: sort and compare as numbers; the cells hold an integer, possibly in brackets) |
| `tabs[].rows` | [object], 0 to 400 | `id` (int, unique), `cells` ([string], exactly one per column) |

`squadlist` columns, in order: `squadron`, `type`, `base`, `category`, `state`, `aircraft` (num), `pilots` (num). Filters:
`ac` (aircraft type), `group`, `min_ac`, `min_pilots`, `category` (the game's own spinners, the option index is what the game's
handler takes). Row `id` is the squadron's index in the game's squadron table.

`geschwaderlist` columns: `geschwader`, `gruppe`, `type`, `base`, `category`, `state`, `aircraft` (num), `pilots` (num). Filters:
`flotte`, `geschwader`, `min_ac`, `min_pilots`, `category`. Row `id` is the Gruppe's index in the game's Gruppe table.

Sorting is done by the screens (by the cells, text compared case-insensitively, `num` columns as numbers); BoB's row order is the
game's own. The player sorts with the pad: the header row is a cursor stop, Left/Right choose a column, A sorts by it (again: reverses).

### 9.5 squadrondetails

Opened by BoB after an `open` event of a list (live, section 9.1), for one squadron (RAF) or Gruppe (Luftwaffe). `data` is the form
of section 3.4 (slice 2: `sections` with `rows` of kind `num`, `choice`, `bool`, `info`; the same limits and key rules), plus:

| field | type | meaning |
|---|---|---|
| `side` | string | `raf` or `lw` |
| `title` | string | the squadron's name, for example `32 Squadron` |
| `date`, `intro` | string, optional | as for the directives |
| `editable` | bool | true when the readiness, group and move rows can be changed (RAF); false: every row is read only (Luftwaffe) |

Rows: section `Squadron` (all `info` rows, which carry a `label` and `text` and no `key`; short so that the form fits one screen), in this order: `leader` (the leader's name and morale, `Sqn Ldr J. Worrall, morale high`), `morale` (the squadron's), `aircraft` (type, ready, and with those
being repaired: `Hurricane, 14 ready (17 with repairs)`), `base`, `pilots` (`18 pilots, category A`). Section `Orders` (RAF only): first an `info` row `Current readiness` (the state the squadron is in now), then `readiness` (`choice`: the options the
game's readiness combo offers in this state, or `info` when it offers one), `group` (`choice`: 10, 11, 12 or 13 Group, the
browsing group for the move), `move` (`choice`: `Select airfield` first, then the airfields of that group that can take the
squadron; `info` when none can). A change sends `set` with the row's key: `readiness` (the option index, applied through the game's
readiness handler), `group` (the index; BoB rebuilds `move`'s options for that group), `move` (the index; applied as the
game's move handler does, `0` does nothing). `update` follows each.

Item 29 sprint 3 (FIX-BOB-SQDTL-DOSSIER-1): `buttons` (9.16) `sqdiary` and `airfield`, the dialog's own Squadron and Airfield buttons:
`sqdiary` opens the squadron's diary (the game's window), `airfield` moves the map to the squadron's base and, on the Luftwaffe side,
opens the base's dossier (the game's window; on the RAF side the game's button only moves the map).

### 9.6 bases (RAF BasesLuftflotte, Luftwaffe LuftFlotte)

Read-only tabs of tables; a row opens its dossier in the screens (a second level, back with Esc or B). `data` has `side`, `title`,
`date`, `intro` as above, `open` false, `filters` empty, and:

| field | type | meaning |
|---|---|---|
| `tabs` | [object], 1 to 8 | `name` (string, the tab title: RAF `10 Group`, `11 Group`, `12 Group`, `13 Group`; Luftwaffe `Jagd`, `Stuka`, `Zerstorer`, `Kampf`), `columns`, `rows` |
| `tabs[].rows[]` | object | as in 9.4 and `detail` ([string], 0 to 40 lines: the dossier text of this row) |
| `tab` | int, optional | the tab to show first (default 0) |

RAF columns: `sector`, `airfield`, `squadrons` (num: `n/max`), `aircraft` (num: total available), `pilots` (num). Luftwaffe columns:
`geschwader`, `flotte`, `gruppen` (the Gruppen's available aircraft, for example `34, 31, (28)`), `aircraft` (num), `type`. The first `detail` line is the dossier's title; the others
list the squadrons based there (RAF) or the Gruppen with aircraft, pilots and state (Luftwaffe). An `update` replaces all of it.

Item 29 sprint 3 (FIX-BOB-BASES-TOTE-1): the RAF screen has `actions` `tote` (the row's sector's Tote board) and `afdossier` (the
airfield's dossier), both the game's own windows, opened as a click on the sector or the airfield in the game's group list does.

### 9.7 weather (item 29: the weather box, bottom row 4th icon)

Opened by BoB beside the game's weather box (CWeather, WEATHER.CPP), live, read only: one tab, columns `item`, `value`; `open` false;
no filters. The rows are the values the box shows, worked out by the box's own code (`bobWeatherValues`), each with what it is:
`Conditions`, `Temperature, C`, `Pressure, mb`, and one `Cloud base, layer N (cover)` row per cloud layer, N = 1 to 3 (`4700ft (4/8)`, or `None`; FIX-BOB-WEATHER-PLAIN-2: the rows were all called `Cloud base (cover)`): the rows the
installed game's box has. (Its labels come from the shipped string table, which names regions under those ids; BoB now labels them,
BOB-WEATHER-LABELS-1. The source's wind and gust values have no row in the installed box and are not sent.) Row `id` is the value's index
(0 to 5). BoB sends `update` only when a value changes. Close: the box closes too.

### 9.8 logbook (item 29: the pilot's Log Book, bottom row 6th icon)

Opened beside the game's Log Book (PilotLogBook, PLTLOGBK.CPP), live: one tab, columns `date`, `hour`, `aircraft`, `duty`, `remarks`,
`claims` (num), one row per flight of the player, in the book's order; row `id` is the book's row number (1 = the first flight); `open` true.
`intro` names the pilot (`Pilot: <name>. ...`). `open` runs the book's own row click: the flight's combat report opens in the game's own
window (the title bar's COMBATREPORT dialog); the Log Book and the plain screen stay, and an `update` follows. The pilot's name can be
changed only in the game's own Log Book (the plain screen says so). Item 40 sprint 3: with BoB's plain map (`BOB_PLAIN_MAP`, the game's map
dialogs hidden; on by default) the data has `buttons` `[{"key":"gamewin"}]`: Show the game's window, which shows the hidden Log Book (its name box) while
the plain screen stays open. Load/Save (9.15) has the same button, for a save name of one's own.

### 9.9 targetlist (item 29: the Target List, Luftwaffe, or the Asset List, RAF; bottom row 7th icon)

Opened beside the game's list (CAuthorise over six CSupply pages, AUTHOR.CPP and SUPPLY.CPP), live: six tabs in the game's order
(`Airfields`, `Docks`, `RDF`, `Convoys`, `London`, `Factories`; the names are the game's), columns `target` (`Targets` or `Assets`),
`type`, `status`, the rows in the game's order (priority, then position); row `id` is the target's UniqueID; `open` true; and

| field | type | meaning |
|---|---|---|
| `actions` | [object], optional | the row buttons BoB offers now besides open: `key` (`authorize`), `label`. The Luftwaffe list offers `authorize` except in a bad-weather period (the game's page hides its Authorize button then); the RAF list none |

`open` is the page's Details: BoB zooms the map to the target, opens its dossier, and closes the list (and the screen, reason `dialog`).
`action` `authorize` is the page's Authorize: BoB plans a raid on the target with the player's attack profile; when that works it closes the
list and opens the mission folder (the screen is closed, reason `dialog`); when no aircraft are free the game's own warning box says so and
the list stays.

### 9.10 missionfolder (item 29 sprint 2: the Mission Folder, both sides; bottom row 8th icon)

Opened by BoB beside the game's folder (LWMissionFolder, LWMSSFR.CPP; RAFMissionFolder, RAFMSSFR.CPP), live: one tab whose rows are the
game's list rows, filled by the list's own code (so every cell the game's list shows is here, in its order); row `id` N is the list's row
N; `open` true. Columns, Luftwaffe: `raid`, `size` (num), `type`, `takeoff`, `tot`, `status`, `target`, `raf` (num; `RTB` when the folder
opened for aircraft that cannot take off), `tally` (`+kills -losses`; `Cancel` in that case). RAF: `order`, `squadron` (`name (aircraft)`),
`status`, `tally`, `objective` (`raid (size)` or the patrol's place), `raidstatus`, `target`, `targetstatus` (the game's ninth, unlabelled
spacer column is left out). The game's ticks are filters with options `Hidden`, `Shown` (Luftwaffe: `strike`, `escort`, `sweep`, `recon`,
`planned`, `active`, `complete`; RAF: `planned`, `outgoing`, `engaging`, `incoming`, `landed`, `patrols`, `intercepts`); BoB applies a
`filter` event by pressing the tick's own button.

| field | type | meaning |
|---|---|---|
| `actions` | [object] | the folder's buttons: `key`, `label`. Luftwaffe: `frag`, `intell`, `route`, `task`, `delete`, `gruppe`; RAF: `frag`, `intell`, `route`, `task`, `revector`, `delete`, `rtb`, `squadron` (the game's Task button reads Revector, and Delete reads RTB, once the squadron is airborne) |
| `tabs[].rows[].acts` | [string], optional | the keys of `actions` this row allows, as the game enables its buttons once the row is chosen (Luftwaffe: Task and Delete while planned, Frag while airborne up to landing; RAF: Task or Revector up to the target area, Delete or RTB until refuelling, Frag while airborne). Absent: all |

`open` is the list's own row click: the raid (Luftwaffe) or squadron (RAF) is chosen and shown on the map. `action` first chooses the row the
same way, then presses the folder's button: Delete deletes the whole raid, RTB calls the squadron home (both done in the game, then an
`update`); Intell, Route, Task, Revector, Frag and Gruppe/Squadron open the game's own windows (the screen's hint says so). An action the
game's button would not allow for that row is refused by BoB (logged).

### 9.11 hostiles (item 29 sprint 2: the Hostiles List, RAF; bottom row 9th icon)

Opened beside the game's list (HostilesList, HOSTILES.CPP), live, as 9.10: the game's list rows by its own fill code, row `id` N = the
list's row N, `open` true. Columns `raid`, `size` (num), `type`, `escort`, `alt` (num), `status`, `damage` (the target's damage, a picture in
the game's list, here in words: Undamaged, Light Damage, ...), `target`, `out`, `cmbt`, `in` (num: the game's three aircraft counts, under
the game's own column titles), `tally`. Filters (`Hidden`/`Shown`): `forming`, `incoming`, `attarget`, `outgoing`, `noresponse`, `responses`,
`engaged`. `actions`: `respond` (Authorize: the planned response to the raid, then the mission folder), `patrol` (Assign patrol: the nearest
patrol is sent; the game's own box says when there is none), `intell` (the target's dossier, game's window; offered when the raid has a
target), `missionfolder` (the answering squadrons in the mission folder; offered when a squadron answers the raid: the game draws the button
dim otherwise). `open` chooses the raid and shows it on the map.

### 9.12 acalloc (item 29 sprint 2: Aircraft Allocation, both sides; bottom row 1st icon)

A live form (as `squadrondetails`, 9.5: `editable` true, changes go out as `set`), beside the game's dialog (AircraftAllocation,
ACALLOC.CPP). One section per aircraft type the dialog shows, titled with the type; its rows: `recipient_N` (choice: the Gruppe or squadron
that receives the new aircraft, the names of the dialog's combo in its order; up to 64 options), `Airfield` (info), `Ready (total)` (info),
`required_N` (num: the aircraft required, 0 to 44 Luftwaffe, 0 to 27 RAF), `ETA` (info: the next aircraft's time, with `(the next day)` or
`(the day after next)` where the game colours it amber or red), `Rate per week` (info). N is the dialog's line (0 to 4). With no line (the
game shows "production paused") one info row says so. BoB applies `required_N` through the spinner's own handler, and `recipient_N` by the
combo's list.

### 9.13 review (item 29 sprint 2: the Review, both sides; bottom row 5th icon)

Opened beside the game's Review (LWReviewTop, RAFReviewTop), live, read only: five tabs (`Strength`, `Aircraft`, `Targets` or `Assets`,
`Claims`, `Enemy`, the game's names), each the list of that page filled by the page's own code; columns `c0` (the row names) and `c1`... (num),
labelled with the page's own header row; `open` false; no filters. BoB works the values out again at most every 5 seconds.

### 9.14 mapfilter (item 29 sprint 2: the map filter, both sides; top row 5th icon)

A live form beside the game's map filter (MapFiltersTop over MapFiltersTarget and MapFiltersRaids / MapFiltersRaidsLW), `editable` true.
Sections: the Targets (Assets) page's ticks: `operational`, `damaged`, `destroyed` (at least one stays ticked, as the game's buttons keep it),
`convoys`, `airfields` (all), `af_fighter`, `af_bomber`, `af_coastal`, `defences` (all), `flak`, `balloons`, `rdf` (all), `ch`, `chl`, `docks`
(all), `dock_civ`, `dock_naval`, `factories` (all), `f_fighter`, `f_bomber`, `f_other`, `oil`, `power`, `navpoints` (all), `city`, `town`,
`villages`, `lighthouses`; the Aircraft page's ticks (RAF: `raf_routes` (all), `lwarrows`, `rafintercepts`, `rafpatrols`; Luftwaffe:
`lw_routes` (all), `sweeps`, `bombers`, `targetlines`) and `plots` (choice: the raid plot style). A group tick (all) is ticked when all its
members are; setting it sets or clears them all, as the game's group buttons do. BoB redraws the map on every change and the game's page
shows the new ticks.

### 9.15 loadsave (item 29 sprint 3: Load/Save, both sides; top row 6th icon)

Opened beside the game's Load/Save (CFiling over its Save and Load pages, FILING.CPP and LOAD.CPP), live: one tab, columns `name`, `saved`
(the time the file was written, `YYYY-MM-DD HH:MM`); `open` false. Row `id` 0 is a new save: its name is made by BoB from the side, the
campaign day and month and the time (`Luftwaffe 24 August 0930`, `RAF 24 August 0930`; a number is added when the name is taken; the plain
screens have no text box, and the game's own Save page keeps its name box), `saved` reads `(new save)`, `acts` `save`. Rows 1 to N are the
saves of the player's side the game's own pages list (the same search, in the player's folder), newest first, `acts` `load`, `overwrite`.

| field | type | meaning |
|---|---|---|
| `actions` | [object] | `load`, `save`, `overwrite`; an action may carry `confirm` (string): the question the screens show on its first press (`{row}` is replaced by the row's first cell); only a second press of the same button on the same row sends the event, and any other key (Esc too) drops the question and keeps the screen |

`save` and `load` are the dialog's own OK with that file (the save goes where the game's Save writes, the player's folder); `overwrite`
writes over the file as the game's OK does once its "are you sure" box is answered Yes (the plain screen asked). The game's dialog then
closes, and the screen with it (reason `dialog`).

### 9.16 strip (item 29 sprint 3: the bottom-left panel; both sides)

The message list, the clock and the tape buttons of the map's bottom-left panel (TeleType, TitleBar). Live, read only. BoB opens it by
itself while the map is up and no other plain screen is open; it **gives way**: when BoB opens any other screen it closes the strip first
(reason `dialog`) and opens the strip again after that screen has ended. When the player closes it (Esc), BoB leaves it closed until
another plain screen has been open.

`date` is the clock as the game's own box shows it, and the speed: `24 August 1940 09:23 x20, fast forward` (`paused`, `normal speed`,
`fast forward`). One tab, columns `time`, `message`, `place` (the titles are the game's), one row per message the game keeps (up to 256),
newest first; row `id` is the message's slot in the game's buffer; `open` true: the message opens in the game's own window, as a click on
its line does. BoB sends `update` when a message arrives or the clock or speed changes (at most twice a second).

| field | type | meaning |
|---|---|---|
| `buttons` | [object] | the screen's buttons (9.3 `button`), each `{"key": ...}` (a label may be given; the screens name them in the game's words): `pause`, `play`, `fastforward`, `timecontrol` |

The game's tape has four buttons, and the strip has the same four: Pause, Play, Fast forward (the campaign chooses the speed: faster with
no raid about, slower with raids; it drops back to play at the events named in the time controls, so it runs to the next event) and Time
controls (the game's own window where those speeds and events are set). There is no separate "fastest" in the game.

**Item 40 sprint 1: the map menu.** The strip is the plain window's home screen and its menu (`title` "Map menu"). It has two tabs:
**Commands** (columns `command`, `keys`, `opens`; one row per command of the map's two icon rows, the player's side only) and **Messages**
(as above; a message row's `id` is its slot, below 256). `tab` is the tab the player chose last: BoB keeps it from the `tab` event and sends it
back in every update and the next opening. `buttons` as above (the clock stays in `date`).

| field | type | meaning |
|---|---|---|
| `commands` | [object] | `{"key", "mn", "id"}`: the command's key (sent back in the event `command`), its Alt letter (one ASCII letter, not one of the screen's buttons: O, P, L, F, T, C) and the `id` of its row in the Commands tab (BoB uses 1000 and up). Keys, letters and rows are unique. Only the `strip` has commands |

Opening a command row, or its Alt letter from either tab, sends `{"kind":"command","key":...}`; the screens send `open` for message rows
only. The commands (key: Luftwaffe / RAF label, letter): `acalloc` Aircraft allocation A, `bases` Luftwaffe / RAF resources R, `unitlist`
Geschwader / Squadron list U, `weather` W, `review` V, `logbook` Log book K, `targetlist` Target / Asset list G, `missionfolder` M,
`hostiles` Hostiles list H (RAF only), `mapfilter` I, `loadsave` Load or save S, `zoomlevel` Z, `togglezoom` Zoom in or out N,
`directives` Directives pop-up D (the column `opens` says on or off), `thumbnail` Map overview (the telephone icon) B, `replay` Replay, or
Ready room in a multiplayer game, E (PLANMAP-1217: `thumbnail` opens the plain map overview, 9.37). A command whose game window has a plain screen opens that screen in place of the menu; the others
open the game's window (or act on the map) and the menu stays. With BoB's plain map (`BOB_PLAIN_MAP`, on by default since item 40 sprint 3; `BOB_PLAIN_MAP=0` brings back the icon rows) the menu opens again at once when the player
closes it (the icon rows are hidden then).

**Where the window goes (item 40).** The screens put modal screens (sections 3 to 8) full screen on the seat's monitor, as before. The
live map screens (this menu and every map dialog's screen) go full screen on the menu monitor, `--menu-screen N` (or
`BOB_SCREENS_MENU_SCREEN`), when it is given and is not the seat's monitor; else into a window beside the map (a third of the monitor
wide, at its right edge; a Wayland compositor places it itself). The launcher gives `--menu-screen` with one player at the computer and
a second monitor: the first monitor in the lobby's order that is not the seat's.

**Opening the menu again (item 40 sprint 2).** With `BOB_PLAIN_MAP=0`, a menu the player closed (Esc, Close, the pad's B) stays closed
until another plain screen has been open. The player opens it again with M on the map (BoB's window), or with the pad's Start while the
screens show nothing: the screens then send one line with no `id`:

```
{"menu":{}}
```

The screens send it only after the hellos and only while no screen is open (a screen that is open owns the pad's Start). BoB opens the menu
at its next map tick when the map is showing and ignores the line anywhere else (in a flight, on a picture screen). The menu's text line
says both ways.

**The simple campaign view (CAMPUI-1, BoB's default with the plain map; `BOB_CAMP_SIMPLE=0` is the old layout).** The menu no longer
opens by itself: the map's band carries big Pause, 1x, 2x, 4x, 8x, Fly and More controls, and More (M, the pad's Start, the band's button)
opens and closes the menu. Choosing a command or a message in it, or closing it, goes back to the map. Between screens the screens also
send the pad's A, X, LB and RB, with a `key`:

```
{"menu":{"key":"fly"}}      A: the offer's Fly (only while a take-over offer stands)
{"menu":{"key":"pause"}}    X: pause, again: resume
{"menu":{"key":"slower"}}   LB: one step down (8x, 4x, 2x, 1x, paused)
{"menu":{"key":"faster"}}   RB: one step up
```

BoB takes them only on the simple campaign map; elsewhere they are ignored. An older BoB reads any `menu` line as the pad's Start.

### 9.17 zoomlevel (item 40 sprint 1: the Zoom Level box, both sides; top row 2nd icon)

Opened beside the game's Zoom Level box (ZoomLevel, ZOOMLEVL.CPP), live, a form like `mapfilter` (9.14): `editable` true, one section,
rows `defaultzoom` and `secondzoom` (choices of the box's sixteen zoom factors, `0.25` to `100.00`, as its spinners list them) and an
info row with the map's zoom now. A `set` is the spinner's own handler (it sets that zoom and redraws the map at it) and moves the game's
spinner to the same value. The Zoom in or out command switches the map between the two.

### 9.18 dossier (item 40 sprint 3: the dossier of a place, both sides)

A live form (as 9.5: `editable` true) beside the game's dossier. BoB opens it whenever the game opens a dossier: a click on a target,
airfield or place on the map, the Target List's Details, the Hostiles List's and the Mission Folder's Intell, a squadron's Airfield. Two
kinds, told apart by their rows:

- a **target dossier** (the game's Dossier: a General and a Damage page). Section `General`: info rows `Name`, `Type`, `AAA`, `Balloon`,
  `Production` (aircraft factories, as the game shows it), `Status`, then the missions on the place (`Missions`, one row each, the first
  labelled) or `Notes` (reconnaissance required). Section `Damage` (absent when the game's dossier has no Damage page: a Luftwaffe target
  whose reconnaissance is out of date): `element` (choice: the page's element combo, `name:    damaged/total`) and an info row per element
  of the chosen one (its damage state). `buttons`, the dossier's own, only those the game shows now: `centre`, `zoom`, then `photo`
  (the 3D view of the place, a graphic screen BoB keeps) or `reconn` (a reconnaissance raid), then `raid` (Luftwaffe: Authorize, a raid on
  the place, then the mission folder) or `patrolhere` (RAF: Patrol); on a Luftwaffe airfield of the Luftwaffe side `fighters` and
  `bombers` (the Gruppen based there: their plain squadron details, 9.5).
- an **RAF airfield dossier** (the game's AirfieldDossier). Section `General`: `Sector Ops`, `Repair Facilities`, `Refuelling`, `Field`,
  `Staff Buildings`, `Maximum Squadrons`, `Spitfire Squadrons`, `Hurricane Squadrons`, the missions. Section `Damage` as above. Section
  `Squadrons`: an info row per squadron based there and `squadron` (choice: `Choose a squadron`, then the squadrons); choosing one opens
  its plain squadron details (9.5), and the dossier opens again when they are closed. `buttons`: `centre`, `photo`, `patrolhere`.

`set` `element` is the element combo's handler (the list follows, the map marks the element); `set` `squadron` opens the details. A button
is the dossier's own button, pressed as a click on it. Close closes the game's dossier.

### 9.19 route (item 40 sprint 3: the Route window, both sides)

A live table beside the game's Route window (from the Mission Folder's Route): one tab per page of the window, in its order (Luftwaffe:
take-off, main route, strike, air cover, landing; RAF: take-off, main route, landing; the names are the game's), `tab` 1 (the main route,
as the game opens it). Each tab is the page's waypoint list filled by the page's own code: columns `c0` (`Waypoint`: the waypoint and the
Gruppe or squadron it applies to) and the game's `Location`, `Alt`, `ETA`, `Rel to ToT`. Row `id` is page index times 1000 plus the row
(1 = the first waypoint). `open` true: a row is the page's row click (the waypoint is chosen on the map and the game's waypoint window
opens; PLANMAP-1217: its plain `waypoint` form, 9.33). Changing the route is plain too: the row actions of 9.34. Close closes the
Route window.

### 9.20 takeover (item 40 sprint 3: the take-over offer, both sides)

A live form beside the game's "Take over?" offer (TakeOverOffered: a flight of the player's side is about to meet the enemy). Section
`Offer`: info rows `Message` (the offer's message as the dialog shows it) and `Time left` (the dialog's countdown; BoB updates it). `buttons`:
`pause` and `play` (the dialog's Pause and Normal time: the campaign clock) and `flyit` (Fly: the player takes the flight over; the frag and
the briefing follow, as the game's button). Close is the dialog's Cancel: the offer is declined. When the countdown ends the game declines
the offer itself and closes the screen (reason `dialog`).

### 9.21 timecontrol (CAMPWIN-1: the time controls window, both sides; the Map menu's Time controls button)

A live form like `zoomlevel` (9.17) with no game window behind it: the game's time controls (ControlTopLevel: its Accel and Fly pages) as
BoB's own state. Sections: "Fast forward speeds" (`nonraid`, `reconn`, `raid`, `dialog`: choices of the spinners' tables, `x1` to `x600`;
the note names the speed running now), "Back to normal time at" (`slow_<event>` bools), "Offer a flight at (any unit)" (`flyall_<event>`)
and "(the favourite unit)" (`flyfav_<event>`); events `raidforming` (slow only), `takeoff`, `coast`, `smallengagement`, `largeengagement`,
`groundattack`, `losses`, `landing`. A `set` follows the pages' rules (a faster situation is never slower than a calmer one) and counts at
once. CAMPWIN-2: section "Favourite unit" holds the Fly page's combos as choices (RAF `fav_group`, `fav_ac`, `fav_squadron`; Luftwaffe
`fav_flotte`, `fav_type`, `fav_geschwader`, `fav_gruppe`; a list with one entry is an info row); a `set` runs the combo's own rule
(OnTextChanged*) and the update brings the narrowed lists. The button `favourite` (the game's window) is gone.

### 9.22 message (CAMPWIN-1: a message of the Map menu's Messages tab)

A live form opened by a Messages row (`open`), in place of the game's message window: the message's title (the form's title), `Time`,
`Place` and `Text` info rows; button `details` when the message names a raid, flight or place (the window's Details: the raid's Hostiles
List or Mission Folder, or the place's dossier). Closing it brings the Map menu back. The Messages tab's filters (`cat_flight`,
`cat_engagement`, `cat_spotting`, `cat_targetstatus`, `cat_management`: Shown / Hidden) are the window's category ticks.

### 9.23 msgbox (CAMPWIN-2: the game's message boxes, both sides)

A modal form (not live) in place of the game's message box (RDialog::RMessageBox: "Are you sure?", "Insufficient aircraft available",
the bad-weather and quit questions, bingo fuel, ...). BoB raises it inside the game's own modal loop, so the game waits for the
answer exactly as for its box. `data`: `side`, `title` (the box's title), `text` (its message), optional `date`, and `buttons`: 1 to 3
objects `{"key": "b0"|"b1"|"b2", "label": "<the game's word>"}`, the box's button index (a box may leave one out: "Yes" "Cancel" is
`b1` `b2`). Optional `default` (PO 12-15): the key of the button the cursor starts on (the pre-flight "Flying ..." question names `b0`,
Fly, its way on); without it the cursor starts on the last button (a stray Enter does not quit or overwrite).
The answer is `result` with `action` the chosen key, or `esc` (Esc or B: the game's Esc, the box's "do nothing" answer).
Game's own screen (`cancel`), an error or the timeout: the game shows its own box. A live screen that was open waits beneath it (9.3)
and opens again after the answer.
PLAINONLY-1217: with plain screens only (the suite: BOB_SCREENS_REQUIRED=1) the game never shows its own box: a cancel or an
unanswered box is asked again, a box with no button gets one `b2` "OK". The same screen is the engine's plain page question: a game
page no other plain screen holds for 2 s (`PLAIN_PAGE_GENERIC` in the engine's log) is asked with the page's own items as `buttons`,
up to ten, keys `b0` to `b9` in the page's order; the answer runs that item; `esc` asks again.

### 9.24 diary (CAMPWIN-2: the squadron diary, both sides; the squadron details' Squadron diary button)

A live table (read-only) in place of the game's diary window (RAFDiary / LWDiary with their list and details pages). Filters: the
window's combos (RAF `group`, `squadron`; Luftwaffe as the window has them); a `filter` event runs the combo's own handler. One tab: a
row per sortie as the window's list shows it, newest first; each row's `detail` is the details page for that sortie (place and height,
result, the aircraft launched, damaged and lost, what was seen and claimed by type, the other units of the raid). Next / Prev of the
window are the list's Up / Down. Closing the screen closes the window.

### 9.25 tote (CAMPWIN-2: a sector's Tote board, RAF; the bases' Tote board action)

A live table (read-only) in place of the game's Tote board picture (ToteSector): the sector's squadrons as the board shows them:
`squadron`, `aircraft` (num), `pilots` (num), `state` (the readiness the board's lights show, in words), `ready` (num: the aircraft the
board's bar shows as able to fly). Refreshed while open, as the board is. Closing the screen closes the board.

### 9.26 task and taskunits (CAMPWIN-3: the Task window of a flight or raid, both sides; the Mission Folder's Task)

`task` is a live form in place of the game's Task window (RAF: Summary, Hurricanes, Spitfires; Luftwaffe: Summary, Bombers, Escort
attached / free / return), one section per page: the pages' own choices (RAF `type`, `size`, `hurr_target`, `hurr_method`, `spit_target`,
`spit_method`; Luftwaffe `btype`, `bombers`, `ftype`, `fighters`, `attached`, `detached`, `bomb_unit`, `bomb_method`, and per escort page
`esc0_` / `esc1_` / `esc2_` + `formation`, `unit`, `tick1`..`tick6` (the six positions, labelled as the page labels them), `strafe`), with
the allocation, totals and each page's units as info rows. A `set` runs the control's own handler; the update brings every page as the
game recomputed it. Button `units` opens `taskunits`; closing `task` is the window's tick (the choices are kept in the directives).
`taskunits` is a live table, one tab per page with units (Unit, Target, Status as the page's list has them, its "Next available" row
included); the row action `pick` (label "Pick") runs the page's own row click: PLANMAP-1217: the plain `unitpick` opens (9.35) in place of
the game's unit window, or for "Next available" the squadron is completed as the game does. PLANMAP-1217: the row action `picktarget`
(label "Choose the target"; Luftwaffe pages, on the rows whose `acts` allow it) is the row's target column click: the plain `targetpick`
opens (9.36). Both send `{"kind":"action","key":...,"id":N}`.

### 9.27 textentry and the `text` row (CAMPWIN-3: names typed on the plain screens)

A form row may be of kind `text`: `{"key", "label", "kind": "text", "value": "<the text>", "max": <1 to 64, default 31>}`. A or Enter on
it starts typing: the keyboard types at the caret (Backspace and Delete remove), and on a pad Up and Down change the letter before the
caret through A-Z, a-z, 0-9 and space, Left and Right move the caret, Right at the end makes room for one more letter. A or Enter again
finishes (trailing spaces dropped) and a live form sends `set` with the string as `value`; Esc or B puts the old text back. The text is
kept across BoB's updates while it is being typed.

`textentry` is a live form with one `text` row, `name`, opened by the screen button `rename` of `logbook` (the pilot's name: BoB runs the
Log Book's own name box handler) and `savename` of `loadsave` (a save under a name of one's own: BoB saves through the dialog's own OK,
asking its own "Are you sure?" when the name is taken). The Log Book and Load/Save no longer need `gamewin` (still accepted).

### 9.28 CAMPWIN-4: no way back to the game's window; the debrief's Report and Diary

The screens no longer offer "Game's own screen". B or Esc on a decision screen still sends `cancel`; BoB then asks the same screen
again (a new id) instead of showing its own window, and a live screen open under a decision screen waits beneath it. Requests no
longer time out into the game's window unless BoB is started with BOB_SCREENS_TIMEOUT. `debrief` and `campdebrief` take two optional
flags: `report: true` (the page's Report tab: the action `report`; BoB opens `textentry` with the `text` row `report`, the General
Report, kept through the report's own save) and `diarytab: true` (the Diary tab: the action `diary`; BoB opens the `diary` table of the
player's unit). Either comes back to the debrief when closed. While any plain screen is up over one of the game's full-screen pages,
the game's window shows a plain cover, not the page.

### 9.29 CAMPWIN-6: the briefing's Return to Player, and the short "Flying" question

`briefing` takes an optional `return: true`: the page's Return to Player (the action `return`; BoB runs the page's own handler and sends
the briefing again with the player's unit and seat selected). When the flight offers one unit only, BoB asks a short `msgbox` first
("Flying <unit>, as <seat>": Fly / Choose the seat / Back); Choose the seat opens the full `briefing`.

### 9.30 flight (CAMPWIN-5: a raid or flight clicked on the map)

A click on a raid or flight marker of the campaign map opens the live form `flight`: the title is the raid's or flight's name, a section
`Raid` or `Flight` of `info` rows from the game's own data (side; the unit, for the player's own side; aircraft; number; the raid's
size; height; heading; task; target; status), then a section `Fly in this flight` with one `info` row: "You may fly it", or "You cannot
fly it" and why in plain words. The rule is the game's: a flight of the player's own side, its package between take-off and landing (the
Mission Folder's Frag) and its squadron too (the briefing's list); pilot and commander campaigns alike. Screen buttons (9.16): `flyflight`
"Fly in this flight", only when it may be flown (BoB does what the take-over's Fly does: the frag, then `msgbox` "Flying ..." or
`briefing`); `msnfolder` or `hostlist`, the game's own click action on that marker (the Mission Folder, or the Hostiles List for a
Luftwaffe raid on the RAF side). The screens start on the first button; B or Esc closes it (back to the map). A click on another marker
while it is open sends an update for that marker.

### 9.31 seats (BOB-MP-2: the multiplayer seat list, every player)

Opened, live, beside the multiplayer briefing page (the game's own unit list, pilot buttons and Unassign stay beneath it as the fallback),
on the host's and on every guest's screens. A table with one tab `Seats`: one row per seat a human may fly in this game, on both sides,
in the game's order (RAF first). Quick mission: every unit of both sides with fighters or the Ju 87 (bombers stay closed). Campaign:
every flight of the day in the air (between take-off and landing) of the host's side, and of the other side those that meet the host's
flight (the raid it intercepts, the interception of its raid): humans meet as opponents only in the same action (PO 12-14); a flight
still to take off is one row whose `pilot` is "not yet (takes off later)". Columns: `side` (RAF, Luftwaffe), `unit`, `aircraft`, `duty`,
(campaign) `target`, `seat` (Leader, No. 2, ...), `pilot` ("free", "You (name)", another player's name, "not yet ..."). Row `id` N is
the seat's place in that list. `open` is false; `intro` says the player's seat and what to do.

`actions`: `take` (Take this seat: on a free seat) and `leave` (Leave this seat: on the player's own); a row's `acts` allow them only
there. A take on the other side, or in another flight of the campaign, changes the player's side (and the flight its briefing page shows)
first; the host grants every seat as the pilot button's own request does, so a seat taken a moment earlier by another player is refused
and the list's next update shows its holder. Screen button (9.16): `flynow` (Fly), the host's only: the page's own Fly, which starts the
flight once every player has a seat. BoB sends an update whenever a seat changes hands (at most twice a second); the screen closes
(reason `dialog`) when the page closes (back to the Ready Room, or the flight starts).

### 9.32 seats as the whole Ready Room (BOB-MPSCREENS-1214)

PO 12-14 ("multiplayer SUN is showing old screen from bob"): in a multiplayer game the plain screens replace every page of the game's
own, so the seat list carries what the game's Ready Room page did. With the developer switch BOB_MP_OLD_PAGES=1 BoB sends the list of
9.31 unchanged.

* The Seats tab has a `callsign` column (the unit's call sign, as the page's Callsign column; `-` when the unit has none).
* Tab `Players`: one row per player in the game (`player`: the name, "(you)" for this player, ", host" for the host; `side`;
  `aircraft`: the aircraft of the seat held, or `-` (SUNMP-1221); `seat`: the unit and seat held, or `-`; `state`: "ready" (at the seat list with a seat), "choosing a seat", "on the way to the seat list",
  "flying", "joining the flight", "reading the debrief", "on the campaign map"), then one row per pilot the suite said will play
  (BOB_MP_EXPECT, BOB_MP_EXPECT_NET) who is not in the game yet ("not in the game yet"). Row ids 1000 and up, 1100 and up.
* Tab `Chat`: the game's chat, oldest first, at most 60 rows (`from`, `text`); row ids 2000 and up.
* Screen buttons (9.16): `flynow` (host only), `chat` (Chat: BoB opens `textentry` with the `text` row `chat`; a `set` sends
  the line to every player and the seat list opens again), `mine` (Return to player: the screens put the cursor on the Seats row whose
  pilot is "You (...)" and send the button; BoB runs the page's own Return to Player too), `unassign` (Unassign me, only while the player
  holds a seat; as the row action `leave`, so the screens show one of the two: on the player's own row, Leave this seat), `leavegame` (Leave the game: BoB asks a `msgbox`, Leave the game / Stay; Leave ends the
  session for this player and the game exits to the launcher; for the host the game ends for everyone).
* No Close button: Esc or B still answers `close`, and BoB opens the list again (the page beneath is never shown). The screens keep the
  tab the player chose across BoB's updates (the Chat and Players tabs change while they are read).
* The host's `flynow` when someone is not ready: BoB asks a `msgbox` "Not everyone is ready" (who, and why): `b0` "Fly when everyone is
  ready" (the flight starts by itself as soon as they are; the list's intro says who it waits for), `b1` "Fly without them" (only when
  everyone already in the game is ready and only expected pilots are missing: they fly in the host's next flight), `b2` Back.
* A guest who reaches the list while the host's flight is under way reads it in the intro, once a flight (no chat lines): it flies in
  the host's next flight, which starts from this list when the host presses Fly again. In a multiplayer quick mission the host's debrief
  OK goes back to the Ready Room (and so to this list) instead of ending the game.
* The lobby screen: while the player is in the game but not at the seat list (the game's Ready Room on its way to the list, a campaign
  guest waiting for the host's flight, the locker room and the session list while joining), BoB shows the same `seats` screen with no
  Seats tab: a title (`Ready Room`, `Multiplayer`), an intro saying what is happening, the Players and Chat tabs and the buttons `chat`
  and `leavegame`. It closes (reason `dialog`) when the seat list opens.
* Each pilot at one computer has screens of his own: the launcher starts one `bob_screens` per pilot there and gives copy N its socket as
  `BOB_SCREENS_SOCK_<N>` (sgw bob passes it to that copy as `BOB_SCREENS_SOCK`).

### 9.33 waypoint (PLANMAP-1217: the waypoint window of a route, both sides)

A live form (as 9.5: `editable` true) in place of the game's waypoint window, opened by a Route row (`open`, 9.19) or by a waypoint
clicked on the map. `title` names the waypoint; sections of rows as every live form (`choice`, `info`, `num`, `bool`, `text`): info rows
(the place, the unit it applies to, the time relative to the time over target) and the choices `alt` (the altitude) and `eta` (the time
over target); a `set` is the window's own control handler. Screen buttons (9.16), the waypoint window's own, each pressed as a click on it:
`prev` "Previous waypoint", `next` "Next waypoint", `insert` "Insert a waypoint after this one", `delete` "Delete this waypoint",
`centre` "Centre the map on it", `route` "Route" (back to the Route window, 9.19). A button sends `{"kind":"button","key":...}`; the
screen stays open and BoB answers with an `update` (or closes it and opens the next screen). Close closes the waypoint window.

### 9.34 route row actions (PLANMAP-1217: changing the route on the plain screens)

`route` (9.19, still one tab per page) has row actions (9.3 `action`), the Route window's own buttons run on that row's waypoint:
`wpinsert` "Insert after", `wpdelete` "Delete", `applyalt` "Apply this altitude to the whole route", `newdogleg` "New dog-leg",
`wpcentre` "Centre on the map". Each row's `acts` says which the game allows there (the take-off and the target cannot be deleted,
for example). An action sends `{"kind":"action","key":...,"id":N}`; BoB chooses the waypoint as the row click does, presses the button
and answers with an `update`. `open` stays the row click (the `waypoint` form).

### 9.35 unitpick (PLANMAP-1217: choosing a unit for a task, both sides)

A live table, one tab, `open` true, in place of the game's unit window (from the Task units' `pick`, 9.26): one row per unit the task
may take, as the window lists it. Opening a row (Enter, A, a click) sends `{"kind":"open","id":N}`: "choose this unit"; BoB runs the
window's own row double-click (the pick and OK) and closes the screen. Close (Esc, B; the button reads "Cancel") answers `close`: the
window's Cancel, the task keeps its unit.

### 9.36 targetpick (PLANMAP-1217: choosing a target or a raid, both sides)

A live table, `open` true, in place of the game's target choice (SelectTarget): from the Luftwaffe Task units' `picktarget` (9.26), and
for the RAF the Mission Folder's Revector of a flight in the air. Tab "Targets" (a ground target: name and distance from the unit's
current target) or "Raids" (raid, aircraft, number): what the map marks as choosable in that mode (the same tests as the map click),
sorted by name, at most 400. A Luftwaffe target with parts adds the tab "Parts of the target" (the dialog's own combo, row ids from
2001). Opening a row sends `{"kind":"open","id":N}`: BoB runs the dialog's own choice (RefreshData; for a part the combo's TextChanged
and Reset); the dialog closes and so does the screen (reason `dialog`). The target may also be clicked on the map while the screen is
open (the map is the game's): the dialog closes the same way. Close (Esc, B; the button reads "Cancel") answers `close`: the dialog's
Cancel.

### 9.37 thumbnail (PLANMAP-1217: the map overview, both sides; the map menu's command `thumbnail`)

A live screen in place of the game's map overview (the telephone icon). `data`:

```
{"side":"raf"|"lw","title":"Map overview","date":"...","intro":"...",
 "map":{"w":W,"h":H,"rgb":"<standard base64, with padding, of W*H*3 bytes: RGB, rows top to bottom>"},
 "view":{"x":X,"y":Y,"w":VW,"h":VH}}
```

`W` and `H` are 16 to 1024 each; `view` is the map window's visible area as a rectangle in picture pixels (it may reach past the
picture; without `view` no box is drawn). The screens show the picture scaled to fit (its aspect kept) with the view drawn as a 2 px red
outline. A click on the picture sends `{"kind":"point","x":PX,"y":PY}` in picture pixels (integers, clamped to the picture); the
arrows, the d-pad and the left stick move the box's centre by W/8 or H/8 and send the same `point` at once (the centre of the moved
box). A (Enter) sends the `point` of the box's centre as it is. BoB centres the map view there, as the overview's own click does, and
sends an `update` with the new `view`. An `update` may change the picture, the view or both; the screens decode the picture only when
`rgb` changed. Esc or B answers `close`.

### 9.38 pageform (PLANMAP-1217: a game page's own options, loads and campaign choices, both sides)

A live form for one of the game's own full-screen pages (preferences, load, the campaign choices), so the page itself is never shown.
`data` as every live form (`side`, `editable`, `title`, `date`, `intro`, up to 16 `sections` of up to 64 rows: `choice` with up to 64
options, `bool`, `num`, `text`, `info`), plus `buttons` as `msgbox`'s (9.23): `[{"key":"b0","label":"3D"}, ...]`, keys `b0` to `b9`
each at most once, the labels the engine's (the page's own items, in its order; none is allowed), and optional `default`, the key of
the button the cursor starts on (without it: the first row that changes, else the first button). A `set` (value: the option index,
the bool, the number or the string) is the page control's own handler. A button sends `{"kind":"button","key":"bN"}`: the page's own
item; it is an event, not a `result`, and the screen stays until BoB closes it (the item opened another page) or sends an `update`.
After the page's items BoB may add the page's own panel buttons (their own words, keys after the items', a button repeating an item's
words left out): such a button is its own Clicked. A row's `key` is `c<control id>_<panel>`; a `set` on a combo or spin button is its
TextChanged (a spin button's SpinCompleted after), on a list its Select (one data row of columns: the column; else the row). Esc or B
answers `close`: the page stays and the form comes again after 2 s (the game never shows the page). A page with nothing to set keeps
the plain page question (9.23), except the side-select page (its items have no words: RAF, Luftwaffe, Back). In the engine's log:
`PLAIN_PAGE_FORM <page>: ... key=label ...`.
