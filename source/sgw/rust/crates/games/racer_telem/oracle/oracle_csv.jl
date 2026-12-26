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
const write_csv_fn = getfield(LDM, first(n for n in names(LDM) if occursin(r"^write_.*_csv$", string(n))))
const read_csv_fn = getfield(LDM, first(n for n in names(LDM) if occursin(r"^read_.*_csv$", string(n))))
const CSVNAME = "Telemetry CSV File"
const OUT = ARGS[1]
hx(s) = "x" * bytes2hex(codeunits(String(s)))
bits(x::Float64) = string(reinterpret(UInt64, x), base = 16)
rng = MersenneTwister(77)
mkpath(OUT)
meta = LDMeta(driver = "Zoë \"Q\", Müller", vehicle = "Car, 1", venue = "Ring", date = "24/11/2026", time = "13:45:09", short_comment = "c", session = "Race", vehicle_comment = "vc")
function special(T, n)
    v = T.(randn(rng, n) .* 10.0 .^ rand(rng, -6:6, n))
    sp = T.([NaN, Inf, -Inf, 1e-5, 1e22, -0.0, 0.1, 3.0, 65504.0, 6.1e-5, 1e-7, 123456.0, 0.3333333])
    for (i, s) in enumerate(sp); i <= n && (v[i] = s); end
    v
end
cases = Dict{String,Any}()
function wcase(name, rate, names, units, cols; beacons = Float64[])
    d = joinpath(OUT, name); mkpath(d)
    write_csv_fn(joinpath(d, "out.csv"), meta, rate, names, units, cols; beacons = beacons)
    open(joinpath(d, "dump.txt"), "w") do io
        println(io, "rate ", rate isa Integer ? "i" : "f", " ", rate isa Integer ? string(rate) : bits(Float64(rate)))
        println(io, "names ", join(hx.(names), " ")); println(io, "units ", join(hx.(units), " "))
        println(io, "beacons ", join(bits.(beacons), " "))
        for c in cols; println(io, "col ", eltype(c), " ", length(c), " ", bytes2hex(collect(reinterpret(UInt8, c)))); end
    end
end
wcase("csv_f64", 60, ["a", "b,\"c\"", "ü"], ["m", "", "rad/s"], [special(Float64, 50), special(Float64, 50), special(Float64, 50)]; beacons = [1.5, 2.25])
wcase("csv_f32", 59.94, ["a", "b"], ["x", "y"], [special(Float32, 1000), special(Float32, 1000)])
wcase("csv_int", 10, ["i16", "i32"], ["", "n"], [rand(rng, Int16, 40), rand(rng, Int32, 40)]; beacons = [0.0, 12.5, 3.0e-7])
wcase("csv_f16", 100, ["h"], ["u"], [special(Float16, 60)])
wcase("csv_mixed", 25, ["a", "b", "c", "d", "e"], ["", "", "", "", ""], [[1.5], Float32[2.5], Int16[3], Int32[4], Float16[5.5]])
wcase("csv_n0", 60, ["a", "b"], ["", ""], [Float64[], Int16[]])
wcase("csv_nc0", 60, String[], String[], Vector[])
wcase("csv_rate_float_int", 60.0, ["a"], [""], [special(Float64, 5)])
function wtxt(name, text); mkpath(joinpath(OUT, name)); write(joinpath(OUT, name, "out.csv"), text); end
good = read(joinpath(OUT, "csv_f64", "out.csv"), String)
lines = split(good, "\n")
wtxt("err_empty", "")
wtxt("err_noformat", "\"Foo\",\"x\"\n\n\"Time\",\"a\"\n\"s\",\"\"\n")
wtxt("err_unbalanced", replace(good, "\"Venue\",\"Ring\"" => "\"Venue\",\"Ring"))
wtxt("err_shortrow", good * "\"1.0\",\"2\"\n")
wtxt("err_badnum", good * "\"1.0\",\"2\",\"x\",\"4\"\n")
wtxt("err_badtime", good * "\"t\",\"2\",\"3\",\"4\"\n")
wtxt("err_notime", replace(good, "\"Time\",\"a\"" => "\"T\",\"a\""))
wtxt("err_units", replace(good, "\"s\",\"m\"" => "\"s\",\"m\",\"zz\""))
wtxt("err_noheader", join(lines[1:11], "\n") * "\n")
wtxt("ok_crlf", replace(good, "\n" => "\r\n"))
wtxt("ok_blank_rows", good * "\n   \n\"9.0\",\"1\",\"2\",\"3\"\n")
wtxt("ok_ints_floaty", "\"Format\",\"" * CSVNAME * "\"\n\n\"Time\",\"a\",\"b\"\n\"s\",\"\",\"\"\n\n\n\"0.0\",\"1\",\"+7\"\n\"0.1\",\"-3\",\" 8 \"\n")
wtxt("err_int_float", "\"Format\",\"" * CSVNAME * "\"\n\n\"Time\",\"a\"\n\"s\",\"\"\n\n\n\"0.0\",\"1.5\"\n")
wtxt("err_int_empty", "\"Format\",\"" * CSVNAME * "\"\n\n\"Time\",\"a\"\n\"s\",\"\"\n\n\n\"0.0\",\"\"\n")
wtxt("ok_numforms", "\"Format\",\"" * CSVNAME * "\"\n\n\"Time\",\"a\"\n\"s\",\"\"\n\n\n\"0\",\"1e3\"\n\"1\",\"0x10\"\n\"2\",\"-Inf\"\n\"3\",\"nan\"\n\"4\",\".5\"\n\"5\",\"5.\"\n\"6\",\"1e400\"\n")
files = String[]
for (d, _, fs) in walkdir(OUT), f in fs; endswith(f, ".csv") && push!(files, joinpath(d, f)); end
sort!(files)
open(joinpath(OUT, "csv_read.txt"), "w") do io
    for p in files, (tn, T) in (("F64", Float64), ("F32", Float32), ("I16", Int16), ("I32", Int32))
        println(io, "FILE ", relpath(p, OUT), " ", tn)
        try
            r = read_csv_fn(p; eltype = T)
            for (k, v) in r.meta; println(io, "meta ", hx(k), " ", join(hx.(v), " ")); end
            println(io, "names ", join(hx.(r.names), " ")); println(io, "units ", join(hx.(r.units), " "))
            println(io, "time ", join(bits.(r.time), " "))
            for j in 1:size(r.data, 2); println(io, "col ", length(r.data[:, j]), " ", bytes2hex(collect(reinterpret(UInt8, r.data[:, j])))); end
        catch e
            println(io, "ERR")
        end
    end
end
println("csv oracle written, ", length(files), " files")
