// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <limits.h>
#include <mach-o/dyld.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static void alert(const char* text) {
    char script[2048];
    snprintf(script, sizeof script, "display alert \"Serious Games Week\" message \"%s\" as critical", text);
    execl("/usr/bin/osascript", "osascript", "-e", script, (char*)0);
}

int main(int argc, char** argv) {
    char exe[PATH_MAX];
    uint32_t n = sizeof exe;
    if (_NSGetExecutablePath(exe, &n) != 0) return 1;
    char dir[PATH_MAX];
    if (!realpath(exe, dir)) return 1;
    for (int i = 0; i < 4; i++) {
        char* s = strrchr(dir, '/');
        if (!s || s == dir) return 1;
        *s = 0;
    }
    char sgw[PATH_MAX + 8];
    snprintf(sgw, sizeof sgw, "%s/sgw", dir);
    char** args = calloc((size_t)argc + 1, sizeof *args);
    if (!args) return 1;
    int k = 0;
    args[k++] = sgw;
    for (int i = 1; i < argc; i++)
        if (strncmp(argv[i], "-psn_", 5) != 0) args[k++] = argv[i];
    args[k] = 0;
    setenv("SGW_ROOT", dir, 0);
    const char* home = getenv("HOME");
    if (home && *home) (void)chdir(home);
    execv(sgw, args);
    alert("The program sgw is not beside Serious Games Week.app. Keep the app in the folder SGW-<release> with the other files, and unzip the Mac file and the data file into that folder.");
    return 1;
}
