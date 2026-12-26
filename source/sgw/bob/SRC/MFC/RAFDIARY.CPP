/*
	 Battle of Britain
	 Copyright (C) 2000, 2001 Empire Interactive (Europe) Ltd,
	 677 High Road, North Finchley, London N12 0DA

	 Please see the document licence.doc for the full licence agreement

2. LICENCE
 2.1 	
 	Subject to the provisions of this Agreement we now grant to you the 
 	following rights in respect of the Source Code:
  2.1.1 
  	the non-exclusive right to Exploit  the Source Code and Executable 
  	Code on any medium; and 
  2.1.2 
  	the non-exclusive right to create and distribute Derivative Works.
 2.2 	
 	Subject to the provisions of this Agreement we now grant you the
	following rights in respect of the Object Code:
  2.2.1 
	the non-exclusive right to Exploit the Object Code on the same
	terms and conditions set out in clause 3, provided that any
	distribution is done so on the terms of this Agreement and is
	accompanied by the Source Code and Executable Code (as
	applicable).

3. GENERAL OBLIGATIONS
 3.1 
 	In consideration of the licence granted in clause 2.1 you now agree:
  3.1.1 
	that when you distribute the Source Code or Executable Code or
	any Derivative Works to Recipients you will also include the
	terms of this Agreement;
  3.1.2 
	that when you make the Source Code, Executable Code or any
	Derivative Works ("Materials") available to download, you will
	ensure that Recipients must accept the terms of this Agreement
	before being allowed to download such Materials;
  3.1.3 
	that by Exploiting the Source Code or Executable Code you may
	not impose any further restrictions on a Recipient's subsequent
	Exploitation of the Source Code or Executable Code other than
	those contained in the terms and conditions of this Agreement;
  3.1.4 
	not (and not to allow any third party) to profit or make any
	charge for the Source Code, or Executable Code, any
	Exploitation of the Source Code or Executable Code, or for any
	Derivative Works;
  3.1.5 
	not to place any restrictions on the operability of the Source 
	Code;
  3.1.6 
	to attach prominent notices to any Derivative Works stating
	that you have changed the Source Code or Executable Code and to
	include the details anddate of such change; and
  3.1.7 
  	not to Exploit the Source Code or Executable Code otherwise than
	as expressly permitted by  this Agreement.

questions about this file may be asked at bob@rowansoftware.com a
better place to ask is http://www.simhq.com/ or even :-
http://www.simhq.com/cgi-bin/boards/cgi-bin/forumdisplay.cgi?action=topics&forum=Battle+of+Britain&number=40&DaysPrune=20&LastLogin=
*/

#include "STDAFX.H"
#include "BOB.H"
#include	"SQDDIARY.H"
#include "RAFDIARY.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

#ifndef	BOB_DEMO_VER
RDialog*	RAFDiary::Make(SquadNum squad)
{
	RAFDiary* rafdiary  = new RAFDiary();

	rafdiary->sqnum = squad;
	rafdiary->sqnumptr = &rafdiary->sqnum;
	rafdiary->currentryptr = &rafdiary->currentry;
	rafdiary->sqdetailsptr = rafdiary->sqdetails; 

	rafdiary->FindGroup();
	rafdiary->FillSquadronDetails(rafdiary->sqnum,NULL,rafdiary->sqdetails,rafdiary->currentry);



	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialList(DialBox(FIL_D_SQUADRON_LOGBOOK,rafdiary,Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
						DialBox(FIL_D_SQUADRON_LOGBOOK,new RAFDiaryList(rafdiary->sqnumptr, rafdiary->currentryptr, rafdiary->sqdetailsptr)),
						DialBox(FIL_D_SQUADRON_LOGBOOK,new RAFDiaryDetails(rafdiary->sqnumptr, rafdiary->currentryptr, rafdiary->sqdetailsptr, false))
					)
			);
}
#endif

RAFDiary::RAFDiary(CWnd* pParent )
	: RowanDialog(RAFDiary::IDD, pParent)
{
		groupnum=0;

}
void	RAFDiary::RefreshData(int effect)
{
	switch (effect)
	{
		case 0:
		case 1:
		{
			RowanDialog*	dlist=(RowanDialog*)fchild;
			RowanDialog*	ddet=(RowanDialog*)dlist->sibling;
			CRect parentpos;
			GetWindowRect(parentpos);
			CPoint parentoff(parentpos.left,parentpos.top);
			CRect dlistpos;
			dlist->GetWindowRect(dlistpos);
			CRect ddetpos;
			ddet->GetWindowRect(ddetpos);
			dlistpos-=parentoff;
			ddetpos-=parentoff;
			dlist->MoveWindow(ddetpos);
			ddet->MoveWindow(dlistpos);
			if (parentoff.x>0)
				dlist->RefreshData(groupnum);
			else
				ddet->RefreshData(groupnum);

			break;
		}
		case 2:
		{
			FindGroup();
			Refresh();
			break;
		}
	}

}


void RAFDiary::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RCOMBOSQUAD, m_IDC_RCOMBOSQUAD);
	DDX_Control(pDX, IDC_RCOMBOGROUP, m_IDC_RCOMBOGROUP);
}


BEGIN_MESSAGE_MAP(RAFDiary, CDialog)
END_MESSAGE_MAP()

void	RAFDiary::FindGroup()
{
	int j=0, i = 0;
	while (		(Node_Data.squadron[i].squadron != SQ_ZERO)
			&&	(j < MAX_SQUAD)			
		  )
	{
		UniqueID uid = Node_Data.squadron[i].homeairfield;
		TargetFighterField* af;
		af = Node_Data[uid];
	 	TargetSectorField*	sectorfield = af->getsectoraf();

		if(*sqnumptr == Node_Data.squadron[i].squadron)
		{
			group = sectorfield->groupname - IDS_GROUP_10;
			break;
		}
	  i++;
	 }



}
void	RAFDiary::FillList()
{
	int j=0, i = 0;
	while (		(Node_Data.squadron[i].squadron != SQ_ZERO)
			&&	(j < MAX_SQUAD)			
		  )
	{
		UniqueID uid = Node_Data.squadron[i].homeairfield;
		TargetFighterField* af;
		af = Node_Data[uid];
	 	TargetSectorField*	sectorfield = af->getsectoraf();
		if	(	(group == 5)
					||
					(sectorfield->groupname == IDS_GROUP_10+group)
					||
					(
						(group == 4)
						&&  (sectorfield->groupname != IDS_GROUP_13)
					)
			)
			
			{
					Squadron[j] = i;
					j++;
			}
	  i++;
	 }
	maxsquads = j;



}





void RAFDiary::Refresh()
{
	
	CRCombo* combo;

	combo=GETDLGITEM(IDC_RCOMBOGROUP);
	combo->Clear()->RESCOMBO(10,6)->
					SetIndex(group);

	combo=GETDLGITEM(IDC_RCOMBOSQUAD);
	combo->Clear();
	
	int index = 0;
	for (int i = 0; i < maxsquads; i++)
	{
		combo->AddString(Node_Data.squadron[Squadron[i]].SubName());
		if(sqnum == Node_Data.squadron[Squadron[i]].squadron)
			index = i;

	}

	combo->SetIndex(index);



}

BOOL RAFDiary::OnInitDialog() 
{
	CDialog::OnInitDialog();
#if defined(BOB_LINUX)
	{ extern RAFDiary* g_bobRAFDiary; g_bobRAFDiary = this; }
#endif
	
	FillList();

	Refresh();	

	return TRUE;
}

BEGIN_EVENTSINK_MAP(RAFDiary, CDialog)
	ON_EVENT(RAFDiary, IDC_RCOMBOGROUP, 1 , OnTextChangedRcombogroup, VTS_BSTR VTS_I2)
	ON_EVENT(RAFDiary, IDC_RCOMBOSQUAD, 1 , OnTextChangedRcombosquad, VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()

void RAFDiary::FillSquadronDetails(SquadNum sqnum,SquadronBase* indexer,SquadronBase** sqdetails,int& currentry)
{
	SquadronBase*	sqentry = Squad_Diary.FindLast(sqnum);

	int i = 0;
	currentry = -1;
 	while (	(i < RAFDiary::MAX_SQDETAILS) && (sqentry))
 	{
 		sqdetails[i] = sqentry;
		if (sqentry==indexer)
			currentry = i;
 		sqentry = Squad_Diary.FindPrev(sqentry);
 		i++;
 	}
	if (currentry==-1 && i>0)
		currentry = 0;
		
 	{
 		sqdetails[i++] = NULL;
 	}

}

void RAFDiary::OnTextChangedRcombogroup(LPCTSTR Caption, short index) 
{
	group = index;
	FillList();

	Refresh();
	RowanDialog*	dlist=(RowanDialog*)fchild;
	RowanDialog*	ddet=(RowanDialog*)dlist->sibling;

	sqnum = Node_Data.squadron[Squadron[0]].squadron;	

	FillSquadronDetails(sqnum,NULL,sqdetails,currentry);
	dlist->RefreshData(0);
	ddet->RefreshData(0);
	
}

void RAFDiary::OnTextChangedRcombosquad(LPCTSTR Caption, short index) 
{
	sqnum = Node_Data.squadron[Squadron[index]].squadron;	
	FillSquadronDetails(sqnum,NULL,sqdetails,currentry);

	RowanDialog*	dlist=(RowanDialog*)fchild;
	RowanDialog*	ddet=(RowanDialog*)dlist->sibling;
	dlist->RefreshData(0);
	ddet->RefreshData(0);

}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
#include "RAFDRYL.H"
#include "RAFDRYD.H"
#include "MAINFRM.H"
RAFDiary* g_bobRAFDiary = NULL;
static int bobRDAlive(void) { return g_bobRAFDiary && MainToolBar().LoggedChild(CMainToolbar::DIARY) != NULL; }
static std::string g_bobRDJson;
static std::string bobRDRefresh(void) { return bobRDAlive() ? g_bobRDJson : std::string(); }
static void bobRDEvent(void) { if (bobRDAlive()) g_bobRAFDiary->BobScrEvent(); }
static void bobRDClose(void)
{
	bsLog("diary: closed by the player -> the toolbar's own close", "");
	if (MainToolBar().LoggedChild(CMainToolbar::DIARY)) MainToolBar().CloseLoggedChild(CMainToolbar::DIARY);
	g_bobRAFDiary = NULL;
}
std::string RAFDiary::BobScrJson()
{
	RAFDiaryList* dlist = new RAFDiaryList(sqnumptr, currentryptr, sqdetailsptr);
	RAFDiaryDetails* ddet = new RAFDiaryDetails(sqnumptr, currentryptr, sqdetailsptr, false);
	BobScrTbl t;
	t.begin("raf", "Squadron diary", bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(),
	        "Group and Squadron choose the unit. Up and Down choose a sortie (the window's Next and Prev); A shows its details.", false);
	std::vector<std::string> o;
	for (int i = 0; i < 6; i++) o.push_back(bsS(RESLIST(10, i)));
	t.filter("group", "Group", group < 0 || group > 5 ? 5 : group, o);
	o.clear();
	int sel = 0;
	for (int i = 0; i < maxsquads && i < 64; i++) { o.push_back(bsS(Node_Data.squadron[Squadron[i]].SubName())); if (sqnum == Node_Data.squadron[Squadron[i]].squadron) sel = i; }
	if (o.size() >= 2) t.filter("squadron", "Squadron", sel, o);
	BobLBRec r;
	dlist->BobRec(&r);
	std::vector<bool> num(r.cols.size(), false);
	if (num.size() > 2) num[2] = true;
	std::vector<std::pair<std::string, std::string> > c;
	for (int k = 0; k < (int)r.cols.size(); k++) if (k != 1) c.push_back(std::make_pair("c" + bsI(k), r.cell(0, k)));
	std::vector<bool> nm;
	for (int k = 0; k < (int)r.cols.size(); k++) if (k != 1) nm.push_back(num[k]);
	t.tab("", c, nm);
	std::vector<std::string> det;
	for (int i = 1; i < r.nrows(); i++) {
		std::vector<std::string> cells;
		for (int k = 0; k < (int)r.cols.size(); k++) if (k != 1) cells.push_back(r.cell(i, k));
		ddet->BobDetail(i - 1, det);
		t.row(i, cells, det);
	}
	delete dlist; delete ddet;
	return t.end();
}
void RAFDiary::BobScrEvent()
{
	std::string kind = bob_scr_event_str("kind"), key = bob_scr_event_str("key");
	long v = bob_scr_event_int("value", -1);
	RowanDialog* fc = (RowanDialog*)fchild;
	bool pages = fc && dynamic_cast<RAFDiaryList*>(fc) && fc->sibling && dynamic_cast<RAFDiaryDetails*>((RowanDialog*)fc->sibling);
	if (kind == "filter" && key == "group" && v >= 0 && v < 6) {
		if (pages) OnTextChangedRcombogroup("", (short)v);
		else { group = v; FillList(); sqnum = Node_Data.squadron[Squadron[0]].squadron; FillSquadronDetails(sqnum, NULL, sqdetails, currentry); }
		bsLog(std::string("diary: group -> OnTextChangedRcombogroup") + (pages ? "" : " (records only: the pages are not linked)"), bsI(v));
	} else if (kind == "filter" && key == "squadron" && v >= 0 && v < maxsquads) {
		if (pages) OnTextChangedRcombosquad("", (short)v);
		else { sqnum = Node_Data.squadron[Squadron[v]].squadron; FillSquadronDetails(sqnum, NULL, sqdetails, currentry); }
		bsLog(std::string("diary: squadron -> OnTextChangedRcombosquad") + (pages ? "" : " (records only: the pages are not linked)"), bsI(v) + " " + bsS(Node_Data.squadron[Squadron[v]].SubName()));
	}
	else if (kind != "tab") { bsLog("diary: event ignored", kind + " " + key); return; }
	g_bobRDJson = BobScrJson();
}
extern "C" void bob_scr_rafdiary_open(void)
{
	if (!bob_scr_wanted() || !bobRDAlive() || !bob_scr_listed("diary")) return;
	g_bobRDJson = g_bobRAFDiary->BobScrJson();
	{ RowanDialog* fc = (RowanDialog*)g_bobRAFDiary->fchild; bsLog("diary: pages", fc ? typeid(*fc).name() : "none"); }
	if (g_bobRDJson.empty()) return;
	if (bob_scr_open_live("diary", g_bobRDJson, bobRDClose, bobRDEvent, bobRDRefresh, bobRDAlive))
		bsLog("diary: sent", std::string(Node_Data[g_bobRAFDiary->sqnum].SubName()) + ", " + bsI((long)g_bobRDJson.size()) + " bytes");
}
#endif

#if defined(BOB_LINUX)
std::string bob_scr_qdiary_json_raf(void)
{
	Diary::Player* pptr = Squad_Diary.GetFirstPlayer();
	SquadronBase* squad = pptr ? Squad_Diary.GetSquadron(pptr) : NULL;
	if (!squad) return std::string();
	SquadNum sq = (SquadNum)squad->squadnum;
	static SquadronBase* det[RAFDiary::MAX_SQDETAILS + 1];
	static int cur = 0;
	RAFDiary::FillSquadronDetails(sq, NULL, det, cur);
	RAFDiaryList* dlist = new RAFDiaryList(&sq, &cur, det);
	RAFDiaryDetails* ddet = new RAFDiaryDetails(&sq, &cur, det, false);
	BobScrTbl t;
	t.begin("raf", "Squadron diary", bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Up and Down choose a sortie; A shows its details. Close goes back to the debrief.", false);
	BobLBRec r;
	dlist->BobRec(&r);
	std::vector<std::pair<std::string, std::string> > c;
	std::vector<bool> nm;
	for (int k = 0; k < (int)r.cols.size(); k++) if (k != 1) { c.push_back(std::make_pair("c" + bsI(k), r.cell(0, k))); nm.push_back(k == 2); }
	if (c.empty()) { c.push_back(std::make_pair("c0", "")); nm.push_back(false); }
	t.tab("", c, nm);
	std::vector<std::string> d;
	for (int i = 1; i < r.nrows() && i <= 400; i++) {
		std::vector<std::string> cells;
		for (int k = 0; k < (int)r.cols.size(); k++) if (k != 1) cells.push_back(r.cell(i, k));
		ddet->BobDetail(i - 1, d);
		t.row(i, cells, d);
	}
	delete dlist; delete ddet;
	return t.end();
}
#endif
