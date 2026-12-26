// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "fight_panel.h"

#include <algorithm>
#include <cctype>
#include <cerrno>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <sstream>

#include <climits>
#include <fcntl.h>
#include <signal.h>
#include <spawn.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>
#ifdef __APPLE__
#include <mach-o/dyld.h>
#endif

#include "font.h"

extern char** environ;

namespace replaylab {

namespace {

struct JVal {
    enum T { NUL, BOOL, NUM, STR, ARR, OBJ } t = NUL;
    bool b = false;
    double n = 0;
    std::string s;
    std::vector<JVal> a;
    std::vector<std::pair<std::string, JVal>> o;
    const JVal* get(const char* k) const {
        if (t != OBJ) return nullptr;
        for (auto& kv : o) if (kv.first == k) return &kv.second;
        return nullptr;
    }
};

struct JParser {
    const std::string& s;
    size_t i = 0;
    bool bad = false;
    explicit JParser(const std::string& src) : s(src) {}
    void ws() { while (i < s.size() && (s[i] == ' ' || s[i] == '\n' || s[i] == '\r' || s[i] == '\t')) i++; }
    static void put_utf8(std::string& o, unsigned c) {
        if (c < 0x80) o += (char)c;
        else if (c < 0x800) { o += (char)(0xC0 | (c >> 6)); o += (char)(0x80 | (c & 63)); }
        else if (c < 0x10000) { o += (char)(0xE0 | (c >> 12)); o += (char)(0x80 | ((c >> 6) & 63)); o += (char)(0x80 | (c & 63)); }
        else { o += (char)(0xF0 | (c >> 18)); o += (char)(0x80 | ((c >> 12) & 63)); o += (char)(0x80 | ((c >> 6) & 63)); o += (char)(0x80 | (c & 63)); }
    }
    unsigned hex4() {
        if (i + 4 > s.size()) { bad = true; return 0; }
        unsigned v = 0;
        for (int k = 0; k < 4; k++) {
            char c = s[i++];
            v <<= 4;
            if (c >= '0' && c <= '9') v |= (unsigned)(c - '0');
            else if (c >= 'a' && c <= 'f') v |= (unsigned)(c - 'a' + 10);
            else if (c >= 'A' && c <= 'F') v |= (unsigned)(c - 'A' + 10);
            else bad = true;
        }
        return v;
    }
    std::string str() {
        std::string o;
        i++;
        while (i < s.size() && s[i] != '"') {
            char c = s[i++];
            if (c != '\\') { o += c; continue; }
            if (i >= s.size()) break;
            char e = s[i++];
            switch (e) {
                case 'n': o += '\n'; break; case 't': o += '\t'; break; case 'r': break; case 'b': case 'f': break;
                case 'u': {
                    unsigned c1 = hex4();
                    if (c1 >= 0xD800 && c1 < 0xDC00 && i + 1 < s.size() && s[i] == '\\' && s[i + 1] == 'u') {
                        i += 2;
                        unsigned c2 = hex4();
                        c1 = 0x10000 + ((c1 - 0xD800) << 10) + (c2 - 0xDC00);
                    }
                    put_utf8(o, c1);
                    break;
                }
                default: o += e;
            }
        }
        if (i >= s.size()) bad = true;
        i++;
        return o;
    }
    JVal val(int depth = 0) {
        JVal v;
        ws();
        if (i >= s.size() || depth > 64) { bad = true; return v; }
        char c = s[i];
        if (c == '{') {
            v.t = JVal::OBJ; i++; ws();
            if (i < s.size() && s[i] == '}') { i++; return v; }
            while (!bad) {
                ws();
                if (i >= s.size() || s[i] != '"') { bad = true; break; }
                std::string k = str();
                ws();
                if (i >= s.size() || s[i] != ':') { bad = true; break; }
                i++;
                v.o.emplace_back(k, val(depth + 1));
                ws();
                if (i < s.size() && s[i] == ',') { i++; continue; }
                if (i < s.size() && s[i] == '}') { i++; break; }
                bad = true;
            }
        } else if (c == '[') {
            v.t = JVal::ARR; i++; ws();
            if (i < s.size() && s[i] == ']') { i++; return v; }
            while (!bad) {
                v.a.push_back(val(depth + 1));
                ws();
                if (i < s.size() && s[i] == ',') { i++; continue; }
                if (i < s.size() && s[i] == ']') { i++; break; }
                bad = true;
            }
        } else if (c == '"') { v.t = JVal::STR; v.s = str(); }
        else if (s.compare(i, 4, "true") == 0) { v.t = JVal::BOOL; v.b = true; i += 4; }
        else if (s.compare(i, 5, "false") == 0) { v.t = JVal::BOOL; i += 5; }
        else if (s.compare(i, 4, "null") == 0) { i += 4; }
        else {
            char* end = nullptr;
            v.n = std::strtod(s.c_str() + i, &end);
            if (end == s.c_str() + i) { bad = true; return v; }
            v.t = JVal::NUM;
            i = (size_t)(end - s.c_str());
        }
        return v;
    }
};

bool parse_json(const std::string& text, JVal* out) {
    JParser p(text);
    *out = p.val();
    p.ws();
    return !p.bad && p.i >= text.size();
}

bool read_file(const std::string& path, std::string* out) {
    std::ifstream f(path, std::ios::binary);
    if (!f) return false;
    std::ostringstream ss;
    ss << f.rdbuf();
    *out = ss.str();
    return true;
}

const JVal* at(const JVal* v, const char* path) {
    std::string p = path;
    size_t a = 1;
    while (v && a <= p.size()) {
        size_t e = p.find('/', a);
        if (e == std::string::npos) e = p.size();
        v = v->get(p.substr(a, e - a).c_str());
        a = e + 1;
    }
    return v;
}

std::string text_of(const JVal* v) {
    if (!v) return "";
    if (v->t == JVal::STR) return v->s;
    if (v->t == JVal::NUM) { char b[32]; std::snprintf(b, sizeof b, "%g", v->n); return b; }
    if (v->t == JVal::ARR) {
        std::string o;
        for (auto& x : v->a) { std::string t = text_of(&x); if (!t.empty()) { if (!o.empty()) o += " "; o += t; } }
        return o;
    }
    return "";
}

std::vector<std::string> list_of(const JVal* v) {
    std::vector<std::string> o;
    if (!v) return o;
    if (v->t == JVal::ARR) { for (auto& x : v->a) { std::string t = text_of(&x); if (!t.empty()) o.push_back(t); } }
    else { std::string t = text_of(v); if (!t.empty()) o.push_back(t); }
    return o;
}

std::string clock_ms(double s) {
    if (s < 0) s = 0;
    int t = (int)std::lround(s);
    char b[32];
    std::snprintf(b, sizeof b, "%d:%02d", t / 60, t % 60);
    return b;
}

std::string exe_dir() {
    char buf[PATH_MAX];
#ifdef __APPLE__
    uint32_t n = sizeof buf;
    if (_NSGetExecutablePath(buf, &n) != 0) return ".";
    char rp[PATH_MAX];
    if (realpath(buf, rp)) std::snprintf(buf, sizeof buf, "%s", rp);
#elif defined(_WIN32)
    std::snprintf(buf, sizeof buf, "%s", port_self_exe());
    if (!buf[0]) return ".";
#else
    ssize_t n = readlink("/proc/self/exe", buf, sizeof buf - 1);
    if (n <= 0) return ".";
    buf[n] = 0;
#endif
    std::string s = buf;
    size_t k = s.find_last_of('/');
    return k == std::string::npos ? "." : s.substr(0, k);
}

bool runnable(const std::string& p) {
    struct stat sb;
    return !p.empty() && stat(p.c_str(), &sb) == 0 && S_ISREG(sb.st_mode) && access(p.c_str(), X_OK) == 0;
}

std::string find_helper(const char* env, const char* name) {
    const char* e = std::getenv(env);
    if (e && *e) return runnable(e) ? std::string(e) : std::string();
#if defined(_WIN32)
    std::string p = exe_dir() + "/" + name + ".exe";
#else
    std::string p = exe_dir() + "/" + name;
#endif
    if (runnable(p)) return p;
    const char* path = std::getenv("PATH");
    std::string ps = path ? path : "";
    size_t a = 0;
    while (a <= ps.size()) {
        size_t c = ps.find(':', a);
        if (c == std::string::npos) c = ps.size();
        std::string d = ps.substr(a, c - a);
        if (!d.empty() && runnable(d + "/" + name)) return d + "/" + name;
        a = c + 1;
    }
    return "";
}

std::string stem_of(const std::string& path) {
    size_t sl = path.find_last_of('/'), dot = path.find_last_of('.');
    if (dot != std::string::npos && (sl == std::string::npos || dot > sl + 1)) return path.substr(0, dot);
    return path;
}

std::string base_of(const std::string& path) {
    size_t sl = path.find_last_of('/');
    return sl == std::string::npos ? path : path.substr(sl + 1);
}

bool is_phase_char(char c) { return c >= '0' && c <= '9'; }

const char* const MSG_MISSING = "The analysis helper is not installed with this build.";

Face face_of(int st) { return st == 1 || st == 5 || st == 6 ? SANS_BOLD : SANS; }
double px_of(int st) { return st == 2 ? 12 : st == 5 ? 15 : st == 6 ? 18 : 14; }

void col_of(int st, bool link, float* c) {
    if (link) { c[0] = 0.47f; c[1] = 0.82f; c[2] = 1.0f; c[3] = 1; return; }
    switch (st) {
        case 1: c[0] = 0.95f; c[1] = 0.80f; c[2] = 0.40f; break;
        case 2: c[0] = 0.68f; c[1] = 0.73f; c[2] = 0.80f; break;
        case 4: c[0] = 1.0f; c[1] = 0.62f; c[2] = 0.55f; break;
        case 5: case 6: c[0] = 0.96f; c[1] = 0.96f; c[2] = 0.96f; break;
        default: c[0] = 0.90f; c[1] = 0.91f; c[2] = 0.92f; break;
    }
    c[3] = 1;
}

std::string link_mark(int idx, const std::string& label) { return "\x01" + std::to_string(idx) + "\x02" + label + "\x03"; }

}

FightPanel::~FightPanel() {
    stop_child(true);
    if (!txt_tmp_.empty()) unlink(txt_tmp_.c_str());
}

void FightPanel::set_recording(const std::string& acmi_path) {
    if (acmi_path == rec_) return;
    stop_child(true);
    rec_ = acmi_path;
    stem_ = stem_of(acmi_path);
    state = IDLE; tried = false; cached = false;
    blocks_.clear(); links_.clear(); sel_ = -1; lay_w_ = -1; scroll_ = 0; note_.clear(); error_.clear();
}

void FightPanel::stop_child(bool hard) {
    if (out_fd_ >= 0) { ::close(out_fd_); out_fd_ = -1; }
    if (pid_ > 0) {
        kill(-pid_, hard ? SIGKILL : SIGTERM);
        kill(pid_, hard ? SIGKILL : SIGTERM);
        int st;
        for (int k = 0; k < 50 && waitpid(pid_, &st, WNOHANG) == 0; k++) {
            if (k == 20) { kill(-pid_, SIGKILL); kill(pid_, SIGKILL); }
            usleep(2000);
        }
        pid_ = -1;
    }
}

bool FightPanel::spawn(const std::vector<std::string>& args, bool pipe_out) {
    int pfd[2] = {-1, -1};
    if (pipe_out && pipe(pfd) != 0) return false;
    if (pipe_out) {
        fcntl(pfd[0], F_SETFD, FD_CLOEXEC);
        fcntl(pfd[0], F_SETFL, fcntl(pfd[0], F_GETFL) | O_NONBLOCK);
    }
    posix_spawn_file_actions_t fa;
    posix_spawnattr_t at;
    posix_spawn_file_actions_init(&fa);
    posix_spawnattr_init(&at);
    posix_spawn_file_actions_addopen(&fa, 0, "/dev/null", O_RDONLY, 0);
    if (pipe_out) posix_spawn_file_actions_adddup2(&fa, pfd[1], 1);
    else posix_spawn_file_actions_addopen(&fa, 1, "/dev/null", O_WRONLY, 0);
    posix_spawn_file_actions_addopen(&fa, 2, "/dev/null", O_WRONLY, 0);
    for (int fd = 3; fd < 1024; fd++)
        if (fcntl(fd, F_GETFD) != -1) posix_spawn_file_actions_addclose(&fa, fd);
    short flags = POSIX_SPAWN_SETSIGMASK | POSIX_SPAWN_SETSIGDEF | POSIX_SPAWN_SETPGROUP;
    sigset_t none, all;
    sigemptyset(&none);
    sigfillset(&all);
    posix_spawnattr_setsigmask(&at, &none);
    posix_spawnattr_setsigdefault(&at, &all);
    posix_spawnattr_setpgroup(&at, 0);
    posix_spawnattr_setflags(&at, flags);
    std::vector<char*> argv;
    for (auto& a : args) argv.push_back(const_cast<char*>(a.c_str()));
    argv.push_back(nullptr);
    pid_t pid = 0;
    int rc = posix_spawn(&pid, args[0].c_str(), &fa, &at, argv.data(), environ);
    posix_spawn_file_actions_destroy(&fa);
    posix_spawnattr_destroy(&at);
    if (pipe_out) ::close(pfd[1]);
    if (rc != 0) { if (pipe_out) ::close(pfd[0]); return false; }
    pid_ = (int)pid;
    out_fd_ = pipe_out ? pfd[0] : -1;
    out_buf_.clear();
    return true;
}

void FightPanel::fail(const std::string& sentence) {
    stop_child(false);
    state = FAILED;
    error_ = sentence;
    blocks_.clear(); links_.clear(); sel_ = -1; lay_w_ = -1; scroll_ = 0;
}

void FightPanel::start(bool force) {
    stop_child(true);
    tried = true;
    cached = false;
    force_ = force;
    error_.clear(); note_.clear(); result_path_.clear();
    blocks_.clear(); links_.clear(); sel_ = -1; lay_w_ = -1; scroll_ = 0;
    phase_t_.clear(); window_to_ = -1;
    t_start_ = std::chrono::steady_clock::now();
    {   struct stat sb;
        rec_size_ = stat(rec_.c_str(), &sb) == 0 ? (long long)sb.st_size : -1;   }
    if (rec_.empty()) { fail("There is no recording to analyse."); return; }
    std::string facts_bin = find_helper("REPLAYLAB_FACTS_BIN", "replaylab-facts");
    std::string analyst_bin = find_helper("REPLAY_ANALYST_BIN", "replay-analyst");
    if (facts_bin.empty() || analyst_bin.empty()) {
        std::fprintf(stderr, "[fight] helper missing:%s%s\n", facts_bin.empty() ? " replaylab-facts" : "", analyst_bin.empty() ? " replay-analyst" : "");
        fail(MSG_MISSING);
        return;
    }
    state = FACTS;
    if (!spawn({facts_bin, rec_, "--out", facts_path()}, false)) fail(MSG_MISSING);
}

bool FightPanel::stale() const {
    struct stat sb;
    return tried && stat(rec_.c_str(), &sb) == 0 && (long long)sb.st_size != rec_size_;
}

void FightPanel::cancel() {
    if (!busy()) return;
    stop_child(false);
    state = CANCELLED;
    blocks_.clear(); lay_w_ = -1;
}

void FightPanel::read_out() {
    char buf[4096];
    while (out_fd_ >= 0) {
        ssize_t n = ::read(out_fd_, buf, sizeof buf);
        if (n > 0) { out_buf_.append(buf, (size_t)n); continue; }
        if (n == 0) { ::close(out_fd_); out_fd_ = -1; }
        break;
    }
    size_t a = 0, e;
    while ((e = out_buf_.find('\n', a)) != std::string::npos) {
        std::string ln = out_buf_.substr(a, e - a);
        a = e + 1;
        while (!ln.empty() && (ln.back() == '\r' || ln.back() == ' ')) ln.pop_back();
        if (ln == "STATUS cached") cached = true;
        else if (ln.compare(0, 7, "RESULT ") == 0) result_path_ = ln.substr(7);
        else if (ln.compare(0, 6, "ERROR ") == 0) error_ = ln.substr(6);
    }
    out_buf_.erase(0, a);
}

void FightPanel::load_facts() {
    std::string text;
    JVal v;
    if (!read_file(facts_path(), &text) || !parse_json(text, &v)) return;
    const JVal* ph = v.get("phases");
    if (ph && ph->t == JVal::ARR)
        for (auto& p : ph->a) {
            const JVal *id = p.get("id"), *t0 = p.get("t0"), *t1 = p.get("t1");
            if (id && id->t == JVal::STR && t0 && t0->t == JVal::NUM) phase_t_[id->s] = {t0->n, t1 && t1->t == JVal::NUM ? t1->n : t0->n};
        }
    const JVal* to = at(&v, "/window/to_s");
    if (to && to->t == JVal::NUM) window_to_ = to->n;
}

void FightPanel::after_facts(int status) {
    pid_ = -1;
    struct stat sb;
    if (!(WIFEXITED(status) && WEXITSTATUS(status) == 0) || stat(facts_path().c_str(), &sb) != 0 || sb.st_size == 0) {
        fail("The fight could not be read from the recording, so there is nothing to analyse.");
        return;
    }
    load_facts();
    std::string analyst_bin = find_helper("REPLAY_ANALYST_BIN", "replay-analyst");
    if (analyst_bin.empty()) { fail(MSG_MISSING); return; }
    if (!txt_tmp_.empty()) unlink(txt_tmp_.c_str());
    const char* tmp = std::getenv("TMPDIR");
    static int serial = 0;
    char nm[64];
    std::snprintf(nm, sizeof nm, "/replaylab-analysis-%d-%d.txt", (int)getpid(), ++serial);
    txt_tmp_ = std::string(tmp && *tmp ? tmp : "/tmp") + nm;
    std::vector<std::string> args = {analyst_bin, facts_path(), "--txt", txt_tmp_};
    if (force_) args.push_back("--force");
    state = ASKING;
    if (!spawn(args, true)) fail(MSG_MISSING);
}

void FightPanel::after_analyst() {
    pid_ = -1;
    if (!result_path_.empty() && result_path_ != "-") {
        if (load_result(result_path_)) { state = RESULT; return; }
        fail("The analysis was written but could not be read.");
        return;
    }
    fail(!error_.empty() ? error_ : std::string("The analysis helper stopped without an answer."));
}

void FightPanel::poll() {
    if (!busy() || pid_ <= 0) return;
    if (state == ASKING) read_out();
    int st = 0;
    pid_t r = waitpid(pid_, &st, WNOHANG);
    if (r == 0) return;
    if (r < 0 && errno == EINTR) return;
    if (state == FACTS) { after_facts(st); return; }
    read_out();
    if (out_fd_ >= 0) { ::close(out_fd_); out_fd_ = -1; }
    if (!out_buf_.empty()) { out_buf_ += "\n"; read_out(); }
    after_analyst();
}

bool FightPanel::load_result(const std::string& path) {
    std::string text;
    JVal doc;
    if (!read_file(path, &text) || !parse_json(text, &doc) || doc.t != JVal::OBJ) return false;
    const JVal* a = doc.get("analysis");
    if (!a || a->t != JVal::OBJ) return false;
    blocks_.clear(); links_.clear(); sel_ = -1; lay_w_ = -1; scroll_ = 0;
    auto linked = [&](const std::string& s) {
        std::string o;
        for (size_t i = 0; i < s.size();) {
            if (s[i] == 'P' && i + 1 < s.size() && is_phase_char(s[i + 1]) && (i == 0 || !std::isalnum((unsigned char)s[i - 1]))) {
                size_t j = i + 1;
                while (j < s.size() && is_phase_char(s[j])) j++;
                std::string id = s.substr(i, j - i);
                auto it = phase_t_.find(id);
                if (it != phase_t_.end() && (j >= s.size() || !std::isalnum((unsigned char)s[j]))) {
                    links_.push_back({it->second.first, id});
                    o += link_mark((int)links_.size() - 1, id);
                    i = j;
                    continue;
                }
            }
            if (s[i] >= 1 && s[i] <= 3) { i++; continue; }
            o += s[i++];
        }
        return o;
    };
    auto add = [&](int style, const std::string& s, double indent = 0) { blocks_.push_back({style, s, indent}); };
    auto add_text = [&](int style, const std::string& s, double indent = 0) { if (!s.empty()) add(style, linked(s), indent); };

    add(1, "What happened");
    add_text(0, text_of(a->get("what_happened")));
    add(1, "The decisive moment");
    const JVal* dm = a->get("decisive_moment");
    std::string pid = text_of(at(dm, "/phase_id"));
    auto it = phase_t_.find(pid);
    if (it != phase_t_.end()) {
        links_.push_back({it->second.first, clock_ms(it->second.first)});
        std::string line = "At " + link_mark((int)links_.size() - 1, clock_ms(it->second.first)) + " on the recording clock (phase ";
        links_.push_back({it->second.first, pid});
        line += link_mark((int)links_.size() - 1, pid) + ").";
        add(3, line);
    }
    add_text(0, text_of(at(dm, "/moment")));
    std::string fe = text_of(at(dm, "/first_error"));
    if (!fe.empty()) add_text(0, "First error: " + fe);
    std::vector<std::string> chain = list_of(at(dm, "/cause_chain"));
    if (!chain.empty()) add(2, "How it came about:");
    for (size_t k = 0; k < chain.size(); k++) add_text(0, std::to_string(k + 1) + ". " + chain[k], 18);
    std::string rc = text_of(at(dm, "/root_cause"));
    if (!rc.empty()) add_text(0, "Root cause: " + rc);
    add(1, "What each side did well");
    const JVal* dw = a->get("did_well");
    if (dw && dw->t == JVal::ARR)
        for (auto& side : dw->a) {
            std::string sd = text_of(side.get("side"));
            if (!sd.empty()) add(2, sd + ":");
            for (auto& p : list_of(side.get("points"))) add_text(0, "- " + p, 18);
        }
    add(1, "Three things to practise");
    std::vector<std::string> pr = list_of(a->get("practise"));
    for (size_t k = 0; k < pr.size(); k++) add_text(0, std::to_string(k + 1) + ". " + pr[k], 18);
    add(1, "Closing remark");
    add_text(0, text_of(at(a, "/closing/remark")));
    std::vector<std::string> refs = list_of(at(a, "/closing/references"));
    if (!refs.empty()) {
        std::string r;
        for (auto& x : refs) r += (r.empty() ? "" : "; ") + x;
        add(2, "Reference: " + r);
    }
    add(1, "What the recording cannot tell us");
    for (auto& x : list_of(a->get("cannot_tell"))) add_text(0, x);
    const JVal* ck = doc.get("check");
    std::string cs = text_of(at(ck, "/status"));
    const JVal* un = at(ck, "/unsupported");
    int nun = un && un->t == JVal::ARR ? (int)un->a.size() : 0;
    const JVal* nc = at(ck, "/numbers_checked");
    char line[300];
    if (cs == "stripped")
        std::snprintf(line, sizeof line, "Check: %d sentence%s with details the recording does not support %s removed.", nun, nun == 1 ? "" : "s", nun == 1 ? "was" : "were");
    else if (cs == "flagged")
        std::snprintf(line, sizeof line, "Check: %d sentence%s with details the recording does not support %s kept and marked.", nun, nun == 1 ? "" : "s", nun == 1 ? "was" : "were");
    else if (cs == "ok") {
        if (nc && nc->t == JVal::NUM) std::snprintf(line, sizeof line, "Check: every number and aircraft type is backed by the recording (%d numbers checked).", (int)nc->n);
        else std::snprintf(line, sizeof line, "Check: every number and aircraft type is backed by the recording.");
    } else std::snprintf(line, sizeof line, "Check: not reported.");
    add(2, line);
    std::string wb = text_of(doc.get("written_by"));
    if (!wb.empty()) add(2, "Written by: " + wb + (cached ? " (saved answer, no new model call)." : "."));
    else if (cached) add(2, "Saved answer, no new model call.");
    return true;
}

void FightPanel::layout(int w) {
    lines_.clear(); hits_.clear();
    double y = 4, right = w - 14;
    line_h_ = font_height(SANS, 14) + 4;
    const double space = text_width(" ", SANS, 14);
    for (size_t bi = 0; bi < blocks_.size(); bi++) {
        const Block& b = blocks_[bi];
        if (b.style == 1 && bi > 0) y += 8;
        Face fc = face_of(b.style);
        double px = px_of(b.style), lh = font_height(fc, px) + 4, x0 = 14 + b.indent;
        Line ln; ln.y = y; ln.h = lh; ln.style = b.style;
        double x = x0;
        size_t a = 0;
        const std::string& s = b.text;
        while (a <= s.size()) {
            size_t e = s.find(' ', a);
            if (e == std::string::npos) e = s.size();
            std::string word = s.substr(a, e - a);
            a = e + 1;
            if (word.empty()) { if (e >= s.size()) break; continue; }
            std::vector<Span> segs;
            for (size_t i = 0; i < word.size();) {
                if (word[i] == '\x01') {
                    size_t m = word.find('\x02', i), z = word.find('\x03', i);
                    if (m == std::string::npos || z == std::string::npos) { i++; continue; }
                    segs.push_back({word.substr(m + 1, z - m - 1), b.style, std::atoi(word.c_str() + i + 1), 0, 0});
                    i = z + 1;
                } else {
                    size_t j = word.find('\x01', i);
                    if (j == std::string::npos) j = word.size();
                    segs.push_back({word.substr(i, j - i), b.style, -1, 0, 0});
                    i = j;
                }
            }
            double ww = 0;
            for (Span& sp : segs) { sp.w = text_width(sp.text, fc, px); ww += sp.w; }
            double sp_w = b.style == 1 || b.style == 5 || b.style == 6 ? text_width(" ", fc, px) : space;
            if (x > x0 && x + sp_w + ww > right) {
                lines_.push_back(ln);
                y += lh;
                ln = Line(); ln.y = y; ln.h = lh; ln.style = b.style;
                x = x0 + (b.indent > 0 ? 12 : 0);
            }
            if (x > x0 || !ln.spans.empty()) x += sp_w;
            for (Span& sp : segs) {
                sp.x = x;
                x += sp.w;
                if (sp.link >= 0) hits_.push_back({sp.x - 2, y, sp.w + 4, lh, sp.link});
                ln.spans.push_back(sp);
            }
            if (e >= s.size()) break;
        }
        lines_.push_back(ln);
        y += lh + (b.style == 1 ? 1 : 3);
    }
    content_h_ = y + 6;
    lay_w_ = w;
}

void FightPanel::scroll_lines(int n) { scroll_ += n * line_h_; scroll_ = std::max(0.0, std::min(scroll_, std::max(0.0, content_h_ - body_h_))); }
void FightPanel::scroll_pages(int n) { scroll_ += n * std::max(line_h_, body_h_ - 2 * line_h_); scroll_ = std::max(0.0, std::min(scroll_, std::max(0.0, content_h_ - body_h_))); }
void FightPanel::scroll_to(bool end) { scroll_ = end ? std::max(0.0, content_h_ - body_h_) : 0; }

void FightPanel::keep_selected_visible() {
    for (const Hit& h : hits_)
        if (h.link == sel_) {
            if (h.y < scroll_) scroll_ = h.y;
            else if (h.y + h.h > scroll_ + body_h_) scroll_ = h.y + h.h - body_h_;
            scroll_ = std::max(0.0, std::min(scroll_, std::max(0.0, content_h_ - body_h_)));
            return;
        }
}

void FightPanel::select_link(int dir) {
    if (links_.empty() || state != RESULT) return;
    int n = (int)links_.size();
    sel_ = sel_ < 0 ? (dir > 0 ? 0 : n - 1) : (sel_ + dir + n) % n;
    keep_selected_visible();
}

bool FightPanel::go_link(double* t) {
    if (state != RESULT || sel_ < 0 || sel_ >= (int)links_.size()) return false;
    *t = links_[sel_].t;
    return true;
}

static const double HEAD_H = 30;

bool FightPanel::click(double x, double y, double* t) {
    if (state != RESULT || y < HEAD_H || y > HEAD_H + body_h_) return false;
    double cy = y - HEAD_H + scroll_;
    for (const Hit& h : hits_)
        if (x >= h.x && x < h.x + h.w && cy >= h.y && cy < h.y + h.h) { sel_ = h.link; *t = links_[sel_].t; return true; }
    return false;
}

bool FightPanel::link_pos(int i, double* x, double* y) const {
    for (const Hit& h : hits_)
        if (h.link == i) {
            double cy = HEAD_H + h.y - scroll_ + h.h / 2;
            if (cy < HEAD_H || cy > HEAD_H + body_h_) continue;
            *x = h.x + h.w / 2; *y = cy;
            return true;
        }
    return false;
}

bool FightPanel::save_text(std::string* msg) {
    if (state != RESULT) { *msg = "There is no analysis to save yet."; return false; }
    std::string body;
    if (txt_tmp_.empty() || !read_file(txt_tmp_, &body) || body.empty()) { *msg = "The text of the analysis is not available; ask again with Shift+N."; return false; }
    FILE* f = std::fopen(text_path().c_str(), "wb");
    if (!f) { *msg = "The text could not be saved next to the recording."; return false; }
    bool ok = std::fwrite(body.data(), 1, body.size(), f) == body.size();
    ok = std::fclose(f) == 0 && ok;
    *msg = ok ? "Saved as " + base_of(text_path()) + " next to the recording." : std::string("The text could not be saved next to the recording.");
    return ok;
}

const char* FightPanel::state_word() const {
    switch (state) {
        case FACTS: return "facts"; case ASKING: return "asking"; case RESULT: return cached ? "result-cached" : "result";
        case FAILED: return "error"; case CANCELLED: return "cancelled"; default: return "idle";
    }
}

Frame FightPanel::frame(int w, int h) {
    Frame f;
    f.w = w; f.h = h;
    f.bg[0] = 0.07f; f.bg[1] = 0.09f; f.bg[2] = 0.13f;
    auto text = [&](double x, double base, const std::string& s, int st, bool link = false) {
        Prim p; p.kind = Prim::Text; p.x = x; p.y = base; p.text = s; p.face = face_of(st); p.px = px_of(st);
        col_of(st, link, p.stroke);
        f.overlay.push_back(p);
    };
    auto rect = [&](double x, double y, double rw, double rh, float r, float g, float b, float a) {
        Prim p; p.kind = Prim::Rect; p.x = x; p.y = y; p.w = rw; p.h = rh;
        p.fill[0] = r; p.fill[1] = g; p.fill[2] = b; p.fill[3] = a;
        f.overlay.push_back(p);
    };
    if (state != RESULT) {
        blocks_.clear(); links_.clear(); sel_ = -1;
        if (busy()) {
            int el = (int)std::chrono::duration<double>(std::chrono::steady_clock::now() - t_start_).count();
            blocks_.push_back({6, "Analysing... " + std::to_string(el) + " s", 0});
            blocks_.push_back({0, state == FACTS ? "Reading the fight from the recording." : "Asking the model. This can take a minute or two.", 0});
            blocks_.push_back({2, "Cancel: X (pad X).", 0});
        } else if (state == FAILED) {
            blocks_.push_back({1, "No analysis", 0});
            blocks_.push_back({4, error_, 0});
        } else if (state == CANCELLED) {
            blocks_.push_back({1, "Analysis cancelled.", 0});
        } else {
            blocks_.push_back({0, "Press N to analyse this fight.", 0});
        }
        lay_w_ = -1;
    }
    std::string keys, pad;
    if (busy()) { keys = "X: cancel    N or Esc: hide the panel (the analysis goes on)"; pad = "Pad: X cancel, B hide"; }
    else if (state == RESULT) {
        keys = "Up/Down, PgUp/PgDn or wheel: scroll    Tab, Enter or click: go to a moment    S: save as text    Shift+N: ask again    N or Esc: close";
        pad = "Pad: D-pad up/down scroll, shoulder buttons page, D-pad left/right pick a moment, A go there, Y save, B close";
    } else { keys = "Shift+N: try again    N or Esc: close"; pad = "Pad: A try again, B close"; }
    std::vector<std::string> foot;
    for (const std::string& src : {keys, pad}) {
        std::string cur;
        size_t a = 0;
        while (a < src.size()) {
            size_t e = src.find("    ", a);
            std::string part = src.substr(a, e == std::string::npos ? std::string::npos : e - a);
            a = e == std::string::npos ? src.size() : e + 4;
            std::string trial = cur.empty() ? part : cur + "    " + part;
            if (!cur.empty() && text_width(trial, SANS, 12) > w - 28) { foot.push_back(cur); cur = part; }
            else cur = trial;
        }
        if (!cur.empty()) foot.push_back(cur);
    }
    const double fh = font_height(SANS, 12) + 2, foot_h = foot.size() * fh + 8;
    body_h_ = std::max(20.0, h - HEAD_H - foot_h);
    if (lay_w_ != w) layout(w);
    scroll_ = std::max(0.0, std::min(scroll_, std::max(0.0, content_h_ - body_h_)));
    rect(0, 0, w, HEAD_H, 0.10f, 0.12f, 0.17f, 1);
    std::string title = "Fight analysis";
    std::string sub = base_of(rec_);
    if (window_to_ >= 0 && state != IDLE) sub += "   up to " + clock_ms(window_to_);
    if (state == RESULT && cached) sub += "   saved answer";
    text(14, 20, title, 5);
    text(28 + text_width(title, SANS_BOLD, 15), 20, sub, 2);
    if (state == RESULT && content_h_ > body_h_) {
        char b[64];
        int pct = (int)std::lround(100.0 * scroll_ / std::max(1.0, content_h_ - body_h_));
        std::snprintf(b, sizeof b, "%d%%", pct);
        text(w - 14 - text_width(b, SANS, 12), 20, b, 2);
    }
    if (!note_.empty()) {
        double nw = text_width(note_, SANS, 12), nx = std::max(14.0, w - 64 - nw);
        rect(nx - 8, 4, nw + 16, HEAD_H - 8, 0.18f, 0.30f, 0.20f, 1);
        text(nx, 20, note_, 2);
    }
    { Prim c; c.kind = Prim::Clip; c.on = true; c.x = 0; c.y = HEAD_H; c.w = w; c.h = body_h_; f.overlay.push_back(c); }
    for (const Line& ln : lines_) {
        double y = HEAD_H + ln.y - scroll_;
        if (y + ln.h < HEAD_H || y > HEAD_H + body_h_) continue;
        double base = y + font_ascent(face_of(ln.style), px_of(ln.style)) + 1;
        for (const Span& sp : ln.spans) {
            bool lk = sp.link >= 0;
            if (lk && sp.link == sel_) rect(sp.x - 3, y, sp.w + 6, ln.h - 1, 0.20f, 0.34f, 0.50f, 1);
            text(sp.x, base, sp.text, sp.style, lk);
            if (lk) {
                Prim u; u.kind = Prim::Line; u.x = sp.x; u.y = base + 2; u.w = sp.x + sp.w; u.h = base + 2; u.sw = 1;
                col_of(sp.style, true, u.stroke);
                f.overlay.push_back(u);
            }
        }
    }
    if (content_h_ > body_h_) {
        double th = std::max(16.0, body_h_ * body_h_ / content_h_), ty = HEAD_H + (body_h_ - th) * scroll_ / std::max(1.0, content_h_ - body_h_);
        rect(w - 6, HEAD_H, 4, body_h_, 0.16f, 0.19f, 0.25f, 1);
        rect(w - 6, ty, 4, th, 0.55f, 0.62f, 0.72f, 1);
    }
    { Prim c; c.kind = Prim::Clip; c.on = false; f.overlay.push_back(c); }
    double fy = h - foot_h;
    rect(0, fy, w, foot_h, 0.10f, 0.12f, 0.17f, 1);
    for (size_t k = 0; k < foot.size(); k++) text(14, fy + 4 + font_ascent(SANS, 12) + k * fh, foot[k], 2);
    return f;
}

}
