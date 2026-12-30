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
#include "RAFSQLST.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	RAFSquadList::Make()
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_D_SQUADRONLIST,new RAFSquadList())
			);
}


RAFSquadList::RAFSquadList(CWnd* pParent )
	: RowanDialog(RAFSquadList::IDD, pParent)
{
}


void RAFSquadList::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RLISTBOXCTRL1, m_IDC_RLISTBOXCTRL1);
	DDX_Control(pDX, IDC_RCOMBOAIRCRAFT, m_IDC_RCOMBOAIRCRAFT);
	DDX_Control(pDX, IDC_RCOMBOGROUP, m_IDC_RCOMBOGROUP);
	DDX_Control(pDX, IDC_RCOMBOREADINESS, m_IDC_RCOMBOREADINESS);
	DDX_Control(pDX, IDC_RSPINBUT_MINAC, m_IDC_RSPINBUT_MINAC);
	DDX_Control(pDX, IDC_RSPINBUT_MINPILOTS, m_IDC_RSPINBUT_MINPILOTS);
	DDX_Control(pDX, IDC_RSPINBUT_CAT, m_IDC_RSPINBUT_CAT);
 	CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
	rlistbox->AddString("",0);
}


BEGIN_MESSAGE_MAP(RAFSquadList, CDialog)
END_MESSAGE_MAP()

void	RAFSquadList:: RefreshOneLine(int i)
{
	CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
	rlistbox->AddString(Node_Data.squadron[i].SubName(),0);
	rlistbox->AddString(RESLIST(SPIT_A, Node_Data.squadron[i].AcType()),1);
	rlistbox->AddString(GetTargName(Node_Data.squadron[i].homeairfield),2);
	CString chr = (TCHAR)(Node_Data.squadron[i].Category() + 'A');
	rlistbox->AddString(chr,3);
	rlistbox->AddString(RESSTRING(READY),4);
	rlistbox->AddString(CSprintf("%i", Node_Data.squadron[i].acavail),5);
	rlistbox->AddString(CSprintf("%i", Node_Data.squadron[i].pilotsavail),6);

}
void	RAFSquadList::RefreshList()
{
	FillList();

 	CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
 	rlistbox->Clear();

	rlistbox->AddString(RESSTRING(SQUAD),0);
	rlistbox->AddString(RESSTRING(TYPE),1);
	rlistbox->AddString(RESSTRING(BASE),2);
	rlistbox->AddString(RESSTRING(CAT),3);
	rlistbox->AddString(RESSTRING(READY),4);
	rlistbox->AddString(RESSTRING(AC),5);
	rlistbox->AddString(RESSTRING(PILOTS),6);

	for (int i = 0; i < maxsquads; i++)
		RefreshOneLine(Squadron[i]);



}
void	RAFSquadList::FillList()
{

	int j=0, i = 0;
	while (		(Node_Data.squadron[i].squadron != SQ_ZERO)
			&&	(j < MAX_SQUAD)			
		  )
	{
		PlaneTypeSelect	actype = Node_Data.squadron[i].AcType();
		if  (	(MMC.sl_ac == 2)
				||
				(
					(MMC.sl_ac == 0)
					&&  (		(actype == PT_SPIT_A)
							||	(actype == PT_SPIT_B) 
						)

				)
				||
				(	(MMC.sl_ac == 1)
					&&  (		(actype == PT_HURR_A)
							||	(actype == PT_HURR_B) 
						)
				)
			)
		{
			UniqueID uid = Node_Data.squadron[i].homeairfield;
			TargetFighterField* af;
			af = Node_Data[uid];
		 	TargetSectorField*	sectorfield = af->getsectoraf();
			if	(	(MMC.sl_group == 5)
					||
					(sectorfield->groupname == IDS_GROUP_10+MMC.sl_group)
					||
					(
						(MMC.sl_group == 4)
						&&  (sectorfield->groupname != IDS_GROUP_13)
					)
				)
			{
				if (		(MMC.sl_min_pilot <= Node_Data.squadron[i].pilotsavail)
						&&	(MMC.sl_min_ac <= Node_Data.squadron[i].acavail)
						&&	(MMC.sl_category >= Node_Data.squadron[i].Category())
				   )
				{
					Squadron[j] = i;
					j++;
				}
			}
		}
	  i++;
	 }
	maxsquads = j;



}


BOOL RAFSquadList::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	CRSpinBut* spinbut;

	spinbut=GETDLGITEM(IDC_RSPINBUT_MINAC);
	spinbut->Clear()->MakeNumList(20,0,1)->SetIndex(MMC.sl_min_ac);

	spinbut=GETDLGITEM(IDC_RSPINBUT_MINPILOTS);
	spinbut->Clear()->MakeNumList(20,0,1)->SetIndex(MMC.sl_min_pilot);

 	spinbut=GETDLGITEM(IDC_RSPINBUT_CAT);
	spinbut->Clear();
	spinbut->AddString("C");
	spinbut->AddString("B");
	spinbut->AddString("A");
	int index = 2 - MMC.sl_category;
	if (index < 0)
		index = 0;
	if (index > 2)
		index = 2;


	spinbut->SetIndex(index);		


	CRCombo* combo;
	combo=GETDLGITEM(IDC_RCOMBOAIRCRAFT);
	combo->Clear()->RESCOMBO(SPITFIRE,3)->
					SetIndex(MMC.sl_ac);

 	combo=GETDLGITEM(IDC_RCOMBOGROUP);
	combo->Clear()->RESCOMBO(10,6)->
					SetIndex(MMC.sl_group);

	RefreshList();

	
	BobScrOpen();
	return TRUE;
}

BEGIN_EVENTSINK_MAP(RAFSquadList, CDialog)
	ON_EVENT(RAFSquadList, IDC_RLISTBOXCTRL1, 1 , OnSelectRlistboxctrl1, VTS_I4 VTS_I4)
	ON_EVENT(RAFSquadList, IDC_RCOMBOAIRCRAFT, 1 , OnTextChangedRcomboaircraft, VTS_BSTR VTS_I2)
	ON_EVENT(RAFSquadList, IDC_RCOMBOGROUP, 1 , OnTextChangedRcombogroup, VTS_BSTR VTS_I2)
	ON_EVENT(RAFSquadList, IDC_RCOMBOREADINESS, 1 , OnTextChangedRcomboreadiness, VTS_BSTR VTS_I2)
	ON_EVENT(RAFSquadList, IDC_RSPINBUT_MINAC, 1 , OnTextChangedRspinbutMinac, VTS_BSTR VTS_I2)
	ON_EVENT(RAFSquadList, IDC_RSPINBUT_MINPILOTS, 1 , OnTextChangedRspinbutMinpilots, VTS_BSTR VTS_I2)
	ON_EVENT(RAFSquadList, IDC_RSPINBUT_CAT, 1 , OnTextChangedRspinbutCat, VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()

void RAFSquadList::OnSelectRlistboxctrl1(long row, long column) 
{
#ifndef	BOB_DEMO_VER

	if (row > 0)
	{
		UniqueID homeuid = Node_Data.squadron[Squadron[row - 1]].homeairfield;
		int j=1, i = 0;
		do
		{
		  if (Node_Data.squadron[i].homeairfield == homeuid)
		  {
			  j++;
		  }
		  i++;
		}
		while	(		(i <= Squadron[row - 1])
					&&	(Node_Data.squadron[i].squadron != SQ_ZERO)
				);	
		if (Node_Data.squadron[Squadron[row - 1]].homeairfield==UID_AF_NEWCASTLE)
			MainToolBar().OpenACDossier(Node_Data.squadron[Squadron[row - 1]].homeairfield,Node_Data.squadron[Squadron[row - 1]].squadron);
		else
			MainToolBar().OpenACDossier(Node_Data.squadron[Squadron[row - 1]].homeairfield,j);
	}

#endif	
}

void RAFSquadList::OnTextChangedRcomboaircraft(LPCTSTR Caption, short index) 
{
	MMC.sl_ac = index;
	RefreshList();

}

void RAFSquadList::OnTextChangedRcombogroup(LPCTSTR Caption, short index) 
{
	MMC.sl_group = index;
	RefreshList();
	
}

void RAFSquadList::OnTextChangedRcomboreadiness(LPCTSTR Caption, short index) 
{
	
}

void RAFSquadList::OnTextChangedRspinbutMinac(LPCTSTR caption, short Index) 
{
	MMC.sl_min_ac = Index;	
	RefreshList();

}

void RAFSquadList::OnTextChangedRspinbutMinpilots(LPCTSTR caption, short Index) 
{
	MMC.sl_min_pilot = Index;	
	RefreshList();

}

void RAFSquadList::OnTextChangedRspinbutCat(LPCTSTR caption, short Index) 
{
	MMC.sl_category = 2 - Index ;		
	RefreshList();

}

#include "BOBSCRMAP.H"
bool bob_scr_details_open(int sqnum, int returnto);
static RAFSquadList* g_bobSqList = NULL;
static int bobSqListAlive(void) { return g_bobSqList && MainToolBar().LoggedChild(CMainToolbar::SQUADRONLIST) != NULL; }
static std::string bobSqListRefresh(void) { return g_bobSqList ? g_bobSqList->BobScrJson() : std::string(); }
static void bobSqListEvent(void) { if (g_bobSqList) g_bobSqList->BobScrEvent(); }
static void bobSqListClose(void)
{
	bsLog("squadlist: closed by the player -> the toolbar's own close", "");
	g_bobSqList = NULL;
	MainToolBar().CloseLoggedChild(CMainToolbar::SQUADRONLIST);
}

RAFSquadList::~RAFSquadList() { if (g_bobSqList == this) g_bobSqList = NULL; }

std::string RAFSquadList::BobScrJson()
{
	FillList();
	BobScrTbl t;
	t.begin("raf", "RAF squadrons", bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Up and Down choose a squadron. A opens it. The column titles sort the list.", true);
	std::vector<std::string> o;
	for (int i = 0; i < 3; i++) o.push_back(bsS(RESLIST(SPITFIRE, i)));
	t.filter("ac", "Aircraft", (int)MMC.sl_ac, o);
	o.clear(); for (int i = 0; i < 6; i++) o.push_back(bsS(RESLIST(10, i)));
	t.filter("group", "Group", (int)MMC.sl_group, o);
	o.clear(); for (int i = 0; i < 20; i++) o.push_back(bsI(i));
	t.filter("min_ac", "Aircraft at least", (int)MMC.sl_min_ac, o);
	t.filter("min_pilots", "Pilots at least", (int)MMC.sl_min_pilot, o);
	o.clear(); o.push_back("C"); o.push_back("B"); o.push_back("A");
	int ci = 2 - (int)MMC.sl_category; if (ci < 0) ci = 0; if (ci > 2) ci = 2;
	t.filter("category", "Category at least", ci, o);
	std::vector<std::pair<std::string, std::string> > c;
	c.push_back(std::make_pair("squadron", "Squadron")); c.push_back(std::make_pair("type", "Type")); c.push_back(std::make_pair("base", "Base"));
	c.push_back(std::make_pair("category", "Cat")); c.push_back(std::make_pair("state", "State")); c.push_back(std::make_pair("aircraft", "Aircraft")); c.push_back(std::make_pair("pilots", "Pilots"));
	std::vector<bool> num(7, false); num[5] = num[6] = true;
	t.tab("", c, num);
	for (int j = 0; j < maxsquads; j++) {
		int i = Squadron[j];
		std::vector<std::string> cells;
		cells.push_back(bsS(Node_Data.squadron[i].SubName()));
		cells.push_back(bsS(RESLIST(SPIT_A, Node_Data.squadron[i].AcType())));
		cells.push_back(bsS(GetTargName(Node_Data.squadron[i].homeairfield)));
		cells.push_back(std::string(1, (char)(Node_Data.squadron[i].Category() + 'A')));
		cells.push_back(bsS(RESSTRING(READY)));
		cells.push_back(bsI(Node_Data.squadron[i].acavail));
		cells.push_back(bsI(Node_Data.squadron[i].pilotsavail));
		t.row(i, cells);
	}
	return t.end();
}

void RAFSquadList::BobScrOpen()
{
	if (!bob_scr_wanted() || m_pView->m_currentpage != 0 || !bob_scr_listed("squadlist")) return;
	g_bobSqList = this;
	std::string j = BobScrJson();
	if (bob_scr_open_live("squadlist", j, bobSqListClose, bobSqListEvent, bobSqListRefresh, bobSqListAlive))
		bsLog("squadlist: sent", bsI((long)maxsquads) + " squadrons, " + bsI((long)j.size()) + " bytes");
	else
		g_bobSqList = NULL;
}

void RAFSquadList::BobScrEvent()
{
	std::string kind = bob_scr_event_str("kind");
	long v = bob_scr_event_int("value", 0);
	if (kind == "filter") {
		std::string k = bob_scr_event_str("key");
		if (k == "ac") OnTextChangedRcomboaircraft("", (short)v);
		else if (k == "group") OnTextChangedRcombogroup("", (short)v);
		else if (k == "min_ac") OnTextChangedRspinbutMinac("", (short)v);
		else if (k == "min_pilots") OnTextChangedRspinbutMinpilots("", (short)v);
		else if (k == "category") OnTextChangedRspinbutCat("", (short)v);
		else { bsLog("squadlist: unknown filter ignored", k); return; }
		bsLog("squadlist: filter " + k + " -> OnTextChanged", "value=" + bsI(v) + " ac=" + bsI(MMC.sl_ac) + " group=" + bsI(MMC.sl_group) + " min_ac=" + bsI(MMC.sl_min_ac) + " min_pilots=" + bsI(MMC.sl_min_pilot) + " category=" + bsI(MMC.sl_category) + " rows=" + bsI(maxsquads));
	} else if (kind == "open") {
		long id = bob_scr_event_int("id", -1);
		int row = -1;
		for (int j = 0; j < maxsquads; j++) if (Squadron[j] == id) row = j + 1;
		if (row < 0) { bsLog("squadlist: open of a row that is not listed ignored", bsI(id)); return; }
		int sq = (int)Node_Data.squadron[id].squadron;
		OnSelectRlistboxctrl1(row, 0);
		bsLog("squadlist: open -> OnSelectRlistboxctrl1", "row=" + bsI(row) + " squadron=" + bsI(sq));
		bob_scr_withdraw();
		if (!bob_scr_details_open(sq, 1)) bsLog("squadlist: the details screen was not taken; the game's own dossier stays", "");
	} else if (kind != "tab") bsLog("squadlist: unknown event ignored", kind);
}

void bob_scr_raflist_reopen(void)
{
	if (g_bobSqList && MainToolBar().LoggedChild(CMainToolbar::SQUADRONLIST)) g_bobSqList->BobScrOpen();
}
