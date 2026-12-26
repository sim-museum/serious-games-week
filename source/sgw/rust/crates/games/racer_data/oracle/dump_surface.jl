# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
using Random
const N = "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native"
const DATA = "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks"
const OUT = ARGS[1]; mkpath(OUT)
include(joinpath(N, "classicdat.jl")); include(joinpath(N, "classic3do.jl")); include(joinpath(N, "classictrack.jl"))
using JRTrack
hx(u) = string(u; base = 16, pad = 16)
jb(x) = "\"" * hx(reinterpret(UInt64, Float64(x))) * "\""
function fh(v)
    h = 0xcbf29ce484222325
    for x in v, i in 0:7
        h = (h ⊻ ((reinterpret(UInt64, Float64(x)) >> (8i)) & 0xff)) * 0x00000100000001b3
    end
    hx(h)
end
flat2(v) = [c for p in v for c in p]
let rng = MersenneTwister(5), bad = 0
    for _ in 1:100000
        x = randn(rng) * 10.0^rand(rng, -3:3); y = randn(rng) * 10.0^rand(rng, -3:3)
        h = hypot(x, y); b = Float64(sqrt(big(x)^2 + big(y)^2)); bad += h != b
    end
    open(joinpath(OUT, "surface.jsonl"), "w") do io; println(io, "{\"k\":\"hypot_fma\",\"v\":$(bad == 0),\"bad\":$bad}"); end
end
function writemesh(path, mesh)
    texs = String[]; ids = Dict{String,UInt32}()
    for t in mesh.tris; haskey(ids, t.tex) || (push!(texs, t.tex); ids[t.tex] = UInt32(length(texs) - 1)); end
    open(path, "w") do io
        write(io, UInt32(length(mesh.tris)), UInt32(length(texs)))
        for s in texs; write(io, UInt32(sizeof(s))); write(io, s); end
        for t in mesh.tris
            for i in 1:3, j in 1:3; write(io, t.p[i][j]); end
            write(io, ids[t.tex])
        end
    end
end
function hatdump(hat)
    "{\"n\":$(length(hat.tris)),\"nx\":$(hat.nx),\"nz\":$(hat.nz),\"x0\":$(jb(hat.x0)),\"z0\":$(jb(hat.z0)),\"tris\":\"$(fh(flat2([(t.a..., t.b..., t.c...) for t in hat.tris])))\",\"blen\":\"$(fh(length.(hat.buckets)))\",\"bidx\":\"$(fh(reduce(vcat, hat.buckets; init = Int[])))\"}"
end
function surfdump(s)
    "{\"n\":$(length(s.pos)),\"nx\":$(s.nx),\"nz\":$(s.nz),\"lap\":$(jb(s.lap_length)),\"pos\":\"$(fh(flat2(s.pos)))\",\"perp\":\"$(fh(flat2(s.perp)))\",\"hw\":\"$(fh(flat2(s.halfwidth)))\",\"ld\":\"$(fh(s.lapdist))\",\"blen\":\"$(fh(length.(s.buckets)))\",\"bidx\":\"$(fh(reduce(vcat, s.buckets; init = Int[])))\"}"
end
for (ti, tr) in enumerate(["zandvort", "watglen", "monza", "rouen", "nurburg", "spa67"])
    dir = joinpath(DATA, tr); datp = joinpath(dir, first(f for f in readdir(dir) if lowercase(f) == tr * ".dat"))
    d = CLASSICDat.parse_dat(datp)
    tmp = mktempdir(); trkp = joinpath(tmp, tr * ".trk"); write(trkp, d[tr * ".trk"]); p3 = joinpath(tmp, tr * ".3do"); write(p3, d[tr * ".3do"])
    mesh = CLASSIC3DO.parse_3do(p3)
    writemesh(joinpath(OUT, tr * ".mesh.bin"), mesh)
    cl = CLASSICTrack.trk_centreline(trkp); ta = CLASSICTrack.trk_altitude(trkp)
    rng = MersenneTwister(100 + ti)
    variants = [("A", () -> CLASSICTrack.build_hat(mesh)),
                ("B", () -> CLASSICTrack.build_hat(mesh; drop_overpass = true, road_pred = lt -> !occursin("grass", lt), exclude_pred = lt -> occursin("shadow", lt)))]
    Q = nothing
    for (vn, mk) in variants
        hat = mk()
        al = CLASSICTrack.align_centreline(cl, hat)
        surf = CLASSICTrack.build_surface(al, hat)
        if Q === nothing
            xs = [p[1] for t in hat.tris for p in (t.a, t.b, t.c)]; zs = [p[3] for t in hat.tris for p in (t.a, t.b, t.c)]
            q = Float64[]
            for _ in 1:2000
                i = rand(rng, 1:length(surf.pos)); p = surf.pos[i]; pq = surf.perp[i]; o = (rand(rng) - 0.5) * 50; a = (rand(rng) - 0.5) * 6
                push!(q, p[1] + o * pq[1] + a * pq[3], p[3] + o * pq[3] - a * pq[1])
            end
            for _ in 1:1000
                push!(q, minimum(xs) + rand(rng) * (maximum(xs) - minimum(xs)), minimum(zs) + rand(rng) * (maximum(zs) - minimum(zs)))
            end
            Q = q; write(joinpath(OUT, tr * ".q.f64"), Q)
        end
        pts = [(Q[2i-1], Q[2i]) for i in 1:length(Q)÷2]
        r1 = Float64[]; r2 = Float64[]; nf = 0
        for (x, z) in pts
            h = JRTrack.hat3d(hat, x, z; ref = Inf); h2 = JRTrack.hat3d(hat, x, z; ref = 5.0); nf += h[3]
            push!(r1, h[1], h[2][1], h[2][2], h[2][3], h[3]); push!(r2, h2[1], h2[2][1], h2[2][2], h2[2][3], h2[3])
        end
        s1 = Float64[]; s2 = Float64[]; non = 0
        for (x, z) in pts
            for (poly, out) in ((false, s1), (true, s2))
                JRTrack.hat_polyline!(poly); r = JRTrack.hat(surf, x, z)
                push!(out, r.height, r.normal[1], r.normal[2], r.normal[3], r.on_track, r.lateral, r.lapdist, r.found, r.perp[1], r.perp[2]); poly || (non += r.on_track)
            end
        end
        JRTrack.hat_polyline!(false)
        hf = CLASSICTrack.trk_height_field(ta, surf, hat)
        hfs = "null"
        if hf !== nothing
            vals = Float64[]; np = length(surf.pos)
            for k in 0:1499; push!(vals, hf(1 + (np - 1) * k / 1499 + 0.37 * (k % 3), (k % 13 - 6) * 0.9)); end
            hfs = "\"$(fh(vals))\""
        end
        println("done $tr $vn")
        open(joinpath(OUT, "surface.jsonl"), "a") do io
            println(io, "{\"track\":\"$tr\",\"v\":\"$vn\",\"hat\":$(hatdump(hat)),\"nfound\":$nf,\"h3\":\"$(fh(r1))\",\"h3ref\":\"$(fh(r2))\",\"aligned\":{\"n\":$(length(al)),\"hash\":\"$(fh(flat2(al)))\"},\"surf\":$(surfdump(surf)),\"hat\":\"$(fh(s1))\",\"hatpoly\":\"$(fh(s2))\",\"ontrack\":$non,\"hf\":$hfs}")
        end
    end
    syn = [(100cos(2pi * k / 400) + (k == 100 ? 6.0 : 0.0), 60sin(2pi * k / 400) + (k == 250 ? -5.0 : 0.0)) for k in 0:399]
    syn2 = copy(syn); syn2[50], syn2[51] = syn2[51], syn2[50]
    open(joinpath(OUT, "surface.jsonl"), "a") do io
        for (nm, c) in (("cl", cl), ("syn", syn), ("syn2", syn2))
            df = CLASSICTrack.defold(c); dj = CLASSICTrack.dejog(c)
            println(io, "{\"track\":\"$tr\",\"k\":\"fold\",\"in\":\"$nm\",\"defold\":{\"n\":$(length(df)),\"hash\":\"$(fh(flat2(df)))\"},\"dejog\":{\"n\":$(length(dj)),\"hash\":\"$(fh(flat2(dj)))\"}}")
        end
    end
    rm(tmp; recursive = true)
end
println("done")
