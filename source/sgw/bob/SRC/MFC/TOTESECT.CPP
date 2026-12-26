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
#include "../H/TOTESECT.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

int	ToteSector::readinesslevel[ToteSector::MAXTOTEOPTIONS] = 
{

						0,
						1,
						1,
						2,
							3,
						4,
							5,
					5,
			6,
							6,
							6,
							6,
					6,
					7,
						7,
					7,
					8,
					9,
				10,
					11,
					11,
						11,
					12,
						12,
};

RDialog*	ToteSector::Make(UniqueID uid)
{
	return
		MakeTopDialog(::Place(POSN_MAX,POSN_MIN),
			DialBox(FIL_D_TOTEBOARD,new ToteSector(uid))
			);
}


ToteSector::ToteSector(UniqueID uid, CWnd* pParent )
	: RowanDialog(ToteSector::IDD, pParent)
{
	sectoraf = uid;
}


void ToteSector::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDJ_TITLE, m_IDJ_TITLE);
	DDX_Control(pDX, IDC_RBUTTON_W0, m_IDC_RBUTTON_W0);
	DDX_Control(pDX, IDC_RBUTTON_B0, m_IDC_RBUTTON_B0);
	DDX_Control(pDX, IDC_RBUTTON_W1, m_IDC_RBUTTON_W1);
	DDX_Control(pDX, IDC_RBUTTON_B1, m_IDC_RBUTTON_B1);
	DDX_Control(pDX, IDC_RBUTTON_B2, m_IDC_RBUTTON_B2);
	DDX_Control(pDX, IDC_RBUTTON_B3, m_IDC_RBUTTON_B3);
	DDX_Control(pDX, IDC_RBUTTON_B4, m_IDC_RBUTTON_B4);
	DDX_Control(pDX, IDC_RBUTTON_W2, m_IDC_RBUTTON_W2);
	DDX_Control(pDX, IDC_RBUTTON_W3, m_IDC_RBUTTON_W3);
	DDX_Control(pDX, IDC_RBUTTON_W4, m_IDC_RBUTTON_W4);
	DDX_Control(pDX, IDC_RSTATIC_AC0, m_IDC_RSTATIC_AC0);
	DDX_Control(pDX, IDC_RSTATIC_PLT0, m_IDC_RSTATIC_PLT0);
	DDX_Control(pDX, IDC_RSTATICSQ0, m_IDC_RSTATICSQ0);
	DDX_Control(pDX, IDC_RSTATIC_PLT1, m_IDC_RSTATIC_PLT1);
	DDX_Control(pDX, IDC_RSTATIC_PLT2, m_IDC_RSTATIC_PLT2);
	DDX_Control(pDX, IDC_RSTATIC_PLT3, m_IDC_RSTATIC_PLT3);
	DDX_Control(pDX, IDC_RSTATIC_PLT4, m_IDC_RSTATIC_PLT4);
	DDX_Control(pDX, IDC_RSTATICSQ1, m_IDC_RSTATICSQ1);
	DDX_Control(pDX, IDC_RSTATICSQ2, m_IDC_RSTATICSQ2);
	DDX_Control(pDX, IDC_RSTATICSQ3, m_IDC_RSTATICSQ3);
	DDX_Control(pDX, IDC_RSTATICSQ4, m_IDC_RSTATICSQ4);
	DDX_Control(pDX, IDC_RSTATIC_AC1, m_IDC_RSTATIC_AC1);
	DDX_Control(pDX, IDC_RSTATIC_AC2, m_IDC_RSTATIC_AC2);
	DDX_Control(pDX, IDC_RSTATIC_AC3, m_IDC_RSTATIC_AC3);
	DDX_Control(pDX, IDC_RSTATIC_AC4, m_IDC_RSTATIC_AC4);
}


BEGIN_MESSAGE_MAP(ToteSector, CDialog)
END_MESSAGE_MAP()

void ToteSector::RefreshData(int childnum)
{
	if (childnum == -2)
	{
		RefreshLights();
	}
}
extern UByte	Bit_Count_Nibble[];

void ToteSector::RefreshLights()
{
  
	CRect parentpos(1,1,0,0);
	GetWindowRect(parentpos);
	parentpos.top=1;
	CPoint parentoff(-parentpos.left,parentpos.top);
	
	
	enum{MAXSQUAD = 4, MAXAIRFIELDS = 10};
	SquadNum	squad[MAXSQUAD];
	UniqueID	Airfields[MAXAIRFIELDS];
	TargetFighterField* af = Node_Data[sectoraf];

	int m = 0;
	Airfields[m++] = sectoraf;
	while (		((af = af->nextsatelite())!= NULL)
				&&	(m < MAXAIRFIELDS)
		  )
	   Airfields[m++]= af->uid;
	while	(m < MAXAIRFIELDS)
		Airfields[m++]= UID_Null;

	int j=0, k = 0;
	m = 0;
	while (Node_Data.squadron[k].squadron != SQ_ZERO)
	{
		for (m = 0; m < MAXAIRFIELDS; m++)
		{
			if (Node_Data.squadron[k].homeairfield == Airfields[m])
			{
			  squad[j++] = Node_Data.squadron[k].squadron;
			}
		}
	  k++;
	}




	BritSquadron* sq;
	int  i =0;
	CRButton* bb;
	CRButton* bw;
	CRStatic*   sn;
	CRStatic*   sp;
	CRStatic*   sa;

	while (i < 5)
	{
		switch(i)
		{
			default_neverreferenced;
			case 0:
			{
				bw = GETDLGITEM(IDC_RBUTTON_W0);
				bb = GETDLGITEM(IDC_RBUTTON_B0);
				sn=GETDLGITEM(IDC_RSTATICSQ0);
				sp=GETDLGITEM(IDC_RSTATIC_PLT0);
				sa=GETDLGITEM(IDC_RSTATIC_AC0);
				break;
			}
			case 1:
			{
				bw = GETDLGITEM(IDC_RBUTTON_W1);
				bb = GETDLGITEM(IDC_RBUTTON_B1);
				sn=GETDLGITEM(IDC_RSTATICSQ1);
				sp=GETDLGITEM(IDC_RSTATIC_PLT1);
				sa=GETDLGITEM(IDC_RSTATIC_AC1);
				break;
			}
			case 2:
			{
				bw = GETDLGITEM(IDC_RBUTTON_W2);
				bb = GETDLGITEM(IDC_RBUTTON_B2);
				sn=GETDLGITEM(IDC_RSTATICSQ2);
				sp=GETDLGITEM(IDC_RSTATIC_PLT2);
				sa=GETDLGITEM(IDC_RSTATIC_AC2);
				break;
			}
			case 3:
			{
				bw = GETDLGITEM(IDC_RBUTTON_W3);
				bb = GETDLGITEM(IDC_RBUTTON_B3);
				sn=GETDLGITEM(IDC_RSTATICSQ3);
				sp=GETDLGITEM(IDC_RSTATIC_PLT3);
				sa=GETDLGITEM(IDC_RSTATIC_AC3);
				break;
			}
			case 4:
			{
				bw = GETDLGITEM(IDC_RBUTTON_W4);
				bb = GETDLGITEM(IDC_RBUTTON_B4);
				sn=GETDLGITEM(IDC_RSTATICSQ4);
				sp=GETDLGITEM(IDC_RSTATIC_PLT4);
				sa=GETDLGITEM(IDC_RSTATIC_AC4);
				break;
			}


		}

				if (i<j)
				{
					sq = Node_Data[squad[i]];

					sn->SetString(sq->SubName());
			
					sp->SetString(CSprintf("%i", sq->pilotsavail));

					sa->SetString(CSprintf("%i", sq->acavail));
				

					bw->ShowWindow(true);
					bb->ShowWindow(true);

					CRect dlistpos;
					bw->GetWindowRect(dlistpos);

					int status = sq->totestatus;
					int index = readinesslevel[status];
					if (index < 9)
						index = 76+ index *28;
					else
						index = 392 + ((index - 9) * 28);
					parentoff.y=parentpos.top+(index)-dlistpos.top;

					SLong hr, mins;
					hr = MMC.currtime / SECSPERHR;
					mins = ((MMC.currtime- (SECSPERHR * hr)) / SECSPERMIN);
					SWord ind = mins %15;
					ind = ind /5;
					ind = 3 - ind;
					if (sq->totestatus<Profile::PS_PLANNED)
					{
						int max=sq->acavail;
						if (max>sq->pilotsavail)
							max=sq->pilotsavail;
						if (max>15)
							max=15;
						max=max/3;
						dlistpos.right=dlistpos.left+(max*10);
						ind=0;
					}
					else
					{
						int availbits=sq->usedacbits;
						int avail = Bit_Count_Nibble[availbits&15];
						avail += Bit_Count_Nibble[(availbits>>4)&15];
						avail += Bit_Count_Nibble[(availbits>>8)&15];
						avail/=3;
						dlistpos.right=dlistpos.left+(avail*10);

					}
					dlistpos+=parentoff;
					bw->MoveWindow(dlistpos);
					
					bb->GetWindowRect(dlistpos);

					bb->SetNormalFileNum(ICON_BTOTE+ind-1);
					parentoff.y=parentpos.top+316+(ind*14)-dlistpos.top;
					dlistpos+=parentoff;
					bb->MoveWindow(dlistpos);
				}else
				{
					bw->ShowWindow(false);
					bb->ShowWindow(false);
					sn->SetString("");
					sp->SetString("");
					sa->SetString("");
				

				}
		i++;
	}

}

void ToteSector::RefreshTote()
{

 	
		RefreshLights();



}

BOOL ToteSector::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	CRButton* title;
	title = GETDLGITEM(IDJ_TITLE);

	title->SetString(GetTargName(sectoraf));

		
	RefreshTote();
#if defined(BOB_LINUX)
	{ extern void bob_scr_tote_set(ToteSector*); bob_scr_tote_set(this); }
#endif


	return TRUE;
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
#include "MAINFRM.H"
#include "TITLEBAR.H"
static ToteSector* g_bobTote = NULL;
static int bobToteAlive(void) { return g_bobTote && TitleBarPtr().LoggedChild(TitleBar::TOTE) != NULL; }
static std::string bobToteJson(void)
{
	if (!bobToteAlive()) return std::string();
	enum { MAXAF = 10, MAXSQ = 8 };
	UniqueID af[MAXAF];
	TargetFighterField* f = Node_Data[g_bobTote->sectoraf];
	int m = 0;
	af[m++] = g_bobTote->sectoraf;
	while (((f = f->nextsatelite()) != NULL) && m < MAXAF) af[m++] = f->uid;
	BobScrTbl t;
	t.begin("raf", (std::string("Tote board: ") + bsS(GetTargName(g_bobTote->sectoraf))).c_str(), bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(),
	        "The sector's squadrons as the operations room's board shows them.", false);
	std::vector<std::pair<std::string, std::string> > c;
	c.push_back(std::make_pair("squadron", "Squadron")); c.push_back(std::make_pair("aircraft", "Aircraft"));
	c.push_back(std::make_pair("pilots", "Pilots")); c.push_back(std::make_pair("state", "Readiness"));
	c.push_back(std::make_pair("bar", "On the bar"));
	std::vector<bool> num(5, false); num[1] = num[2] = true;
	t.tab("", c, num);
	int j = 0;
	for (int k = 0; Node_Data.squadron[k].squadron != SQ_ZERO && j < MAXSQ; k++)
		for (int a = 0; a < m; a++) if (Node_Data.squadron[k].homeairfield == af[a]) {
			BritSquadron* sq = Node_Data[Node_Data.squadron[k].squadron];
			std::vector<std::string> cells;
			cells.push_back(bsS(sq->SubName())); cells.push_back(bsI(sq->acavail)); cells.push_back(bsI(sq->pilotsavail));
			cells.push_back(bsS(RESLIST(PS_SPARE, sq->totestatus)));
			if (sq->totestatus < Profile::PS_PLANNED) {
				int mx = sq->acavail; if (mx > sq->pilotsavail) mx = sq->pilotsavail; if (mx > 15) mx = 15;
				cells.push_back(bsI(mx) + " can fly");
			} else {
				int b = sq->usedacbits, n = 0;
				for (int i = 0; i < 12; i++) if (b & (1 << i)) n++;
				cells.push_back(bsI(n) + " committed");
			}
			t.row(++j, cells);
			break;
		}
	return t.end();
}
static void bobToteEvent(void) { std::string k = bob_scr_event_str("kind"); if (k != "tab") bsLog("tote: event ignored", k); }
static void bobToteClose(void)
{
	bsLog("tote: closed by the player -> the title bar's own close", "");
	if (TitleBarPtr().LoggedChild(TitleBar::TOTE)) TitleBarPtr().CloseLoggedChild(TitleBar::TOTE);
	g_bobTote = NULL;
}
void bob_scr_tote_set(ToteSector* d) { g_bobTote = d; }
extern "C" void bob_scr_tote_open(void)
{
	if (!bob_scr_wanted() || !bob_scr_listed("tote") || !bobToteAlive()) return;
	std::string j = bobToteJson();
	if (j.empty()) return;
	if (bob_scr_open_live("tote", j, bobToteClose, bobToteEvent, bobToteJson, bobToteAlive))
		bsLog("tote: sent", bsS(GetTargName(g_bobTote->sectoraf)) + ", " + bsI((long)j.size()) + " bytes");
}
#endif
