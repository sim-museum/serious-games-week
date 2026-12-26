# Sim Racing: pit repairs, engine temperatures, aids, watching

The final defaults before the release, with the reasons (SATFINAL-1220, PO decisions of 12-20). The code holds the same
figures: `racer_race::pit` (repairs), `racer_phys::enginetemp` and `racer_session::session` (temperatures),
`racer_view::teamcockpit` (dials), `racer_game` (aids, watching).

## Pit repairs

PO: "do whatever is the best compromise between authenticity and playability".

Come to a stop in your own marked pit stall with damage, wait a second, and the crew repairs the damage (not fuel, not
tyres: the PO has not asked for those). The car is held; the HUD counts down ("Repairing: N s -- stay stopped"). The
throttle drives off at any time and the damage stays.

Period repairs took minutes. In 1955-1967 a crew beat out a bent nose or taped a panel in a minute or two, changed a
damaged wheel and checked the hub in two or three, and replaced a bent wishbone or steering arm in five to fifteen
minutes; a car that needed longer was retired. A race in the game lasts minutes, so the game scales that time by about
1/8. The repair time is `base + per_unit x damage`, capped. Damage is 0..5: four corners plus the engine; 1.0 is one corner
torn up.

| Setting | Base | Per damage unit | Cap | Scratch | Bent corner (0.5) | Corner torn up (1.0) | Two corners (2.0) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Realistic (default) | 10 s | 25 s | 90 s | 10 s | 22.5 s | 35 s | 60 s |
| Quick | 5 s | 10 s | 25 s | 5 s | 10 s | 15 s | 25 s |

Realistic is the compromise and the default: a careless driver pays for a crash, but a repair is still worth making in a
3-lap race. The 90 s cap is about 12 period minutes, the longest repair a team would make before retiring the car. Quick
is the PITBOX-1219 table, for short races and arcade play.

Where it is set: the launcher's Drive screen, "Pit repairs" (saved as `session/pit_repairs`); `racer --pit-repairs
quick|realistic`. In a network race the host's setting goes to every joiner with the race settings, and the waiting room
shows it on the Weather line ("dry, realistic pit repairs").

## Engine temperatures

* Cooper 1967 "OIL TEMP" dial (Smiths, 0..60, no unit): the art was read again. There is no unit and no x10 mark. Read
  as degrees C, a running engine's 90-110 C oil would sit past the 60 stop. Read as degrees F, 0..60 is below freezing. So
  the half-degree reading stays: 0..120 C.
* Vanwall 1955 oil dial: blurred, but readable enough to calibrate. Its centre (uv 0.691, 0.293) was measured on the art
  with a brightness scan round the tick ring. The tick radius (0.033 u) uses the same 0.85-of-face rule as the water
  dial beside it. The major ticks (degrees F) are 90 at -152, 140 at -111, 160 at -84, 180 at -42, 200 at +6, 220 at +56
  and 250 at +156. The needle now reads the model's oil temperature in degrees F, as the water dial does.
* Thermostat: the 1967 cars keep the wax thermostat. The 1955 cars have none (`EngineSpec::period55`): the period Grand
  Prix teams ran without one and blanked part of the radiator for the day's weather. Compared with the thermostat
  model, a 1955 car from cold takes about 150 s instead of 72 s to reach 70 C water. At race pace it settles about 2.5 C
  cooler, and it runs cold on a slow lap. The temperatures are shown only and do not change the car's motion, so this
  has no cost in play.
* Starts: practice starts cold (the car parked in its stall, at the air temperature), as before. Qualifying now starts
  warm (75 C water / 70 C oil for a 1967 car, 72 / 65 for a 1955 car): the crews ran the engines up before the timed
  session, and a cold engine in a short hot-lap session would only punish. The race starts warm after its warm-up lap,
  and a race after a qualifying is set warm again when the grid forms. There is no "cold start" option.

## Aids

No live aids strip or badges in Sim Racing: no "Aids in use" list under the label, and no tags after the names in the
standings. The aids are seen only after the race, in the race report's aids section, which is recorded per driver as
before. The waiting room keeps the host's rule ("Aids allowed").

## Watching a network race

With `racer --watch`, the speedometer, the rev counter, the dials and the HUD (POS, laps) show the car being followed (C
cycles the cars), not the watcher's own hidden car:

* Speed and steer come from the car's poses.
* Gear and revs come from the speed, as for a replay's computer car.
* Water and oil come from an engine model of the race's car set, driven by them. It is warm when C picks another car.
* POS and LAPS come from the standings. Incidents (INC) are not shown for another car.
* A person's gearbox mode is an aid, so it is not shown during the race. Computer cars show automatic.

A replay's POS is the followed car's place, worked out from the recorded laps and distances. A recording without them
shows no POS row (it used to show "POS 1/1").
