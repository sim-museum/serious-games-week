# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
using Random
const SRC = get(ENV, "JR_SRC", "/home/user/sgw/SAT/jrpkg/juliaRacer/JuliaMotorMTK/src")
include(joinpath(SRC, "drive_log.jl")); using .DriveLog
using .DriveLog.RefLog
const LDMN = first(n for n in names(DriveLog.RefLog; all = true) if n != :SetupText && n != :RefLog && getfield(DriveLog.RefLog, n) isa Module)
@eval using .DriveLog.RefLog.$LDMN
const LDM = getfield(DriveLog.RefLog, LDMN)
const OUT = ARGS[1]
hx(s) = "x" * bytes2hex(codeunits(String(s)))
bits(x::Float64) = string(reinterpret(UInt64, x), base = 16)

function dump_meta(io, m)
    println(io, "meta driver ", hx(m.driver), " vehicle ", hx(m.vehicle), " venue ", hx(m.venue), " date ", hx(m.date),
            " time ", hx(m.time), " short_comment ", hx(m.short_comment), " event ", hx(m.event), " session ", hx(m.session),
            " comment ", hx(m.comment), " vehicle_type ", hx(m.vehicle_type), " vehicle_comment ", hx(m.vehicle_comment),
            " vehicle_weight ", m.vehicle_weight, " device_type ", hx(m.device_type), " device_serial ", m.device_serial,
            " device_version ", m.device_version)
end
function dump_sections(io, secs)
    for (s, es) in secs
        println(io, "section ", hx(s))
        for (k, v) in es; println(io, "entry ", hx(k), " ", hx(v)); end
    end
end
function mkdir_case(name); d = joinpath(OUT, name); mkpath(d); d; end

rng = MersenneTwister(20261201)
longs(n) = String(rand(rng, ['a':'z'; 'A':'Z'; ' '], n))
metas = [LDMeta(),
    LDMeta(driver = "Zoë Müller", vehicle = "Lotus 49", venue = "Nürburgring Nordschleife", date = "24/11/2026", time = "13:45:09",
           short_comment = "a short comment", event = "event name", session = "Qualifying", comment = "multi\nline comment\twith tab",
           vehicle_type = "F1", vehicle_comment = "veh comment", vehicle_weight = 640, device_type = "ADL3", device_serial = 0xdeadbeef, device_version = 421),
    LDMeta(driver = longs(100) * "é", vehicle = longs(70), venue = longs(63) * "ü", date = longs(20), time = longs(16), short_comment = "é"^40,
           event = longs(64), session = longs(70), comment = longs(1100), vehicle_type = longs(40), vehicle_comment = "ü"^20, device_type = "toolongtype")]

function raw_case(ci, meta, nch)
    d = mkdir_case("raw$ci")
    types = [Int16, Int32, Float16, Float32, Float64]
    chans = LDChannel[]
    for i in 1:nch
        T = types[mod1(i + ci, 5)]
        n = rand(rng, [0, 1, 2, 3, 7, 101, 1000, 4097])
        data = T <: Integer ? rand(rng, T, n) : T.(randn(rng, n) .* 10.0^rand(rng, -3:6))
        if T <: AbstractFloat && n > 3; data[2] = T(NaN); data[3] = T(-Inf); end
        push!(chans, LDChannel(longs(rand(rng, 1:40)) * (i == 2 ? "é" : ""), "u$i" * "é"^(i % 3) * longs(rand(rng, 0:14)), rand(rng, [1, 10, 60, 360, 1000, 65535]), data;
                               short = longs(rand(rng, 0:9)), shift = rand(rng, -5:5), mul = rand(rng, 1:3), scale = rand(rng, 1:4), dec = rand(rng, -2:2)))
    end
    write_ld(joinpath(d, "out.ld"), LDFile(meta, chans))
    nb = rand(rng, 0:6)
    beacons = sort!(rand(rng, nb) .* 300)
    nb > 0 && (beacons[1] = 0.0000005)
    nb > 1 && (beacons[2] = 12.3456785)
    details = ["Total Laps" => string(nb + 1), "a&b<c>\"d\"" => "x&amp;y <z> \"q\"", "Empty" => "", "Uni" => "Zoë"]
    write_ldx(joinpath(d, "out.ldx"), LDXInfo(details, beacons))
    secs = ["one" => [("k.a", "v 1"), ("k.b", "")], "two" => [("drivers.0.car_idx", "3 = x"), ("é", "ü")]]
    write_session_text(joinpath(d, "out.session.txt"), secs; title = "title é")
    open(joinpath(d, "dump.txt"), "w") do io
        println(io, "kind raw"); dump_meta(io, meta)
        for c in chans
            T = eltype(c.data)
            println(io, "chan ", hx(c.name), " ", hx(c.short), " ", hx(c.unit), " ", c.freq, " ", T, " ", c.shift, " ", c.mul, " ", c.scale, " ", c.dec, " ", length(c.data), " ",
                    bytes2hex(collect(reinterpret(UInt8, c.data))))
        end
        for b in beacons; println(io, "beacon ", bits(b)); end
        for (k, v) in details; println(io, "detail ", hx(k), " ", hx(v)); end
        println(io, "title ", hx("title é")); dump_sections(io, secs)
    end
end
for ci in 1:6; raw_case(ci, metas[mod1(ci, 3)], [1, 2, 5, 12, 40, 3][ci]); end

function rand_value(rng, T)
    r = rand(rng)
    if T <: Integer
        r < 0.1 && return NaN
        r < 0.2 && return rand(rng, -40000:40000) + 0.5
        r < 0.3 && return 1e12 * (rand(rng) - 0.5)
        r < 0.4 && return Float64(rand(rng, 0:5))
        return randn(rng) * 3000
    else
        r < 0.05 && return NaN
        r < 0.1 && return Inf
        r < 0.2 && return 0.0
        r < 0.3 && return ldexp(Float64(rand(rng, 1:2^11 - 1)) + 0.5 + (rand(rng) < 0.5 ? 1e-12 : -1e-12), rand(rng, -24:15)) * rand(rng, (-1, 1))
        r < 0.4 && return reinterpret(Float64, reinterpret(UInt64, Float64(Float32(rand(rng) * 100))) | UInt64(rand(rng, 0:1)) << 28)
        r < 0.5 && return 7e4 * randn(rng)
        return randn(rng) * 10.0^rand(rng, -6:6)
    end
end
function drive_case(name, table_path, nrows, meta; with_session = true, lapmode = :normal, tick = 60, setup_from = nothing)
    d = mkdir_case(name)
    chans = drive_channels(table_path)
    rows = Dict{String,Float64}[]
    lap = 1.0
    for r in 1:nrows
        row = Dict{String,Float64}()
        for c in chans
            c.name != "lap" && rand(rng) < 0.15 && continue
            row[c.name] = c.name == "lap" ? lap : rand_value(rng, c.T)
        end
        if rand(rng) < 0.1; row["not_in_table_$(r % 3)"] = 1.0; end
        push!(rows, row)
        lapmode == :normal && rand(rng) < 0.06 && (lap += 1)
        lapmode == :long && rand(rng) < 0.0007 && (lap += 1)
        lapmode == :fixed && r % (1500 + 7*r÷1500) == 0 && (lap += 1)
        lapmode == :dec && rand(rng) < 0.01 && (lap += rand(rng) < 0.3 ? -1 : 1)
    end
    secs = with_session ? ["a" => [("x", "1"), ("y.z", "two words")], "b" => [("k", "v")]] : nothing
    base = joinpath(d, "out")
    pp = setup_from === nothing ? nothing : DriveLog.RefLog.SetupText.setup_params_of(DriveLog.RefLog.SetupText.read_setup_text(setup_from))
    r = write_drive_log(base, rows; tick = tick, meta = meta, session = secs, chans = chans, setup = pp)
    open(joinpath(d, "dump.txt"), "w") do io
        println(io, "kind drive"); dump_meta(io, meta); println(io, "tick ", tick)
        for c in chans; println(io, "ctab ", hx(c.name), " ", c.T, " ", c.k, " ", hx(c.unit)); end
        for row in rows
            print(io, "row ", length(row))
            for (k, v) in row; print(io, " ", hx(k), ":", bits(v)); end
            println(io)
        end
        setup_from === nothing || println(io, "setup ", setup_from)
        println(io, "dropped ", join(hx.(r.dropped), " "))
        secs === nothing || dump_sections(io, secs)
    end
end
real = joinpath(SRC, "drive_log_channels.txt")
synth = joinpath(OUT, "synth_table.txt")
write(synth, """
# synthetic
lap | int16 | 1 | 
speed | float16 | 1 | kph
f16fast | float16 | 3 | x
i16x3 | int16 | 3 | n
i32 | int32 | 2 | n
f32 | float32 | 6 | m
f64 | float64 | 6 | s
f64b | float64 | 1 | s
""")
nolap = joinpath(OUT, "nolap_table.txt")
write(nolap, "a | float32 | 1 | m\nb | int32 | 2 | \n")
drive_case("drive_real_a", real, 1200, metas[2])
drive_case("drive_real_b", real, 37, metas[1]; with_session = false)
drive_case("drive_real_1row", real, 1, metas[3])
drive_case("drive_real_0row", real, 0, metas[1])
drive_case("drive_synth_a", synth, 5000, metas[2])
drive_case("drive_synth_odd", synth, 4097, metas[3]; lapmode = :dec)
drive_case("drive_synth_long", synth, 20000, metas[1]; lapmode = :long, tick = 60)
drive_case("drive_synth_tick1", synth, 700, metas[1]; tick = 1)
drive_case("drive_synth_slow", synth, 20000, metas[2]; lapmode = :long, tick = 1)
drive_case("drive_nolap", nolap, 55, metas[2])
println("oracle written")
drive_case("drive_synth_vlong", synth, 9000, metas[1]; lapmode = :long, tick = 1)
drive_case("drive_synth_fixed", synth, 7000, metas[2]; lapmode = :fixed, tick = 1)
REFD = "/home/user/sgw/SAT/jrpkg/data/reference"
setups = String[]
for (d, _, fs) in walkdir(REFD), f in fs; endswith(f, ".setup.txt") && push!(setups, joinpath(d, f)); end
sort!(setups)
for (i, k) in enumerate((1, length(setups) ÷ 2, length(setups)))
    drive_case("drive_setup$i", real, 300, metas[mod1(i, 3)]; setup_from = setups[k])
end
