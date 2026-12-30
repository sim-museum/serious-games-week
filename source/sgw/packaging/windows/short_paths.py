#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Short paths in the Windows release: Explorer's "Extract all" stops at 260 characters, destination included.

  short_paths.py apply RELEASE_FOLDER     rename the over-long folders and files of the flight sim's game data (below), and
                                          change the read-me lines that name them; safe to run again
  short_paths.py gate ZIP [--max 150]     list the 10 longest paths in ZIP; exit 1 when one is longer than --max

Only files nothing reads by name are renamed: the optional skin folders (the player copies their Imagemap/Maskmap into the
game folder by hand, as their read-me says) and one BDG Advisor settings file (the advisor lists every *.xml it finds).
The engine, the launchers and sgw.exe name none of them.
"""
import os
import sys
import zipfile

GAME = "SUN/drive_c/Program Files/Rowan Software/Battle Of Britain"

RENAMES = [
    ("OPTIONAL-BF109-HighResSkinAlternative-AllBattle", "OPT-BF109-HIRES-ALLBATTLE"),
    ("OPTIONAL-BF109-HighResSkinAlternative-LateBattle", "OPT-BF109-HIRES-LATEBATTLE"),
    ("OPTIONAL-Bf109-Bf110-LATEBATTLE schemes", "OPT-BF109-BF110-LATEBATTLE"),
    ("OPTIONAL-Hurricane-LATEBATTLE schemes", "OPT-HURRICANE-LATEBATTLE"),
    ("OPTIONAL-LUFTWAFFE Bomber emblems", "OPT-BOMBER-EMBLEMS"),
    ("OPTIONAL-ME110 emblems", "OPT-ME110-EMBLEMS"),
    ("OPTIONAL-NEW-ENGINE-SOUNDS", "OPT-ENGINE-SOUNDS"),
    ("OPTIONAL-SPITFIRE-VARIANTS", "OPT-SPITFIRE"),
    ("OPTIONAL-Stuka emblems", "OPT-STUKA-EMBLEMS"),
    ("OPT-SPITFIRE/No-roundels_54_66_74_92_222_266_610Sq", "OPT-SPITFIRE/No-roundels"),
    ("OPT-SPITFIRE/No-roundels/Spit_no_roundels_54_66_74_92_222_266_610Sq.jpg", "OPT-SPITFIRE/No-roundels/Spit_no_roundels.jpg"),
    ("OPT-SPITFIRE/Wingtip-roundels_19_41_602_603_609Sq", "OPT-SPITFIRE/Wingtip-roundels"),
    ("OPT-SPITFIRE/Wingtip-roundels/Spit_wingtip_roundels_19_41_602_603_609Sq.jpg",
     "OPT-SPITFIRE/Wingtip-roundels/Spit_wingtip_roundels.jpg"),
    ("BDGAdvisor/Let me input the gfx card and framerate (tweak the so called cardbase).xml",
     "BDGAdvisor/Let me input the gfx card and framerate (cardbase).xml"),
]

EDITS = [
    ("Readme_artwork.txt", b"\\OPTIONAL-NEW-ENGINE-SOUNDS folder", b"\\OPT-ENGINE-SOUNDS folder"),
    ("OPT-SPITFIRE/Readme-SPITFIRE-VARIANTS.txt", b"\\No-roundels_54_66_74_92_222_266_610Sq  ",
     b"\\No-roundels         squadrons 54, 66, 74, 92, 222, 266 and 610"),
    ("OPT-SPITFIRE/Readme-SPITFIRE-VARIANTS.txt", b"\\Wingtip-roundels_19_41_602_603_609Sq",
     b"\\Wingtip-roundels    squadrons 19, 41, 602, 603 and 609"),
    ("OPT-SPITFIRE/Readme-SPITFIRE-VARIANTS.txt", b"are listed in the folder name.", b"are listed above."),
]


def apply(root):
    game = os.path.join(root, GAME)
    if not os.path.isdir(game):
        sys.exit("short_paths: no %s in %s" % (GAME, root))
    for old, new in RENAMES:
        o, n = os.path.join(game, old), os.path.join(game, new)
        if os.path.lexists(o) and os.path.lexists(n):
            sys.exit("short_paths: both %s and %s exist" % (old, new))
        if os.path.lexists(o):
            os.rename(o, n)
            print("   renamed %s -> %s" % (old, new))
        elif not os.path.lexists(n):
            sys.exit("short_paths: neither %s nor %s in the game folder" % (old, new))
    for rel, old, new in EDITS:
        p = os.path.join(game, rel)
        b = open(p, "rb").read()
        if b.count(old) == 1:
            st = os.stat(p)
            open(p, "wb").write(b.replace(old, new))
            os.utime(p, ns=(st.st_atime_ns, st.st_mtime_ns))
            print("   %s: %s" % (rel, new.decode()))
        elif new not in b:
            sys.exit("short_paths: %s holds neither %r nor %r" % (rel, old, new))
    left = [d for d in os.listdir(game) if d.startswith("OPTIONAL")]
    if left:
        sys.exit("short_paths: optional folders not in the list: %s" % ", ".join(left))


def gate(zpath, limit):
    names = zipfile.ZipFile(zpath).namelist()
    names.sort(key=lambda n: (-len(n), n))
    over = [n for n in names if len(n) > limit]
    print("   the 10 longest paths in %s (limit %d characters, the zip's top folder included):" % (os.path.basename(zpath), limit))
    for n in names[:10]:
        print("   %4d %s" % (len(n), n))
    if over:
        print("   %d paths are longer than %d: Windows Explorer cannot unpack them under a usual folder" % (len(over), limit))
        return 1
    print("   %d entries, longest %d: within %d" % (len(names), len(names[0]) if names else 0, limit))
    return 0


def main(a):
    if len(a) == 2 and a[0] == "apply":
        apply(a[1])
        return 0
    if len(a) in (2, 4) and a[0] == "gate":
        limit = int(a[3]) if len(a) == 4 and a[2] == "--max" else 150
        return gate(a[1], limit)
    sys.exit(__doc__)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
