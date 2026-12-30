// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_SCREENS_H
#define BOB_SCREENS_H
#pragma pack(push)
#pragma pack()
#include <string>
#include <vector>
#include <utility>

void bob_scr_str(std::string& out, const char* s);

struct BobScrForm {
	std::string s;
	bool anysec, anyrow;
	bool nextro;
	BobScrForm() : anysec(false), anyrow(false), nextro(false) {}
	void begin(const char* side, bool commander, const char* date, const char* title, const char* intro);
	void section(const char* title);
	void num(const char* key, const char* label, long value, long min, long max, const char* unit = "", const char* note = "");
	void choice(const char* key, const char* label, long value, const char* const* options, int n, const char* note = "");
	void flag(const char* key, const char* label, bool value, const char* note = "");
	void info(const char* label, const char* text);
	void text(const char* key, const char* label, const char* value, int max, const char* note = "");
	const std::string& end();
};

int bob_scr_open_live(const char* name, const std::string& data, void (*onclose)(void), void (*onevent)(void),
                      std::string (*refresh)(void), int (*alive)(void));
void bob_scr_live_yields(void);
std::string bob_scr_event_str(const char* key);
long bob_scr_event_int(const char* key, long def);

struct BobScrTbl {
	std::string s;
	int nfilt, ntab, nrow, totalrows;
	bool tabopen;
	static const std::string& lastTabs();
	BobScrTbl() : nfilt(0), ntab(0), nrow(0), totalrows(0), tabopen(false) {}
	void begin(const char* side, const char* title, const char* date, const char* intro, bool open, int tab = 0);
	void filter(const char* key, const char* label, int value, const std::vector<std::string>& options);
	void tab(const char* name, const std::vector<std::pair<std::string, std::string> >& cols, const std::vector<bool>& num);
	void row(long id, const std::vector<std::string>& cells, const std::vector<std::string>& detail = std::vector<std::string>());
	const std::string& end();
};

int  bob_scr_reply_settings(std::vector<std::pair<std::string, long> >& out);
int  bob_scr_reply_bool(const char* key, int def);
long bob_scr_reply_int(const char* key, long def);
std::string bob_scr_reply_str(const char* key);
void bob_scr_close_reason(const char* reason);

extern "C" {
int  bob_scr_wanted(void);
int  bob_scr_open(const char* name, const char* data_json, int timeout_s, const char* ok_action,
                  void (*onok)(const char* action), int (*alive)(void));
int  bob_scr_open_over(const char* name, const char* data_json, int timeout_s, const char* ok_action,
                       void (*onok)(const char* action), int (*alive)(void));
int  bob_scr_listed(const char* name);
int  bob_scr_timeout_env(int dflt);
void bob_scr_withdraw_named(const char* name);
void bob_scr_withdraw(void);
int  bob_scr_stacked(const char* name);
void bob_scr_reveal(void);
int  bob_scr_revealed(void);
int  bob_scr_busy(void);
const char* bob_scr_open_name(void);
void bob_scr_tick(void);
int  bob_plain_only(void);
int  bob_scr_has(const char* name);
}
static_assert(alignof(BobScrTbl) == alignof(std::string) && alignof(std::string) == alignof(void*), "bob_screens.h seen under #pragma pack");
#pragma pack(pop)
#endif
