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
#include "LWDIARY.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

#ifndef	BOB_DEMO_VER
RDialog*	LWDiary::Make(SquadNum squad)
{
	LWDiary* lwdiary  = new LWDiary();

	lwdiary->grnum = squad;
	lwdiary->grnumptr = &lwdiary->grnum;

	lwdiary->currentryptr = &lwdiary->currentry;
	lwdiary->grdetailsptr = lwdiary->grdetails; 
	lwdiary->FindGeschwader();
	lwdiary->FillGruppeDetails(squad,NULL,lwdiary->grdetailsptr,*lwdiary->currentryptr);





	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
		DialList(DialBox(FIL_D_GRUPPEN_LOGBOOK,lwdiary),
						DialBox(FIL_D_GRUPPEN_LOGBOOK,new LWDiaryList(lwdiary->grnumptr, lwdiary->currentryptr, lwdiary->grdetailsptr)),
						DialBox(FIL_D_GRUPPEN_LOGBOOK,new LWDiaryDetails(lwdiary->grnumptr, lwdiary->currentryptr, lwdiary->grdetailsptr, false))
					)
			);
}
#endif

LWDiary::LWDiary(CWnd* pParent )
	: RowanDialog(LWDiary::IDD, pParent)
{
	groupnum=0;
}

void	LWDiary::RefreshData(int effect)
{
			RowanDialog*	dlist=(RowanDialog*)fchild;
			RowanDialog*	ddet=(RowanDialog*)dlist->sibling;
	switch (effect)
	{
		case 0:
		case 1:
		{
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
			FindGeschwader();
			Refresh();
			dlist->RefreshData(groupnum);
			ddet->RefreshData(groupnum);

			break;
		}
	}

}

void LWDiary::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RCOMBOGROUP, m_IDC_RCOMBOGROUP);
	DDX_Control(pDX, IDC_RCOMBOGESCHWADER, m_IDC_RCOMBOGESCHWADER);
}


BEGIN_MESSAGE_MAP(LWDiary, CDialog)
END_MESSAGE_MAP()

void	LWDiary::FindGeschwader()
{
	geschwadertype = 0;
 	{
 		{
			int wader = GruppenPtr(Node_Data[*grnumptr])->wadernum;
 			geschwadertype = Node_Data.geschwader[wader].wadername;
 		}
 	 }
 

}
void	LWDiary::FillList()
{

	int j=0, i = 0;
	while (		(Node_Data.gruppe[i].squadron != SQ_ZERO)
			&&	(j < MAX_GRUPPE)			
		  )
	{
		int wader = Node_Data.gruppe[i].wadernum;
		if  (geschwadertype == 	Node_Data.geschwader[wader].wadername)
		{
			Gruppe[j] = i;
			j++;
		}
	  i++;
	 }
	maxsquads = j;

}





void LWDiary::Refresh()
{
	
	CRCombo* combo;
	combo=GETDLGITEM(IDC_RCOMBOGROUP);
	combo->Clear()->RESCOMBO(JAGD,4)->
	SetIndex(geschwadertype);

	FillList();

	combo=GETDLGITEM(IDC_RCOMBOGESCHWADER);
	combo->Clear();
	
	int index = 0;
	for (int i = 0; i < maxsquads; i++)
	{
		Squadron* sq = &Node_Data.gruppe[Gruppe[i]];
		CString name = sq->ShortName() + "/";
		name = name + sq->SubName();
		combo->AddString(name);

		if(grnum == Node_Data.gruppe[Gruppe[i]].squadron)
			index = i;

	}

	combo->SetIndex(index);


}

BOOL LWDiary::OnInitDialog() 
{
	CDialog::OnInitDialog();
#if defined(BOB_LINUX)
	{ extern LWDiary* g_bobLWDiary; g_bobLWDiary = this; }
#endif
	
	FillList();

	Refresh();	

	return TRUE;
}



BEGIN_EVENTSINK_MAP(LWDiary, CDialog)
	ON_EVENT(LWDiary, IDC_RCOMBOGROUP, 1 , OnTextChangedRcombogroup, VTS_BSTR VTS_I2)
	ON_EVENT(LWDiary, IDC_RCOMBOGESCHWADER, 1 , OnTextChangedRcombogeschwader, VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()



void LWDiary::FillGruppeDetails(SquadNum grnum,SquadronBase* currrecord,SquadronBase** grdetails,int& currentry)
{
 	SquadronBase*	grentry = Squad_Diary.FindLast(grnum);
 
 	int i = 0;
	currentry = -1;

  	while (	(i < MAX_SQDETAILS) && (grentry))
  	{
  		grdetails[i] = grentry;
		if (grentry==currrecord)
			currentry=i;
  		grentry = Squad_Diary.FindPrev(grentry);
  		i++;
  	}
 	if (currentry==-1 && i>0)
	{
 		currentry = 0;
		if (currrecord)
			INT3;
	}
 
  		grdetails[i++] = NULL;

}




void LWDiary::OnTextChangedRcombogroup(LPCTSTR text, short index) 
{
	geschwadertype = index;

	Refresh();
	RowanDialog*	dlist=(RowanDialog*)fchild;
	RowanDialog*	ddet=(RowanDialog*)dlist->sibling;

	grnum = Node_Data.gruppe[Gruppe[0]].squadron;	

	FillGruppeDetails(grnum,NULL,grdetails,currentry);
	dlist->RefreshData(0);
	ddet->RefreshData(0);

	
}




void LWDiary::OnTextChangedRcombogeschwader(LPCTSTR Caption, short index) 
{
	grnum = Node_Data.gruppe[Gruppe[index]].squadron;	
	FillGruppeDetails(grnum,NULL,grdetails,currentry);

	RowanDialog*	dlist=(RowanDialog*)fchild;
	RowanDialog*	ddet=(RowanDialog*)dlist->sibling;
	dlist->RefreshData(0);
	ddet->RefreshData(0);
	
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
#include "LWDIARYL.H"
#include "LWDIARYD.H"
#include "MAINFRM.H"
LWDiary* g_bobLWDiary = NULL;
static int bobLDAlive(void) { return g_bobLWDiary && MainToolBar().LoggedChild(CMainToolbar::DIARY) != NULL; }
static std::string g_bobLDJson;
static std::string bobLDRefresh(void) { return bobLDAlive() ? g_bobLDJson : std::string(); }
static void bobLDEvent(void) { if (bobLDAlive()) g_bobLWDiary->BobScrEvent(); }
static void bobLDClose(void)
{
	bsLog("diary: closed by the player -> the toolbar's own close", "");
	if (MainToolBar().LoggedChild(CMainToolbar::DIARY)) MainToolBar().CloseLoggedChild(CMainToolbar::DIARY);
	g_bobLWDiary = NULL;
}
std::string LWDiary::BobScrJson()
{
	LWDiaryList* dlist = new LWDiaryList(grnumptr, currentryptr, grdetailsptr);
	LWDiaryDetails* ddet = new LWDiaryDetails(grnumptr, currentryptr, grdetailsptr, false);
	BobScrTbl t;
	t.begin("lw", "Gruppe diary", bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(),
	        "Type and Gruppe choose the unit. Up and Down choose a sortie (the window's Next and Prev); A shows its details.", false);
	std::vector<std::string> o;
	for (int i = 0; i < 4; i++) o.push_back(bsS(RESLIST(JAGD, i)));
	t.filter("type", "Geschwader type", geschwadertype < 0 || geschwadertype > 3 ? 0 : geschwadertype, o);
	o.clear();
	int sel = 0;
	for (int i = 0; i < maxsquads && i < 64; i++) {
		Squadron* sq = &Node_Data.gruppe[Gruppe[i]];
		o.push_back(bsS(sq->ShortName()) + "/" + bsS(sq->SubName()));
		if (grnum == Node_Data.gruppe[Gruppe[i]].squadron) sel = i;
	}
	if (o.size() >= 2) t.filter("gruppe", "Gruppe", sel, o);
	BobLBRec r;
	dlist->BobRec(&r);
	std::vector<std::pair<std::string, std::string> > c;
	std::vector<bool> nm;
	for (int k = 0; k < (int)r.cols.size(); k++) if (k != 1) { c.push_back(std::make_pair("c" + bsI(k), r.cell(0, k))); nm.push_back(k == 2); }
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
void LWDiary::BobScrEvent()
{
	std::string kind = bob_scr_event_str("kind"), key = bob_scr_event_str("key");
	long v = bob_scr_event_int("value", -1);
	RowanDialog* fc = (RowanDialog*)fchild;
	bool pages = fc && dynamic_cast<LWDiaryList*>(fc) && fc->sibling && dynamic_cast<LWDiaryDetails*>((RowanDialog*)fc->sibling);
	if (kind == "filter" && key == "type" && v >= 0 && v < 4) {
		if (pages) OnTextChangedRcombogroup("", (short)v);
		else { geschwadertype = v; FillList(); grnum = Node_Data.gruppe[Gruppe[0]].squadron; FillGruppeDetails(grnum, NULL, grdetails, currentry); }
		bsLog(std::string("diary: type -> OnTextChangedRcombogroup") + (pages ? "" : " (records only)"), bsI(v));
	} else if (kind == "filter" && key == "gruppe" && v >= 0 && v < maxsquads) {
		if (pages) OnTextChangedRcombogeschwader("", (short)v);
		else { grnum = Node_Data.gruppe[Gruppe[v]].squadron; FillGruppeDetails(grnum, NULL, grdetails, currentry); }
		bsLog(std::string("diary: gruppe -> OnTextChangedRcombogeschwader") + (pages ? "" : " (records only)"), bsI(v));
	}
	else if (kind != "tab") { bsLog("diary: event ignored", kind + " " + key); return; }
	g_bobLDJson = BobScrJson();
}
extern "C" void bob_scr_lwdiary_open(void)
{
	if (!bob_scr_wanted() || !bobLDAlive() || !bob_scr_listed("diary")) return;
	g_bobLDJson = g_bobLWDiary->BobScrJson();
	{ RowanDialog* fc = (RowanDialog*)g_bobLWDiary->fchild; bsLog("diary: pages", fc ? typeid(*fc).name() : "none"); }
	if (g_bobLDJson.empty()) return;
	if (bob_scr_open_live("diary", g_bobLDJson, bobLDClose, bobLDEvent, bobLDRefresh, bobLDAlive))
		bsLog("diary: sent", bsI((long)g_bobLDJson.size()) + " bytes");
}
#endif

#if defined(BOB_LINUX)
std::string bob_scr_qdiary_json_lw(void)
{
	Diary::Player* pptr = Squad_Diary.GetFirstPlayer();
	SquadronBase* squad = pptr ? Squad_Diary.GetSquadron(pptr) : NULL;
	if (!squad) return std::string();
	SquadNum sq = (SquadNum)squad->squadnum;
	static SquadronBase* det[LWDiary::MAX_SQDETAILS + 1];
	static int cur = 0;
	LWDiary::FillGruppeDetails(sq, NULL, det, cur);
	LWDiaryList* dlist = new LWDiaryList(&sq, &cur, det);
	LWDiaryDetails* ddet = new LWDiaryDetails(&sq, &cur, det, false);
	BobScrTbl t;
	t.begin("lw", "Gruppe diary", bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Up and Down choose a sortie; A shows its details. Close goes back to the debrief.", false);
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
