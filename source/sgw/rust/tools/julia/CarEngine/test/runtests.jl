# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
using CarEngine, Test

const S67 = spec67()
const S55 = spec55(kr = 0.8, kp = 0.8)

@testset "CarEngine" begin
    @testset "parameter sanity: the fuel energy split at full power" begin
        for s in (S67, S55, spec67(kr = 8800 / 9000, kp = 330 / 400), spec67(kr = 11500 / 9000, kp = 414 / 400))
            st = steady_state(s, 8000s.kr, 1.0, 60.0)
            f = flows(s, st, 8000s.kr, 1.0, 60.0, 20.0)
            brake, coolant, oil, exh = f.Pb / f.Qf, f.Qmc / f.Qf, (f.Qpist + s.b_fric_oil * f.Pf) / f.Qf, f.Qexh / f.Qf
            @test 0.22 < brake < 0.32
            @test 0.22 < coolant < 0.32
            @test 0.04 < oil < 0.09
            @test 0.30 < exh < 0.50
            @test s.a_wall + s.a_piston + s.eta_ind < 1
            bsfc = f.Qf / CarEngine.LHV * 3.6e9 / f.Pb
            @test 270 < bsfc < 360
        end
        _, _, _, qf = engine_power(S67, 8000.0, 1.0)
        @test abs(qf / CarEngine.LHV * 3600 - 77.9) / 77.9 < 0.05
        @test 230e3 < engine_power(S67, 8650.0, 1.0)[3] < 270e3
        @test engine_power(S67, 0.0, 1.0) == (0.0, 0.0, 0.0, 0.0)
    end

    @testset "energy balance at steady state" begin
        for (s, rpm, thr, v) in ((S67, 8000.0, 1.0, 60.0), (S67, 6000.0, 0.5, 40.0), (S55, 6400.0, 1.0, 55.0), (S67, 2000.0, 0.0, 0.0))
            st = steady_state(s, rpm, thr, v)
            f = flows(s, st, rpm, thr, v, 20.0)
            @test max(abs(f.dTm), abs(f.dTc), abs(f.dTo)) < 1e-6
            @test isapprox(f.Qf, f.Pb + f.Qexh + f.Qrad + f.Qoc + f.Qma; rtol = 1e-4)
        end
    end

    @testset "steady temperatures at sustained full power are period racing figures" begin
        st = steady_state(S67, 8000.0, 1.0, 60.0)
        @test 85 < st.Tc < 95 && 100 < st.To < 115
        st = steady_state(S55, 6400.0, 1.0, 60.0)
        @test 80 < st.Tc < 95 && 90 < st.To < 115
        @test st.Tm > st.To > st.Tc
    end

    @testset "warm-up from cold and the race-start state" begin
        r = run_drive(S67, cold_state(20.0); T = 300.0, Ta = 20.0, every = 1.0)
        t70 = first(x[1] for x in r if x[2] >= 70.0)
        @test 30 < t70 < 180
        @test all(x -> x[2] < 100 && x[3] < 115, r)
        st = warm_state(S67); step!(st, S67, 2000.0, 0.0, 0.0, 20.0, 60.0)
        @test S67.warm_c < st.Tc < S67.warm_c + 5
        st = warm_state(S67); step!(st, S67, 0.0, 0.0, 0.0, 20.0, 600.0)
        @test 20 < st.Tc < S67.warm_c && st.fuel == 0.0
    end

    @testset "the thermostat" begin
        @test thermostat_open(S67, S67.th_open - 5) == S67.th_min
        @test thermostat_open(S67, S67.th_full + 1) == 1.0
        @test thermostat_open(S67, 0.5 * (S67.th_open + S67.th_full)) ≈ S67.th_min + 0.5 * (1 - S67.th_min)
        st = steady_state(S67, 5000.0, 0.3, 50.0)
        @test S67.th_open - 1 < st.Tc < S67.th_full
        open_rad = EngineSpec(; (k => getfield(S67, k) for k in fieldnames(EngineSpec))..., th_open = -100.0, th_full = -90.0)
        @test steady_state(open_rad, 5000.0, 0.3, 50.0).Tc < st.Tc - 5
    end

    @testset "cooling depends on the air speed" begin
        g(v) = air_conductance(S67.rad_A, S67.rad_UA0, air_speed(v, S67.rad_kram, S67.v_nat))
        @test g(0.0) < g(20.0) < g(40.0) < g(70.0)
        @test g(70.0) < S67.rad_UA0 * (0.3 * 70 / 10)^0.6
        @test steady_state(S67, 8000.0, 1.0, 70.0).Tc < steady_state(S67, 8000.0, 1.0, 50.0).Tc
    end

    @testset "frames: one long frame is the same as its steps" begin
        a = warm_state(S67); b = warm_state(S67)
        step!(a, S67, 7000.0, 1.0, 50.0, 20.0, 0.1)
        step!(b, S67, 7000.0, 1.0, 50.0, 20.0, 0.05); step!(b, S67, 7000.0, 1.0, 50.0, 20.0, 0.05)
        @test a.Tc == b.Tc && a.To == b.To && a.Tm == b.Tm
    end
end
