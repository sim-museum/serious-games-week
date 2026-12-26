// Detector tests (included by fight_facts_test.cpp after the generator and helpers).

static void test_merge_and_energy() {
    // head-on: the Spitfire is 1000 m higher and faster, so it has the energy advantage at the merge
    std::vector<GenAc> acs = {
        {"a1", "Spitfire", "Blue", 0, 70, straight(-4000, 0, 4000, 90, 130)},
        {"b1", "Bf-109", "Red", 0, 70, straight(4000, 300, 3000, 270, 110)},
    };
    Facts f = compute_facts(*rec_of(gen_acmi(acs, {}, {}, 70)));
    const FactsPhase* m = phase_of(f, "merge");
    CHECK(m != nullptr);
    if (m) {
        CHECK(m->between.size() == 2 && m->between[0] == "a1" && m->between[1] == "b1");
        CHECK(m->t0 > 20 && m->t0 < 34);                                   // 1500 m is crossed near 27 s
        CHECK(has(m->fields_json, "\"geometry\":\"head_on\""));
        double cl = num_after(m->fields_json, "\"closure_ms\":");
        CHECK(cl > 170 && cl < 245);                                       // 240 m/s closing on the ground; 3D range closes a little slower
        CHECK(m->confidence == "high");
    }
    const FactsPhase* e = phase_of(f, "energy_fight");
    CHECK(e != nullptr);
    if (e) {
        CHECK(has(e->fields_json, "\"advantage_at_merge\":\"a1\""));
        CHECK(has(e->fields_json, "\"e_m_merge\":{\"a1\":48"));            // 4000 + 130^2/2g = 4862
    }
    CHECK(has(f.json, "\"engagements\":[\n{\"id\":\"E1\""));
    CHECK(has(f.json, "\"altitude\":\"RAF\"") && has(f.json, "\"energy\":\"RAF\""));
    CHECK(!f.flags.empty() && has(f.flags[0], "b1 entered the merge"));
    // two fighters of the same side never form an engagement
    std::vector<GenAc> same = {{"a1", "Spitfire", "Blue", 0, 70, straight(-4000, 0, 4000, 90, 130)}, {"a2", "Hurricane", "Blue", 0, 70, straight(4000, 300, 4000, 270, 130)}};
    Facts g = compute_facts(*rec_of(gen_acmi(same, {}, {}, 70)));
    CHECK(phase_of(g, "merge") == nullptr && has(g.json, "\"engagements\":[]"));
    // Korean-war pair keeps working (sabre vs mig, sides from colour)
    std::vector<GenAc> kor = {{"a1", "F-86", "Blue", 0, 70, straight(-4000, 0, 4000, 90, 200)}, {"b1", "MiG-15", "Red", 0, 70, straight(4000, 0, 4000, 270, 200)}};
    Facts k = compute_facts(*rec_of(gen_acmi(kor, {}, {}, 70)));
    CHECK(phase_of(k, "merge") != nullptr && has(k.json, "\"game\":\"ma\"") && has(k.json, "\"side\":\"Blue\""));
}

static void test_turn_fight() {
    // two fighters on one circle (r 800 m, 10 deg/s clockwise), a1 50 degrees behind b1: a1 has the angles
    std::vector<GenAc> acs = {
        {"a1", "Spitfire", "Blue", 0, 60, circle(0, 0, 3000, 800, 10, 0)},
        {"b1", "Bf-109", "Red", 0, 60, circle(0, 0, 3000, 800, 10, 50)},
    };
    Facts f = compute_facts(*rec_of(gen_acmi(acs, {}, {}, 60)));
    const FactsPhase* t = phase_of(f, "turn_fight");
    CHECK(t != nullptr);
    if (t) {
        CHECK(t->t1 - t->t0 > 40);
        CHECK(has(t->fields_json, "\"who_has_angles\":\"a1\""));
        CHECK(has(t->fields_json, "\"rotation\":\"same_direction\""));
        CHECK(has(t->fields_json, "\"turn_direction\":{\"a1\":\"right\",\"b1\":\"right\"}"));
        double tr = num_after(t->fields_json, "\"turn_rate_degs\":{\"a1\":");
        CHECK(tr > 9.0 && tr < 11.0);
        CHECK(has(t->fields_json, "\"angles_gained_by\":\"neither\""));
        CHECK(t->confidence == "high");
    }
    // straight flight past each other is not a turn fight
    std::vector<GenAc> st = {{"a1", "Spitfire", "Blue", 0, 60, straight(-2000, 0, 3000, 90, 130)}, {"b1", "Bf-109", "Red", 0, 60, straight(2000, 300, 3000, 270, 130)}};
    CHECK(phase_of(compute_facts(*rec_of(gen_acmi(st, {}, {}, 60))), "turn_fight") == nullptr);
    // opposite circles: counter-rotating
    std::vector<GenAc> op = {{"a1", "Spitfire", "Blue", 0, 60, circle(-700, 0, 3000, 800, 10, 90)}, {"b1", "Bf-109", "Red", 0, 60, circle(700, 0, 3000, 800, -10, 270)}};
    Facts of = compute_facts(*rec_of(gen_acmi(op, {}, {}, 60)));
    const FactsPhase* o = phase_of(of, "turn_fight");
    CHECK(o != nullptr && has(o->fields_json, "\"rotation\":\"opposite_directions\""));
}

static void test_formations() {
    std::vector<GenAc> acs;
    // a pair (RAF), a vic of three (RAF), a four (Luftwaffe) all heading east, far apart
    acs.push_back({"a1", "Spitfire", "Blue", 0, 70, straight(0, 0, 3000, 90, 100)});
    acs.push_back({"a2", "Spitfire", "Blue", 0, 70, straight(-80, 150, 3000, 90, 100)});
    acs.push_back({"c1", "Hurricane", "Blue", 0, 70, straight(0, 20000, 3000, 90, 100)});
    acs.push_back({"c2", "Hurricane", "Blue", 0, 70, straight(-120, 20120, 3000, 90, 100)});
    acs.push_back({"c3", "Hurricane", "Blue", 0, 70, straight(-120, 19880, 3000, 90, 100)});
    for (int i = 0; i < 4; i++) acs.push_back({std::string("d") + std::to_string(i + 1), "Bf-110", "Red", 0, 70, straight(-30.0 * i, -20000 + 150.0 * i, 3000, 90, 100)});
    // a line astern of three Hurricanes: echelon/line, not a vic
    for (int i = 0; i < 3; i++) acs.push_back({std::string("e") + std::to_string(i + 1), "Hurricane", "Blue", 0, 70, straight(-150.0 * i, 40000, 3000, 90, 100)});
    Facts f = compute_facts(*rec_of(gen_acmi(acs, {}, {}, 70)));
    CHECK(count(f.json, "\"kind\":\"pair\"") == 1);
    CHECK(count(f.json, "\"kind\":\"vic\"") == 1);
    CHECK(count(f.json, "\"kind\":\"four\"") == 1);
    CHECK(count(f.json, "\"kind\":\"echelon_or_line\"") == 1);
    CHECK(has(f.json, "\"lead\":\"c1\""));
    CHECK(has(f.json, "{\"id\":\"c1\",\"call\":\"Hurricane\",\"side\":\"RAF\",\"aircraft\":\"Hurricane\",\"type_role\":\"fighter\",\"flight\":\"F"));
    CHECK(has(f.json, "\"role\":\"leader\"") && has(f.json, "\"role\":\"wingman\""));
    CHECK(has(f.json, "\"spacing_m_median\":"));
    CHECK(has(f.json, "\"members\":[\"a1\",\"a2\"],\"lead\":\"a1\""));
}

static void test_intercept_and_escort() {
    std::vector<GenAc> acs;
    for (int i = 0; i < 6; i++) acs.push_back({std::string("b") + std::to_string(i + 1), "He-111", "Red", 0, 70, straight(-100.0 * i, (i % 2) * 200.0, 3000, 90, 80)});
    acs.push_back({"e1", "Bf-109", "Red", 0, 70, straight(0, 400, 3600, 90, 80)});
    acs.push_back({"e2", "Bf-109", "Red", 0, 70, straight(0, -400, 3600, 90, 80)});
    acs.push_back({"a1", "Spitfire", "Blue", 0, 70, straight(-3000, 0, 3000, 90, 120)});
    std::vector<GenHit> hits = {{40.0, "b1", "a1"}, {40.2, "b1", "a1"}};
    Facts f = compute_facts(*rec_of(gen_acmi(acs, {}, hits, 70)));
    const FactsPhase* in = phase_of(f, "intercept");
    CHECK(in != nullptr);
    if (in) {
        CHECK(has(in->fields_json, "\"attacker\":\"a1\"") && has(in->fields_json, "\"approach_sector\":\"astern\""));
        CHECK(has(in->fields_json, "\"altitude_vs_unit\":\"level\""));
        CHECK(has(in->fields_json, "\"escorts_at_start\":[\"e1\",\"e2\"]"));
        CHECK(has(in->fields_json, "\"hits_on_unit\":2") && has(in->fields_json, "\"unit_members_hit\":1"));
        CHECK(in->t0 >= 0 && in->t0 < 5);
    }
    CHECK(count(f.json, "\"kind\":\"escort\"") == 2);
    CHECK(has(f.json, "\"kind\":\"formation\",\"side\":\"Luftwaffe\"") && has(f.json, "\"size\":6"));
    // the attacker also fights the escorts: those fighters make an engagement
    CHECK(has(f.json, "\"engagements\":[\n{\"id\":\"E1\""));
    // no escort: the flag says so
    std::vector<GenAc> bare(acs.begin(), acs.begin() + 6);
    bare.push_back(acs[8]);
    Facts g = compute_facts(*rec_of(gen_acmi(bare, {}, {}, 70)));
    CHECK(phase_of(g, "intercept") != nullptr && phase_of(g, "escort") == nullptr);
    bool flagged = false;
    for (auto& fl : g.flags) if (has(fl, "no Luftwaffe fighter")) flagged = true;
    CHECK(flagged);
    // a fighter that comes from ahead and above is "ahead" / "above"
    std::vector<GenAc> head(acs.begin(), acs.begin() + 6);
    head.push_back({"a1", "Spitfire", "Blue", 0, 70, straight(3000, 0, 3000 + 500, 270, 120)});
    Facts hf = compute_facts(*rec_of(gen_acmi(head, {}, {}, 70)));
    const FactsPhase* h = phase_of(hf, "intercept");
    CHECK(h != nullptr && has(h->fields_json, "\"approach_sector\":\"ahead\"") && has(h->fields_json, "\"altitude_vs_unit\":\"above\""));
}

static void test_unknowns() {
    std::vector<GenAc> acs = {{"a1", "Zeppelin", "", 0, 30, straight(0, 0, 3000, 90, 30)}, {"b1", "Zeppelin", "", 0, 30, straight(100, 0, 3000, 90, 30)}};
    Facts f = compute_facts(*rec_of(gen_acmi(acs, {}, {}, 30)));
    CHECK(f.phases.empty() && has(f.json, "\"game\":\"UNKNOWN\""));
    Facts e = compute_facts(*rec_of("FileType=text/acmi/tacview\nFileVersion=2.2\n#0.00\n"));
    CHECK(has(e.json, "\"duration_s\":0.0") && has(e.json, "\"combatants\":[]"));
}

static void test_selfhit_and_flyby() {
    std::vector<GenAc> one = {{"a1", "Ju-87", "Blue", 0, 20, straight(0, 0, 500, 90, 60)}};
    Facts f = compute_facts(*rec_of(gen_acmi(one, {}, {{10.0, "a1", "a1"}}, 20)));
    CHECK(f.shots.empty() && has(f.json, "\"event\":\"self_hit\",\"object\":\"a1\",\"cause\":\"UNKNOWN\""));
    // a Spitfire passing a bomber pair at 2000 m (inside 2500, outside the 1200 m "close" test) with no fire: no intercept
    std::vector<GenAc> acs = {
        {"b1", "He-111", "Red", 0, 70, straight(0, 0, 3000, 90, 80)}, {"b2", "He-111", "Red", 0, 70, straight(-100, 100, 3000, 90, 80)},
        {"a1", "Spitfire", "Blue", 0, 70, straight(-3000, 2000, 3000, 90, 120)}};
    CHECK(phase_of(compute_facts(*rec_of(gen_acmi(acs, {}, {}, 70))), "intercept") == nullptr);
}
