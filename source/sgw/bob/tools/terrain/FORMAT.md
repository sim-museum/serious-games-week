# Item 23 period terrain: file formats

Every item 23 output is a plain file with the format and units written down here, so any engine can read it: the
C++ view today, a Rust view later. The C++ hook only reads these files plus the game's own ground images. No terrain
data lives only in C++ code. The tools that write the files are in this directory. The files themselves are in the
pipeline directory: `$TERR_SCRATCH/pipeline/` when built; in the AppImage, `usr/share/bob/terrain/`.

## Common frame

- **Game world:** metres. `u` is east (the game's X) and `v` is north (the game's Z), both measured from the world's
  south-west corner. The world is 512 × 512 land blocks of 1310.72 m each (131072 cm).
- **Heights:** none of these files carries a height. Ground height stays the game's own, and an object's height is
  given above that ground.
- **Class legend:** one byte per pixel, defined in `terrlib.py` (`CLASSES`):

  | id | name | meaning |
  |---|---|---|
  | 0 | none | no source data: the game's own ground |
  | 1 | keep | the game's own ground on purpose (its airfields, streams, coast mismatch) |
  | 2 | sea | the game's own sea |
  | 3 | water | inland water from the map |
  | 4 | arable | arable field |
  | 5 | pasture | pasture or meadow |
  | 6 | woods | woods |
  | 7 | heath | heath or rough grazing |
  | 8 | orchard | orchard or garden |
  | 9 | village | village or scattered buildings |
  | 10 | town | town |
  | 11 | city | city |
  | 12 | marsh | marsh |
  | 13 | sand | sand, dunes or beach |
  | 14 | chalk | chalk (cliffs, from the game data) |
  | 15 | open | open land; classifier output only, never in a shipped raster |

  Classes 0, 1 and 2 mean "draw the game's own ground here".

## calib_all.txt: map to game calibration (calib_all.py)

`calib_all.txt` is text, one `key value...` per line; lines starting with `#` are comments.

- **Map frame:** `lat0 50.9` and `lon0 1.6` set a local equirectangular frame:
  - E = (lon − lon0) × 111320 × cos(lat0)
  - N = (lat − lat0) × 111132
  - E and N are in metres; lat and lon are WGS84 degrees.
- **Affine:** `A a b c d e f` gives
  - u = a·E + b·N + c
  - v = d·E + e·N + f
- **Optional quadratic:** `Q qu1 qu2 qu3 qv1 qv2 qv3` adds the following, where Es = E / 1e5 and Ns = N / 1e5:
  - to u: 1e5 × (qu1·Es² + qu2·Es·Ns + qu3·Ns²)
  - to v: the same with qv1, qv2, qv3
- **Residual warp:** each `W e n du dv wu wv` line is one control point. At (e, n) the game lies (du, dv) game metres off
  the affine, and wu, wv weigh the two axes. The warp at (E, N) is:
  - k_i = exp(−((E − e_i)² + (N − n_i)²) / (2 · 10000²))
  - du(E, N) = Σ k_i·wu_i·du_i / (0.25 + Σ k_i·wu_i)
  - dv(E, N) works the same way with the v terms.
  - The warp is added to u and v.
- **Inverse:** take the affine inverse, then 8 Newton steps using the affine's inverse matrix (`terrlib.Calib.uv2en`).

## BOBLUC1: the ground class raster (build_raster.py)

The file is `bobluc1.bin`, little-endian. It holds one class chunk per land block.

- **Header (64 bytes):**
  - `char magic[8] = "BOBLUC1\0"`
  - `u32 version = 1`, `u32 nx = 512`, `u32 nz = 512`, `u32 block_cm = 131072`
  - `u32 flags`: bit 0 set = pixels packed 4 bits, high nibble = western pixel; clear = one byte per pixel (what the
    tool writes)
  - `u32 index_off`, `u32 index_zlen`, `u32 data_off`
  - `u32 nclasses = 16`, `u32 res_lo = 128`, `u32 res_hi = 256`
  - `u32 reserved[3] = 0`
- **Index:** a zlib stream of `nx * nz` entries, with entry = `zb * nx + xb` (`xb` east, `zb` north). Each entry is
  8 bytes:
  - `u32 offset`, counted from `data_off`
  - `u32 w`: bits 0–23 = zlen, bits 24–27 = kind, bits 28–31 = class
- **Kinds:**
  - 0 = absent (the game's own ground)
  - 1 = uniform: the whole block is `class`, with no chunk
  - 2 = a `res_lo` chunk (10.24 m pixels)
  - 3 = a `res_hi` chunk (5.12 m pixels; used in the coastal and airfield bands)
- **Chunk:** a zlib stream of `res * res` class bytes, rows north first, columns west first. Pixel (i, j) of block
  (xb, zb) is centred at:
  - u = xb × 1310.72 + (i + 0.5) × 1310.72 / res
  - v = (zb + 1) × 1310.72 − (j + 0.5) × 1310.72 / res
- **Field mosaic:** already baked into the classes. Its reference is `fields.py` (a pure function of u, v, region shares
  in `fields_params.json`; 64-bit splitmix hash spelled out in the code) in case an engine wants the field ids
  themselves.

## class_textures.txt: class to game ground image (P1b)

`tools/terrain/class_textures.txt` is a text table that the hook reads at start. It holds:
- for each class 3–14 (15 optional), the game area type or types that draw it (the game's own ground images, 0–31);
- the field-mosaic regions and the England/continent line;
- a lat/lon fit, used only to place region borders.

Its header spells out the texel mapping and the per-field variant hash bit for bit (the splitmix64 of `fields.py`).

Its header also gives the settlement rules (TERRAIN-PG-TOWNS-1, PO 12-09: no painted buildings on the ground). Built-up
ground is the raster's village/town/city pixels, the game's raised settlement polygons (23, 25, 26), and the game's other
settlement polygons where the raster has no class (0-2). GROUND-1214 (PO 12-14, default): it is drawn PLAIN, the game's
midGrass image in the world mapping, with no painted streets, tint or garden lots (and town parks without paths): the
town is its 3-D buildings on plain ground, the streets show only by where they stand. With BOB_PERIOD_GROUND_STREETS=1
the 12-09 look comes back: the game's grass and garden images toned toward grey-green per block, with streets painted
on the 3-D buildings' own street frames (bobobj1.bin's building layer). Small isolated village/town/city groups of the raster (box at most 28 x 28
pixels of 5.12 m and fewer than 200 pixels: map lettering, lane specks, single farms) count as the land around them.
These are drawing rules: the raster file itself is unchanged. A 3-D building layer should use the same built-up rule.

Inland water (TERRAIN-PG-WATER-1): in a block where fewer than half of the raster pixels of the 3 x 3 blocks around it are
sea (class 2; uniform-sea and absent blocks count as sea), the game's own sea polygons (the Thames through London, river
mouths) are drawn as plain water; the open sea and the wide estuary keep the game's sea. Parks (TERRAIN-PG-PARKS-1): open
land in urban blocks is lawn with gravel paths. Promenade (TERRAIN-PG-PROM-1): built-up ground within 15 m of sea is pale
stone. All drawing rules, spelled out in the class_textures.txt header.

Hedgerow lines (TERRAIN-PG-HEDGES-1): a narrow dark-green line on every field edge of the mosaic, with gaps and
hedgerow-tree spots from a position hash (rule in the class_textures.txt header). It lies under the 3-D hedgerow trees,
which use the same field edges (BOBOBJ1 cell value 3).

Field surfaces (TERRAIN-PG-FIELDTEX-1, `BOB_PERIOD_GROUND_FIELDTEX`, default on): each arable or pasture field of the
mosaic is one surface chosen from its field hash and the raster class: ploughed (pink-brown or brown, furrows along the
field's own axis), stubble or golden wheat (fine rows, a lighter headland band round the edge), pasture (soft mottle, the
odd darker patch), hay/meadow (mown swathes) or green crop. Each texel takes one of 6 light levels of the surface colour
from smooth waves and value noise in the field's frame, dithered by a position hash. A drawing rule only (exact rule in
the class_textures.txt header); no data file changes.

The hook looks for it in the raster's directory unless `BOB_PERIOD_GROUND_TABLE` gives another path. If it is missing
or invalid, the game's own ground stays. A copy sits next to `bobluc1.bin` in the pipeline directory.

## roads.json: the period road layer (roads.py)

JSON with these keys:
- `format`: "roads1"
- `units`, `source`: text descriptions
- `km`: per source, the kilometres of main road, secondary road and bridge
- `lines`: a list of line objects

Each line has:
- `src`: "npe" (England) or "ign50" (France)
- `class`: "main" (English A roads) or "secondary" (English B roads and the cased French roads)
- `bridge`: true where the line crosses the game's own water (sea or stream). Bridge runs are separate lines.
- `pts`: [[u, v], ...] in game metres, rounded to 0.1 m, simplified to 2 m

Lines are cut at junctions and where the bridge flag changes. Ends that meet are within a few metres of each other.

## BOBRTE1: the map roads and keep zones per block (routes_bin.py, P2)

The file is `bobrte1.bin`, little-endian, written by `routes_bin.py ROADS.json KEEPZONES.json OUT.bin` from
`roads.json` (roads1) and `keepzones.json` (keep1). It ships next to `bobluc1.bin`; the game reads it only with
`BOB_PERIOD_ROUTES=1` and only in tiles that get the period ground. No JSON is read by the game.

- **Header (64 bytes):** `char magic[8] = "BOBRTE1\0"`, then `u32`: `version = 1`, `nx = 512`, `nz = 512`,
  `block_cm = 131072`, `unit = 16` (point units per texel), `mask_res = 64`, `nlines`, `npoints`, `nmasks`,
  `body_zlen`, `body_len`; 12 bytes zero.
- **Body:** one zlib stream of `body_len` bytes: the index, then the data.
- **Index:** `nx * nz` entries of 12 bytes, entry = `zb * nx + xb` (`xb` east, `zb` north, as BOBLUC1):
  `u32 line_off` (from the start of the data), `u16 nlines`, `u8 keep`, `u8 0`, `u32 mask_off` (from the start of the
  data; `0xFFFFFFFF` when there is none).
  - `keep`: 0 = no keep zone in the block, 1 = the whole block is inside keep zones, 2 = partly: a mask at `mask_off`.
- **Line (8 bytes + points):** `u8 class` (1 = main: English A roads; 2 = secondary: English B roads and the cased
  French roads), `u8 width` (the full strip width in quarter texels: 32 for main = the game's own road strip, 24 for
  secondary), `u8 flags` (bit 0 = bridge run), `u8 0`, `u16 npts`, `u16 0`, then `npts` pairs `i16 x, i16 y`.
  - x is east from the block's west edge, y is north from the block's south edge, in 1/16 texel (texel = 5.12 m,
    256 per block), so x / 16 and y / 16 are the game's tile coordinates (x, 256 − z).
  - A line is the part of a map line inside the block grown by 6 texels (cut by Liang–Barsky clipping), so a strip
    that overhangs a block edge is drawn in both tiles; points can be a little outside 0..4096.
- **Keep mask (512 bytes):** 64 × 64 cells of 4 × 4 texels (20.48 m), row 0 = the southern row; cell (c, r) is bit
  `r * 64 + c`, in byte `(r * 64 + c) >> 3`, least significant bit first. A set bit: the cell centre is inside a keep
  zone polygon (even-odd rule).
- **Built as:**
  - bridge runs longer than 500 m (`--max-bridge-m`) are dropped: they cross the game's sea where the game coast and
    the map coast disagree (42 runs, 41 km in the 12-08 data);
  - every map line is cut where it enters a keep zone (sampled every 2 m), so inside a zone only the game's own roads
    show;
  - the rest is clipped to the blocks as above and quantised; repeated points after rounding are dropped.
- **How the game uses it** (bob_period_maproads.h): in a period tile, outside keep zones and where the raster class is
  not 0, the game's own road and rail lines and widened road and rail polygons are left out; the map lines are drawn
  with the game's road strip at their width. Coast, cliff, airfield, river and stream routes stay the game's own.

## rivers.json: the period river layer (rivers.py)

JSON with these keys:
- `format`: "rivers1"
- `units`, `source`: text descriptions
- `km`: per source, the kilometres of river and stream, and `dense_dropped` (streams left out in dense ditch networks)
- `lines`: a list of line objects

Each line has:
- `src`: "npe" (England) or "ign50" (France)
- `class`: "river" (median ink width 14 m or more, or the line borders a water body too wide to be a line) or "stream"
- `width_m`: the median width of the map's water ink along the line, in metres (a map symbol width, not the true
  width; double-line rivers measure their outer width)
- `pts`: [[u, v], ...] in game metres, rounded to 0.1 m, simplified to 2 m

Lines are cut at junctions. Water wider than about 60 m (lakes, the sea tint, estuaries) is not in the file: it is water
in the class raster. Streams in dense ditch networks (over 0.012 m of line per m² in the 325 m box around them: marsh
drains, peat cuttings) are left out.

## BOBRIV1: the map rivers and keep zones per block (rivers_bin.py)

The file is `bobriv1.bin`, written by `rivers_bin.py RIVERS.json KEEPZONES.json OUT.bin` from `rivers.json` (rivers1)
and `keepzones.json` (keep1). It ships next to `bobluc1.bin`; the game reads it (bob_period_rivers.cpp) only in tiles
that get the period ground, unless `BOB_PERIOD_RIVERS=0`. No JSON is read by the game.

The layout is BOBRTE1's (above) with these differences:
- `magic` = `"BOBRIV1\0"`; `version` = 1.
- **Line:** `u8 class` 3 = river, 4 = stream; `u8 width` the full strip width in quarter texels: streams 24 (3/4 of
  the game's own river strip), rivers 32 (the game's strip, 8 texels) rising to 48 for map ink wider than 25 m
  (32 + 0.8 per metre over 25); `u8 flags` = 0.
- **Keep:** a set bit (or `keep` = 1 for the whole block) means the game keeps its own river lines there: the cell centre
  is inside a keep zone OR no map river line (any class) lies within 400 m (`--near-m`) of it, so a game river the map
  does not show is never removed. A block with no map river within 400 m and no mask has `keep` = 1; a block with a
  map river near every cell and no zone has `keep` = 0; otherwise `keep` = 2 and a mask. (BOBRTE1's mask holds the
  keep zones only.)
- **Built as:** lines under 150 m dropped; every line cut where it enters a keep zone (routes_bin.py's own cut, sampled
  every 2 m); the rest clipped to the blocks grown by 6 texels and quantised exactly as BOBRTE1.
- **How the game uses it** (bob_period_rivers.h): in a period tile with the game's Routes option on, where the keep
  mask is clear and the raster class is not 0, the game's own river and stream LINES (RT_MajorRiver, RT_MinorRiver,
  RT_Tributary) are left out and the map lines are drawn with the game's river strip (its BLENDMAP river band) at their
  width, under the map roads. The game's water polygons (sea, AT_stream, widened river polygons) always stay.

## Objects (towns, bridges, trees): planned

One JSON file per kind, `format` "objects1", with `units` as above. Each object will have:
## BOBOBJ1: the 3-D scenery placements (objects.py)

The file is `bobobj1.bin`, little-endian, written by `objects.py build`. It extends the planned `objects1` record with a
compact form for woods: one cell raster per block instead of one record per tree. The C++ reader is
`SRC/compat/bob_scenery.cpp`; it looks for the file next to `BOB_PERIOD_GROUND_FILE` unless `BOB_SCENERY_FILE` names it.

- **Header (64 bytes):** `char magic[8] = "BOBOBJ1\0"`, then `u32 version = 1`, `nx = 512`, `nz = 512`,
  `block_cm = 131072`, `cells = 64`, `index_off = 64`, `nobj`, `obj_off`, `flags` (bit 0: a building layer follows;
  bit 1: each block's building data starts with 16 street frames; bit 2: each block's tree data is zlib-compressed;
  bit 3 (P4b): building-layer value 13 marks orchard cells; bit 4 (SHORE-1214): building-layer value 14 marks the shore
  band),
  `index2_off` (the building layer's index, when flags bit 0), then 16 bytes of zeros.
- **Index:** `nx * nz` entries at `index_off`, entry = `zb * nx + xb`, each `u32 offset` (from the start of the file)
  and `u32 length` in bytes. Length 0: no cells in that block.
- **Cells:** 64 x 64 cells of 20.48 m per block, rows north first, columns west first; cell (i, j) of block (xb, zb) is
  centred at u = xb × 1310.72 + (i + 0.5) × 20.48, v = (zb + 1) × 1310.72 − (j + 0.5) × 20.48. Run-length coded:
  one byte per run, `value << 6 | (run − 1)`, runs of 1..64 cells along the rows, 4096 cells in all (with flags bit 2
  the block's bytes are a zlib stream of those runs). Values:
  - 0: nothing;
  - 1: **stand**, a tree clump in the game's own woods (AT_woods). The game's Trees option makes those polygons a
    solid 15 m block in the simulation (MIGLAND.CPP FindAltNType), so every game wood is covered, keep zones included
    (where the game itself drew its raised block). A cell is set when at least half of its four 10.24 m sub-pixels
    lie in a woods polygon (the polygons rasterised in stream order as `gamemap.raster_block` does);
  - 2: **copse**, a map wood (BOBLUC1 class 6, at least half the cell) where the game has none. Not solid, at most
    8 m tall (PO 12-08). Not in keep zones (keepzones.json `zones`), not where any of the cell's sub-pixels is the
    game's sea, stream, settlement (22-27, 31) or airfield, and not on a map road (roads.json lines drawn 1 cell wide);
  - **Tree clumps** (GROUND-1214, PO 12-14: trees in woods, clumps, hedgerows and gardens, never sprinkled over open
    land): the clump noise N_s of a cell is a value noise on the world cell grid (gx = 64 xb + i, gz = 64 zb + 63 - j,
    cell centres gx + 0.5, gz + 0.5), lattice every 4 cells: u01(mix(4 x0, 4 z0, s)) at the lattice points (x0, z0 =
    floor of the centre / 4), bilinear between them (objects.py clump_noise; fields.py mix and u01);
  - 2 on the sandy heath (raster classes 16-19, appended by the heath raster; at least half the cell; GROUND-1214): no field
    hedgerows; a **clump** cell where N_79 > 0.80 and u01(mix(xb, zb, j, i, 79)) < 0.7; same exclusions (and no keep zone);
    drawn as copse clumps (until 12-13: a lone tree on 4 % of the cells, value 3);
  - 2 in an **urban block** (GROUND-1214; the period ground's parks rule: at least 35 % of the BOBLUC1 pixels of the 3 x 3
    blocks round it are classes 9-11, a 128-pixel chunk's pixel counting 4) marks **park clumps** on its open land (classes
    4, 5, 7, 8 on at least half the cell, not on the game's water, settlement, airfield or woods sub-pixels): 45 % of the
    park's edge cells (u01(mix(xb, zb, j, i, 77)) < 0.45) within 3 cells of built-up ground (a cell with any BOBLUC1 9-11
    pixel or any game settlement sub-pixel, 22-27, 31; 8-neighbour growth), and, in the Greater London box (block centre in
    u 262-308 km, v 333-372 km), the inner cells within 8 cells of it where N_77 > 0.78 and that hash < 0.8; never in
    an airfield keep zone (keepzones.json zones of kind airfield), nor within 120 m of a target item; the park's open land
    gets no field hedgerows. (Until 12-13: in the Greater London box u 262-308 km, v 333-372 km, a lone tree on 60 % of
    every open-land edge cell and 18 % of the rest, keep zones included: the "mushrooms" over farmland and airfields.)
  - 3: **hedgerow** (P4 v3, PO 12-09): a cell on an edge of the period ground's field mosaic (the field ids of
    class_textures.txt / fields.py `field_ids` at the cell centre, with the region's field width and length, differing
    from the cell east or south of it) or beside a map road (roads.json, drawn 1 cell wide; the road's own cells
    excluded), in open land (raster classes 4, 5, 7, 8 on at least half the cell); not in keep zones, nor on the game's
    sea, stream, settlement, airfield or woods sub-pixels. A tree on 85 % of such cells: when
    `splitmix64(h) & 0xFF < 218` (h as below); top `8 × (0.72 + 0.28 r)` m (at most 8 m, not solid, like the copses),
    spread `20.48 × (0.45 + 0.15 r)` m. On half of those cells a second, smaller tree: `h3 = splitmix64(h XOR 0x4EDCE00000000000)`,
    when `h3 & 0xFF < 128`, at ((h3 >> 8) & 0xFFFF) / 65536 × 360 degrees, 5 + 5 × ((h3 >> 24) & 0xFF) / 255 m from the
    first; r2 = ((h3 >> 32) & 0xFF) / 255, top `8 × (0.62 + 0.30 r2)` m, spread `20.48 × (0.36 + 0.16 r2)` m. Hedgerow
    trees are single rounded crowns on a short trunk (the C++ reader's own tree shape).
- **Airfield ground** (GROUND-1214 b, PO 12-14: airfields completely clear): per airfield keep zone (keepzones.json zones of
  kind airfield), the game's own airfield grass and runways (area types 4 and 30 of game_atmap32.npz, 40.96 m pixels)
  in 8-connected pieces that touch the zone, within the zone's box grown by 800 m (so the aerodrome grass that runs on
  beyond the zone counts -- Croydon -- and ordinary grass of type 4 elsewhere does not); a 20.48 m cell is airfield ground
  when its 40.96 m pixel is. No building cell (1..12), orchard (13), copse, clump or hedgerow cell (2, 3) is set there;
  the game's own woods (value 1, solid in the simulation) stay. objects.py airfield_ground.
- **Hedgerow trees on the line** (GROUND-1214, reader switch BOB_SCENERY_HEDGESNAP, default on): a value-3 cell's tree
  stands on the field boundary the period ground paints: with F(u, v) the mosaic field at a point (class_textures.txt /
  fields.py field_ids with the region and border warp of the point), take the first of the east, south, west and north
  neighbour cell centres whose field differs from the cell centre's; along that direction, from the two points 6 m either
  side of the cell centre (across it), halve the 20.48 m step 7 times to the field change; the tree's line is through
  the two crossing points, its position their middle, moved ((h & 0xFFFF) / 65536 - 0.5) x 10 m along the line and
  ((h >> 16 & 0xFFFF) / 65536 - 0.5) x 0.8 m across. Cells with no such neighbour keep the rule below.
- **The instance rule** (what a reader draws for a cell, so every engine places the same trees):
  - `key = ((zb × 512 + xb) << 12) | (j × 64 + i)`, `h = splitmix64(key XOR 0x7EE5194000000000)`, where splitmix64
    is: `x += 0x9E3779B97F4A7C15; z = x; z = (z ^ (z >> 30)) × 0xBF58476D1CE4E5B9; z = (z ^ (z >> 27)) ×
    0x94D049BB133111EB; return z ^ (z >> 31)` (all 64-bit, wrapping);
  - position: the cell centre plus `((h & 0xFFFF) / 65536 − 0.5) × 0.5 × 20.48` m east and
    `(((h >> 16) & 0xFFFF) / 65536 − 0.5) × 0.5 × 20.48` m north;
  - turn: `((h >> 32) & 0xFFFF) / 65536 × 360` degrees, clockwise from north;
  - variant: `((h >> 48) & 0xFF) mod 3` (the reader's own clump shapes);
  - `r = ((h >> 56) & 0xFF) / 255`; stand: top `15 × (0.93 + 0.14 r)` m, spread `20.48 × (1 + 0.15 r)` m; copse:
    top `8 × (0.72 + 0.28 r)` m (never above 8 m), spread `20.48 × (0.9 + 0.2 r)` m;
  - the clump stands on the game's own drawn ground at its position (the reader takes the height from the game).
- **Objects:** `nobj` records of 32 bytes at `obj_off`: `u16 kind`, `u16 flags` (bit 0: solid, 0 for every object
  now; bit 1: a rail truss bridge, Hungerford; the reader draws side trusses instead of arches), `f32 u`, `f32 v` (m), `f32 heading_deg` (the long axis, clockwise from north), `f32 length_m`, `f32 width_m`,
  `f32 height_m`, `u32 src` (index into keepzones.json `targets`). Kinds:
  - 1 **bridge_deck**: the plain deck of a London target bridge whose game item has no shape (BritBridgeBAND,
    `Shape EMPTY`; PO 12-08, looks only). The game's drawn Thames does not pass through every bridge item, so the deck
    is put across the game's own water (AT_sea/AT_stream in `game_atmap32.npz`) nearest the item (within 820 m;
    the move is in `bobobj1.bin.stats.txt`), along the shortest crossing there, 20 m onto each bank; `height_m` is the
    deck top above the higher bank end's ground.
- **Building layer (P4 v3, 2026-12-09)** at `index2_off`: an index laid out as above. Per block (with flags bit 1) 32
  bytes of **street frames**, one pair per region of 16 x 16 cells (327.68 m; region r = rz × 4 + rx, rx east and rz
  north from the block's south-west corner): `angle` (degrees clockwise from north, 0..179; 255 = none) and `phase`
  (× 56 / 256 m); then 64 x 64 cells run-length coded as `value << 4 | (run − 1)` (runs of 1..16). The frame is the
  length-weighted main direction of the roads.json pieces (cut to at most 40 m, taken by their mid-points) in the
  region (doubled-angle mean), and the phase puts a street line through the pieces within 20 degrees of it (circular
  mean of their across-street offset modulo 56 m). A region with less than 60 m of road of its own takes the same
  doubled-angle mean over the 5 x 5 regions around it (else 9 x 9), phase 0; none (255) when that too holds less than 60 m. Cell values:
  the built-up ground exactly as the period ground's towns rule draws it (class_textures.txt TERRAIN-PG-TOWNS-1):
  - 4..7: the game's AT_denseTown polygons (any of the cell's four 10.24 m sub-pixels), 4 + the polygon's rotation
    bits; 8..11: AT_denseCity / AT_sparseCity likewise. Raise (LANDSCAP.CPP RaiseLookUp, by rotation): denseTown 6,
    9, 12, 15 m; denseCity and sparseCity 12, 15, 20, 25 m. With the buildings on, the reader has the game draw these
    polygons flat (the DRAW raise only; the simulation keeps its solid block);
  - 1 village, 2 town, 3 city: the raster's classes 9, 10, 11 after the speck rule of class_textures.txt (8-connected
    groups on the 5.12 m grid whose box is at most 28 x 28 pixels and that have fewer than 200 pixels are not
    built-up; groups labelled over the 3 x 3 blocks around), at least half the cell;
  - 12: the game's other settlement polygons (village 22, sparseTown 24, cityBase 27, urbanBuildup 31) where the
    raster's class is 0, 1 or 2, at least half the cell;
  - no building cell where any sub-pixel is the game's airfield, sea, stream or woods, in an airfield keep zone, or
    within 300 m (docks), 200 m (factory), 150 m (radar, historic) or 60 m (bridge) of a keepzones.json target item.
  - 13 (P4b, flags bit 3): an **orchard** cell, not built-up: at least half the cell BOBLUC1 orchard (classes 8, 19, 23),
    no tree-layer value on it, none of the game's water, airfield, settlement or woods sub-pixels, not in a keep zone or
    on a map road; GROUND-1214: only cells of some fully set 2 x 2 window of such cells (a morphological opening, as the
    copses), so no 1-cell specks or lines. Every building rule treats 13 as 0. Blocks with orchard cells but no building cell carry frames too.
- **Shore band** (SHORE-1214, PO 12-14: "there should never be 3-D objects on or very near the beach"; flags bit 4;
  `shore.py`, run by `objects.py build` on its output, or `shore.py band IN OUT`). The drawn shore of the period ground at
  5.12 m (the rule in `shore.py`'s head: SEA = the game's AT_sea polygons and the smooth shore's painted sea in coastal
  blocks, INLAND WATER = AT_sea / AT_stream elsewhere and raster class 3, SAND = raster class 13, the game's sand polygons
  under raster class 0..2 and the smooth shore's beach band, CHALK = raster class 14 and the game's chalk polygons under
  class 0..2). A 20.48 m cell is in the band when any of its 4 x 4 texels lies within 28 m of SEA, 24 m of SAND or CHALK,
  or 6 m of inland water; blocks that are all water get none. In the band the tree layer's copse, clump and hedgerow cells
  (2, 3) are cleared and the building layer is set to 14; the game's own woods (stand, value 1) stay (solid in the
  simulation). **Reader rule:** every building rule reads 14 as 0; after a block is placed, no instance is kept whose
  footprint touches a band cell of any block -- a building's middle and four corners (frontage along its ridge, depth
  across), a tree's middle and the four points of its crown's rim east, west, north and south -- except the stand
  clumps. So every building, farmstead, church, garden, street, hedgerow and orchard tree keeps at least ~25 m from the
  sea, ~20 m from beach sand and chalk and stands in no water. Harbour structures that belong at the water are not 3-D
  scenery of this file: the landmark piers, quays and harbour walls of `bobmrk1.txt`, the bridge decks (objects kind 1),
  the moored ships (`bobshp1.txt`) and the game's own items (targets) are the exceptions.
- **Hedgerow trees by boundary** (HEDGES-1214, PO 12-14: "many fields should have no trees on the boundary between
  fields, perhaps 25 % should"; reader switch BOB_SCENERY_HEDGESHARE, default 0.25, 1 = every boundary): a hedgerow
  cell's field f0 = the mosaic field at its middle (`pg_field | 1`, the period ground's `bob_pg_field_at`) and f1 = the
  field of the first of its east, south, west and north neighbour cells' middles that differs (0 when none: a road-side
  hedge, one boundary per field); with lo, hi the two in order, the boundary carries trees when
  `u01(splitmix64(splitmix64(lo XOR 0x4ED9E00000000000) XOR hi)) < 0.25` (u01(h) = (h >> 11) / 2^53). Every cell of a
  boundary that does not is bare (the painted hedge line only); the farmsteads still seed on all hedgerow cells. The
  period ground's painted hedgerow-tree spots follow the same choice. Measured over the whole map (`scndump.cpp`): 25.0 %
  of 7,405,400 boundaries carry trees.
- **The building rule** (version 3; PO 12-09: buildings are 3-D only, pitched roofs and chimneys, rows along the roads,
  terraces in towns). Per region with any building cell: θ = the frame's angle, or, with none,
  `(splitmix64(rkey XOR 0xB10C000000000000) & 0xFFFF) / 65536 × 180` degrees with phase 0, `rkey = ((zb × 512 + xb) << 4)
  | r`. Along-street unit vector e_a = (sin θ, cos θ) (east, north), across e_b = (cos θ, −sin θ); C = the region's
  centre. Streets are the lines b = 56 k + phase + shift_k (b, a measured from C along e_b, e_a), 4 m half-width,
  `hk = splitmix64(((rkey << 32) | ((k & 0xFFF) << 20)) XOR 0xB0B8000000000000)`, shift_k = (b(hk,0) − 0.5) × 8 m;
  cross streets every 112 m of a from offset_k = b(hk,1) × 112 m (no plot centre of a town or city within 6 m of
  a = offset_k + 112 m × integer). For k = −6..6, side s = 0, 1 (sgn −1, +1), plot n =
  −46..45 (plots of 5.5 m, a0 = (n + 0.5) × 5.5): the class comes from the cell under the nominal point (a0, 56 k +
  phase + shift_k + sgn × 11): value 1 village, 2 / 12 / 4..7 town, 3 / 8..11 city. `pk = (rkey << 32) | ((k & 0xFFF) << 20) |
  (s << 19)`, `hp = splitmix64((pk | (n & 0x7FFFF)) XOR 0xB0B5000000000000)`, b(x, i) = byte i of x / 255:
  - village: plots with n mod 3 = 0, present when b(hp, 0) < 0.62; centre a = (n + 1.5) × 5.5; frontage 7 + 2.5 b(hp,1),
    depth 7.5 + 2 b(hp,4), top 6.5 + 2 b(hp,5), setback 5 + 4 b(hp,6) m; a chimney when b(hp,7) < 0.85; turn
    jitter (b(hp,3) − 0.5) × 8 degrees;
  - town: terraces of varied length: per 10 plots (b10 = n div 10, o = n mod 10) `hB = splitmix64((pk | (b10 &
    0x7FFFF)) XOR 0xB0B7000000000000)`, g = 2 + hB mod 6; plots o = g and o = 9 stay open, so two runs (o < g: part 0;
    o > g: part 1; run = 2 b10 + part) of g and 8 − g houses; per run `hr = splitmix64((pk | (run & 0x7FFFF)) XOR
    0xB0B6000000000000)`, present when b(hr,0) < 0.93 (0.78 for value 12). A run of at least 3 plots becomes one
    hall (chapel, school, pub, warehouse) when b(hB,3) (part 0) or b(hB,7) (part 1) < 0.12: centred on the run, frontage (run plots × 5.5 − 1), depth 13 + 5 b(hB,4),
    top 10 + 4 b(hB,5), setback 4, no chimney, painted by hB. Otherwise each house: frontage 5.5 m, depth 8.5 + 1.5
    b(hr,1) (+ 2 on the raised values), top 7.5 + 1.5 b(hr,4) + 0.5 (b(hp,5) − 0.5), setback 2 + 2.5 b(hr,6); a chimney
    stack on its +a end; walls and roof by the run (hr); turn jitter (b(hr,7) − 0.5) × 3.4 degrees per run;
  - city: plots with n even and n mod 16 ≠ 14, present when b(hp,0) < 0.96; centre a = (n + 1) × 5.5; frontage 10.7,
    depth 15 + 4 b(hp,4) (+ 2 raised), top 11 + 5 b(hp,5), setback 2; gabled with a chimney when b(hp,1) < 0.55, else a hipped block (two stacks); turn jitter
    (b(hp,3) − 0.5) × 2.3 degrees;
  - the centre is C + a e_a + (56 k + phase + shift_k + sgn (4 + setback + depth / 2)) e_b; it must lie in the region (each plot
    belongs to one region), on a building cell, and none of its four corners on a zero cell;
  - on the raised values (4..11), ONLY while the simulation keeps its solid town block (BOB_TOWNS_SOLID=1; GROUND-1214
    made those polygons bare ground in the simulation, so by default the buildings there follow the ordinary rule), with
    the raise R of the cell's own polygon: R ≥ 9 m: a hipped block, top R + 1 + 2 b(hp,5); else top max(top, R + 1.5);
  - per street (village and town gabled houses, not on raised values, not halls): top × (0.85 + 0.35 b(hk,2)), depth ×
    (0.85 + 0.30 b(hk,3)): each street its own eave height and roof pitch;
  - map villages and towns (values 1, 2): top at most 8 m (PO 12-08);
  - turn: the frontage along e_a; the base: the game's bare ground at the centre, sunk 0.8 m;
  - paint: region London (u 276-298 km, v 343-359 km), England (the country line of class_textures.txt), else the
    continent; wall by b(x, 2), roof by b(x, 3), x = hr for terraces, hp otherwise:

    | region | walls (cumulative) | roofs (cumulative) |
    |---|---|---|
    | London | stock brick .50, red brick .80, render .95, dark brick 1 | slate .60, clay tile .90, weathered tile 1 |
    | England | red brick .55, render .75, dark brick/flint .85, whitewash .95, stock brick 1 | clay tile .55, slate .80, weathered tile 1 |
    | continent | whitewash .45, limestone .80, render .90, red brick 1 | slate .45, pantile .80, clay tile 1 |

    Colours (linear RGB; shaded ± 12 % by byte 6 of splitmix64(hp)): red brick .56 .30 .22, stock brick .64 .57 .43,
    render .80 .77 .68, whitewash .88 .86 .80, limestone .76 .72 .61, dark brick/flint .42 .33 .28; slate .29 .31 .35,
    clay tile .52 .27 .19, weathered tile .41 .30 .24, pantile .68 .38 .23.
- **London** (PO 12-09; the region's centre in u 276-298 km, v 343-359 km): towns are Georgian and Victorian terraces
  of 3-4 storeys: depth 10 + 2 b(hr,1), top 10.5 + 4 b(hr,4) + 0.4 (b(hp,5) − 0.5) m, a parapet and mansard with
  chimney rows on both party walls when b(hr,2) < 0.6 (else gabled); a town hall run becomes a long public building
  (depth + 5, top + 6 m, limestone, slate, parapet); city rows are parapet blocks when b(hp,1) < 0.7 (else gabled),
  top 13 + 6 b(hp,5) m; raised values with R >= 9 take the parapet block, top R + 1 + 3 b(hp,5). No 8 m cap there.
  Walls: stock brick .42, red brick .66, stucco/render .84, dark brick .90, whitewash .97, stone 1; roofs slate .75,
  clay tile .93, weathered tile 1 (cumulative).
- **Street blocks** (P4b, PO 12-09 refs 21-26; every region since P4B-4, squares and street trees in London only;
  reader switch BOB_SCENERY_GARDENS, default on, =0 gives the rule above). The strip between streets j and j + 1 (b_j = 56 j + phase + shift_j) has
  `hj = splitmix64(((rkey << 32) | ((j & 0xFFF) << 20)) XOR 0xB0BA000000000000)`, block length XL_j = 84 + 56 b(hj,2) m
  and cross streets (8 m wide) at a = xo_j + c XL_j, xo_j = b(hj,1) XL_j (c integer; block c runs from a = xo_j + c XL_j to
  the next). A row of street k side s belongs to strip k (s = 1) or k − 1 (s = 0) and uses that strip's cross streets.
  Town and city rows are continuous from corner to corner (no open plots, no missing runs; halls stay), no plot centre
  within 4 + 1 + frontage / 2 m of a cross street; London city rows are 12 + 3 b(hp,4) m deep. A block whose middle
  (a and b halfway) lies on a village cell (value 1) gets no end terraces and no garden trees. Per block
  `hb = splitmix64(hj XOR ((c & 0xFFFFF) × 0x9E3779B97F4A7C15))`:
  - **garden square** (London only) when b(hb,0) < 0.08: no building in the block (neither row nor end terrace); trees (tree mesh
    12..14) round its railings 3 m inside the kerbs every 8-10 m (spacing 8 + 2 b(hb,1)), 12 % left out, 9-12 m tall,
    7-10 m across, and three inside, 10-13 m, 9-12 m across;
  - otherwise **end terraces** close the block: at each end (c start and c + 1 start) a row of houses facing the cross
    street, frontage 5.5 m along e_b, depth 9 + 2 b(he,1), setback 1.5 + 1.5 b(he,2), top 10.5 + 4 b(he,4) m in London
    (elsewhere 7 + 1.5 b(he,4), gabled with a chimney, and the 8 m cap of map towns), parapet and mansard (London) when
    b(he,3) < 0.6, `he = splitmix64(hb XOR (e + 1) XOR 0xE4D0000000000000)` (e = 0 the start, 1 the
    end); they fill b from b_j + 20.5 to b_(j+1) − 20.5 (the deepest backs of the two rows) in whole 5.5 m plots, centred;
  - **garden trees** in the open middle: at a = c start + 16 + 12 i (to the block's end − 16), on 45 % of the spots,
    a jittered ±3 m, b anywhere between the row backs (2 m clear), 6.5-8.5 m tall, 5-8 m across.
  - **Street trees** (BOB_SCENERY_AVENUES, default on): 35 % of London streets (b(hk,4) < 0.35) carry plane trees on
    both pavements, 4.7 m from the street's line, every 11 + 2 b(hk,5) m, none within 9 m of a cross street, 10 % left
    out, 9-11.5 m tall, 6-8 m across; each moved (b(ht,5) − 0.5) × 4 m along the street, and when b(ht,6) < 0.125 a
    big mature plane, 11.5 + 1.5 b(ht,1) m tall, 8.5 + 1.5 b(ht,2) m across (P4B-5).
  - Every tree and building of this rule stands only on a building cell of its own region and keeps clear of a church
    yard and of excluded places, as the plots do.
  - **Open inner-block ground** (for a ground drawer that wants lawn there): within a built-up cell (not a village block), a point at
    (a, b) of its region's frame lies in strip j with b_j < b < b_(j+1) and block c. It is open garden ground when
    b_j + 20.5 < b < b_(j+1) − 20.5 and xo_j + c XL_j + 16 < a < xo_j + (c + 1) XL_j − 16 (behind both rows and both end
    terraces), and the whole block between its four kerbs (b_j + 4 < b < b_(j+1) − 4, |a − cross street| > 4) is
    lawn when the block is a garden square. Streets are |b − b_k| < 4 and |a − (xo_j + c XL_j)| < 4. The ground
    under the rows and end terraces is hidden by them.
- **Hedgerow lines** (P4b, PO 12-09 ref 19; BOB_SCENERY_AVENUES, default on): a hedgerow cell's tree stands on the
  hedgerow line: the line's direction is half the angle of the summed doubled angles of its hedgerow neighbours
  (8-neighbourhood, same block; none: b(h, 4..5) × 180 degrees); the tree is moved from the cell's middle by
  ((h & 0xFFFF) / 65536 − 0.5) × 10 m along the line and (((h >> 16) & 0xFFFF) / 65536 − 0.5) × 2.4 m across it, a
  round crown 7-10.5 m across (7 + 3.5 r), 6.5-8 m tall (species as below); a second, smaller tree (6-9 m across) on 30 %
  of the cells, 9-12 m further along the line. So the trees stand singly, about 15-20 m apart, along every hedgerow and lane.
- **Orchards** (P4b; value 13; tree parts letter `t` and the building layer): fruit trees on a 7.5 m square lattice per
  region (GROUND-1214, PO 12-14: no regular arrays with wide gaps; 12 m until 12-13, BOB_SCENERY_ORCHARD_OLD=1),
  `ho = splitmix64(rkey XOR 0x0C4A000000000000)`, rows turned b(ho,0) × 180 degrees (e_a = (sin, cos), e_b = (cos,
  −sin)), lattice origin the region's south-west corner; each lattice point (ka, kb) inside an orchard cell carries a tree
  unless b(ht,0) ≥ 0.94, `ht = splitmix64(ho XOR ((ka & 0xFFFFF) << 20) XOR (kb & 0xFFFFF) XOR 0x0C4B000000000000)`,
  moved (b(ht,5) − 0.5) × 3.6 m along e_a and (b(ht,6) − 0.5) × 3.6 m along e_b: the round tree mesh, 4-5.5 m tall
  (4 + 1.5 b(ht,2)), 7-9 m across (7 + 2 b(ht,3)), variant (ht >> 62) mod 3.
- **Churches** (reader parts letter `c`; PO 12-09). Per region: nv = its village cells (value 1), nt = its other
  building cells; `hc = splitmix64(rkey XOR 0xC4C4000000000000)`. A church when nv >= 8 (at the village cell nearest
  the village cells' centroid) or, else, when nt >= 40 and b(hc,0) < 0.6 (at the building cell nearest all the cells'
  centroid). The nave runs east-west (turn 90 + (b(hc,1) − 0.5) × 20 degrees), the tower at its west end: tower
  6 m (village) / 7 m square, with a spire when b(hc,2) < 0.55 (top 28 / 34 + 6 b(hc,4) m, the spire from 55 % of the
  height), else a plain tower 17 / 21 + 4 b(hc,4) m; nave 22 x 9 m, 11 m (village) or 30 x 12 m, 14 m; on a raised
  value at least the raise + 8 m (tower) / + 1.5 m (nave). Limestone, or flint (b(hc,3) >= 0.6) in England; slate.
  No plot centre within 30 m of the church's middle. Not solid; taller than the 8 m of other map-only objects.
  **Village green** (P4b, with BOB_SCENERY_GARDENS on): beside a village church an ellipse, its long axis along the
  nave, semi-axes 22 + 8 b(splitmix64(hc),0) and 15 + 5 b(splitmix64(hc),1) m, its middle across the nave from the
  church's middle: tried 48 m on the side b(hc,7) picks (< 0.5: e_b negative), 48 m on the other side, then 36 m on each;
  the first place whose middle and four axis ends (± semi-axes) all lie on village cells (value 1) wins; none: no green.
  No plot centre within the ellipse grown by 4 m;
  trees 2 m inside its rim every 11 m (70 %), 7-8 m tall, 7-11 m across, and one big tree on the green (8 m, 12-15 m).
- **Farmsteads** (parts letter `f`). Seeded on tree-layer hedgerow cells (value 3) with `hf = splitmix64(key XOR
  0xFA4E000000000000)`, `hf & 0xFFFF < 260`, no building cell within 5 cells and no woods cell next to it, at most 8
  per block and 300 m apart (taken in cell order). Yard turn fy = b(hf,2) × 180 degrees; in the yard's frame (along,
  across): farmhouse at (−12, 0) 10 x 8 m, 7.5 m, chimney; barn at (9, 7) 22 x 10 m, 8 m, dark weatherboard; shed
  at (8, −9) 12 x 6 m, 4.5 m, turned 90 degrees. In Kent (England, u 292-365 km, v 300-346 km) when
  b(splitmix64(hf),0) < 0.5 an oast house at (−3, 14): round kiln 6.5 m across, cone and white cowl to 11 m, and a
  second one at (4.5, 14) when b(splitmix64(hf),1) < 0.5.
- **Species** (parts letter `s`). `hs = splitmix64(h XOR 0x5BEC000000000000)` (h the tree cell's hash), sp = byte 1
  of hs / 255. Hedgerow cells: sp < 0.12 a poplar (3-4.5 m wide, 7-8 m), < 0.20 a conifer (5-7 m wide), < 0.30 a big
  oak (13-16 m wide, 8 m); else the rounded tree. Map copses (value 2): sp < 0.25 a dark conifer plantation clump.
  - The C++ reader draws buildings to 4 km (BOB_SCENERY_BDIST; blocks of at most 1500 buildings to 6 km,
    BOB_SCENERY_BDIST_FAR), chimneys to 1 km, and beyond 1.8 / 2.8 km an even half /
    quarter of the buildings of a block that holds more than 1500 (a hashed order). A reader may clear buildings around hand-made models (the C++
    reader: `bob_scenery_exclude_buildings(u, v, r)`).
- `objects.py view FILE XB ZB N OUT.png` draws the cells of N x N blocks (stand dark green, copse light green).

## BOBSTR1: the street map of the towns (streets.py, GROUND-1214)

The file is `bobstr1.bin`, little-endian, written by `streets.py build OUT.bin RAW.npz...` from OpenStreetMap extracts
(`streets.py extract PBF RAW.npz`; licence: LICENCES entry 7) through `calib_all.txt`. The C++ reader is
`SRC/compat/bob_scenery.cpp`; it looks for the file next to `bobobj1.bin` unless `BOB_SCENERY_STREETS_FILE` names it
(`BOB_SCENERY_STREETS=0`: not read). Draw only.

- **What is kept:** ways with `highway` = trunk, primary (class 1, main), secondary, tertiary (class 2), unclassified,
  residential, living_street, road, pedestrian (class 3), and the `_link` ways of the first four; no motorways, service
  roads, tracks or paths. A way tagged bridge, tunnel or covered has flags bit 0 (it carries no houses). Only the parts
  inside the 1940 built-up ground are kept: the line is tested every 5 m against the building layer of `bobobj1.bin`
  (cells 1-12) grown by 2 cells, and each run of built-up samples (widened by one sample, at least 10 m) is kept. So the
  modern streets beyond the period maps' town edges are left out; inside them the street pattern is today's.
- **Header (64 bytes):** `char magic[8] = "BOBSTR1\0"`, then `u32`: `version = 1`, `nx = 512`, `nz = 512`,
  `block_cm = 131072`, `unit = 16` (point units per metre), `npieces`, `npoints`, `index_off = 64`, `data_off`,
  `margin_m = 40`; 16 bytes of zeros.
- **Index:** `nx * nz` entries at `index_off`, entry = `zb * nx + xb`, each `u32 offset` (from `data_off`) and
  `u32 length`; length 0: no streets in the block.
- **Block data:** `u32 rawlen`, then a zlib stream of `rawlen` bytes: `u32 npieces`, then per piece `u8 class`, `u8 flags`,
  `u16 npts`, `u32 line` (the line's number in the file, the same in every block it crosses), `f32 arc0` (metres along the
  whole line to the piece's first point), then `npts` pairs `i16 x, i16 y`: east and north of the block's south-west
  corner in 1/16 m. Pieces are the line clipped to the block grown by `margin_m` (so a reader sees the streets just over
  its edge), simplified to 1 m. The arc of a later point is arc0 plus the lengths of the piece's segments.
- `streets.py view FILE XB ZB N OUT.png [bobobj1.bin]` draws the pieces over the building layer.

**The street building rule** (GROUND-1214, PO 12-14: real streets, each settlement its own mix; reader switch
`BOB_SCENERY_STREETS`, default on). In a block, a 327.68 m region whose pieces (not bridges) have at least 40 m of
segments with their middles within 30 m of the region takes this rule instead of the frame rows of "The building rule"
(churches and village greens as there; a church in such a region stands where the tower point and the points 20 m and
34 m east along the nave are at least 10, 8 and 6 m clear of every street's half width). In such a region the frame rows
(and the street blocks) still run, but only on its town and city cells (values 2..12) whose centre is more than 40 m beyond
every street's half width: where today's map has no street (post-war estates, precincts) the 1940 town was built up;
those houses are placed first and the street houses keep clear of them.
- Half widths: class 1 5.5 m, class 2 4.5 m, class 3 3.5 m. b(x, k) = byte k of x / 255; splitmix64 as BOBOBJ1.
- Lines are taken by class (1, then 2, then 3), pieces in file order, the left side (s = 0) then the right (s = 1) of the
  line's direction. Plots of 5.5 m run from the line's start (arc 0) on each side, in groups of 12 (66 m): group g
  covers arc 66 g .. 66 (g + 1). `hG = splitmix64((line << 24) XOR ((g & 0x3FFFFF) << 1) XOR s XOR 0x5752000000000000)`,
  `hS = splitmix64(line XOR 0x5751000000000000)`.
- The group's settlement: the building-layer value at the first of the plot points o = 6, 5, 7, 4, 8, ... (arc
  (12 g + o + 0.5) × 5.5 on the piece) moved (half width + 8 m) off the line on its side that is 1..12: 1 village,
  2 / 12 / 4..7 town, 3 / 8..11 city; London when the piece's first point is in u 276-298 km, v 343-359 km.
- **Villages** (r = b(hG,0); houses at x m along the group): r < 0.08 on a class 1-2 street: an inn at x 30, frontage
  12 + 3 b(hG,1), depth 9, 8 m, whitewash (b(hG,3) < 0.6) or render, clay tile or slate; r < 0.24: a farm, the house
  at x 12 (8.5-10.5 m frontage, 8 m deep, 7-7.8 m, set back 4-8 m) and a barn at x 42-48 (17-23 by 8.5-10.5 m, 7-8.2 m,
  dark weatherboard, set back 6-16 m, end-on to the lane on 35 %); r < 0.36: a row of 3 or 4 cottages from x 14
  (5-5.6 m each, 6.5 m deep, 6-7.2 m, set back 1.5-5 m); r < 0.52: a semi-detached pair at x 20 (2 × 6.5 m, 8 m deep,
  7.2-8 m, set back 4-8 m) and on 85 % a cottage at x 45-51; else three detached houses or cottages at x 11, 33, 55
  (± 3 m), each on 75 %, 7-10 m frontage, 6.5-8.5 m deep, 6-7.8 m, set back 3-10 m. Village walls (England): red brick
  .38, render .56, whitewash .74, flint .90, stock brick 1; roofs clay tile .62, weathered tile .86, slate 1 (cumulative,
  bytes 2 and 3 of the house hash); elsewhere the region table.
- **Towns, cities, London:** the street's pattern q = b(hS,1) on 75 % of streets (b(hS,0) < 0.75), else b(hG,1) per
  group. Town main streets (class 1-2): shop rows < 0.55, terraces < 0.80, semi-detached < 0.92, else a hall; town side
  streets: terraces < 0.55, semis < 0.83, villas < 0.95, else a hall; city main streets: tall blocks < 0.55, terraces
  < 0.92, hall; city side streets: terraces < 0.80, semis < 0.95, hall; London main: blocks < 0.70, terraces < 0.95,
  hall; London side: terraces < 0.93, hall. A hall stands only when b(hG,2) < 0.25 (else shops on a town main street,
  terraces otherwise). `hr = splitmix64(hG XOR 0x7E77)`:
  - shop row: 12 houses of 5.5 m at x = (o + 0.5) 5.5 (o = 11 left out when b(hr,2) < 0.5), 11-14 m deep, 8.5-11 m, at the
    pavement (0.5 m);
  - terrace: 12 houses of 5.5 m (one gap at o = 5 + hr mod 3 when b(hr,2) < 0.35; in towns o = 11 open), one wall and roof
    for the row (hash hr); towns 8.5-10 m deep, 7.3-8.5 m, set back 2-4.5 m; cities 9.5-12 m, 8.5-11 m, 1.5-3.5 m; London
    10-12 m deep, 10.5-14.5 m, 1.5-3 m, parapet and mansard when b(hr,3) < 0.6;
  - semi-detached: three pairs at x 11, 33, 55 (± 1 m), 90 % each, 2 × 6.3-7.1 m, 8-9.5 m deep, 7.6-8.4 m, set back 5-8 m,
    hipped on half;
  - villas: three at x 11, 33, 55 (± 2 m), 85 % each, 8.5-11 m frontage, 8-10 m deep, 7.5-8.5 m, set back 6-10 m;
  - hall (chapel, school): one at x 33, 16-22 by 13-18 m, 10-13 m, set back 4 m, limestone (London: a parapet block);
  - tall blocks: six of 11 m frontage, 12-16 m deep (London 14-18), 10.5-14.5 m (London 13-18 m, parapet on 75 %), at the
    pavement (1 m).
- **Far footprints** (reader, GROUND-1214 b; BOB_SCENERY_BGROWFAR, default 1.6, 1 = off): where the distance thinning
  draws only the fraction k < 1 of the buildings (TOWNS-LOD-1), each drawn house's frontage and depth grow by
  min(1.6, 1 / sqrt(k)) (its height stays), so a town keeps its built-up share of the ground seen from height.
- **Placing a house** at arc A = 66 g + x on its piece (skipped when A is outside the piece's arcs): the point and unit
  tangent t there, n = t turned left (s = 0) or right (s = 1); centre = point + n (half width + setback + depth / 2), the
  frontage along t (a barn end-on: along n). It is placed only when its centre is in this block and in a region that
  takes this rule, the centre's value is 1..12, its four corners are on built-up cells (1..12) and at least 0.8 m clear of
  every street's half width (the centre 1 m), it is outside every church (30 m) and green circle, and its footprint
  (each side 0.4 m in) overlaps no house placed before it. So corners and curves open by themselves. Map villages and
  towns (values 1, 2; not London) at most 8 m. Base: the drawn ground at the centre, sunk 0.8 m.
- **Gardens:** a house with a garden chance c (villages 0.25-0.55, town semis 0.35, villas 0.5, inns 0.3, terraces
  0.15 / 0.08) has a tree when b(ht,0) < c, `ht = splitmix64(house hash XOR 0x6A4E000000000000 XOR (131 g + piece))`:
  depth / 2 + 5 + 8 b(ht,1) m behind it, (b(ht,2) − 0.5) × frontage along, 6-10 m tall, 5-9 m across. London side streets
  with b(hS,4) < 0.25 have plane trees on both pavements, every 11 + 2 b(hS,5) m (85 %), half width + 0.9 m from the line,
  9-11.5 m. A tree stands only on a built-up cell, 2 m (pavement trees 0.3 m) clear of every street's half width and
  1 m clear of every house.

## BOBPAV1: the paving routed to the placed buildings (paving.py, PAVING-1214)

The file is `bobpav1.bin`, little-endian, written by `paving.py build OUT.bin --bld BLD.bin --game GAMEDIR [--atmap
game_atmap32.npz]` (stats in `OUT.bin.stats.txt`). It is routed AFTER the 3-D objects are placed (PO 12-14): `BLD.bin`
is the game's own final building placement, written by `placedump.cpp` (it compiles `SRC/compat/bob_scenery.cpp`
unchanged, with the drawing and ground hooks stubbed, over `bobobj1.bin` and `bobstr1.bin`; format in its header). The
candidate ways are all in game metres already, so no map calibration is needed: the town streets of `bobstr1.bin`
(OpenStreetMap, LICENCES entry 7: the very lines the houses were placed along), the 1940 map roads (`roads.json`) and
the game's own A, B and minor roads (the convoy roads, decoded from `Landscap/NORTH.DAT` by `gamemap.py`). Also read:
`bobluc1.bin` (water), `bobafd1.bin` (airfield grass and hangars) and, optionally, the game's area-type map (`gamemap.py
atmap`: the airfield grass and runways). `paving_check.py` measures the result against the buildings (the defect list in
its head). The C++ reader is `SRC/compat/bob_period_paving.cpp`; it looks for the file next to `BOB_PERIOD_GROUND_FILE`
unless `BOB_PERIOD_PAVING_FILE` names it (`BOB_PERIOD_PAVING=0`: not read, no paving). Draw only.

- **Header (64 bytes):** `char magic[8] = "BOBPAV1\0"`, then `u32`: `version = 1`, `nx = 512`, `nz = 512`,
  `block_cm = 131072`, `unit = 16` (point units per texel of 5.12 m), `nlines`, `npoints`, `index_off = 64`,
  `data_off`, `margin = 10` (texels); 16 bytes of zeros.
- **Index:** `nx * nz` entries at `index_off`, entry = `zb * nx + xb`, each `u32 offset` (from `data_off`) and
  `u32 length`; length 0: no paving in the block.
- **Block data:** `u32 rawlen`, then a zlib stream of `rawlen` bytes: `u32 nlines`, then per line `u8 kind`, `u8 width`
  (the paved width in decimetres), `u8 flags` (bit 0: a bridge, drawn across water), `u8 0`, `u16 npts`, `u16 0`, then
  `npts` pairs `i16 x, i16 y`: east and north of the block's south-west corner in 1/16 texel (x / 16 and y / 16 are
  the game's tile coordinates x, 256 - z, as BOBRTE1). Lines are clipped to the block grown by `margin` texels.
- **Kinds and widths:** 1 main road (trunk, primary) 7.5 m; 2 secondary road (secondary, tertiary) 6.5 m; 3 town
  street (the stretch houses front: carriageway and pavements, 2 x the placement's half width - 1 m: 10, 8 or 6 m); 4
  lane 4.5 m; 5 farm or house track 3.5 m; 6 airfield road 5 m.
- **The routing rule:** the head of `paving.py` spells it out step by step: no way through a building (map and game
  roads 12 m clear of them), over water (except mapped bridges and main roads over at most 120 m) or on airfield ground;
  house fronts (each town and village house given to the street it fronts), streets from 6 m before the first house to
  6 m after the last; frame-row houses (where today's map has no street) on the placement's own frame street, joined to
  the paving; places (6 or more buildings, or a group with its own street) joined by the cheapest roads between
  neighbouring places (map roads preferred); gaps and junctions within 120 m filled; dead ends with no building within
  40 m cut back; a track to every farmstead and every building off the paving; a road to every airfield's hangar; road
  ends that stop 2.5-25 m short of other paving joined to it where the join is clear.
- **How the game draws it** (bob_period_paving.h): in a period-ground tile at the texture levels of 256 to 32 pixels,
  each line as an alpha-blended strip of its width, box-filtered to the tile's pixel (FORMAT of the strip texture in
  bob_period_paving.cpp's head), over the ground, edge blends, map rivers and surf. Independent of the game's Routes
  option; with the paving on the period map roads (BOBRTE1) are not drawn as well.
- **Off the beach and the water** (SHORE-1214, `shore.py pave_cut`, run at the end of `paving.py build`): every
  non-bridge line sampled every metre on the drawn shore (the masks of the shore band, above); runs over SEA or SAND,
  and over inland water longer than 12 m (culverts stay), are cut out, the pieces left under 25 m dropped.
- **Colours:** main and secondary roads tarmac (74, 73, 69), town streets (84, 82, 77), lanes (90, 86, 76), tracks
  (96, 88, 72); the airfield road as a town street (TERRAIN-1217; until 12-17 (92, 91, 88), (108, 106, 101), (124, 118,
  104), (146, 134, 110), which the tile's lighting made pale grey-white: BOB_PERIOD_PAVING_1214=1). A strip narrower
  than the tile's pixel (r < 1/2) has its box-filter alpha multiplied by 2r more, so a far road does not spread into a
  broad pale stroke over a 10-40 m pixel.
- **Through routes** (TERRAIN-1217, paving.py step 5b; PAVING_THROUGH=0 = the 12-14 rule): every usable sample of the
  1940 map's main and secondary roads is paved, and the town-street samples that took their place within 22 m (step 1)
  carry them on, drawn as the 1940 road's kind and width where no house fronts them; the dead-end and orphan rules
  still cut what serves no building.

## BOBAFD1: the airfield dressing (airfield_dress.py)

The file is `bobafd1.bin`, little-endian, written by `airfield_dress.py build OUT.bin` (stats in `OUT.bin.stats.txt`)
from the game's own landscape (Landscap/NORTH.DAT through gamemap.py), the battlefield files and group shapes (through
keepzones.py) and `keepzones.json`. The C++ reader is `SRC/compat/bob_airfield_dress.cpp`; it looks for the file next
to `BOB_PERIOD_GROUND_FILE` unless `BOB_PERIOD_AIRFIELD_FILE` names it. Draw only: nothing in it is solid.

- **Header (64 bytes):** `char magic[8] = "BOBAFD1\0"`, then `u32 version = 1`, `nfields`, `field_off`, `nobj`,
  `obj_off`, `u32 cells_per_block = 256`, `f32 cell_m = 5.12` (the game's ground pixel), then zeros.
- **Fields:** `nfields` records of 40 bytes at `field_off`, one per airfield keep zone (keepzones.json zones of kind
  airfield, in the order of their `uid`, sorted as strings): `f32 u0, v0` (the south-west corner of the field's grid,
  on a landscape block corner), `u16 w, h` (cells), `u32 mask_off` (from the start of the file), `u32 mask_len`
  (bytes), `f32 cu, cv` (the grid centre), `f32 radius_m` (half the grid diagonal), `u32 nset` (set cells, a check),
  4 zero bytes.
- **Tuft mask:** `w × h` cells, rows south first, columns west first; cell (i, j) is the square from
  u0 + i × cell_m, v0 + j × cell_m. Run-length coded: one byte per run, `value << 7 | (run − 1)`, runs of 1..128.
  A cell is 1 where the game draws its airfield grass (area type golfCourse, 4, rasterised at 5.12 m from the game's
  polygons in stream order, widened routes left out) inside the airfield's keep zone, at least 6 m from the game's
  tracks and runways (area type airField, 30) and its widened route polygons, and at least 20 m from every game item
  of the airfield (its targets and their group-shape elements, as keepzones.py reads them), and where the ground the
  period ground draws is grass: the BOBLUC1 class there (the pack's bobluc1.bin unless `--luc` names another, `--luc
  none` for the game's ground alone) is 0 none, 1 keep, 2 sea or absent (the game's own airfield grass stays), 5
  pasture or 7 heath; never on arable or anything else the period ground paints over the game's airfield grass.
- **The tuft instance rule** (what a reader draws for a set cell): `h = splitmix64(((f << 40) | (j << 20) | i) XOR
  0xAFD7000000000000)` with f the field index and splitmix64 as in BOBOBJ1. No clump when `(h & 0xFF) ≥ 230`.
  Position: `u0 + (i + 0.5 + (((h >> 8) & 0xFFFF) / 65536 − 0.5) × 0.9) × cell_m`, likewise v with `(h >> 24)`.
  Turn `((h >> 40) & 0xFF) / 256 × 360` degrees. Spread `1.4 + 1.8 × ((h >> 48) & 0xFF) / 255` m, height
  `0.40 + 0.45 × ((h >> 56) & 0xFF) / 255` m. Variant (blade count) `(h >> 4) & 1`. Tint (dark to light green, the
  top tenth straw-tinged) `((h >> 32) & 0xFF) / 255`. A clump with `((h >> 12) & 3) == 0` is also drawn in the far
  band (40-100 % of the drawing radius); nearer, every clump is drawn. AIRFIELD-LOOK-3: two short tufts per set cell
  (`g = splitmix64(h XOR (0x6A55 + e))`, e = 0, 1), drawn within 350 m. AIRFIELD-LOOK-5: mown stripes, runs of up to 4
  set cells along a row drawn as one faint flat band 0.18 m above the highest ground under it, lighter on rows with
  `(j >> 2) & 1 == 0` and darker otherwise (bands 20.48 m wide, east-west), within 700 m. It stands on the game's drawn ground, 0.12 m
  sunk.
- **Objects:** `nobj` records of 36 bytes at `obj_off`: `u16 kind`, `u16 field`, `f32 u, v` (m, the footprint
  centre), `f32 heading_deg` (clockwise from north; the long axis, and the end the doors are in), `f32 length_m`
  (along the heading), `f32 width_m`, `f32 height_m`, `u32 variant` (a hash, for tints), 4 zero bytes. Kinds:
  - 1 **timber hangar** (46 × 30 m, 10.5 m; length along the heading, the doors in the end the heading points to):
    creosoted weatherboard, a brown roof, a row of windows along each long side, big doors facing the airfield item.
    PO reference (12-09): ONE per airfield, the centrepiece, with a tree line behind it and the vehicles and crew in
    front of its doors. 2 **timber hut**: the watch office (below).
  - 30 **tree** of the tree line behind the hangar (spread `length_m` = `width_m` 9-14 m, top `height_m` 12-18 m,
    a broadleaf clump: the reader's own mesh): up to 11 trees about 13 m apart across the hangar's back, 28-37 m behind
    it; each stands on open ground or the game's woods (area types 0-14, 15, 17-19), at least 30 m from the tracks and
    runways, 40 m from every game item, 8 m from the take-off corridors. GROUND-1214 (PO 12-14: airfields completely clear of trees): the
    reader draws a tree-line tree only when no tuft-mask cell (airfield grass) lies within 25 m of it
    (BOB_PERIOD_AIRFIELD_TREELINE=1 draws all).
  - 10 **fuel bowser**, 11 **tractor**, 12 **ground crew figure** (standing): one group a field (a bowser, a tractor,
    four figures within about 8 m) 24 m (16 m on the second try) in front of the hangar doors, facing the hangar.
  - AIRFIELD-LOOK-2 (PO 12-09): 40 **dispersal pen U** (20 m deep by 26 m wide, one bay) and 41 **dispersal pen E**
    (20 by 46 m, two bays): earth and sandbag blast walls 2.3-2.9 m high, about 4.4 m thick at the base with sloping sides and a
    grassed top, the open side toward the airfield item; one E and two U pens a field. 50 **fuel dump** (12 by 18 m,
    2.9-3.5 m): three horizontal tanks on saddles behind a blast wall that faces the airfield, walls on its sides. The
    **watch office** is a kind 2 timber hut (10 x 6 m, 4.4 m) side on to the field, with a 60 **windsock** (mast
    `height_m` 7.5 m, sock about 2.7 m, orange and white) 14 m to its right. Each is placed after the hangar group on
    the same candidate cells and with the same clearances (its own half-diagonal), apart from every earlier object by
    20 m (office), 35 m (dump) or 30 m (pens) plus both radii; order: office, dump, E pen, U pen, U pen.
  - AIRFIELD-LOOK-4: every pen bay is manned: a tractor 3.5 m right of the bay centre and 1.5 m toward its mouth, and
    two ground crew figures 2.5-3.2 m toward the back wall (kinds 11 and 12, the bay's own turn plus a small hash).
  - The composition stands where the hangar's footprint (centre at least 4 m plus its half-diagonal from woods, water,
    towns and the zone edge; within 70 m inside or 60 m outside the edge of the airfield grass, or anywhere open in the
    zone 200-900 m from the airfield item when the field has no grass) is at least 30 m (plus its half-diagonal) from
    the game's tracks, runways and widened routes and 90 m (plus its half-diagonal) from every game item of the
    airfield (so never on the game's own buildings), the group spot likewise (radius 12 m), and no part of either
    within the **take-off corridors**: 110 m either side of the line from each runway start/end item (RunwaySBAND,
    RunwayEBAND of the field) and from the game's own fallback take-off and landing points 250 m south and north of
    the airfield item (AUTOMOVE.CPP GetTakeOffPos), from 300 m behind that point through the airfield item to 1200 m
    beyond it; the lines between any two runway items; and a 150 m disc round the airfield item. At least 6 trees
    must fit (3 on the second try). Candidates are taken in the order of `splitmix64((f << 32) XOR (row << 16) XOR
    col)`: no randomness. 96 of the 100 airfields get one; Laval, Orleans-Bricy and Rennes lie on the map's southern
    edge with no ground polygons, Rochford has no spot clear of its corridors and items.
  - The reader stands each object on the lowest drawn-ground height of its centre and four footprint corners, sunk
    0.4 m (figures 0.05 m), so no corner floats.
- **AA-SITES-1 (PO 12-09): heavy AA gun sites and searchlight sites, 1940.** Written as extra field records after the
  airfields (pseudo-fields: a 1 x 1 cell grid with an empty tuft mask, `radius_m` covering the site), so a reader builds
  and culls them like an airfield. Kinds: 80 **heavy AA gun pit** (a round sandbagged earth wall 9 m across, a gun
  pointing up, 5 m to the muzzle), 81 **searchlight pit** (a sandbagged ring 7 m across with the light tilted up), 2 the
  command post or generator hut. A heavy site is four gun pits on a 44 m square (turned by a hash) round a command hut:
  24 on a ring 13-18 km round London (287000, 351000), 8 along the Thames estuary, one or two 2.2 km from each RAF
  fighter airfield. Searchlights: clusters of three about 900 m from a cluster centre on a 12 km grid over Kent and
  Sussex (England only, not within 11 km of London), each with a generator hut 14 m away. A site stands where the
  BOBLUC1 class at its centre and eight points on a circle of its radius (45 m heavy, 25 m searchlight) is open land
  (4 arable, 5 pasture, 7 heath, 15 open) and the game's own area type (game_atmap32.npz) at its centre and four
  points 40 m beyond its radius is grass or fields (not its woods, where the scenery trees stand), at least its radius + 15 m from every roads.json point and its radius + 50 m
  outside every keep zone; heavy sites 400 m and searchlights 300 m apart; the spot is searched by a fixed hash within
  1500 m (heavy) or 600 m (searchlight) of the target. This build: 61 heavy sites, 176 searchlights.
  AA-SITES-2: four crew figures (kind 12) and three ammunition boxes (82, 1 x 0.6 x 0.55 m) inside each gun pit, three
  crew and a box in each searchlight pit, and at each heavy site a predictor / height-finder post (83, 4 m) 9 m from
  the command hut with three crew. The pit walls show three sandbag courses (reader's mesh).
- `airfield_dress.py view FILE UID OUT.png` draws one field: the game's area types, the tuft cells darkened, routes
  grey, the objects, the game items (red squares) and runway items (yellow circles).

## Objects: the planned JSON form

The first plan was one JSON file per kind, `format` "objects1", with `units` as above. BOBOBJ1 (above) replaced it for
woods, towns and the bridge decks; the record below stays the reference for single objects:
- `kind`
- `u`, `v` in game metres
- `heading_deg`, measured clockwise from north
- `size_m` [x, y, z]: the height is above the game's ground
- `solid`: false for every map-only object (PO 12-08: map woods and towns where the game has none are not solid, and are
  at most 8 m tall)
- `source`

The nine London target bridge decks (PO 12-08: looks only) will be a `bridge_deck` kind. This section will be filled
in when the files exist.

## keepzones.json: the keep zones around the game's targets (keepzones.py)

Inside a keep zone the game draws everything as today: its own roads, rail, rivers, widened route polygons and ground.
The file is JSON, `format` "keep1". Built offline from the game's battlefield files and ground data; no game run.

- **Sources:** `SRC/BFIELDS/MAINWLD.BFI`, `RAFAF/`, `LUFAF/`, `INDUSTRY/`, `RADAR/` (`RAFAF/MAINWLD.BFI` is a stale
  duplicate and is skipped); the group shapes in the installed game's `GRPBIN/`; the AT_airField polygons and area
  types of `game_atmap32.npz` (gamemap.py).
- **Positions:** a battlefield item's `Posn { Abs { X x, Z z } }` is its World.X / World.Z in cm from the world's
  south-west corner, so u = x / 100 and v = z / 100. A coordinate written `{Select base, steps, stepsize [, div]}` is
  base + stepsize · steps / div (SelExpr::Evaluate, BFIELDS/PERSONS7.CPP); the French airfields and their runways use it.
- **Band:** an item with `SetUID` takes the band of that UID by `Persons2::getbandfromUID` (the last `uidbandbase`
  entry not above the UID; values from H/UNIQUEID.H and H/UIDVALS.G); an item without one takes its `UIDBand`.
- **Targets and margins** (`margins_m`):

  | kind | bands | margin |
  |---|---|---|
  | airfield | RAF_Fighter/Bomber/CoastalAFBAND, LUF_*BAND, RunwaySBAND, RunwayEBAND, AfStaffBAND, AfStoresBAND, AfFieldBAND | 400 m around the AT_airField polygon and the items |
  | docks | DocksBAND, PortBAND, NavalBaseBAND | 500 m |
  | radar | CLRadarBAND, CHRadarBAND | 300 m |
  | factory | AircraftFactoryBAND, PowerStationBAND, OilRefineryBAND, IndustryBAND | 300 m |
  | bridge | BritBridgeBAND | 400 m either side of the London bridge line |
  | historic | BritHistoricBAND | 300 m (no margin in the plan; the point-target value) |

- **Zone construction:**
  - footprint = each item's position plus, for a group shape, its DOGROUP element positions (offsets in cm, not
    rotated, as TILEMAKE.CPP walks them);
  - an airfield's parts (runways, staff, stores, field) join the airfield named by their enclosing `ItemGroup
    { Target ... }` when it lies within 5 km of it, else the nearest airfield item within 3 km, else it is zoned on
    its own (the game files hold two such parts, a Rennes/Evreaux runway end placed in England among them); the AT_airField polygon parts within 600 m of the
    airfield's items join its footprint;
  - the bridge items except the Tower of London are chained west to east (nearest neighbour) into one line; the game's
    own sea and stream within 500 m of that line join the footprint, so the river between the bridges is covered;
  - the footprint is rasterised at 5 m, grown by the margin (Euclidean distance), holes filled, and each connected
    part's outline traced and simplified to 2.5 m.
- **Keys:**
  - `format` "keep1", `units`, `source`, `margins_m` {kind: metres}
  - `zones`: list of
    - `id`, `kind`, `band` (the zone's main item), `uid` (its UID name, or the BFI item name when it has no SetUID)
    - `margin_m`, `src` ("BFIELDS/FILE.BFI:line" of the main item), `members` (target items in the zone),
      `airfield_polys` (AT_airField parts used, airfields only, else null), `area_km2`
    - `poly`: [[u, v], ...] in game metres, 0.1 m, one outer ring, counter-clockwise (u east, v north), not closed
      (the last point does not repeat the first), no holes. A zone may be split into several entries with the same
      `uid` when its parts do not touch.
  - `targets`: every target item, once (repeats in mission variants of a battlefield are dropped): `uid` (or null),
    `name` (BFI item name), `parent` (enclosing Target UID or null), `band`, `kind`, `u`, `v` (metres, 0.01 m),
    `shape`, `group_elements`, `site` (the zone key it belongs to), `src`. These are the control points of the later
    warp step.
  - `unplaced`: target items whose position is not an absolute one (expected empty).
The nine London target bridge decks are BOBOBJ1 objects of kind 1 and the buildings its building layer (above).

## BOBMRK1: in-house landmark models (landmarks.py, LANDMARKS-1)

`bobmrk1.txt` is UTF-8 text, one record per line; `#` starts a comment. Read by `SRC/compat/bob_landmarks.cpp` (drawn by
the scenery pass, draw only, no collision). Every model is built in `landmarks.py` from the shapes below, sized from the
buildings' published overall dimensions in their 1940 state.

- Line 1: `BOBMRK1`.
- `colour <name> <r> <g> <b>`: a named colour, linear 0..1 (lit by the scenery's sun, haze and fog).
- `landmark <id> <u> <v> <heading> <radius> <top> "<name>"`: a model's origin at game (u, v) metres (Common frame), the
  model's +z axis on `heading` degrees clockwise from north (the game's north), `radius` m = its footprint (used for the
  view test and to keep generated buildings off it), `top` m = its highest point. Its parts follow, up to `end`.
- `part <shape> <x> <y> <z> <sx> <sy> <sz> <yaw> <colour> [own|cliff]`: a unit shape (footprint x, z in −0.5..0.5, height
  0..1) scaled to `sx` × `sy` × `sz` metres, turned by `yaw` degrees (clockwise, about its own centre) after the
  landmark's heading, its base centre at (x, y, z) in the model frame: x to the right of the heading, z ahead, y up. The
  base stands on the game's drawn ground under the landmark's origin, or under the part itself with `own` (for walls on
  a slope). `cliff` (a chalk face; the part's +x points inland): its foot is the ground 30 m seaward of the part less
  3 m, its top the ground `y` metres inland plus `sy`, its foot the lowest ground up to 200 m seaward less 3 m, and the face moves seaward to where the drawn ground has fallen half way; no face where the rise is under 6 m. Shapes:
  - `box`; `roof`: a gable prism, eaves along x = ±0.5 at y 0, ridge along z at y 1; `pyr`: a square pyramid;
  - `cyl`, `cone`: 16 sides, smooth; `cyl8`, `pyr8`: octagonal prism and spire; `dome`: a half ellipsoid (radius 0.5
    across, height 1). Cylinders have a top, no bottom.
- `exclude <x> <z> <r>` (in a landmark, any number): a circle of radius r m at (x, z) in the model frame where no
  generated town building (BOBOBJ1 building layer) may stand; written for building models (their footprint covered by
  35 m circles), never for piers, walls or the viaduct.
- `end`.
- **World to model** (u, v of a part's base): with θ = heading, u = u0 + x·cos θ + z·sin θ, v = v0 − x·sin θ + z·cos θ.
- **Placement:** real WGS84 position → `calib_all.txt` → in London a local similarity fit onto the game's own drawn Thames
  (`LONDON_FIT` in landmarks.py, redone by `landmarks.py --fit-london`), then riverside models put in their real relation
  to the drawn river (`BANK`: the face towards the river at its real distance from the drawn water); at Dover the
  calibration plus `DOVER_SHIFT`; a pier's shore end goes 30 m inland of the nearest drawn sea, heading out on its real
  bearing (or along the direction to the sea round it when the real bearing is more than 40 degrees off that); (the game draws its harbour ~0.85 km north-east of the calibrated one). The heading is
  the real bearing carried through the same transform. The chalk faces are generated from the game's own area types
  (whiteChalk next to sea): the 0.5 contour of the blurred sea mask, 20 m pieces, grouped per 500 m.
- **Embankment walls:** pieces of the game's own drawn Thames edge (0.5 contour of the blurred sea/stream mask, 10 m
  grid) within 130 m of each embankment's real line (Victoria: Westminster Bridge to Blackfriars, Albert: Westminster
  Bridge to Vauxhall, Chelsea: Chelsea Bridge to Battersea Bridge; WGS84 points through the London fit) whose land side
  is the embankment's side; a 1.5 m light grey granite wall straddling the edge (the promenade lies landward), 3.4 m over the ground there, with a 2 m paler coping.
- **Westminster Abbey** is placed relative to the game's own Houses of Parliament model (`parl` region in landmarks.py).
- **Not in the file:** landmarks the game already draws with its own model (Tower Bridge, the Tower of London, St Paul's,
  the Palace of Westminster with both towers, Buckingham Palace: `GAME_HAS` in landmarks.py); their in-house models stay
  in the tool for comparison (`--with-game-duplicates`) and are never shipped.

## BOBSEA1: distance from land for the period sea (sea.py)

The file is `bobsea1.bin`, little-endian, read by `SRC/compat/bob_period_sea.cpp` (TERRAIN-PG-SEA-1) as the stand-in for
water depth (the game has none). Source: the game's own area polygons (`gamemap.py GAMEDIR atmap game_atmap32.npz 32`);
water = AT_sea or AT_stream, everything else is land; outside the map counts as water.
- **Header (64 bytes):** `char magic[8] = "BOBSEA1\0"`, then `u32 version = 1`, `u32 nx = 512`, `u32 nz = 512`,
  `u32 cells = 32` (cells per block side, 40.96 m), `u32 unit_m = 20`, `u32 index_off = 64`, `u32 data_off`,
  `u32 flags = 0`, zero padding.
- **Index:** 512 × 512 entries of `u32 offset, u32 w`, block (xb, zb) at entry `zb * 512 + xb` (xb east, zb north).
  `w` bits 24–31 = kind: 0 = no water in the block (all 0), 1 = uniform (every cell = bits 0–7), 2 = chunk (bits 0–23 =
  zlib length; the stream starts at `data_off + offset`).
- **Chunk:** a zlib stream of 32 × 32 bytes, rows from the SOUTH edge, columns from the west. Byte = the Euclidean
  distance from the cell centre to the nearest land cell centre, in `unit_m` metres, rounded, capped at 255 (5.1 km);
  0 = land; a water cell is at least 1.

- **The sea where the class raster has no data** (TERRAIN-1217): the smooth shore's sea field (below, "The smooth
  shore") takes BOBSEA1's water (distance > 0) for class-0 pixels and for blocks absent from BOBLUC1, as a 0..1
  indicator interpolated bilinearly between the cell centres (texel (i, j) of a block, i east and j north from the south
  edge, sits at cell coordinates ((i + 0.5 - 4) / 8, (j + 0.5 - 4) / 8)). The source maps' sheet edges cut straight
  across the open Channel; read as land there, they drew a foam line along every sheet and block edge at sea.

## The furlong pattern: the continental field parcels (fields.py furlong_ids, TERRAIN-1217)

PO 12-17: France's open land was cut into 40 x 300 m strips, all parallel across 2 km cells, a tree row on every edge:
"long thin parallel rectangles that do not look like fields". Northern France in 1940 was open field (Artois, Picardy,
the Cambresis, Caux): unenclosed, elongated parcels grouped in furlongs that lie at different angles, partly narrow
from inheritance splitting, few hedges, before the consolidation (remembrement) that the law of 9 March 1941 began and
that ran mostly after 1950; the Boulonnais and the Pays de Bray were bocage (small hedged irregular fields, mostly
grass); the polders of Dunkirk and Calais drained rectangular parcels; interior Flanders small parcels with tree rows.
A region of `fields_params.json` with `"pattern": "furlong"` (and its class_textures.txt line, `fields.py table`)
cuts its open land as follows; every number is a pure function of the position (u, v metres) and fields.py mix / u01:
- **Furlongs:** warp wu = u + 0.08 F sin(2 pi v / (3.1 F) + 0.7), wv = v + 0.08 F sin(2 pi u / (2.7 F) + 2.1); the
  furlong is the nearest (squared distance to (wu, wv), first in dy, dx = -1..1 order on ties) of the seeds of grid cells
  (cx, cy) = (floor(wu / F) + dx, floor(wv / F) + dy), seed sx = (cx + 0.1 + 0.8 u01(mix(cx, cy, 21))) F,
  sy = (cy + 0.1 + 0.8 u01(mix(cx, cy, 22))) F; (fx, fy) its cell.
- **Its angle:** u01(mix(ax, ay, 24)) pi with (ax, ay) = floor of (sx, sy) / 5F, plus pi / 2 when
  u01(mix(fx, fy, 25)) < 0.40, plus (u01(mix(fx, fy, 26)) - 0.5) x 0.2. In its frame (from the seed, unwarped):
  ru = lu cos a + lv sin a (along), rv = -lu sin a + lv cos a (across).
- **Parcels:** w = rv + u01(mix(fx, fy, 27)) B, band b = floor(w / B), t = w / B - b; the band's parcel count
  k = 1 + the number of entries of the normalised cumulative `strips` weights <= u01(mix(fx, fy, b, 28)) (at most
  len(strips) - 1); cuts at (q + 0.4 (u01(mix(fx, fy, b, q, 29)) - 0.5)) / k for q = 1..k-1, the parcel index s =
  the number of cuts <= t. A parcel is cut once along its length when u01(mix(fx, fy, b, s, 30)) < `split`, at
  ru = (u01(mix(fx, fy, b, s, 31)) - 0.5) x 0.7 F (part 1 beyond). Parcel id pid = mix(fx, fy, b, s, part, 32);
  furlong id fid = mix(fx, fy, 34).
- **Its use:** sole = u01(mix(pid, 33)) < `sole`; x = u01(mix(sole ? fid : pid, 5)); the use is the number of entries
  of the region's normalised cumulative shares (arable, pasture, orchard, rough) <= x (at most 3): class 4, 5, 8 or 7.
  The continental regions draw no orchards (share 0): orchards are the map's and the village garden rings.
- **The surface hash** the hook uses for the field's surface and image (class_textures.txt TERRAIN-PG-FIELDTEX-1):
  mix(pid, 6), with bits 44..47 taken from mix(fid, 6) for a sole parcel (a furlong's crop shows as one block) and
  bit 0 cleared in a band of 2 or more parcels (the plough runs along the parcel).
- **The raster:** `refield.py IN.bin OUT.bin` rewrote the 12-08 raster's mosaic pixels of the continental regions with
  this rule (which pixels: refield.py's head); `refield.py orchards` cleared BOBOBJ1 orchard cells (value 13) that
  had stood on the 12-08 mosaic's orchard strips. In the hook a furlong region's open-land classes 4, 5, 7 take the
  parcel's use at each texel (5.12 m), so the parcel edges are not the raster's 10.24 m steps.
- **Edges:** a furlong-region field texel whose centre lies within half a texel of its parcel's edge (d metres) takes
  0.5 - d / 5.12 of the colour of its first 4- (then diagonal) neighbour of another parcel (BOB_PERIOD_GROUND_FIELDAA=0
  off): slanting parcel edges without 5.12 m stairs.
- **Hedges:** class_textures.txt `hedge_lines` / `hedge_trees` per region (open field 0, bocage 1 / 0.6); a 3-D hedgerow
  tree in a furlong region stands only where its cell holds a parcel boundary (BOBOBJ1 "Hedgerow trees on the line").

## BOBLUC1 classes 16..23: sandy heath and farmyards (farmheath.py, TERRAIN-PG-FARMHEATH-1)

`farmheath.py BASE.bin OUT.bin` adds two ground classes to a finished raster. Each new class records the class it
replaced, so a reader that does not know it (or has its switch off) draws the replaced class:

| id | name | replaced class | meaning |
|---|---|---|---|
| 16, 17, 18, 19 | heath_arable, heath_pasture, heath_heath, heath_orchard | 4, 5, 7, 8 | sandy heath: the map's heath and rough-pasture symbol (New Popular Edition: rows of short dark dashes with fir and furze symbols, `classify.py npe farmheath`) |
| 20, 21, 22, 23 | farm_arable, farm_pasture, farm_heath, farm_orchard | 4, 5, 7, 8 | farmyard: the enclosure round an isolated farmstead on the map |

- Only pixels of classes 4, 5, 7 and 8 change; every other pixel and every unchanged block stay byte for byte.
- A changed uniform block becomes a 128 x 128 chunk (the index's 4-bit class field cannot hold 16..23); the header's
  `nclasses` stays 16. A reader built before these classes draws 16..23 as class 4 (its fallback for unknown classes).
- `class_textures.txt` rows 16..23 carry the replaced class as a 4th column; the drawing rule is in its comment.
- Inputs per source chunk (next to the final labels): `fh_<cx>_<cy>.png` (0/1 heath mask in the chunk's own pixels)
  and `fh_<cx>_<cy>.json` (`buildings`: [x, y, size_m] and `farms`: {x, y, n, extent_m, axis_deg}, global Web Mercator
  pixels of the source zoom).
- Outputs beside OUT.bin: `.stats.txt` (heath km², farmyard km², enclosures drawn) and `.farms.tsv` (each farmstead
  drawn: game u, v; lat, lon; source; buildings; extent; each building's lat,lon,size).

## BOBSHP1: moored 1940 harbour shipping (ships.py)

The file is `bobshp1.txt`, plain text, next to `bobluc1.bin` (the hook reads `BOB_PERIOD_SHIPS_FILE`, else that place).
Lines starting `#` are comments. Each ship is one line:

    ship HARBOUR U V YAW_DEG KIND LENGTH_M

- `U`, `V`: game world metres (U east, V north; block = 1310.72 m), the hull's middle.
- `YAW_DEG`: the bow's heading, degrees clockwise from north (V).
- `KIND`: 0 small coaster, 1 steam trawler, 2 steam drifter, 3 naval motor launch, 4 river / invasion barge.
  `LENGTH_M`: the hull length.
- Written by `tools/terrain/ships.py GAMEDIR CALIB BOBMRK OUT`: per harbour (the table HARBOURS in ships.py: Dover,
  Folkestone, Ramsgate, Newhaven, Shoreham, Portsmouth, the Downs, Calais, Boulogne, Dunkirk, Dieppe, Le Havre,
  Cherbourg, the Somme estuary) a fixed hash of (harbour, try) proposes points inside a radius of
  the harbour's 1940 position (calibration `calib_all.txt`); a point is kept when the game's own AT_sea raster (5.12 m)
  is water 25 m all round, it is 30 m from every game route line, 50 m from every landmark pier of `bobmrk1.txt` and
  70 m from the ships already placed. Same input, same file.

## BOBCLF1: chalk cliff faces on the 1940 chalk coasts (cliffs.py, TERRAIN-PG-CLIFFS-2)

`bobclf1.txt` is UTF-8 text next to `bobluc1.bin` (the hook reads `BOB_PERIOD_CLIFFS_FILE`, else that place; read by
`SRC/compat/bob_landmarks.cpp`, drawn by the scenery pass, draw only). Line 1 is `BOBCLF1`; every other line is a
BOBMRK1 record (`colour`, `landmark`, `part`, `end`, `#` comments), and every part is a `box ... chalk chalkface` face,
the parts of a record in order along the cliff line. **`chalkface`** (only in BOBCLF1): the part's base centre is on the
game's drawn sea edge, its +x inland, `y` = how far inland the drawn slope is searched (400 m). Along the inland normal
in 10 m steps from 200 m seaward to `y` inland: foot yf = the lowest drawn ground seaward of the part, top yt = the
highest inland; the raw place is where the ground first reaches 35 % of the way from yf to yt (the game draws its slope
behind its sand strip); none where yt - yf < 6 m. The places are averaged over the face and 3 neighbours each side
(faces of the same record that have a place); the face stands there, from yf - 3 m to the highest ground within 60 m
behind its place (averaged over the face and 2 neighbours each side) plus `sy`. One record per 500 m of cliff line.
- **Where (the 1940 source):** `STRETCHES` in cliffs.py: the chalk cliff stretches of the period maps (cliff symbols of
  the New Popular Edition sheets; the 1:50000 sheets in France) as WGS84 polylines along the cliff edge: Folkestone
  Warren to Shakespeare Cliff, Langdon Cliffs to Kingsdown, the Isle of Thanet, Black Rock to Newhaven, Seaford Head /
  the Seven Sisters / Beachy Head, the Needles to Freshwater Bay, Culver Cliff, Ballard Down and Old Harry, Cap
  Blanc-Nez, Cap de la Heve to Ault. Chalk only (Copt Point, Fairlight and Cap Gris-Nez are not white). The game's own
  chalk polygons are NOT used (they lie 200-300 m behind a sand strip).
- **Laid on the drawn coast:** each polyline (cut into pieces of at most 6 km) goes through `calib_all.txt` and is then
  shifted by the translation that best lays it on the game's drawn open-sea edge (mean distance of points every 50 m
  to the nearest AT_sea edge cell, capped at 600 m, plus 0.05 x the shift; search +-2.4 km). The shift and the median
  distance after it are written in the file's comments.
- **Pieces:** the 0.5 contour of the blurred AT_sea mask (41 m cells, one-cell Gaussian) on a 20 m grid, kept within
  350 m of the shifted line, strictly between its ends, with open sea 150 and 300 m out (blurred sea >= 0.9) and land
  60 and 150 m in (<= 0.1: no pier, breakwater, spit or river mouth). Each continuous run (station gaps under 60 m) is
  averaged over 40 m and cut every 20 m; each face is 4 m thick, 26 m long, its inland bearing the mean normal within
  60 m along the line.
- **Never:** inside the Dover landmark faces' box (u 370542-377949, v 313540-317153; bobmrk1.txt's `dover_cliffs`),
  within a harbour circle (`HARBOURS` in cliffs.py, at the calibrated and at the shifted position) or within a
  bobmrk1.txt landmark pier's radius + 150 m.
- `cliffs.py OUT.txt [--bobmrk PATH]` writes the file; `cliffs.py --map ID OUT.png` draws a stretch on the period map
  for the eye. Same input, same file.


## The smooth shore, the chalk cliffs and no aerial images (SHORE-1214, CHALK-1214, GROUND-IMG-1214; drawing rules)

PO 12-14: "the shoreline should be smooth, not jagged/pixelated"; the cliffs "white box-like segments, floating and
overlapping ... should be more realistic"; "a 2D terrain image of a city lies underneath the 3D houses". Drawing rules of
the period ground (`bob_period_ground.cpp`), spelled out bit for bit in `class_textures.txt` (TERRAIN-PG-SHORE-1,
CHALK-1214, GROUND-IMG-1214); no data file changes for them.
- **Coastal block:** any block of the 5 x 5 round it at least 75 % raster class 2 (uniform-sea and absent blocks count
  as all sea). Replaces the 3 x 3 half-sea rule of TERRAIN-PG-WATER-1, which made coast blocks with land to the north
  "inland" (their sea took the plain inland water, cut off at the block edge).
- **Smooth sea edge:** f = the class-2 indicator of the 3 x 3 blocks convolved with the normalised Gaussian
  exp(-k^2 / (2 s^2)), s = 12 / 5.12 texels, |k| <= 7 (rows then columns). On the land polygons of a coastal block, with
  a(T) = clamp(0.5 + (f - T) / |grad f|, 0, 1): the beach a(0.02) (the game's sand image, the pale promenade on built-up
  ground) over raster classes 0-2, 4-8, 13, 15, 16-23, then the sea a(0.15) (neither on the game's woods polygons,
  whose trees are solid in the simulation; raster sand under them is drawn as woods): the period sea's colour at the texel with a
  foam line (f = 0.20 .. 0.56, strongest at 0.38; the period sea texture draws the same band on its side of the polygon
  edge, so the line runs on across it). The surf strips and the sea blend strips along the polygon edges are left
  out there. The beach is ~12 m wide, the sea reaches ~12 m over the polygon edge on a straight coast.
- **Raster sand edges:** the class-13 indicator smoothed the same way (s = 1.6 texels); texels with 0.02 < I < 0.98 take
  the sand colour by smoothstep(0.3, 0.7, I) over the ground they would otherwise show.
- **Chalk cliffs on the drawn slope:** within 450 m of a `bobclf1.txt` face (the 1940 chalk stretches), a land texel whose
  drawn height (the game's point heights over its triangles) is 2 m or more and whose slope S = |grad h| is steep takes
  the chalk face by smoothstep(0.20, 0.42, S + 0.12 (n - 0.5)) (n: value noise on 4-texel cells): white bedding in
  bands of ~3.2 m with flint lines, streaks, a greyer foot, grass over the easing top. The `bobclf1.txt` box faces are
  no longer drawn by default (BOB_PERIOD_CLIFFS=1); the file now only says where the chalk coasts are.
- **No aerial images:** the game's garden (3), spread-field (10-14) and settlement (22-27, 31) images are never drawn
  in a period tile (raster class 0-2 there: plain midGrass in the world mapping; in a keep zone: the period class).

## BOBCLF2: the sheer chalk cliffs, a second ground surface (sheer.py, CLIFFS-1214)

PO 12-14: realistic white chalk cliffs; the simulation's ground may be made steeper for a real sheer face. `bobclf2.bin`
(next to `bobluc1.bin`; the hook reads `BOB_CLIFFS_SHEER_FILE`, else that place, else `Landscap/bobclf2.bin`) is the
only item 23 file that carries **heights**, because it changes the ground itself: a surface M on the game's own 5.12 m
point grid over the chalk coasts. **The ground is max(G, M) wherever M is defined**, G the game's own ground, in every
read: the simulation (CMigLand::GetAltitude: the player, the AI, crash tests, items placed on the ground), the coarse
whole-map read (`bob_coarse_ground_cm`: max of the grid file and M; the grid file itself is unchanged), the rough block
height (GetRoughAltitude: also the block's highest M), the scenery's ground (BobBareGround) and the drawn landscape
(the tile renderer draws M's triangles in each tile). Where M wins, the surface type is grass (AT_midGrass). Switch:
`BOB_CLIFFS_SHEER=0` = the game's own ground everywhere (every peer must use the same setting and the same file).

- **File:** little-endian. `"BOBCLF2\0"`, uint32 version (1), uint32 block count n; n index entries {int16 xb, int16 zb,
  uint32 offset (from the file start), uint32 size}; then per block: uint32 run count, and per run uint16 j, uint16 i0,
  uint16 count, count x int16 height (cm above the sea), count x uint8 flags. A run is the points (i0 .. i0+count-1, j)
  of the block's 257 x 257 grid: point (i, j) is at x = xb * 131072 + i * 512 cm (east), z = zb * 131072 + j * 512 cm
  (north); rows 256 and columns 256 repeat the next block's first row / column. Runs of a row are in increasing i0, rows
  in increasing j. Flags: bit 7 clifftop (a point of the surface above the game's ground by design), bit 6 foot (a point
  seaward of the face), bits 0-5 the coast's inland heading in 64ths of a turn from north towards east (for the face's
  light and texture). A point with neither bit 7 nor bit 6 lies behind the clifftop, 3 m under the game's ground.
- **Interpolation (integers, cm; the rule every reader uses):** for world (x, z) cm: block (x >> 17, z >> 17), cell
  i = (x & 0x1FFFF) >> 9, j = (z & 0x1FFFF) >> 9, fx = x & 511, fz = z & 511; corners c0 = (i, j), c1 = (i+1, j),
  c2 = (i, j+1), c3 = (i+1, j+1). M is undefined unless all four are in the file. When c0 and c3 are both clifftop or
  both not, the cell splits along c0-c3: fx >= fz: N = h0 * 512 + (h1 - h0) fx + (h3 - h1) fz (triangle c0 c1 c3), else
  N = h0 * 512 + (h3 - h2) fx + (h2 - h0) fz (c0 c3 c2); otherwise along c1-c2: fx + fz <= 512: N = h0 * 512 +
  (h1 - h0) fx + (h2 - h0) fz (c0 c1 c2), else N = h3 * 512 + (h2 - h3)(512 - fx) + (h1 - h3)(512 - fz) (c1 c3 c2).
  M = floor(N / 512), defined only when the triangle has a clifftop corner. (So the face, between clifftop and foot
  points one grid step apart, rises about 85 degrees; the split follows the edge, so the top edge runs straight or at
  45 degrees between points, never as square steps.)
- **Drawing:** the triangles steeper than 40 degrees with a foot corner, with only clifftop corners or 12 m or more
  high are the face (a chalk image, lit by the sun from the coast's outward
  normal, fluted); the others are the clifftop, drawn with the tile's own ground texture at the grid points' texels
  (exactly as the game maps its ground). Detail by the tile's distance (under 1.5 / 4 / 10 km / beyond): the clifftop's
  near-planar parts are drawn as rectangles within 6 / 100 / 300 / 600 cm of M (checked at the points and the cell
  centres; near the eye the drawing stays within 25 cm of M); beyond 1.5 km straight runs of face cells merge and the
  cells where the clifftop meets the game's ground inland are left out; beyond 4 km only the clifftop next to the face
  is drawn. The period ground paints the clifftop turf on the texels the clifftop covers (raster class 0-3 or 13 under
  it, and all of class 14 and the game's chalk in those blocks); the CHALK-1214 painted slope is off while the cliffs
  are on.
  The scenery keeps no building or tree whose footprint is within 4 m of a face cell (`BOB_SCENERY_CLIFFEDGE=0` keeps
  them).
  The game's own cliff faces (its RT_Cliff routes, walls from the route down to the sea) are not drawn where each end
  of a section is under the clifftop (M >= its height - 2 m) or off it within 40 m of a face cell.
- **How sheer.py builds it** (`sheer.py GROUND.bin TERRAIN_DIR OUT.bin`): stations = the face base points of
  `bobclf1.txt` and the Dover `chalk cliff` parts of `bobmrk1.txt` with their inland bearings, in runs (a gap of 60-500 m
  in a stretch is bridged by stations every 20 m on the straight line, the bearing turned between; a longer gap starts a
  new run). GROUND.bin is the game's bare ground at every grid point of the blocks round them (the game's tool
  mode `BOB_DUMP_GROUND=<out> BOB_DUMP_GROUND_BLOCKS=<list>`, list from `sheer.py --blocks`; magic "BOBGND1\0", int32
  n, per block int32 xb, zb, 65536 int32 cm, 65536 area bytes, i east and j north). Per station: the drawn sea edge
  along its inland ray (the first point with 30 m of land behind it); the foot = the median ground 5-30 m inland; the
  top = where the game's slope, having been steeper than 0.15, first eases under 0.06 (the highest ground up to there; where it is never that steep, the highest ground within
  200 m),
  T its height and dlim its distance; along a run T, dlim and the foot are median-filtered (5) and smoothed (2-3
  stations), T is tapered to the foot over the first and last 40 m (a run ends in a steep end face) and capped at 165 m; no cliff where T is under 8 m
  above the foot. Per grid point (weights of the stations by their offset along the coast, s = 15 m): D = distance to
  the nearest sea point; the beach b = 18 m +- 5 m (value noise on 41 m cells) +- 3.5 m (15 m) +- 2 m (10 m), 8-32 m;
  P = T - r max(0, dlim - D) - 0.35 max(0, D - dlim) (r <= 0.04: the clifftop rises gently inland to the game's top, and
  falls at 19 degrees behind it into a lower valley). Clifftop where D >= b and P >= G + 0.3 m, then a 3 x 3 opening and
  a 3 x 3 closing (no lone points, slivers or one-point notches; never on the sea), height P;
  foot where D < b; else behind; foot points are G - 3 m, behind points min(G, P) - 3 m. Kept: the clifftop points
  and their 8 neighbours.
