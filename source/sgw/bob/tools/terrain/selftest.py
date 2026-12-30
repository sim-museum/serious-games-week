#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, tempfile
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from terrlib import *
import classify, build_raster, gamemap

fails = []
def check(name, ok, detail=''):
    print(('PASS ' if ok else 'FAIL ') + name + (f'  ({detail})' if detail else ''))
    if not ok:
        fails.append(name)


def synth(src):
    paper = (250, 250, 250) if src == 'ign50' else (240, 232, 214)
    blue = (185, 209, 228) if src == 'ign50' else (120, 160, 220)
    green = (156, 183, 149) if src == 'ign50' else (190, 220, 100)
    black = (30, 30, 30)
    house = black if src == 'ign50' else (100, 69, 27)
    brown = (200, 120, 80)
    a = np.zeros((768, 768, 3), np.int16); a[:] = paper
    regions = {}
    a[40:240, 40:240] = blue; regions['lake'] = ((60, 220, 60, 220), WATER)
    a[40:240, 300:500] = green
    for k in range(310, 490, 25):
        a[100:104, k:k + 4] = black
    regions['wood'] = ((60, 220, 320, 480), WOODS)
    mpp = classify.SOURCES[src]['mpp']
    hs = max(3, int(round(20 / mpp))); pitch = int(round(hs * 1.6))
    for y in range(300, 520, pitch):
        for x in range(40, 260, pitch):
            a[y:y + hs, x:x + hs] = house
    regions['village'] = ((320, 500, 60, 240), VILLAGE)
    lh = int(round(100 / mpp)); sw = max(3, int(round(14 / mpp)))
    for k in range(6):
        x = 560 + k * (lh * 2 // 3 + 2)
        if k % 2:
            a[600:600 + lh, x:x + lh // 2] = black; a[600 + sw:600 + lh - sw, x + sw:x + lh // 2 - sw] = paper
        else:
            a[600:600 + lh, x:x + sw] = black
    regions['lettering'] = ((600, 600 + lh, 560, 560 + 6 * (lh * 2 // 3 + 2)), 'nobuilt')
    for y in range(300, 520, 9):
        a[y:y + 1, 300:740] = brown
    a[300:520, 520:521] = (200, 0, 200) if src == 'ign50' else black
    a[400:402, 300:740] = black; a[407:409, 300:740] = black
    for x in range(600, 700, 7):
        a[460:475, x:x + 2] = black
    regions['open'] = ((310, 510, 310, 730), None)
    return a, regions


def test_classify():
    for src in classify.SOURCES:
        rgb, regions = synth(src)
        lab, ink = classify.label_chunk(rgb, np.ones(rgb.shape[:2], bool), src)
        for name, ((y0, y1, x0, x1), want) in regions.items():
            sub = lab[y0:y1, x0:x1]
            vals, cnt = np.unique(sub, return_counts=True); top = int(vals[np.argmax(cnt)]); frac = cnt.max() / sub.size
            if want == 'nobuilt':
                bad = np.isin(sub, [VILLAGE, TOWN, CITY]).mean()
                check(f'{src}: lettering is no village (pass 2)', bad < 0.05, f'built {bad:.3f}')
            elif want is None:
                bad = np.isin(sub, [VILLAGE, TOWN, CITY, WATER, WOODS]).mean()
                check(f'{src}: line work stays open land', bad < 0.03 and top in (OPEN, PASTURE, SANDCAND), f'majority {CLASSES[top][1] if top < 16 else top}, built/water/woods {bad:.3f}')
            else:
                check(f'{src}: {name} -> {CLASSES[want][1]}', top == want and frac > 0.8, f'majority {CLASSES[top][1] if top < 16 else top} {frac:.2f}')
        check(f'{src}: no-data stays none', classify.label_chunk(rgb, np.zeros(rgb.shape[:2], bool), src)[0].max() == NONE)


def test_format():
    rng = np.random.RandomState(7)
    ent = {}; ref = {}
    u = np.full((128, 128), ARABLE, np.uint8); ent[(3, 4)] = build_raster.encode_block(u); ref[(3, 4)] = u
    lo = rng.randint(0, 16, (128, 128)).astype(np.uint8); ent[(511, 0)] = build_raster.encode_block(lo); ref[(511, 0)] = lo
    hi = np.zeros((256, 256), np.uint8); hi[:, 100:] = WOODS; hi[50:60, :] = KEEP; ent[(0, 511)] = build_raster.encode_block(hi); ref[(0, 511)] = hi
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, 't.bin'); n = build_raster.write_file(p, ent)
        r = build_raster.Reader(p)
        check('format: header', r.nx == 512 and r.nz == 512 and r.block_cm == 131072 and r.rlo == 128 and r.rhi == 256)
        for k, v in ref.items():
            got = r.block(*k)
            check(f'format: block {k} round trip', got is not None and got.shape == v.shape and (got == v).all())
        check('format: absent block', r.block(100, 100) is None)
        check('format: kinds', [r.entry(*k)[2] for k in ((3, 4), (511, 0), (0, 511))] == [1, 2, 3])
        check('format: file size = header + index + chunks', n == os.path.getsize(p))


def test_calib():
    rng = np.random.RandomState(3)
    e = rng.uniform(-200e3, 200e3, 1000); n = rng.uniform(-150e3, 200e3, 1000)
    for q in (None, [[1e-3, -2e-3, 5e-4], [2e-3, 1e-3, -1e-3]]):
        c = Calib([[0.89, -0.066, 395000], [0.066, 0.89, 294000]], q)
        u, v = c.en2uv(e, n); e2, n2 = c.uv2en(u, v)
        err = np.max(np.hypot(e2 - e, n2 - n))
        check(f'calib: inverse round trip ({"quadratic" if q else "affine"})', err < 1e-3, f'max {err:.2e} m')
    la, lo = en2ll(*ll2en(51.1, 1.3)); check('calib: ll <-> en', abs(la - 51.1) < 1e-9 and abs(lo - 1.3) < 1e-9)
    x, y = ll2px(51.1, 1.3, 15); la, lo = px2ll(x, y, 15); check('mercator round trip', abs(la - 51.1) < 1e-9 and abs(lo - 1.3) < 1e-9)


def test_decoder():
    buf = bytes([0xFF, 0xFF, 20, 0xFF])
    polys, p, st = gamemap.decode_block(buf, 0)
    check('decoder: special block', p == 4 and polys[0][0] == 20 and st.get('special') == 1)
    r = gamemap.raster_block(polys, 32); check('decoder: special block fills', (r == 20).all())
    try:
        gd = find_gamedir()
    except SystemExit:
        print('SKIP decoder on game data (game directory not found)'); return
    gm = gamemap.GameMap(gd)
    pl = gm.block(300, 222)
    ats = {t & 0x1F for t, _ in pl if t < 128}
    check('decoder: block (300, 222) near Cap Gris-Nez holds sea and sand', 20 in ats and 28 in ats, f'types {sorted(ats)}')
    r = gamemap.raster_block(pl, 256)
    check('decoder: polygons cover the block', (r == 255).mean() < 0.02, f'unfilled {(r==255).mean():.4f}')


def test_fields():
    import fields
    P = fields.load_params()
    g = (np.arange(1200) + 0.5) * 10.0
    u, v = np.meshgrid(g + 100000.0, g + 200000.0)
    for i, r in enumerate(P['regions']):
        lab = np.full(u.shape, OPEN, np.uint8)
        fields.assign(lab, u, v, None, None, None, P, region=np.full(u.shape, i, np.int32))
        got = np.array([(lab == c).mean() for c in fields.USES]); want = np.diff(np.concatenate([[0], r['cum']]))
        check(f"fields: {r['name']} shares", np.abs(got - want).max() < 0.06, f"max error {np.abs(got - want).max():.3f}")
    a = fields.field_ids(u, v, 160, 230)
    b = np.concatenate([fields.field_ids(u[:600], v[:600], 160, 230), fields.field_ids(u[600:], v[600:], 160, 230)])
    check('fields: ids depend on position only', (a == b).all())
    lab = np.full(u.shape, WOODS, np.uint8); lab[::2] = OPEN
    fields.assign(lab, u, v, None, None, None, P, region=np.zeros(u.shape, np.int32))
    check('fields: other classes untouched', (lab[1::2] == WOODS).all() and not (lab == OPEN).any())


def test_roads():
    import roads
    from scipy import ndimage as ndi
    a = np.zeros((768, 768, 3), np.int16); a[:] = (240, 232, 214)
    for y in range(100, 700, 40):
        a[y:y + 2, 40:730] = (222, 201, 171)
    a[380:388, 40:730] = (157, 58, 21)
    road, main = roads.road_mask(a, np.ones(a.shape[:2], bool), 'npe')
    check('roads: npe A road found', road[380:388, 100:700].mean() > 0.9, f'{road[380:388, 100:700].mean():.2f}')
    check('roads: npe contours are not roads', road[90:370, :].mean() < 0.01, f'{road[90:370, :].mean():.3f}')
    sk = roads.thin(road); ls = roads.prune(roads.trace(sk), 10)
    ys = [p[0] for l in ls for p in l]
    check('roads: npe centre line on the band', len(ls) >= 1 and abs(np.mean(ys) - 383.5) < 2, f'{len(ls)} lines, mean row {np.mean(ys) if ys else -1:.1f}')
    a = np.zeros((768, 768, 3), np.int16); a[:] = (250, 250, 250)
    a[300:302, 40:730] = (30, 30, 30); a[306:308, 40:730] = (30, 30, 30)
    a[500:502, 40:730] = (30, 30, 30)
    road, _ = roads.road_mask(a, np.ones(a.shape[:2], bool), 'ign50')
    check('roads: ign50 cased road found', road[302:306, 100:700].mean() > 0.9, f'{road[302:306, 100:700].mean():.2f}')
    check('roads: ign50 single line is no road', road[480:520, :].mean() < 0.01, f'{road[480:520, :].mean():.3f}')


def test_keepzones():
    import keepzones as kz, math
    g = kz.Grid(-200, -200, 300, 300)
    sq = [[0, 0], [100, 0], [100, 100], [0, 100]]
    m = kz.zone_mask(g, polys=[sq], margin=50.0)
    polys = kz.mask_polys(g, m)
    want = 100 * 100 + 4 * 100 * 50 + math.pi * 50 ** 2
    a = kz.ring_area(polys[0]) if polys else 0
    check('keepzones: square + 50 m margin, one ccw outline', len(polys) == 1 and a > 0, f'{len(polys)} outlines, area {a:.0f}')
    check('keepzones: grown area within 3 %', abs(a - want) / want < 0.03, f'{a:.0f} vs {want:.0f}')
    check('keepzones: margin reached, not exceeded', kz.point_in_poly(50, 140, polys[0]) and not kz.point_in_poly(50, 165, polys[0])
          and not kz.point_in_poly(140, 140, polys[0]))
    check('keepzones: distance to polygon', kz.dist_to_poly(50, 50, sq) == 0 and abs(kz.dist_to_poly(130, 50, sq) - 30) < 1e-9)
    m2 = kz.zone_mask(kz.Grid(-500, -500, 1500, 500), points=[(0, 0), (1000, 0)], margin=300.0)
    check('keepzones: separate targets give separate zones', len(kz.trace(m2)) == 2)
    gl = kz.Grid(-50, -50, 450, 450)
    L = kz.mask_polys(gl, kz.zone_mask(gl, polys=[[[0, 0], [400, 0], [400, 100], [100, 100], [100, 400], [0, 400]]]))
    check('keepzones: L shape keeps its notch', len(L) == 1 and kz.point_in_poly(50, 300, L[0]) and not kz.point_in_poly(300, 300, L[0]))
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, 'T.BFI')
        open(f, 'w').write('ItemGroup\n{\tTarget\tUID_X,\n\tSimpleItem\ta_1=\n\t{\n\t\tPosn\n\t\t{\n\t\t\tAbs\n'
                           '\t\t\t{\tX\t100,\n\t\t\t\tZ\t{Select\t200,\t1,\t65536}\n\t\t\t}\n\t\t},\n'
                           '\t\tUIDBand\t\tDocksBAND,\n\t\tShape\t\tEMPTY\n\t}\n}\n')
        it = kz.parse_bfi(f)
    ok = len(it) == 1 and it[0]['X'] == 100 and it[0]['Z'] == 200 + 65536 and it[0]['parent'] == 'UID_X' and it[0]['band'] == 'DocksBAND'
    check('keepzones: BFI item, Select position, parent target', ok, str(it))
    base = [('A', 0), ('B', 0x100), ('C', 0x180)]
    check('keepzones: getbandfromUID walk', [kz.band_from_uid(base, u) for u in (5, 0x100, 0x17f, 0x200)] == ['A', 'B', 'B', 'C'])


test_classify(); test_format(); test_calib(); test_decoder(); test_fields(); test_roads(); test_keepzones()
print(f'{len(fails)} failed' if fails else 'all passed')
sys.exit(1 if fails else 0)
