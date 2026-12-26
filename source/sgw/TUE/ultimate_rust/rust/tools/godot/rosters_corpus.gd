# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
extends SceneTree
const ETH := ["east_asian", "white", "black", "nonsense"]
const GROUPS := ["european", "east_asian", "south_asian", "southeast_asian", "middle_eastern", "indigenous",
		"latin_american", "african", "multiracial"]

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var cases := int(a[1]) if a.size() > 1 else 500
	var out := FileAccess.open(a[0], FileAccess.WRITE)
	var r := RandomNumberGenerator.new()
	r.seed = 4242
	for k in cases:
		var toks: Array = []
		var t := r.randi_range(0, 1)
		var n := r.randi_range(0, 17)
		toks.append("of%d:%s" % [t, str(Rosters.of(t))])
		toks.append("draw:%s" % str(Rosters.draw(Rosters.of(t), n, r)))
		toks.append("s:%d" % r.state)
		var e: String = ETH[r.randi_range(0, 3)]
		toks.append("var:%s" % Rosters.variant_for(e, r))
		toks.append("s:%d" % r.state)
		toks.append("grp:%s" % Rosters.pickup_group(r))
		toks.append("s:%d" % r.state)
		var g: String = GROUPS[r.randi_range(0, GROUPS.size() - 1)]
		var gender := "f" if r.randi_range(0, 1) == 0 else "m"
		toks.append("look:%s" % Rosters.pickup_look(g, gender, r))
		toks.append("s:%d" % r.state)
		out.store_line("case %d %s" % [k, " ".join(PackedStringArray(toks))])
	out.close()
	print("rosters_corpus: ", cases, " cases")
	quit(0)
