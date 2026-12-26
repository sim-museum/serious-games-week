# The week menu's pictures

The seven day tiles of the Serious Games Week calendar (`crates/sgw/ui/menu.slint`, `DayArt`). Monday, Wednesday, Thursday
and Friday are vector paths drawn in the `.slint` file itself. Tuesday, Saturday and Sunday are PNG files in
`crates/sgw/ui/art/`, made offline by the scripts below. Nothing runs at play time: `@image-url` embeds the PNGs in the
`sgw` binary (`sgw.exe` on Windows), so a new picture ships with a rebuilt `sgw`/`sgw.exe`. No file is staged beside it.

Run the commands from `crates/sgw/`. They need Python 3 with numpy, scipy and Pillow, and numba for the disc.
The suite's icon is made here too (below).

| Day | File | Made by |
|-----|------|---------|
| Tue Ultimate | `ui/art/ultimate.png` | `tools/disc_art.py` (PO 12-18: a white disc thrown as a hammer) |
| Sat Sim Racing | `ui/art/cars/55-gordini.png` | racer_view `icon_car_dump` + `tools/week_art.py car nodriver=1` (PO 12-18) |
| Sun Flight Sim | `ui/art/flight.png` | `tools/plane_art.py` (PO 12-18: a Hurricane fighter) |

## Tuesday: a white flying disc, thrown as a hammer

```
python3 tools/disc_art.py ui/art/ultimate.png
```

PO 12-18: a 175 g Ultimate disc, white (`colour=0.80,0.80,0.77`), late in a hammer throw: upside down, its hollow 22
degrees open to the eye, rolled 32 degrees, so the rim's edge and the underside both show. It sits on the calendar's
paper with no backdrop. A soft shadow on the paper below it and a slightly darker silhouette edge make the white plastic
read on the light page. The disc carries no brand, logo or text. The underside is smooth (the PO: no pocket, nothing
pressed into it). A neutral printed emblem (a seven-point star in a ring) is on the top, which this pose hides.

The shape, in millimetres: 273 across and 32 deep (height/diameter 0.117), a thin 2.1 mm shell. The flight plate is
nearly flat (2.2 mm of dome), with a shallow recessed ring where it meets the shoulder. The shoulder rolls over into a tall,
slightly convex outer rim (about two thirds of the depth). The rim curls under into a rounded lip, 5 mm thick, that turns
inward. There are eight fine flight rings on the shoulder. `dump=1` writes the section as CSV. The section is built from
lines, arcs and an offset for the inside. It is resampled to about 1200 cones and turned about the axis (an exact surface
of revolution, so it has no facets at any size). It is ray traced on the CPU with numba: the light of a sky and grass
(one sample a ray, occlusion-tested), a sun with soft self-shadows, a GGX highlight with Fresnel, a glossy reflection, and
light through the thin plastic. The cones are culled 12 at a time against the ray. It renders 2720 px square (size=680,
ss=4, 32 rays a pixel) and is box-filtered down. It is deterministic and takes about 45 s on 32 cores (`size=320 ss=2 spp=12`
for a quick look). `bg=1` puts it on a sky-and-grass photograph instead (the superseded 12-18 draft). The poses the PO
looked at: `open=150 roll=35 sun=-0.2,-0.6,0.75`, `open=155 roll=-35 sun=-0.45,0.55,0.70`, and
`open=158 roll=32 sun=-0.2,-0.6,0.75` (the PO's pick, the tile).

## Saturday: the racer's Gordini

The tile shows only the car and the game's name (PO 12-18): the pale blue 1955 Gordini T16, number 38 (the PO's
choice), drawn from the 1955 set's `brm` graphics folder (the 1955 set has no car called BRM). PO 12-18 had several of
the racer's cars made to choose from in Global settings; PO 12-19 removed that choice. The tile always shows this
picture, the only car picture embedded in `sgw`; the other eleven are gone from the tree (the recipe below makes any of
them again). A `~/.config/sgw/week_racing_picture` left by the 12-18 version is ignored. There is no driver in the car
(PO 12-18): `nodriver=1` leaves the figure out by its textures (helmet,
face, suit, arms, hands, neck, knees, and the 1967 cars' driver body and shoulders), and `only=driver` draws those parts
alone, to check. The framing still counts the figure, so the picture is the same as with the driver, less the driver.
PO 12-18 also asked to "smooth the nose a little": `smooth=0.30` shades the front 30% of the car (not the wheels) with
smoothed vertex normals (faces within 40 degrees of each other at a corner, area weighted). The geometry, the view and
the rest of the car stay as they were.

```
for each car (key: a 1955 slot 55s0..55s8, or a 1967 name: Lotus BRM Ferrari Brabham Eagle Honda):
  cargo run --release -p racer_view --example icon_car_dump -- <SAT/jrpkg/data/gamedata> <key> /tmp/car
  python3 tools/week_art.py car /tmp/car ui/art/cars/<name>.png size=512 line=0 crease=0.8 cstrength=0.35 sat=1 \
      gamma=1 amb=0.45 paper=0 spec=0.35 shin=25 blur=0 azim=-38 elev=12 fov=24 steer=0 tilt=0 nodriver=1 smooth=0.30 \
      light=0.35,-0.55,0.75
```

PO 12-21 (item 8): the car points down and to the right. The picture is not flipped: the camera and the light are mirrored
(`azim=-38` instead of 38, the light's sideways part negated), so the car is seen from its right-hand side, and the number
38 and the lettering read the right way round. The size (467 x 266) and the tile line (`tile_align.py`: the same k and
centre) are unchanged. `azim=38` with the default light gives the earlier picture, pointing down and to the left.

(Set `RACER_VIEW_CACHE` to a scratch folder to keep the dump's unpacked car out of `~/.cache`.) The view is
three-quarter front, level, with the wheels straight. PO 12-17's complaint ("the side panels are falling off") was the
earlier 1955 red car seen dead ahead: its pannier tanks stand out between the wheels on struts, as on the real car. From
three-quarters they read as part of the body. The drawing is two-sided, so no face is culled; the picture shows no
hole or loose panel.

## The suite's icon

```
python3 tools/icon_art.py ui/art/icon                  the chosen design (its name in ui/art/icon/DESIGN)
python3 tools/icon_art.py ui/art/icon <out dir>        all six designs and contact.png, for choosing
```

PO 12-18: the desktop icon people click to start the games, drawn from the week menu. There are six designs (`sheet`,
`week`, `grid`, `disc`, `app`, `seven`; see the script's header). The one that ships is named in `ui/art/icon/DESIGN`
(`seven`, the PO's choice of 12-18: a 7 in the menu's own type, Noto Sans Bold like its dates, under a red heading). Each size (16, 24, 32, 48, 64, 128 and 256) is drawn on its own, with fewer and bolder parts
when small. From 48 px the white disc and the Gordini are the menu's own pictures. `SeriousGamesWeek.ico` holds all seven
sizes (the 256 one PNG-compressed). `sgw.rc` and `win_icon.rs` put it into sgw.exe, racer_launcher.exe and racer.exe
(MinGW windres, from their build.rs). The week window and the racer launcher's window use `sgw-128.png` as their window
icon. The AppImage's `sgw.png`/`.DirIcon` is `sgw-256.png`, and the Windows zip has `SeriousGamesWeek.ico` beside sgw.exe
and `Make desktop shortcut.cmd` (packaging/build_sgw_windows.sh). To switch: write another name into `DESIGN`, run the
first command, and rebuild.

## Sunday: a Hurricane fighter

```
python3 tools/plane_art.py ui/art/flight.png
```

PO 12-18: "a hurricane fighter" in place of the elliptical-winged fighter. The flight sim's own Hurricane (replaylab's
`hurricane.mesh`, 470 flat faces) is too coarse for a close-up, so the script models the type from its published
dimensions (span 12.19 m, length 9.58 m), smooth and high-polygon (about 120 000 triangles). It has a deep slab-sided
fuselage lofted from superellipse sections, the long Merlin cowling with exhaust stubs, the humped decking behind the
canopy, the ventral radiator, thick straight-tapered wings with squared, round-cornered tips and outer-panel dihedral, the
tail with its rounded fin, and a spinner with three stopped blades (so there is no blurred propeller disc, the pale blob
of the old picture). It is painted in the 1940 day-fighter scheme: dark green and dark earth above, sky below, roundels,
the fin flash, and the Sky spinner and tail band. PO 12-18: the colours are clean, saturated, sunlit renditions of the
real ones (a lively leaf green, a warm tan earth, a pale duck-egg sky; the look `leaf` of three on
out/tiles-1218/plane5/hurricane_colours_sheet.png), slightly glossy and unweathered, with light-blue glass under a warm
sun and a white sky, so it is cheerful on the paper. `look=bottle` or `look=sunny` gives the others. There are no codes
and no text. PO 12-18 (the choice from out/tiles-1218/plane6/hurricane_schemes_contact_sheet.png): the tile is the spring 1940
scheme (`look=a-bw`: the A pattern, port underside black and starboard white, the two-blade Watts propeller) from the
rear three-quarter, its propeller running: 36 passes with the blades turned are averaged into a translucent disc with
faint blade shapes, the black spinner in front (the command is at the top of tools/plane_art.py). It is drawn banking, three-quarter from above, on the paper with a
soft shadow and a darker edge like the disc. The renderer is a z-buffer with per-pixel normals, a soft shadow map from the
sun, sky light, and a GGX highlight with Fresnel. It takes a few seconds.

## One line, one size

PO 12-18: the seven pictures sit on one horizontal line and look about the same size. In menu.slint, `DayCell` puts
each picture's content centre (not its square's) on the centre of the picture area. It draws the square k times the
common size, where k gives every picture's content about the same geometric-mean size (0.70 of the square, k kept within
0.75 to 1.2). Nothing is stretched. `python3 tools/tile_align.py` measures the content boxes (the paths' extents, and a
PNG's opaque part without its soft shadow) and prints the three table lines. Run it again when a picture changes.
The Hurricane's spread wings and propeller leave most of its box empty, so it looked a bit small (PO 12-18): its k is
multiplied by 1.2 after the clamp (`visual` in tile_align.py), which keeps its wingspan inside the picture area.
Seen from behind it is long and low, so its k is also capped so that it is at most 0.95 of its square in width (`FIT`):
it stays inside the cell.

## Checking in the menu

`SGW_SHOT=<png> SGW_SHOT_SIZE=1920x1080 sgw` renders the menu off-screen with Slint's software renderer (no display) and
exits. `SGW_SHOT_SCALE=2` with `SGW_SHOT_SIZE=3840x2160` gives the 4K look. Run it with a scratch `HOME` so the player's
settings are not read.
