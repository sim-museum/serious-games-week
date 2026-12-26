// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <chrono>
#include <map>
#include <string>
#include <vector>

#include "scene.h"

namespace replaylab {

class FightPanel {
public:
    enum State { IDLE = 0, FACTS, ASKING, RESULT, FAILED, CANCELLED };
    FightPanel() = default;
    FightPanel(const FightPanel&) = delete;
    FightPanel& operator=(const FightPanel&) = delete;
    ~FightPanel();

    void set_recording(const std::string& acmi_path);
    void start(bool force);
    void cancel();
    void poll();
    bool busy() const { return state == FACTS || state == ASKING; }
    bool stale() const;

    bool open = false;
    State state = IDLE;
    bool cached = false;
    bool tried = false;

    Frame frame(int w, int h);
    void scroll_lines(int n);
    void scroll_pages(int n);
    void scroll_to(bool end);
    void select_link(int dir);
    bool go_link(double* t);
    bool click(double x, double y, double* t);
    void set_note(const std::string& s) { note_ = s; }
    bool link_pos(int i, double* x, double* y) const;
    bool save_text(std::string* msg);

    const char* state_word() const;
    int scroll_px() const { return (int)scroll_; }
    int link_count() const { return (int)links_.size(); }
    int selected_link() const { return sel_; }
    const std::string& error_text() const { return error_; }
    std::string facts_path() const { return stem_ + ".facts.json"; }
    std::string text_path() const { return stem_ + ".analysis.txt"; }

private:
    struct Link { double t; std::string label; };
    struct Block { int style; std::string text; double indent; };
    struct Span { std::string text; int style; int link; double x, w; };
    struct Line { std::vector<Span> spans; double y, h; int style; };
    struct Hit { double x, y, w, h; int link; };

    std::string rec_, stem_, txt_tmp_;
    int pid_ = -1, out_fd_ = -1;
    std::string out_buf_, result_path_, error_;
    bool force_ = false;
    long long rec_size_ = -1;
    std::chrono::steady_clock::time_point t_start_;
    std::map<std::string, std::pair<double, double>> phase_t_;
    double window_to_ = -1;
    std::vector<Block> blocks_;
    std::vector<Link> links_;
    int sel_ = -1;
    std::vector<Line> lines_;
    std::vector<Hit> hits_;
    int lay_w_ = -1;
    double content_h_ = 0, body_h_ = 100, line_h_ = 18, scroll_ = 0;
    std::string note_;

    void stop_child(bool hard);
    bool spawn(const std::vector<std::string>& argv, bool pipe_out);
    void fail(const std::string& sentence);
    void after_facts(int status);
    void after_analyst();
    void read_out();
    void load_facts();
    bool load_result(const std::string& path);
    void layout(int w);
    void keep_selected_visible();
};

}
