// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
#include "WPDIALOG.H"
#include "ACUNIT.H"
#include "ACUNITRF.H"
#include "SELTRG.H"
#include "THUMNAIL.H"
#include "MESSENGN.H"
#include <algorithm>
#include <typeinfo>

extern "C" int bob_close_logged_dialog(void* dlgp);

static std::string bmtU(const std::string& s)
{
	std::string o;
	for (size_t i = 0; i < s.size(); i++) {
		unsigned char c = (unsigned char)s[i];
		if (c < 0x80) o += (char)c;
		else { o += (char)(0xC0 | (c >> 6)); o += (char)(0x80 | (c & 0x3F)); }
	}
	return o;
}
template<class T> static std::string bmtS(const T& c) { return bmtU(bsS(c)); }
static const char* bmtSide(void) { return RFullPanelDial::gameside == RFullPanelDial::SIDE_LW ? "lw" : "raf"; }
static std::string bmtDate(void) { return bmtS(GetDateName((int)MMC.currdate, DATE_LONG)); }
template<class T> static T* bmtFindIn(RDialog* n, int depth)
{
	for (; n && depth < 6; n = n->sibling) {
		if (T* t = dynamic_cast<T*>(n)) return t;
		if (T* t = bmtFindIn<T>(n->fchild, depth + 1)) return t;
	}
	return NULL;
}
template<class T> static T* bmtFind(RDialog* root)
{
	if (!root) return NULL;
	if (T* t = dynamic_cast<T*>(root)) return t;
	return bmtFindIn<T>(root->fchild, 0);
}
static void bmtWindowChoice(BobScrForm& f, const char* key, const char* label, CWnd* w, bool spin, long cur, int& lo, const char* note = "")
{
	std::vector<std::string> o = bsCtlItems(w, spin);
	lo = 0;
	if (o.empty()) return;
	if (cur < 0 || cur >= (long)o.size()) cur = 0;
	if (o.size() < 2) { f.info(label, bmtU(o[0]).c_str()); return; }
	int n = (int)o.size(), hi;
	lo = (int)cur - 32; if (lo < 0) lo = 0;
	hi = lo + 64; if (hi > n) { hi = n; lo = hi - 64; if (lo < 0) lo = 0; }
	std::vector<std::string> u; for (int i = lo; i < hi; i++) u.push_back(bmtU(o[i]));
	std::vector<const char*> p; for (size_t i = 0; i < u.size(); i++) p.push_back(u[i].c_str());
	f.choice(key, label, cur - lo, &p[0], (int)p.size(), note);
}
static void bmtButtons(std::string& j, const std::vector<std::string>& keys)
{
	if (keys.empty() || j.empty() || j[j.size() - 1] != '}') return;
	std::string x = ",\"buttons\":[";
	for (size_t i = 0; i < keys.size(); i++) { if (i) x += ','; x += "{\"key\":"; bob_scr_str(x, keys[i].c_str()); x += '}'; }
	x += ']';
	j.insert(j.size() - 1, x);
}

static WayPointDialog* bmtWp(void) { return bmtFind<WayPointDialog>(MainToolBar().LoggedChild(CMainToolbar::WAYPOINT)); }
static int bmtWpAlive(void) { return RDialog::m_pView && RDialog::m_pView->m_currentpage == 0 && bmtWp() && Todays_Packages.hiwp != UID_NULL; }
static int g_wpAltLo = 0, g_wpEtaLo = 0;
static bool bmtWpIsIP(void) { return Profile::WPType(Todays_Packages.hiwp) == IDS_WP_IP; }
std::string BobMapTools::wpJson()
{
	WayPointDialog* d = bmtWp();
	if (!d || Todays_Packages.hiwp == UID_NULL) return std::string();
	info_waypoint* wp = *Persons2::ConvertPtrUID(Todays_Packages.hiwp);
	if (!wp) return std::string();
	const bool dummy = wp->applywave == -2;
	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
	int at = 0, of = 0;
	for (UniqueID u = pk.route; u && of < 400; ) {
		info_waypoint* w = *Persons2::ConvertPtrUID(u);
		if (!w) break;
		of++;
		if (u == Todays_Packages.hiwp) at = of;
		u = w->nextwp;
	}
	std::string type = bmtS(LoadResString(Profile::WPType(Todays_Packages.hiwp)));
	BobScrForm f;
	f.begin(bmtSide(), true, bmtDate().c_str(), (std::string("Waypoint: ") + type).c_str(),
	        dummy ? "A waypoint the game places itself: it cannot be changed here."
	              : "The waypoint's altitude, and at the initial point the time over the target; changes count at once. "
	                "The buttons are the waypoint window's own.");
	f.section("Waypoint");
	if (at) f.info("Waypoint", (bsI(at) + " of " + bsI(of)).c_str());
	{
		std::string place;
		if (wp->target != GOT_UNDEFINED_VAL && wp->target.Evaluate() && wp->target.Evaluate() != ENABLE_COMPLEX_VAL) place = bmtS(GetTargName((UniqueID)wp->target.Evaluate()));
		else place = bmtS(_MsgBuffer.GetPlaceName(wp->World));
		if (!place.empty()) f.info("Place", place.c_str());
	}
	if (!dummy) {
		std::string altlab = "Altitude (" + bmtS(LoadResString(Save_Data.alt.mediumabbr)) + ")";
		bmtWindowChoice(f, "alt", altlab.c_str(), &d->m_IDC_RCOMBOALT, false, d->m_IDC_RCOMBOALT.GetIndex(), g_wpAltLo);
		if (bmtWpIsIP()) bmtWindowChoice(f, "eta", "Time over the target", &d->m_IDC_RSPINETA, true, d->m_IDC_RSPINETA.GetIndex(), g_wpEtaLo,
		                                 "Set at the initial point: the whole route's times follow.");
		else f.info("Time here", bmtS(d->m_IDC_RSTATICETA.GetString()).c_str());
		f.info("Relative to the time over the target", bmtS(d->m_IDC_RSTATICRELTOT.GetString()).c_str());
		f.info("Distance from the last waypoint", bmtS(d->m_IDC_RSTATICRNGFROM.GetString()).c_str());
		f.info("Bearing from the last waypoint", bmtS(d->m_IDC_RSTATICBRGFROM.GetString()).c_str());
		f.info("Fuel left, bombers or main flight", bmtS(d->m_IDC_RSTATICFUEL.GetString()).c_str());
		f.info("Fuel left, escort", bmtS(d->m_IDC_RSTATICESCORTFUEL.GetString()).c_str());
	}
	std::string j = f.end();
	std::vector<std::string> b;
	if (wp->prevwp) b.push_back("prev");
	if (wp->nextwp) b.push_back("next");
	const int v = wp->uid.Evaluate();
	if (!dummy && !(v == -SGR_WPP_TakeOff || v == -SGR_WPP_EscDisperse || v == -SGR_WPP_BombDisperse || v == -SGR_WPP_Landing
	                || v == -SGR_WPC_TakeOff || v == -SGR_WPC_Landing)) b.push_back("insert");
	if (!dummy && v == GOT_UNDEFINED_VAL) b.push_back("delete");
	b.push_back("centre");
	if (!bob_scr_stacked("route")) b.push_back("route");
	bmtButtons(j, b);
	return j;
}
static std::string bmtWpRefresh(void) { return BobMapTools::wpJson(); }
static void bmtWpEventCb(void) { BobMapTools::wpEvent(); }
static void bmtWpClose(void)
{
	bsLog("waypoint: closed by the player -> the toolbar's own close", "");
	if (MainToolBar().LoggedChild(CMainToolbar::WAYPOINT)) MainToolBar().CloseLoggedChild(CMainToolbar::WAYPOINT);
}
void BobMapTools::wpEvent()
{
	WayPointDialog* d = bmtWp();
	if (!d) return;
	std::string kind = bob_scr_event_str("kind"), key = bob_scr_event_str("key");
	const UniqueID was = Todays_Packages.hiwp;
	if (kind == "set") {
		long v = bob_scr_event_int("value", -1);
		if (v < 0) { bsLog("waypoint: a set with no value ignored", key); return; }
		if (key == "alt") {
			const long i = v + g_wpAltLo;
			d->m_IDC_RCOMBOALT.SetIndex(i);
			d->OnTextChangedRcomboalt("", (short)i);
			d->Refresh(false);
			bsLog("waypoint: set alt -> OnTextChangedRcomboalt", "index " + bsI(i) + " wp=" + bsI((long)was));
		} else if (key == "eta" && bmtWpIsIP()) {
			const long i = v + g_wpEtaLo;
			d->m_IDC_RSPINETA.SetIndex(i);
			d->OnTextChangedRspineta("", (short)i);
			d->OnSpinCompletedRspineta();
			bsLog("waypoint: set eta -> OnTextChangedRspineta + OnSpinCompletedRspineta", "index " + bsI(i) + " primary ETA "
			      + bsI((long)Todays_Packages[Todays_Packages.hipack].primarytargetETA));
		} else bsLog("waypoint: unknown key ignored", key);
		RDialog::m_pView->m_mapdlg.Invalidate();
		return;
	}
	if (kind != "button") { bsLog("waypoint: event ignored", kind); return; }
	if (key == "prev") d->OnClickedRbuttonprev();
	else if (key == "next") d->OnClickedRbuttonnext();
	else if (key == "insert") d->OnClickedRbuttoninsert();
	else if (key == "delete") d->OnClickedRbuttondelete();
	else if (key == "centre") d->OnClickedRbuttoncentre();
	else if (key == "route") { bsLog("waypoint: route -> OnClickedRbuttonroute (the plain Route opens over this)", ""); d->OnClickedRbuttonroute(); return; }
	else { bsLog("waypoint: unknown button ignored", key); return; }
	if (Todays_Packages.hiwp != was && Todays_Packages.hiwp != UID_NULL) MainToolBar().OpenWP();
	if (RDialog* r = MainToolBar().LoggedChild(CMainToolbar::ROUTE)) r->GlobalRefreshData();
	RDialog::m_pView->m_mapdlg.Invalidate();
	bsLog("waypoint: " + key + " -> the waypoint window's own button", "wp " + bsI((long)was) + " -> " + bsI((long)Todays_Packages.hiwp));
}
extern "C" void bob_scr_waypoint_open(void)
{
	if (!bob_scr_wanted() || !bmtWpAlive() || !bob_scr_listed("waypoint") || bob_scr_has("waypoint")) return;
	std::string j = BobMapTools::wpJson();
	if (!j.empty() && bob_scr_open_live("waypoint", j, bmtWpClose, bmtWpEventCb, bmtWpRefresh, bmtWpAlive)) bsLog("waypoint: sent", bsI((long)j.size()) + " bytes");
}

static RDialog* bmtUnitRoot(void) { return TitleBarPtr().LoggedChild(TitleBar::ACUNIT); }
static AircraftUnit* bmtUnitLW(void) { return bmtFind<AircraftUnit>(bmtUnitRoot()); }
static AcUnitRAF* bmtUnitRAF(void) { return bmtFind<AcUnitRAF>(bmtUnitRoot()); }
static CWnd* bmtUnitList(void)
{
	if (AircraftUnit* a = bmtUnitLW()) return &a->m_IDC_RLISTBOXCTRL1;
	if (AcUnitRAF* r = bmtUnitRAF()) return &r->m_IDC_RLISTBOXCTRL1;
	return NULL;
}
static int bmtUnitAlive(void) { return RDialog::m_pView && RDialog::m_pView->m_currentpage == 0 && bmtUnitList() != NULL; }
std::string BobMapTools::unitJson()
{
	CWnd* l = bmtUnitList();
	if (!l) return std::string();
	BobScrTbl t;
	t.begin(bmtSide(), "Choose a unit", bmtDate().c_str(),
	        "Open a row to give that unit this task (the Task window's own unit list). Close keeps the task as it is.", true);
	int nc = bob_list_cols(l), nr = bsListRows(l);
	std::vector<std::pair<std::string, std::string> > c; std::vector<bool> num;
	for (int k = 0; k < nc && k < 12; k++) {
		std::string h = bmtU(bsListCell(l, 0, k));
		if (k > 0 && h.empty()) continue;
		c.push_back(std::make_pair("c" + std::to_string(k), h)); num.push_back(k == 2);
	}
	if (c.empty()) { c.push_back(std::make_pair("c0", "Unit")); num.push_back(false); }
	t.tab("Units", c, num);
	for (int r = 1; r < nr - 1 && r <= 400; r++) {
		std::vector<std::string> cells;
		for (size_t k = 0; k < c.size(); k++) cells.push_back(bmtU(bsListCell(l, r, atoi(c[k].first.c_str() + 1))));
		t.row(r, cells);
	}
	return t.end();
}
static void bmtUnitDouble(long row) { BobMapTools::unitDouble(row); }
void BobMapTools::unitDouble(long row)
{
	if (AircraftUnit* a = bmtUnitLW()) a->OnDoubleSelectRlistboxctrl1(row, 0);
	else if (AcUnitRAF* r = bmtUnitRAF()) r->OnDoubleSelectRlistboxctrl1(row, 0);
}
void BobMapTools::unitClose()
{
	CWnd* l = bmtUnitList();
	if (!l) return;
	const int nr = bsListRows(l);
	bsLog("unitpick: closed by the player -> the list's own Cancel row", "row " + bsI(nr - 1));
	if (nr >= 2) bmtUnitDouble(nr - 1);
	if (bmtUnitRoot()) TitleBarPtr().CloseLoggedChild(TitleBar::ACUNIT);
}
void BobMapTools::unitEvent()
{
	std::string kind = bob_scr_event_str("kind");
	long id = bob_scr_event_int("id", -1);
	CWnd* l = bmtUnitList();
	if (kind != "open" || !l) { bsLog("unitpick: event ignored", kind); return; }
	const int nr = bsListRows(l);
	if (id < 1 || id >= nr - 1) { bsLog("unitpick: a row that is not listed ignored", bsI(id)); return; }
	const std::string name = bmtU(bsListCell(l, (int)id, 0));
	const int before = Todays_Packages.hipack >= 0 ? (int)Todays_Packages.pack[Todays_Packages.hipack].squadlist : -1;
	bmtUnitDouble(id);
	bsLog("unitpick: open -> OnDoubleSelectRlistboxctrl1 (the unit, then OK)", "row " + bsI(id) + " " + name + ", flights in the package "
	      + bsI(before) + " -> " + bsI(Todays_Packages.hipack >= 0 ? (long)Todays_Packages.pack[Todays_Packages.hipack].squadlist : -1));
}
static std::string bmtUnitRefresh(void) { return BobMapTools::unitJson(); }
static void bmtUnitEventCb(void) { BobMapTools::unitEvent(); }
static void bmtUnitCloseCb(void) { BobMapTools::unitClose(); }
extern "C" void bob_scr_unitpick_open(void)
{
	if (!bob_scr_wanted() || !bmtUnitAlive() || !bob_scr_listed("unitpick") || bob_scr_has("unitpick")) return;
	std::string j = BobMapTools::unitJson();
	if (!j.empty() && bob_scr_open_live("unitpick", j, bmtUnitCloseCb, bmtUnitEventCb, bmtUnitRefresh, bmtUnitAlive)) bsLog("unitpick: sent", bsI((long)j.size()) + " bytes");
}

static SelectTarget* bmtTrg(void) { return bmtFind<SelectTarget>(TitleBarPtr().LoggedChild(TitleBar::SELTRG)); }
static int bmtTrgAlive(void) { return RDialog::m_pView && RDialog::m_pView->m_currentpage == 0 && bmtTrg() != NULL && RDialog::m_pView->m_mapdlg.TargetSelectSink != NULL; }
static std::vector<int> g_trgUids;
static void bmtTrgCollect(void)
{
	g_trgUids.clear();
	CMIGView* v = RDialog::m_pView;
	const int mode = (int)v->m_mapdlg.TargetSelectMode;
	std::vector<std::pair<std::string, int> > named;
	if (mode == STM_LWAC || mode == STM_RAFAC) {
		for (int i = SagBAND; i < SagBANDEND; i++) {
			ItemBasePtr p = Persons2::ConvertPtrUID(UniqueID(i));
			if (!p) continue;
			info_airgrpPtr ag = *p;
			if (!ag->package) continue;
			const bool lwpack = ag->package->attackmethod > Profile::AM_LWPACKS;
			if ((mode == STM_LWAC) != lwpack) continue;
			if (!v->DrawIconTest(p, UniqueID(i), true, false)) continue;
			int pack, sq;
			std::string nm = "Raid";
			if (bob_fl_entry(i, pack, sq)) {
				Profile& pk = Todays_Packages.pack[pack];
				const int rl = pk.GetRaidIndFromSquadEntry(sq);
				if (rl >= 0) nm = bmtS(CSprintf(Todays_Packages.RaidFormatString(pack, rl), pk.raidnumentries[rl].raidnum));
			}
			named.push_back(std::make_pair(nm, i));
		}
	} else if (mode == STM_GROUND) {
		for (int i = SagBANDEND + 1; i < IllegalBAND; i++) {
			if (i >= LUF_FighterLF2BAND && i < LUF_FighterLF3BAND) continue;
			if (i >= WayPointBAND && i < WayPointBANDEND) continue;
			ItemBasePtr p = Persons2::ConvertPtrUID(UniqueID(i));
			if (!p || !v->DrawIconTest(p, UniqueID(i), true, false)) continue;
			std::string nm = bmtS(GetTargName(UniqueID(i)));
			if (nm.empty()) continue;
			named.push_back(std::make_pair(nm, i));
		}
	}
	std::sort(named.begin(), named.end());
	for (size_t k = 0; k < named.size() && k < 400; k++) g_trgUids.push_back(named[k].second);
}
static std::string bmtTrgName(int uid)
{
	int pack, sq;
	if (uid >= SagBAND && uid < SagBANDEND && bob_fl_entry(uid, pack, sq)) {
		Profile& pk = Todays_Packages.pack[pack];
		const int rl = pk.GetRaidIndFromSquadEntry(sq);
		if (rl >= 0) return bmtS(CSprintf(Todays_Packages.RaidFormatString(pack, rl), pk.raidnumentries[rl].raidnum));
		return "Raid";
	}
	return bmtS(GetTargName(UniqueID(uid)));
}
static bool bmtTrgParts(SelectTarget* d) { return d && d->currtab != -1 && RFullPanelDial::gameside == RFullPanelDial::SIDE_LW; }
std::string BobMapTools::trgJson()
{
	SelectTarget* d = bmtTrg();
	if (!d) return std::string();
	const int mode = (int)RDialog::m_pView->m_mapdlg.TargetSelectMode;
	const bool air = mode == STM_LWAC || mode == STM_RAFAC;
	BobScrTbl t;
	t.begin(bmtSide(), air ? "Choose the raid" : "Choose the target", bmtDate().c_str(),
	        air ? "Open a raid to send the flight against it, or click it on the map. Close keeps the flight's orders."
	            : "Open a target to give it to the unit, or click it on the map. Close keeps the target.", true);
	std::vector<std::pair<std::string, std::string> > c; std::vector<bool> num;
	c.push_back(std::make_pair("c0", air ? "Raid" : "Target"));
	if (air) { c.push_back(std::make_pair("c1", "Aircraft")); c.push_back(std::make_pair("c2", "Number")); num.assign(3, false); num[2] = true; }
	else { c.push_back(std::make_pair("c1", "Distance from the current target")); num.assign(2, false); }
	t.tab(air ? "Raids" : "Targets", c, num);
	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
	UniqueID cur = UID_NULL;
	if (!air && d->currsquad >= 0 && d->currsquad < (int)pk.squadlist) {
		int ti = pk[d->currsquad].targetindex; if (ti < 0) ti = 0;
		cur = pk.packagetarget[ti].currentid;
	}
	ItemBasePtr cp = cur ? Persons2::ConvertPtrUID(cur) : ItemBasePtr();
	for (size_t k = 0; k < g_trgUids.size(); k++) {
		const int uid = g_trgUids[k];
		ItemBasePtr p = Persons2::ConvertPtrUID(UniqueID(uid));
		if (!p) continue;
		std::vector<std::string> cells;
		cells.push_back(bmtTrgName(uid));
		if (air) {
			int pack, sq;
			if (bob_fl_entry(uid, pack, sq)) {
				Squadron* unit = Node_Data[(SquadNum)Todays_Packages.pack[pack][sq].squadnum];
				cells.push_back(unit ? bmtS(RESLIST(MK_SPIT_A, unit->AcType())) : std::string());
				cells.push_back(bsI((long)Todays_Packages.pack[pack][sq].numacleft));
			} else { cells.push_back(""); cells.push_back(""); }
		} else if (cp) {
			double dx = (double)p->World.X - cp->World.X, dz = (double)p->World.Z - cp->World.Z;
			long km = (long)(sqrt(dx * dx + dz * dz) / 100000.0 + 0.5);
			cells.push_back(bsI(km) + " km");
		} else cells.push_back("");
		t.row((long)k + 1, cells);
	}
	if (bmtTrgParts(d)) {
		std::vector<std::pair<std::string, std::string> > pc; pc.push_back(std::make_pair("c0", "Part of the target"));
		t.tab("Parts of the target", pc, std::vector<bool>(1, false));
		std::vector<std::string> o = bsCtlItems(&d->m_IDC_RCOMBOTARGET, false);
		for (size_t i = 0; i < o.size() && i < 64; i++) t.row(2001 + (long)i, std::vector<std::string>(1, bmtU(o[i])));
	}
	return t.end();
}
void BobMapTools::trgEvent()
{
	SelectTarget* d = bmtTrg();
	std::string kind = bob_scr_event_str("kind");
	long id = bob_scr_event_int("id", -1);
	if (!d || kind != "open") { if (kind != "tab") bsLog("targetpick: event ignored", kind); return; }
	if (id >= 2001 && bmtTrgParts(d)) {
		const long i = id - 2001;
		d->m_IDC_RCOMBOTARGET.SetIndex(i);
		d->OnTextChangedRcombotarget("", (short)i);
		d->OnClickedRbuttonreset();
		bsLog("targetpick: part -> OnTextChangedRcombotarget + OnClickedRbuttonreset", "index " + bsI(i));
		return;
	}
	if (id < 1 || id > (long)g_trgUids.size()) { bsLog("targetpick: a row that is not listed ignored", bsI(id)); return; }
	const int uid = g_trgUids[id - 1];
	bsLog("targetpick: open -> SelectTarget::RefreshData (the map click's own sink)", "uid " + bsI(uid) + " " + bmtTrgName(uid));
	d->RefreshData(uid);
	RDialog::m_pView->m_mapdlg.Invalidate();
}
void BobMapTools::trgClose()
{
	SelectTarget* d = bmtTrg();
	if (!d) return;
	bsLog("targetpick: closed by the player -> the dialog's own Cancel", "");
	d->OnClickedRbuttoncancel();
}
static std::string bmtTrgRefresh(void) { return BobMapTools::trgJson(); }
static void bmtTrgEventCb(void) { BobMapTools::trgEvent(); }
static void bmtTrgCloseCb(void) { BobMapTools::trgClose(); }
extern "C" void bob_scr_targetpick_open(void)
{
	if (!bob_scr_wanted() || !bmtTrgAlive() || !bob_scr_listed("targetpick") || bob_scr_has("targetpick")) return;
	bmtTrgCollect();
	std::string j = BobMapTools::trgJson();
	if (!j.empty() && bob_scr_open_live("targetpick", j, bmtTrgCloseCb, bmtTrgEventCb, bmtTrgRefresh, bmtTrgAlive))
		bsLog("targetpick: sent", bsI((long)j.size()) + " bytes, " + bsI((long)g_trgUids.size()) + " choosable");
}

extern "C" void* bob_dib_decode(const void* info, const void* bits);
extern "C" void  bob_bmp_free(void* h);
extern "C" uint32_t* bob_bmp_pixels(void* h, int* w, int* ph);
static int bmtThumbAlive(void)
{
	CRToolBar* t = CMainFrame::toolbars[TB_MISC];
	return RDialog::m_pView && RDialog::m_pView->m_currentpage == 0 && t && t->LoggedChild(CMiscToolbar::THUMBNAIL) && CMIGView::m_thumbnail;
}
static std::string g_thumbB64;
static int g_thumbW = 0, g_thumbH = 0;
static void bmtB64(const std::vector<unsigned char>& in, std::string& out)
{
	static const char* A = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
	out.clear(); out.reserve((in.size() + 2) / 3 * 4);
	for (size_t i = 0; i < in.size(); i += 3) {
		unsigned v = (unsigned)in[i] << 16 | (i + 1 < in.size() ? (unsigned)in[i + 1] << 8 : 0) | (i + 2 < in.size() ? in[i + 2] : 0);
		out += A[(v >> 18) & 63]; out += A[(v >> 12) & 63];
		out += i + 1 < in.size() ? A[(v >> 6) & 63] : '=';
		out += i + 2 < in.size() ? A[v & 63] : '=';
	}
}
static bool bmtThumbPicture(void)
{
	if (!g_thumbB64.empty()) return true;
	fileblock picture(FIL_MAP512_11);
	BYTE* p = (BYTE*)getdata(picture);
	if (!p || p[0] != 'B' || p[1] != 'M') { bsLog("thumbnail: the map picture could not be read", ""); return false; }
	BITMAPFILEHEADER* pf = (BITMAPFILEHEADER*)p;
	void* h = bob_dib_decode(p + sizeof(BITMAPFILEHEADER), p + pf->bfOffBits);
	int w = 0, hh = 0;
	uint32_t* px = h ? bob_bmp_pixels(h, &w, &hh) : NULL;
	if (!px || w <= 0 || hh <= 0) { if (h) bob_bmp_free(h); bsLog("thumbnail: the map picture could not be decoded", ""); return false; }
	int s = 1; while (w / s > 320 || hh / s > 320) s++;
	g_thumbW = w / s; g_thumbH = hh / s;
	std::vector<unsigned char> rgb((size_t)g_thumbW * g_thumbH * 3);
	for (int y = 0; y < g_thumbH; y++) for (int x = 0; x < g_thumbW; x++) {
		unsigned r = 0, g = 0, b = 0;
		for (int dy = 0; dy < s; dy++) for (int dx = 0; dx < s; dx++) { uint32_t c = px[(size_t)(y * s + dy) * w + x * s + dx]; r += (c >> 16) & 255; g += (c >> 8) & 255; b += c & 255; }
		size_t o = ((size_t)y * g_thumbW + x) * 3;
		rgb[o] = (unsigned char)(r / (s * s)); rgb[o + 1] = (unsigned char)(g / (s * s)); rgb[o + 2] = (unsigned char)(b / (s * s));
	}
	bob_bmp_free(h);
	bmtB64(rgb, g_thumbB64);
	bsLog("thumbnail: the map picture", bsI(w) + "x" + bsI(hh) + " -> " + bsI(g_thumbW) + "x" + bsI(g_thumbH));
	return true;
}
static void bmtThumbBox(int& cx, int& cy, int& bw, int& bh)
{
	CMIGView* v = RDialog::m_pView;
	int sw = 0, sh = 0; bob_gdi_screen_size(&sw, &sh);
	const int W = g_thumbW, H = g_thumbH;
	bw = v->m_size.cx ? (W * sw) / v->m_size.cx : W;
	bh = v->m_size.cy ? (H * sh) / v->m_size.cy : H;
	if (bw > W) bw = W;
	if (bh > H) bh = H;
	cx = v->m_size.cx ? (v->m_scrollpoint.x * W) / v->m_size.cx + bw / 2 : W / 2;
	cy = v->m_size.cy ? (v->m_scrollpoint.y * H) / v->m_size.cy + bh / 2 : H / 2;
	cx = max(bw / 2, min(W - bw / 2, cx));
	cy = max(bh / 2, min(H - bh / 2, cy));
}
std::string BobMapTools::thumbJson()
{
	if (!bmtThumbAlive() || !bmtThumbPicture()) return std::string();
	int cx, cy, bw, bh;
	bmtThumbBox(cx, cy, bw, bh);
	std::string j = "{\"side\":\""; j += bmtSide(); j += "\",\"title\":\"Map overview\",\"date\":";
	bob_scr_str(j, bmtDate().c_str());
	j += ",\"intro\":";
	bob_scr_str(j, "The whole map; the red box is what the map window shows. Click a place (or move the box with the arrows) to move the map there.");
	j += ",\"map\":{\"w\":" + bsI(g_thumbW) + ",\"h\":" + bsI(g_thumbH) + ",\"rgb\":\"" + g_thumbB64 + "\"}";
	j += ",\"view\":{\"x\":" + bsI(cx - bw / 2) + ",\"y\":" + bsI(cy - bh / 2) + ",\"w\":" + bsI(bw) + ",\"h\":" + bsI(bh) + "}}";
	return j;
}
void BobMapTools::thumbEvent()
{
	std::string kind = bob_scr_event_str("kind");
	if (kind != "point" || !bmtThumbAlive() || !g_thumbW) { bsLog("thumbnail: event ignored", kind); return; }
	long px = bob_scr_event_int("x", -1), py = bob_scr_event_int("y", -1);
	if (px < 0 || py < 0 || px >= g_thumbW || py >= g_thumbH) { bsLog("thumbnail: a point outside the picture ignored", bsI(px) + "," + bsI(py)); return; }
	CMIGView* v = RDialog::m_pView;
	int cx, cy, bw, bh;
	bmtThumbBox(cx, cy, bw, bh);
	int mx = max(bw / 2, min(g_thumbW - bw / 2, (int)px));
	int my = max(bh / 2, min(g_thumbH - bh / 2, (int)py));
	v->m_scrollpoint = CPoint(((mx - bw / 2) * v->m_size.cx) / g_thumbW + 1, ((my - bh / 2) * v->m_size.cy) / g_thumbH + 1);
	if (v->m_scrollpoint.x < 0) v->m_scrollpoint.x = 0;
	if (v->m_scrollpoint.y < 0) v->m_scrollpoint.y = 0;
	v->m_mapdlg.Invalidate();
	v->UpdateScrollbars();
	bsLog("thumbnail: point -> the thumbnail's own UpdateView", "(" + bsI(px) + "," + bsI(py) + ") -> map scroll (" + bsI((long)v->m_scrollpoint.x) + "," + bsI((long)v->m_scrollpoint.y) + ")");
}
void BobMapTools::thumbClose()
{
	bsLog("thumbnail: closed by the player -> the toolbar's own close", "");
	CRToolBar* t = CMainFrame::toolbars[TB_MISC];
	if (t && t->LoggedChild(CMiscToolbar::THUMBNAIL)) t->CloseLoggedChild(CMiscToolbar::THUMBNAIL);
}
static std::string bmtThumbRefresh(void) { return BobMapTools::thumbJson(); }
static void bmtThumbEventCb(void) { BobMapTools::thumbEvent(); }
static void bmtThumbCloseCb(void) { BobMapTools::thumbClose(); }
extern "C" void bob_scr_thumbnail_open(void)
{
	if (!bob_scr_wanted() || !bmtThumbAlive() || !bob_scr_listed("thumbnail") || bob_scr_has("thumbnail")) return;
	std::string j = BobMapTools::thumbJson();
	if (!j.empty() && bob_scr_open_live("thumbnail", j, bmtThumbCloseCb, bmtThumbEventCb, bmtThumbRefresh, bmtThumbAlive)) bsLog("thumbnail: sent", bsI((long)j.size()) + " bytes");
}

extern "C" int bob_scr_busy(void);
extern "C" void bob_scr_press_toolbar(int id);
extern "C" void bob_scr_maptools_test_tick(void)
{
	static int on = -1;
	if (on < 0) on = getenv("BOB_SCREENS_MAPTOOLS_TEST") ? 1 : 0;
	if (!on || !RDialog::m_pView || RDialog::m_pView->m_currentpage != 0 || !AfxGetMainWnd()) return;
	static unsigned long t0 = 0, last = 0; static int step = 0;
	const unsigned long now = timeGetTime();
	if (!t0) { t0 = now; last = now; return; }
	if (now - last < 14000 || step > 5) return;
	const bool lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	int pack = -1, air = -1;
	for (int p = 0; p < Profile::MAX_PACKS; p++) {
		Profile& pk = Todays_Packages.pack[p];
		if (pk.packagestatus == Profile::PS_SPARE || !pk.squadlist) continue;
		const bool lwpack = pk.attackmethod >= Profile::AM_LWPACKS;
		if (lwpack != lw) continue;
		if (pack < 0 && pk.packagestatus < Profile::PS_TAKINGOFF) pack = p;
		if (air < 0 && pk.packagestatus > Profile::PS_ACTIVE_MIN) air = p;
	}
	last = now;
	if (pack < 0 && !(step == 3 && air >= 0)) { fprintf(stderr, "[screens] maptools test: no planned package of the player's side yet\n"); fflush(stderr); return; }
	step++;
	fprintf(stderr, "[screens] maptools test: step %d (package %d, in the air %d)\n", step, pack, air); fflush(stderr);
	switch (step) {
	case 1:
		RDialog::m_pView->SetHiLightInfo(pack, 0, UID_NULL);
		MainToolBar().OpenRoute();
		break;
	case 2: {
		if (MainToolBar().LoggedChild(CMainToolbar::ROUTE)) MainToolBar().CloseLoggedChild(CMainToolbar::ROUTE);
		UniqueID u = Todays_Packages.pack[pack].route, pick = UID_NULL;
		for (int n = 0; u && n < 60; n++) {
			info_waypoint* w = *Persons2::ConvertPtrUID(u);
			if (!w) break;
			if (!pick && n >= 2 && w->applywave != -2) pick = u;
			if (Profile::WPType(u) == IDS_WP_IP) { pick = u; break; }
			u = w->nextwp;
		}
		if (pick) { RDialog::m_pView->SetHiLightInfo(pack, 0, pick); MainToolBar().OpenWP(); }
		break; }
	case 3:
		if (MainToolBar().LoggedChild(CMainToolbar::WAYPOINT)) MainToolBar().CloseLoggedChild(CMainToolbar::WAYPOINT);
		RDialog::m_pView->SetHiLightInfo(pack, 0, UID_NULL);
		if (lw) TitleBarPtr().OpenLWTask(); else TitleBarPtr().OpenRAFTask();
		break;
	case 4:
		if (TitleBarPtr().LoggedChild(TitleBar::TASK)) TitleBarPtr().CloseLoggedChild(TitleBar::TASK);
		if (!lw) { const int p = air >= 0 ? air : pack; RDialog::m_pView->SetHiLightInfo(p, 0, UID_NULL); TitleBarPtr().OpenSelTrg(Todays_Packages.pack[p][0].squadnum, -1, PackageList::DISPLAY_STAFFEL, STM_LWAC); }
		break;
	case 5:
		if (TitleBarPtr().LoggedChild(TitleBar::SELTRG)) BobMapTools::trgClose();
		bob_scr_press_toolbar(IDC_THUMBNAIL);
		break;
	default:
		fprintf(stderr, "[screens] maptools test: done\n"); fflush(stderr);
	}
}
#endif
