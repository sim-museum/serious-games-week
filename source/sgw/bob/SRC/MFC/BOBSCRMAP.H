// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOBSCRMAP_INCLUDED
#define BOBSCRMAP_INCLUDED
#include "bob_screens.h"
#include <string>
#include <vector>
template<class T> inline std::string bsS(const T& c) { return std::string((const char*)(LPCTSTR)c); }
inline std::string bsI(long n) { return std::to_string(n); }
inline void bsLog(const std::string& what, const std::string& s) { fprintf(stderr, "[screens] %s\n", (what + (s.empty() ? std::string() : " " + s)).c_str()); fflush(stderr); }

class CRListBox;
struct BobLBRec {
	std::vector<std::vector<std::string> > cols;
	void Clear() { cols.clear(); }
	void AddString(const char* t, int col) { if (col < 0) return; if ((int)cols.size() <= col) cols.resize(col + 1); cols[col].push_back(t ? t : ""); }
	void AddIcon(int, int col) { AddString("", col); }
	void AddColumn(long) {}
	int nrows() const { size_t n = 0; for (size_t i = 0; i < cols.size(); i++) if (cols[i].size() > n) n = cols[i].size(); return (int)n; }
	std::string cell(int r, int c) const { return c < (int)cols.size() && r < (int)cols[c].size() ? cols[c][r] : std::string(); }
	void setLast(int col, const std::string& t) { if (col < (int)cols.size() && !cols[col].empty()) cols[col].back() = t; }
	int hilight = -1;
	void SetHilightRow(int r) { hilight = r; }
};
struct BobComboRec {
	std::vector<std::string> items;
	void AddString(const char* t) { items.push_back(t ? t : ""); }
};
inline void bsLBIconText(CRListBox*, const char*, int) {}
inline void bsLBIconText(BobLBRec* r, const char* t, int col) { r->setLast(col, t); }
inline void bsActions(std::string& j, const std::vector<std::pair<std::string, std::string> >& a)
{
	if (a.empty() || j.empty() || j[j.size() - 1] != '}') return;
	std::string x = ",\"actions\":[";
	for (size_t i = 0; i < a.size(); i++) { if (i) x += ','; x += "{\"key\":"; bob_scr_str(x, a[i].first.c_str()); x += ",\"label\":"; bob_scr_str(x, a[i].second.c_str()); x += '}'; }
	x += ']';
	j.insert(j.size() - 1, x);
}
inline void bsRowActs(BobScrTbl& t, const std::vector<std::string>& keys)
{
	if (t.s.empty() || t.s[t.s.size() - 1] != '}') return;
	std::string x = ",\"acts\":[";
	for (size_t i = 0; i < keys.size(); i++) { if (i) x += ','; bob_scr_str(x, keys[i].c_str()); }
	x += ']';
	t.s.insert(t.s.size() - 1, x);
}
inline int bsTabFromRec(BobScrTbl& t, const char* name, const BobLBRec& r, const std::vector<bool>& num, int skip = -1, long id0 = 1)
{
	std::vector<std::pair<std::string, std::string> > c;
	std::vector<bool> nm;
	for (int k = 0; k < (int)r.cols.size(); k++) {
		if (k == skip) continue;
		c.push_back(std::make_pair("c" + std::to_string(k), r.cell(0, k)));
		nm.push_back(k < (int)num.size() && num[k]);
	}
	t.tab(name, c, nm);
	int n = 0;
	for (int i = 1; i < r.nrows(); i++) {
		std::vector<std::string> cells;
		for (int k = 0; k < (int)r.cols.size(); k++) if (k != skip) cells.push_back(r.cell(i, k));
		t.row(id0 + i - 1, cells);
		n++;
	}
	return n;
}
template<class P> inline int bsReviewTab(BobScrTbl& t, const std::string& name)
{
	P* p = new P();
	BobLBRec r;
	p->BobFill(&r);
	delete p;
	if (r.cols.empty()) r.AddString("", 0);
	std::vector<bool> num(r.cols.size(), true); num[0] = false;
	return bsTabFromRec(t, name.c_str(), r, num);
}
extern "C" int bob_plain_map(void);
inline void bsGameWinButton(std::string& j)
{
	if (!bob_plain_map() || j.empty() || j[j.size() - 1] != '}') return;
	j.insert(j.size() - 1, ",\"buttons\":[{\"key\":\"gamewin\"}]");
}
inline bool bsGameWinEvent(const char* screen)
{
	if (bob_scr_event_str("kind") != "button" || bob_scr_event_str("key") != "gamewin") return false;
	bob_scr_reveal();
	bsLog(std::string(screen) + ": button gamewin -> the game's window is shown (BOB_PLAIN_MAP)", "");
	return true;
}
extern "C" int bob_spin_items(CWnd* wrapper, char* buf, int n);
extern "C" int bob_combo_items(CWnd* wrapper, char* buf, int n);
extern "C" int bob_list_cols(CWnd* wrapper);
extern "C" int bob_list_rows(CWnd* wrapper, int col);
extern "C" int bob_list_cell(CWnd* wrapper, int row, int col, char* buf, int n);
inline std::vector<std::string> bsCtlItems(CWnd* w, bool spin)
{
	std::vector<std::string> v;
	static char buf[16384];
	int n = w ? (spin ? bob_spin_items(w, buf, sizeof buf) : bob_combo_items(w, buf, sizeof buf)) : -1;
	if (n <= 0) return v;
	std::string all = buf; size_t at = 0;
	for (int i = 0; i < n; i++) { size_t e = all.find('\n', at); v.push_back(all.substr(at, e == std::string::npos ? std::string::npos : e - at)); if (e == std::string::npos) break; at = e + 1; }
	return v;
}
inline void bsChoiceCtl(BobScrForm& f, const char* key, const char* label, CWnd* w, bool spin, long index, const char* note = "")
{
	std::vector<std::string> o = bsCtlItems(w, spin);
	if (o.size() >= 2 && o.size() <= 64) {
		std::vector<const char*> p; for (size_t i = 0; i < o.size(); i++) p.push_back(o[i].c_str());
		f.choice(key, label, index < 0 || index >= (long)o.size() ? 0 : index, &p[0], (int)p.size(), note);
	} else if (!o.empty()) f.info(label, o[index >= 0 && index < (long)o.size() ? index : 0].c_str());
}
inline std::string bsListCell(CWnd* w, int r, int c) { char b[512]; bob_list_cell(w, r, c, b, sizeof b); return b; }
inline int bsListRows(CWnd* w) { int n = 0, c = bob_list_cols(w); for (int k = 0; k < c; k++) { int r = bob_list_rows(w, k); if (r > n) n = r; } return n; }
inline int bsListTab(BobScrTbl& t, const char* name, CWnd* w, long id0 = 1)
{
	int nc = bob_list_cols(w), nr = bsListRows(w);
	std::vector<std::pair<std::string, std::string> > c; std::vector<bool> num;
	for (int k = 0; k < nc && k < 12; k++) { c.push_back(std::make_pair("c" + std::to_string(k), bsListCell(w, 0, k))); num.push_back(false); }
	if (c.empty()) { c.push_back(std::make_pair("c0", "")); num.push_back(false); }
	t.tab(name, c, num);
	for (int r = 1; r < nr && r <= 400; r++) {
		std::vector<std::string> cells;
		for (size_t k = 0; k < c.size(); k++) cells.push_back(bsListCell(w, r, (int)k));
		t.row(id0 + r - 1, cells);
	}
	return nr > 0 ? nr - 1 : 0;
}
struct BobTask {
	static std::string rafJson();
	static void rafEvent();
	static std::string rafUnitsJson();
	static void rafUnitsEvent();
	static void rafClose();
	static std::string lwJson();
	static void lwEvent();
	static std::string lwUnitsJson();
	static void lwUnitsEvent();
	static void lwClose();
};
struct BobMapTools {
	static void routeAction(const std::string& key, long id);
	static void routeActs(BobScrTbl& t, long id);
	static std::string wpJson();
	static void wpEvent();
	static std::string unitJson();
	static void unitEvent();
	static void unitClose();
	static void unitDouble(long row);
	static std::string trgJson();
	static void trgEvent();
	static void trgClose();
	static std::string thumbJson();
	static void thumbEvent();
	static void thumbClose();
};
#endif
