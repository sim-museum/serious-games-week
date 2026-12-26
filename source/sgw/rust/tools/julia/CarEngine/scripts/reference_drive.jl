# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
using CarEngine

const OUT = get(ARGS, 1, joinpath(@__DIR__, "..", "..", "..", "..", "crates", "games", "racer_phys", "tests", "data", "enginetemp_ref.csv"))
const TA = 25.6
cases = [
    ("67", 1.0, 1.0, :warm),
    ("67", 10500 / 9000, 405 / 400, :warm),
    ("55", 0.8, 0.8, :cold),
]
mkpath(dirname(OUT))
open(OUT, "w") do io
    println(io, "set,kr,kp,start,t,water,oil,metal,fuel_kg")
    for (set, kr, kp, start) in cases
        s = set == "67" ? spec67(; kr, kp) : spec55(; kr, kp)
        st = start == :warm ? warm_state(s) : cold_state(TA)
        for (t, tc, to, tm, fuel) in run_drive(s, st; T = 300.0, dt = 1 / 60, Ta = TA, every = 1.0)
            println(io, join((set, repr(kr), repr(kp), start, repr(t), repr(tc), repr(to), repr(tm), repr(fuel)), ","))
        end
    end
end
println("wrote ", OUT)
