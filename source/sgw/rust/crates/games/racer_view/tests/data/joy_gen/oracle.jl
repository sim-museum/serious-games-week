# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
include(joinpath(ENV["JULIARACER"], "demo", "native", "joycfg.jl"))
using .JoyCfg
gain = 450.0/10.0/rad2deg(0.30); lim = max(1.0, min(450.0, 420.0)/10.0/rad2deg(0.30))
open(joinpath(@__DIR__, "expected.tsv"), "w") do io
    for ln in eachline(joinpath(@__DIR__, "cases.tsv"))
        p = split(ln, '\t'; keepempty=true)
        v = parse.(Float64, split(p[1], ','))
        js = parse.(Float64, split(p[2], ','))
        bs = isempty(strip(p[3])) ? Int[] : parse.(Int, split(p[3], ','))
        m = JoyCfg.JoyMap(JoyCfg.Ctrl(round(Int,v[1]),v[2],v[3]), JoyCfg.Ctrl(round(Int,v[4]),v[5],v[6]), JoyCfg.Ctrl(round(Int,v[7]),v[8],v[9]), JoyCfg.Ctrl(round(Int,v[10]),v[11],v[12]),
                          round(Int,v[13]), round(Int,v[14]), round(Int,v[15]), v[16], v[17])
        s, t, b, c, u, d = JoyCfg.apply(m, js, bs)
        sp = JoyCfg.steer_physical(m, js, gain; lim = lim)
        println(io, join([repr(s), repr(t), repr(b), repr(c), u ? 1 : 0, d ? 1 : 0, repr(sp)], ','))
    end
end
