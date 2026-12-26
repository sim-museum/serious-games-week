// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <exception>
#include <string>

#include "acmi.h"
#include "fight_facts.h"

int main(int argc, char** argv) {
    std::string file, out;
    replaylab::FactsOptions opt;
    for (int i = 1; i < argc; i++) {
        std::string a = argv[i];
        if (a == "--from" && i + 1 < argc) opt.from_s = std::atof(argv[++i]);
        else if (a == "--to" && i + 1 < argc) opt.to_s = std::atof(argv[++i]);
        else if (a == "--out" && i + 1 < argc) out = argv[++i];
        else if (!a.empty() && a[0] == '-') { std::fprintf(stderr, "unknown option %s\n", a.c_str()); return 2; }
        else file = a;
    }
    if (file.empty()) { std::fprintf(stderr, "usage: %s FILE.acmi [--from S] [--to S] [--out FILE]\n", argv[0]); return 2; }
    try {
        auto rec = replaylab::read(file);
        std::string json = replaylab::fight_facts_json(*rec, opt);
        if (out.empty()) { std::fwrite(json.data(), 1, json.size(), stdout); return 0; }
        FILE* f = std::fopen(out.c_str(), "wb");
        if (!f) { std::fprintf(stderr, "cannot write %s\n", out.c_str()); return 1; }
        std::fwrite(json.data(), 1, json.size(), f);
        std::fclose(f);
    } catch (const std::exception& e) {
        std::fprintf(stderr, "replaylab-facts: %s\n", e.what());
        return 1;
    }
    return 0;
}
