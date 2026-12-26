# bob_screens fixes

Named fixes in this crate (the BoB side has its PORT.md entry under the matching BOB-...-PLAIN name).

## FIX-BOB-DEBRIEF-ANALYSE-2 (SGW item 69, 2026-12-08)
PO 12-08 (every item on in the 18:00 pack): the bob_launcher row "Debrief: Analyse this fight (Replay Lab)" defaults to on and is always
passed on only when off (BOB_DEBRIEF_ANALYSE=0); BoB's own default is on too (RL-FIGHT-D5).

## FIX-BOB-DEBRIEF-ANALYSE-1 (SGW item 69, 2026-12-08)
"Analyse this fight" on the quick and the campaign debrief (PROTOCOL.md 3.3 and 3.8): optional `analyse` (bool) in the debrief data; when
true a button "Analyse this fight" (Alt+A, the pad's point grid reaches it) answers `analyse`, and `--auto --action` may answer it. BoB
(RL-FIGHT-D1, bob_live_replaylab.cpp) opens the Replay Lab window on the flight's recording with the fight analysis showing and sends the
debrief again with a `note`; the campaign debrief's info line now leads with that note. bob_launcher: Settings row "Debrief: Analyse this
fight (Replay Lab)", default off, started as BOB_DEBRIEF_ANALYSE=1 when on (with BOB_LIVE_REPLAYLAB, also for the multiplayer start).

## FIX-BOB-TAKEOVER-PLAIN-1 (SGW item 40 sprint 3, 2026-12-08)
New live form `takeover` (PROTOCOL.md 9.20): the take-over offer's message and countdown, Pause, Play and Fly (`flyit`: the intercept
offer's modal screen already has a `fly` button, and button keys share one namespace); Close declines. PROTOCOL.md 9.16 and 9.8: BoB's plain
map is on by default now (`BOB_PLAIN_MAP=0` restores the icon rows).

## FIX-BOB-DOSSIER-PLAIN-1, FIX-BOB-ROUTE-PLAIN-1, FIX-BOB-PLAIN-REVEAL-1 (SGW item 40 sprint 3, 2026-12-08)
New live form `dossier` (PROTOCOL.md 9.18): the target dossier and the RAF airfield dossier, the element choice and the squadron choice as
`set`, the dossier's own buttons (`centre`, `zoom`, `photo`, `reconn`, `fighters`, `raid`, `patrolhere`, `bombers`) as `button` events.
New live table `route` (9.19): a tab per page of the game's Route window, a row chooses its waypoint ("Open the waypoint"). The Log Book
and Load/Save may offer `gamewin`, "Show the game's window" (BoB shows its hidden dialog under BOB_PLAIN_MAP: the name boxes). Button
and action keys share one namespace in the screens, so the dossier's Patrol is `patrolhere` (the Hostiles List's action is `patrol`).

## FIX-BOB-MAPMENU-WAKE-1, FIX-BOB-REPLAYSTART-PLAIN-1, FIX-BOB-MAPSCALE-1 (SGW item 40 sprint 2, 2026-12-08)
The map menu, closed with Esc, opens again: with no screen shown the pad's Start sends `{"menu":{}}` (PROTOCOL.md 9.16; BoB also takes
M on its map). bob_launcher: the Replay screen lists the game's own .cam replays as "in the game" rows, started with BOB_START=replay
(no title screen; the game exits when the playback ends); Settings has "Graphics: campaign map drawn larger" (BoB's gfx_map_scale,
off / on / auto, default auto) and the settings file always says gfx_map_width=0 (the map at the desktop's size).

## FIX-BOB-MAPMENU-PLAIN-1, FIX-BOB-ZOOMLEVEL-PLAIN-1, FIX-BOB-MENU-PLACE-1 (SGW item 40 sprint 1, 2026-12-08)
The strip is the map menu (PROTOCOL.md 9.16): a Commands tab before the Messages tab; each command has an Alt letter (the Keys column) and
sends the event `command` from its row or its letter; message rows still send `open`. New live form `zoomlevel` (9.17). The map's live
screens go full screen on the menu monitor (`--menu-screen`, given by the launcher with one player and a second monitor), else into a
window beside the map; modal screens keep the seat's monitor (`app::place`, `launch::menu_screen`).

## FIX-BOB-LOADSAVE-PLAIN-1, FIX-BOB-STRIP-PLAIN-1 (SGW item 29 sprint 3, 2026-12-08)
New live tables `loadsave` and `strip` (PROTOCOL.md 9.15, 9.16). A table action may carry `confirm`: the first press shows the question,
the second sends the event, any other key (Esc too) drops it. Screen-wide buttons (`buttons`, event `button`) for the strip's tape buttons;
they stay with no rows. A table with no `open` (Load/Save, the RAF bases) now shows its row buttons too.

## FIX-BOB-SQDTL-DOSSIER-1, FIX-BOB-BASES-TOTE-1 (SGW item 29 sprint 3, 2026-12-08)
The squadron details offer the game's Squadron (diary) and Airfield buttons (`buttons`); the RAF bases offer Tote board and the game's
airfield dossier per row (`actions` `tote`, `afdossier`).

## FIX-BOB-WEATHER-PLAIN-2 (SGW item 29 sprint 2, 2026-12-08)
The weather screen's cloud rows were all called "Cloud base (cover)"; they are now "Cloud base, layer 1 (cover)" to "layer 3".

## FIX-BOB-MSNFOLDER-PLAIN-1, FIX-BOB-HOSTILES-PLAIN-1 (SGW item 29 sprint 2, 2026-12-08)
New live tables `missionfolder` and `hostiles` (PROTOCOL.md 9.10, 9.11): the game's list rows, its ticks as filters, and its buttons as row
actions. A row may carry `acts`, the actions it allows; the buttons follow the cursor row. Actions are checked per table. Alt letters
inside a label are shown in lower case (Re_v_ector) and match either case. Up to 12 columns per tab.

## FIX-BOB-ACALLOC-PLAIN-1, FIX-BOB-MAPFILTER-PLAIN-1 (SGW item 29 sprint 2, 2026-12-08)
`acalloc` and `mapfilter` are live forms like `squadrondetails` (PROTOCOL.md 9.12, 9.14): changes go out as `set` events. A choice row
may have up to 64 options (the RAF's Spitfire squadrons).

## FIX-BOB-REVIEW-PLAIN-1 (SGW item 29 sprint 2, 2026-12-08)
New live read-only table `review` with five tabs (PROTOCOL.md 9.13).
