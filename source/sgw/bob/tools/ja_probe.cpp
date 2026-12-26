// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "../SRC/compat/bob_joinauth.h"
#include <iostream>
#include <string>
int main(int argc, char** argv) {
    if (argc >= 3 && std::string(argv[1]) == "answer") {
        char out[200];
        if (!bob_auth_answer(argv[2], out, sizeof out)) { std::cout << "ERR " << out << "\n"; return 1; }
        std::cout << out << "\n"; return 0;
    }
    if (argc >= 2 && std::string(argv[1]) == "host") {
        struct sockaddr_in a; memset(&a, 0, sizeof a); a.sin_addr.s_addr = htonl(0x0a000002); a.sin_port = htons(5000);
        if (!bob_auth_locked()) { std::cout << "open\n"; return 0; }
        char ch[200]; if (!bob_auth_challenge(&a, ch, sizeof ch)) { std::cout << "ERR " << ch << "\n"; return 1; }
        std::cout << ch << "\n" << std::flush;
        for (std::string line; std::getline(std::cin, line);) {
            char why[200]; int wrong = 0;
            int ok = bob_auth_check(&a, line.c_str(), why, sizeof why, &wrong);
            std::cout << (ok ? "ok" : std::string("refused: ") + why) << "\n" << std::flush;
            if (!bob_auth_challenge(&a, ch, sizeof ch)) { std::cout << "WAIT " << ch << "\n" << std::flush; continue; }
            std::cout << ch << "\n" << std::flush;
        }
        return 0;
    }
    return 2;
}
