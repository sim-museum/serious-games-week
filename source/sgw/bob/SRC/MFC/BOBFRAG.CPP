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

#if defined(BOB_LINUX)
#include "bob_mfc_pre.h"
#endif
#include "STDAFX.H"
#include "BOB.H"
#if defined(BOB_LINUX)
#include "bob_screens.h"
class BoBFrag; static BoBFrag* g_bobFragScr = NULL;
static BoBFrag* g_bobFragLive = NULL;
static BoBFrag* g_bobMpSeatFrag = NULL;
static bool bob_mp_seat_taken = false;
static int g_mpHeldSq = -1, g_mpHeldPos = -1;
static bool bob_mp_qm_key(int side, int opt, int k, int& sq, int& pos);
static bool bob_mp_newkey(void) { return RFullPanelDial::incomms && !getenv("BOB_MP_SEATKEY_OLD"); }
static std::string bob_mp_seats_json(void);
static void bob_mp_seats_log(const std::string& j);
extern "C" int bob_mp_lone_seats_max(void);
extern "C" int bob_mp_side_rule(void);
extern "C" int bob_mp_qm_now(void);
static int bob_mp_tried_closed = 0;
static int g_mpSeatsReopen = 0;
static int bob_mp_armed_tick(void);
static void bob_mp_late_tick(void);
static void bob_mp_retake_tick(BoBFrag* f);
static int bob_mp_test_tick(void);
#endif
#if defined(BOB_LINUX)
class ViewPoint;
#include "WORLDINC.H"
#include "RANGES.H"
#include "PACKAGE.H"
#include "MISSMAN2.H"
#include "NODEBOB.H"
#include "WINMOVE.H"
#include "COMMS.H"
#include "bob_mfc_post.h"
#endif
#include "../H/BOBFRAG.H"
#include "PACKAGE.H"
#include "SQUICK1.H"
#include "WINMOVE.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

SLong pselectedsquadron=0;

typedef FragScreenBody::ButtonPos	CP_;
FragScreenBody::ButtonPos	FragScreenBody::buttonpos[FragScreenBody::FT_MAX][16]=
{
	{
		{{100,230},0,CP_::CP_LEADER},	{{26,260},0,CP_::CP_OTHER},		{{174,260},0,CP_::CP_OTHER},
		{{440,230},0,CP_::CP_OTHER},	{{366,260},0,CP_::CP_OTHER},	{{514,260},0,CP_::CP_OTHER},
		{{110,300},0,CP_::CP_SECOND},	{{26,330},0,CP_::CP_OTHER},		{{174,330},0,CP_::CP_OTHER},
		{{440,300},0,CP_::CP_OTHER},	{{366,330},0,CP_::CP_OTHER},	{{514,330},0,CP_::CP_OTHER},

	},
	
	{
		{{100,210},0,CP_::CP_LEADER},	{{26,240},0,CP_::CP_OTHER},		{{174,240},0,CP_::CP_OTHER},	{{248,270},0,CP_::CP_OTHER},
		{{440,210},0,CP_::CP_OTHER},	{{366,240},0,CP_::CP_OTHER},	{{514,240},0,CP_::CP_OTHER},	{{588,270},0,CP_::CP_OTHER},
		{{100,280},0,CP_::CP_SECOND},	{{26,310},0,CP_::CP_OTHER},		{{174,310},0,CP_::CP_OTHER},	{{248,340},0,CP_::CP_OTHER},

	},
	
	{
		{{300,230},0,CP_::CP_LEADER},	{{150,240},0,CP_::CP_OTHER},{{450,240},0,CP_::CP_OTHER},	{{0,250},0,CP_::CP_OTHER},	{{600,250},0,CP_::CP_OTHER},
		{{300,280},0,CP_::CP_OTHER},	{{150,290},0,CP_::CP_OTHER},{{450,290},0,CP_::CP_OTHER},	{{0,300},0,CP_::CP_OTHER},	{{600,300},0,CP_::CP_OTHER},
		{{300,330},0,CP_::CP_SECOND},	{{150,340},0,CP_::CP_OTHER},{{450,340},0,CP_::CP_OTHER},	{{0,350},0,CP_::CP_OTHER},	{{600,350},0,CP_::CP_OTHER},

	}
	
	
};
static int	Prefs_Showline=-1,Prefs_Selline=0,Prefs_Selslot=0;
RDialog*	BoBFrag::Make()
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_NULL,new BoBFrag())
			);
}


BoBFrag::BoBFrag(CWnd* pParent )
	:	RowanDialog(BoBFrag::IDD, pParent),
		squadinfo(*new FragScreenBody)
{
	pselectedsquadron=0;
	squadinfo.acnuminsquad=0;
}
BoBFrag::~BoBFrag()
{
	delete	&squadinfo;
}

void BoBFrag::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RLIST_UNITDETAILS, m_IDC_RLIST_UNITDETAILS);
	DDX_Control(pDX, IDC_PLAYERCHAT, m_IDC_PLAYERCHAT);
	DDX_Control(pDX, IDC_RLIST_INCOMING_CHAT, m_IDC_RLIST_INCOMING_CHAT);
	DDX_Control(pDX, IDC_COMBO_UNIT, m_IDC_COMBO_UNIT);
	DDX_Control(pDX, IDC_UNASSIGNFLAG, m_IDC_UNASSIGNFLAG);
	DDX_Control(pDX, IDC_UNASSIGN, m_IDC_UNASSIGN);

	DDX_Control(pDX, IDC_PILOT_0, m_IDC_PILOT_[0]);
	DDX_Control(pDX, IDC_PILOT_1, m_IDC_PILOT_[1]);
	DDX_Control(pDX, IDC_PILOT_10, m_IDC_PILOT_[10]);
	DDX_Control(pDX, IDC_PILOT_11, m_IDC_PILOT_[11]);
	DDX_Control(pDX, IDC_PILOT_12, m_IDC_PILOT_[12]);
	DDX_Control(pDX, IDC_PILOT_13, m_IDC_PILOT_[13]);
	DDX_Control(pDX, IDC_PILOT_14, m_IDC_PILOT_[14]);
	DDX_Control(pDX, IDC_PILOT_2, m_IDC_PILOT_[2]);
	DDX_Control(pDX, IDC_PILOT_3, m_IDC_PILOT_[3]);
	DDX_Control(pDX, IDC_PILOT_4, m_IDC_PILOT_[4]);
	DDX_Control(pDX, IDC_PILOT_5, m_IDC_PILOT_[5]);
	DDX_Control(pDX, IDC_PILOT_6, m_IDC_PILOT_[6]);
	DDX_Control(pDX, IDC_PILOT_7, m_IDC_PILOT_[7]);
	DDX_Control(pDX, IDC_PILOT_8, m_IDC_PILOT_[8]);
	DDX_Control(pDX, IDC_PILOT_9, m_IDC_PILOT_[9]);

}


BEGIN_MESSAGE_MAP(BoBFrag, CDialog)
	ON_WM_TIMER()
	ON_WM_DESTROY()
END_MESSAGE_MAP()

void	BoBFrag::RefreshData(int targetid)
{
	Prefs_Selline=pselectedsquadron;
	Prefs_Showline=squadinfo.currfrag->currsquadoption;
	Prefs_Selslot=squadinfo.acnuminsquad;

}

BOOL BoBFrag::OnInitDialog() 
{
	CDialog::OnInitDialog();
#if BOB_LINUX
	if (RFullPanelDial::incomms) { extern void bob_mpcamp_guest_frag_init(void); bob_mpcamp_guest_frag_init(); }
#endif
	
	GetSideAndSetFrag();
	squadinfo.currfrag->currsquadoption = 0;
#if BOB_LINUX
	if (getenv("BOB_TRACE_FRAG")) fprintf(stderr,"[frag] OnInitDialog: pack0 status=%d hipack=%d -> %s\n",(int)Todays_Packages[0].packagestatus,(int)Todays_Packages.hipack,
		Todays_Packages[0].packagestatus==Profile::PS_SPARE ? "quick-mission fill" : "campaign fill");
#endif
	if (Todays_Packages[0].packagestatus==Profile::PS_SPARE)
	 	FillSquadronsFromQM();
	else
		FillSquadronsFromCamp();

	CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLIST_UNITDETAILS);
	rlistbox->Clear();
	rlistbox->AddColumn(100);
	rlistbox->AddColumn(100);
	rlistbox->AddColumn(100);
	rlistbox->AddColumn(100);
	rlistbox->AddString(RESSTRING(UNIT),0);
	rlistbox->AddString(RESSTRING(AIRCRAFT),1);
	rlistbox->AddString(RESSTRING(DUTY),2);
	rlistbox->AddString(RESSTRING(CALLSIGN),3);

	if (getenv("BOB_TRACE_FRAGLIST"))
		fprintf(stderr, "[fraglist] maxsquadoption=%d currsquadoption=%d side=%d\n",
		        squadinfo.currfrag->maxsquadoption, squadinfo.currfrag->currsquadoption,
		        GetSideAndSetFrag());

	CString string;
	int staffel = 0;
	Gruppen* prevst = 0;
	for(int i = 0; i < squadinfo.currfrag->maxsquadoption; i++)
	{
		int side=GetSideAndSetFrag();

		if (!side)
		{
			BritSquadron* mysq=Node_Data[squadinfo.currfrag->squadoptions[i].squadnum];
			rlistbox->AddString(mysq->FullName(),0);
			rlistbox->AddString(RESLIST(MK_SPIT_A, mysq->AcType()),1);
			string.LoadString(squadinfo.currfrag->squadoptions[i].somesortofduty);
			rlistbox->AddString(string,2);
			{ CString cn=mysq->CallName();
				rlistbox->AddString((LPCTSTR)cn+strspn((LPCTSTR)cn," "),3); }		
			if (getenv("BOB_TRACE_FRAGLIST")) {
				static bool _dumped = false;
				if (!_dumped) { _dumped = true;
					for (int _k = 0; _k < 8; _k++)
						fprintf(stderr, "[aclist] plain RESLIST(SPIT_A,%d) = id %d -> '%s'"
						        "   |   MK_SPIT_A+%d = id %d -> '%s'\n",
						        _k, (int)(IDS_L_SPIT_A + _k), (LPCTSTR)RESLIST(SPIT_A, _k),
						        _k, (int)(IDS_L_MK_SPIT_A + _k),
						        (LPCTSTR)RESLIST(MK_SPIT_A, _k));
				}
			}
			if (getenv("BOB_TRACE_FRAGLIST"))
				fprintf(stderr, "[fragrow-raf] %d: squadnum=%d unit='%s' AcType()=%d ac='%s'"
				        " duty=%d('%s') call='%s'\n", i,
				        (int)squadinfo.currfrag->squadoptions[i].squadnum,
				        (LPCTSTR)mysq->FullName(), (int)mysq->AcType(),
				        (LPCTSTR)RESLIST(MK_SPIT_A, mysq->AcType()),
				        (int)squadinfo.currfrag->squadoptions[i].somesortofduty,
				        (LPCTSTR)string, (LPCTSTR)mysq->CallName());
		}
		else
		{
			Gruppen* mystfl=Node_Data[squadinfo.currfrag->squadoptions[i].squadnum];	
			CString name = mystfl->ShortName() + "/";
			name = name + mystfl->SubName();
			if (prevst == mystfl)
				staffel++;
			else
			{
				prevst =mystfl;
				staffel =1;
			}

			name = name + CSprintf(" (%i)", staffel + (mystfl->gruppennum*3));

			rlistbox->AddString(name,0);
			rlistbox->AddString(RESLIST(MK_SPIT_A, mystfl->AcType()),1);
			string.LoadString(squadinfo.currfrag->squadoptions[i].somesortofduty);
			rlistbox->AddString(string,2);
			{ CString cn=mystfl->CallName();
				rlistbox->AddString((LPCTSTR)cn+strspn((LPCTSTR)cn," "),3); }		
			if (getenv("BOB_TRACE_FRAGLIST"))
				fprintf(stderr, "[fragrow] %d: unit='%s' ac='%s' duty='%s' call='%s'\n", i,
				        (LPCTSTR)name, (LPCTSTR)RESLIST(MK_SPIT_A, mystfl->AcType()),
				        (LPCTSTR)string, (LPCTSTR)mystfl->CallName());
		}
	}
	
	if (Prefs_Showline!=-1)
	{
		squadinfo.currfrag->currsquadoption=Prefs_Selline;
		OnClickedPilot0(Prefs_Selslot+IDC_PILOT_0);
		OnSelectRlistUnitdetails(Prefs_Showline+1,0);
		Prefs_Showline=-1;
	}
	rlistbox->SetHilightRow(squadinfo.currfrag->currsquadoption+1);
	if (!RFullPanelDial::incomms)
	{
		CRButton* but=GETDLGITEM(IDC_UNASSIGNFLAG);
		but->ShowWindow(SW_HIDE);

	}
	else
	{
		_DPlay.SendStatusChange(DPlay::CPS_FRAG);
	}

	bobfrag_timer=SetTimer(DPlay::TIMER_FRAG,0,NULL);
#if BOB_LINUX
	g_bobFragLive = this;
	BobScrOpen();
	if (RFullPanelDial::incomms) BobMpSeatsOpen();
#endif

	return TRUE;
}
void BoBFrag::ResetRemotePlayerEntry()
{
	int n;
	int	prev;

	for (n = 0; n < FragScreenBody::FE_MAX_PILOTS;n++)
	{
		squadinfo.currfrag->pilotentries[n].remoteplayerinslot = false;
	}

	for (n=0;n<MAXPLAYERS;n++)
	{
		if (DPlay::H2H_Player[n].dpid && n!=_DPlay.mySlot)
		{

			if (squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].squadnum==DPlay::H2H_Player[n].squadron)
			{

				prev=0;

				ULong sel_pos=DPlay::H2H_Player[n].position;

				for( int i = 0; i < squadinfo.currfrag->maxsquadoption; i++)
				{
					if (squadinfo.currfrag->squadoptions[i].squadnum==DPlay::H2H_Player[n].squadron)
					{
						if (i==squadinfo.currfrag->currsquadoption)
						{
							sel_pos-=prev;
							squadinfo.currfrag->pilotentries[sel_pos].remoteplayerinslot = true;
							break;
						}
						prev+=squadinfo.currfrag->squadoptions[i].totalac;
					}
				}
			}
		}
	}
}

void BoBFrag::ResetPlayerEntry(int plyrpos)
{
	for (int i = 0; i < FragScreenBody::FE_MAX_PILOTS;i++)
	{
		squadinfo.currfrag->pilotentries[i].playerallowed      = true; 
	
		if (squadinfo.currfrag->pilotentries[i].playerinslot == true)
		{
			squadinfo.currfrag->pilotentries[i].playerinslot = false;
		}
	}

	int ppos2=plyrpos,prev;

	if (plyrpos >= 0)
	{
		prev=GetPreviousSquadronNumber(squadinfo.currfrag->currsquadoption);

		if (ppos2>prev)
			ppos2-=prev;

		if (RFullPanelDial::incomms)
		{
			squadinfo.currfrag->pilotentries[ppos2].playerslotname     = DPlay::H2H_Player[_DPlay.mySlot].name;
		}
		else
		{
			squadinfo.currfrag->pilotentries[ppos2].playerslotname     = MMC.PlayerName;
		}

		squadinfo.currfrag->pilotentries[ppos2].playerinslot       = true;
	}

 	SetPlayersPosition(ppos2);
}

int	BoBFrag::GetPreviousSquadronNumber(int pos)
{
	int currsquadnum=squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].squadnum;
	int prev=0;

	int i;

	for (i=0;i<squadinfo.currfrag->currsquadoption;i++)
	{
		if (squadinfo.currfrag->squadoptions[i].squadnum==currsquadnum)
		{
			prev+=squadinfo.currfrag->squadoptions[i].totalac;
		}
	}

	return prev;
}

void BoBFrag::SetPlayersPositionCamp(int plyrpos)
{
	int side=GetSideAndSetFrag(),j,curr=0;

	if (plyrpos>=0)
	{
		char index=Todays_Packages.hipack;

		ULong numsquads=Todays_Packages[index].squadlist;

		for (j=0;j<numsquads;j++)
		{
			if (Todays_Packages[index].squadlist[j].status>Profile::PS_ACTIVE_MIN && Todays_Packages[index].squadlist[j].status<Profile::PS_REFUELLING)
			{
				if (curr++==pselectedsquadron)
				{
					MMC.playersquadron=Todays_Packages[index].squadlist[j].squadnum;
					break;
				}
			}
		}
		int	plyrnum=plyrpos;
		if (MMC.playersquadron<SQ_LW_START)
		{
			if (j==0)
			for (j=0;j<index;j++)
			{
				if (Todays_Packages[j][0].instance && Todays_Packages[j][0].squadnum==MMC.playersquadron)
					plyrnum+=Todays_Packages[j][0].numacleft;
			}
		}
		else
		{
			for (j=j-1;j>=0;j--)
				if (Todays_Packages[index][j].instance && Todays_Packages[index][j].squadnum==MMC.playersquadron)
					plyrnum+=Todays_Packages[index][j].numacleft;
		}
		MMC.playeracnum=plyrnum;
#if BOB_LINUX
		if (RFullPanelDial::incomms)
		{
			int flyable=0;
			for (int k=0;k<(int)numsquads;k++)
				if (Todays_Packages[index].squadlist[k].status>Profile::PS_ACTIVE_MIN && Todays_Packages[index].squadlist[k].status<Profile::PS_REFUELLING)
					flyable++;
			bool matched = pselectedsquadron>=0 && pselectedsquadron<flyable;
			if (matched)
			{
				DPlay::H2H_Player[_DPlay.mySlot].squadron=MMC.playersquadron;
				DPlay::H2H_Player[_DPlay.mySlot].position=MMC.playeracnum;
			}
			if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] seat: option %d of %d flyable -> squadron %d aircraft %d (%s)\n",
				(int)pselectedsquadron, flyable, (int)MMC.playersquadron, (int)MMC.playeracnum, matched ? "recorded" : "no match, not recorded");
		}
#endif
	}
}

void BoBFrag::SetPlayersPositionQM(int plyrpos)
{
	
#if BOB_LINUX
	if (bob_mp_newkey() && plyrpos>=0)
	{
		int sq=-1,pos=-1;
		if (bob_mp_qm_key(GetSideAndSetFrag(),pselectedsquadron,plyrpos,sq,pos))
		{
			MMC.playersquadron=sq;
			MMC.playeracnum=pos;
			DPlay::H2H_Player[_DPlay.mySlot].squadron=sq;
			DPlay::H2H_Player[_DPlay.mySlot].position=pos;
		}
		return;
	}
#endif
	int side=GetSideAndSetFrag(),i,j,curr=0;
	bool found=false;

	int	prev[PT_HE59];

	for (i=0;i<PT_HE59;i++)
	{
		prev[i]=0;
	}

	if (plyrpos>=0)
	{
		for (i=0;i<8;i++)
		{

			for (j=0;j<4;j++)
			{
				int numflights=CSQuick1::quickdef.line[side][i][j].flights;

				if (numflights)
				{
					bool allowed=false;
					int side=GetSide();

					switch (CSQuick1::quickdef.line[side][i][j].actype)
					{
					case PT_SPIT_A:
					case PT_SPIT_B:
					case PT_HURR_A:
					case PT_HURR_B:
					case PT_ME109:
					case PT_ME110:
					case PT_JU87:
						allowed=true;
						break;
					case PT_DO17:
					case PT_JU88:
					case PT_HE111:
						if (!_DPlay.PlayerCreated)
						{
							allowed=true;
						}
					}

					if (allowed)
					{
						if (curr++==pselectedsquadron)
						{
							MMC.playersquadron=CSQuick1::quickdef.line[side][i][j].actype;;
							MMC.playeracnum=prev[MMC.playersquadron]+plyrpos;
							found=true;
							break;
						}

						prev[CSQuick1::quickdef.line[side][i][j].actype]+=squadinfo.currfrag->squadoptions[i].totalac;

					}
				}
			}
			if (found)
				break;
		}

		if (RFullPanelDial::incomms)
		{
			DPlay::H2H_Player[_DPlay.mySlot].squadron=MMC.playersquadron;
			DPlay::H2H_Player[_DPlay.mySlot].position=MMC.playeracnum;
		}
	}
	else
	{
	}

}

void BoBFrag::SetPlayersPosition(int plyrpos)
{

	if (plyrpos!=-1)
		squadinfo.acnuminsquad=plyrpos;
	if (Todays_Packages[0].packagestatus==Profile::PS_SPARE)
	{

		SetPlayersPositionQM(plyrpos);
	}
	else
	{

		SetPlayersPositionCamp(plyrpos);
	}
}

void BoBFrag::PositionPilots()
{
	int pilots = squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].totalac;
#if BOB_LINUX
	const bool _tf = getenv("BOB_TRACE_FRAG") != 0;
	if (_tf) {
		fprintf(stderr, "[frag] PositionPilots: currsquadoption=%d totalac(pilots)=%d acperflight=%d\n",
			(int)squadinfo.currfrag->currsquadoption, pilots,
			(int)squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].acperflight);
		fflush(stderr);
	}
#endif
	int formation = squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].acperflight-3; 
	if (formation < 0)
		formation = 0;
	if (formation > 3)
		formation = 3;

	CREdtBt*   b;
 
	
	int i;
	int flightnum=0,acinflight=0;
	int j;

	flightnum=squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].startingcolour;
	i=0;

	while (i < pilots)
	{

		b=GETDLGITEM(IDC_PILOT_[i]);

		int side=GetSideAndSetFrag();

		if (!side)
		{
			BritSquadron* mysq=Node_Data[squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].squadnum];


			if (_DPlay.PlayerCreated && _DPlay.IsPilotDead(squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].squadnum+1,i+1))
			{
				b->SetCaption(RESSTRING(COMMSKIA));
			}
			else
			if (squadinfo.currfrag->pilotentries[i].playerinslot == true)
				b->SetCaption(squadinfo.currfrag->pilotentries[i].playerslotname);
			else if (squadinfo.currfrag->pilotentries[i].remoteplayerinslot)
			{
				ULong n;

				for (n=0;n<MAXPLAYERS;n++)
				{
					if (DPlay::H2H_Player[n].squadron==squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].squadnum)
					{

						SLong sel_pos=GetSelectedPosition(DPlay::H2H_Player[n].squadron,DPlay::H2H_Player[n].position);

						if (sel_pos==i)
						{
							b->SetCaption(DPlay::H2H_Player[n].name);
							break;
						}
					}
				}
			}
			else if (FragScreenBody::buttonpos[formation][i].commandposition == CP_::CP_LEADER && !flightnum)
				b->SetCaption(LoadResString(mysq->leadername));
			else if (FragScreenBody::buttonpos[formation][i].commandposition == CP_::CP_SECOND && !flightnum)
				b->SetCaption(LoadResString(mysq->replaceleadername));
			else
			{
				if (mysq->squadron<SQ_LW_START)
					b->SetCaption(LoadResString((IDS_PHRASE_CALLEE_SN01+(flightnum*5))+acinflight));
				else
					b->SetCaption(LoadResString((IDS_PHRASE_CALLEE_LWSN01+(flightnum*5))+acinflight));
			}
		}
		else
		{
			Gruppen* mysq=Node_Data[squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].squadnum];


			if (_DPlay.PlayerCreated && _DPlay.IsPilotDead(squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].squadnum+1,i+1))
			{
				b->SetCaption(RESSTRING(COMMSKIA));
			}
			else
			if (squadinfo.currfrag->pilotentries[i].playerinslot == true)
				b->SetCaption(squadinfo.currfrag->pilotentries[i].playerslotname);
			else if (squadinfo.currfrag->pilotentries[i].remoteplayerinslot)
			{
					ULong n;

					for (n=0;n<MAXPLAYERS;n++)
					{
						if (DPlay::H2H_Player[n].squadron==squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].squadnum)
						{

							SLong sel_pos=GetSelectedPosition(DPlay::H2H_Player[n].squadron,DPlay::H2H_Player[n].position);

							if (sel_pos==i)
							{
								b->SetCaption(DPlay::H2H_Player[n].name);
								break;
							}
						}
					}
			}
			else if (FragScreenBody::buttonpos[formation][i].commandposition == CP_::CP_LEADER && !flightnum)
				b->SetCaption(LoadResString(mysq->leadername));
			else if (FragScreenBody::buttonpos[formation][i].commandposition == CP_::CP_SECOND && !flightnum)
				b->SetCaption(LoadResString(mysq->replaceleadername));
			else
			{
				if (mysq->squadron<SQ_LW_START)
					b->SetCaption(LoadResString((IDS_PHRASE_CALLEE_SN01+(flightnum*5))+acinflight));
				else
					b->SetCaption(LoadResString((IDS_PHRASE_CALLEE_LWSN01+(flightnum*5))+acinflight));
			}
		}

		CRect currpos;
		b->GetWindowRect(currpos);
		currpos.bottom = 	currpos.bottom - currpos.top;
		currpos.right = 	currpos.right - currpos.left;


		currpos.left =  FragScreenBody::buttonpos[formation][i].coords.x;
		currpos.top = FragScreenBody::buttonpos[formation][i].coords.y;

		currpos.right += currpos.left;
		currpos.bottom += currpos.top;
		b->MoveWindow(currpos);
		b->ShowWindow(SW_SHOW);
#if BOB_LINUX
		if (_tf) fprintf(stderr, "[frag]   slot %d -> SHOW at (%ld,%ld)-(%ld,%ld) flight=%d acinflight=%d\n",
			i, (long)currpos.left, (long)currpos.top, (long)currpos.right, (long)currpos.bottom,
			flightnum, acinflight);
#endif

		i++;

		if (++acinflight==squadinfo.currfrag->squadoptions[squadinfo.currfrag->currsquadoption].acperflight)
		{
			acinflight=0;
			flightnum++;
		}
	}
	while (i<15)
	{
		b=GETDLGITEM(IDC_PILOT_[i]);
		b->ShowWindow(SW_HIDE);
#if BOB_LINUX
		if (_tf) fprintf(stderr, "[frag]   slot %d -> HIDE (b=%p)\n", i, (void*)b);
#endif
		i++;
	}
  	CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLIST_UNITDETAILS);

	rlistbox->SetHilightRow(squadinfo.currfrag->currsquadoption+1);
}

BEGIN_EVENTSINK_MAP(BoBFrag, CDialog)
	ON_EVENT(BoBFrag, IDC_PLAYERCHAT, 1 , OnReturnPressedPlayerchat, VTS_BSTR)
	ON_EVENT(BoBFrag, IDC_RLIST_UNITDETAILS, 1 , OnSelectRlistUnitdetails, VTS_I4 VTS_I4)
	ON_EVENT(BoBFrag, IDC_UNASSIGNFLAG, 1 , OnClickedUnassignflag, VTS_NONE)
	ON_EVENT(BoBFrag, IDC_RETURNTOPLAYER, 1 , OnClickedReturntoplayer, VTS_NONE)
	ON_EVENT_RANGE(BoBFrag, IDC_PILOT_0, IDC_PILOT_14,1 , OnClickedPilot0, VTS_I4)
END_EVENTSINK_MAP()


void BoBFrag::OnReturnPressedPlayerchat(LPCTSTR text) 
{
	
}					

bool BoBFrag::IsControlledByGroup()
{
	return false;
}

void BoBFrag::SetMissSelSquadron(int sel)
{

	if (IsControlledByGroup())
		CSQuick1::quickdef.plgrp=sel;
	else
		CSQuick1::quickdef.plwave=sel;
}

void BoBFrag::SetSelectedSquadron()
{

	if (CSQuick1::quickdef.plwave)
		pselectedsquadron=squadinfo.currfrag->currsquadoption=CSQuick1::quickdef.plwave;
	else
		pselectedsquadron=squadinfo.currfrag->currsquadoption=CSQuick1::quickdef.plgrp;
}

void BoBFrag::FillSquadronsFromQM()
{
	squadinfo.currfrag = &squadinfo.britfrag;

	int side=GetSideAndSetFrag();

	if (!RFullPanelDial::incomms)
	{
		strcpy(MMC.PlayerName,Save_Data.CommsPlayerName);
	}

	ResetRemotePlayerEntry();

	squadinfo.currfrag->maxsquadoption = 0;
	squadinfo.currfrag->currsquadoption = 0;

	SetSelectedSquadron();

	int numsquads=0,i,j;
	int	countflights[PT_VEHICLES]={0};
	for (i=0;i<8;i++)
	{
		for (j=0;j<4;j++)
		{
			int numflights=CSQuick1::quickdef.line[side][i][j].flights;

			if (numflights)
			{

				int num=3;
				int side=GetSide();
				int qmtype=CSQuick1::quickdef.line[side][i][j].actype;
				if (qmtype>=PT_BADMAX && qmtype<SQ_MAX)
					qmtype=(int)Node_Data[SquadNum(qmtype)].AcType();
				if (qmtype<0 || qmtype>=PT_VEHICLES) qmtype=PT_SPIT_A;
				if (getenv("BOB_TRACE_FRAGLIST")) fprintf(stderr,"[fraglist-qm] side=%d wave=%d grp=%d flights=%d actype=%d -> type=%d\n",side,i,j,numflights,(int)CSQuick1::quickdef.line[side][i][j].actype,qmtype);

				squadinfo.currfrag->squadoptions[numsquads].startingcolour=countflights[qmtype];
				if (!side)
				{
					countflights[qmtype]+=numflights;
					num=3;
					switch (qmtype)
					{
					case PT_SPIT_A:
					case PT_SPIT_B:
					case PT_HURR_A:
					case PT_HURR_B:
						squadinfo.currfrag->squadoptions[numsquads].playerallowed = true;
						squadinfo.currfrag->squadoptions[numsquads].squadnum = (SquadNum)CSQuick1::quickdef.line[side][i][j].actype;
						
						break;
					case PT_DEFIANT:
					case PT_BLEN:
					default:
						squadinfo.currfrag->squadoptions[numsquads].playerallowed = false;
						squadinfo.currfrag->squadoptions[numsquads].squadnum = (SquadNum)CSQuick1::quickdef.line[side][i][j].actype;
						break;
					}
				}
				else
				{
					countflights[qmtype]+=4;
					switch (qmtype)
					{
					case PT_ME109:
						num=4;
						squadinfo.currfrag->squadoptions[numsquads].squadnum = (SquadNum)CSQuick1::quickdef.line[side][i][j].actype;
						squadinfo.currfrag->squadoptions[numsquads].playerallowed = true;
						break;
					case PT_ME110:
						num=4;
						squadinfo.currfrag->squadoptions[numsquads].squadnum = (SquadNum)CSQuick1::quickdef.line[side][i][j].actype;
						squadinfo.currfrag->squadoptions[numsquads].playerallowed = true;
						break;
					case PT_JU87:
						num=3;
						squadinfo.currfrag->squadoptions[numsquads].squadnum = (SquadNum)CSQuick1::quickdef.line[side][i][j].actype;
						squadinfo.currfrag->squadoptions[numsquads].playerallowed = true;
						break;
					case PT_DO17:
					case PT_JU88:
					case PT_HE111:
						num=5;
						if (!_DPlay.PlayerCreated)
						{
							squadinfo.currfrag->squadoptions[numsquads].squadnum = (SquadNum)CSQuick1::quickdef.line[side][i][j].actype;
							squadinfo.currfrag->squadoptions[numsquads].playerallowed = true;
						}
						else
						{
							squadinfo.currfrag->squadoptions[numsquads].playerallowed = false;
						}
						break;
					case PT_HE59:
					default:
						num=5;
						squadinfo.currfrag->squadoptions[numsquads].playerallowed = false;
						break;
					}
				}
				num=CSQuick1::ACPerFlight(PlaneTypeSelect(qmtype));
				if (	CSQuick1::quickdef.line[side][i][j].Duty()==QuickFields::QFD_BRIT_LONE
					||	CSQuick1::quickdef.line[side][i][j].Duty()==QuickFields::QFD_GERM_LONE
					||	CSQuick1::quickdef.line[side][i][j].Duty()==QuickFields::QFD_FIXED_NUM_PLAYER
					)
					num=1;
#if BOB_LINUX
				if (RFullPanelDial::incomms && !getenv("BOB_NO_MPQS_LONE")
					&& (	CSQuick1::quickdef.line[side][i][j].Duty()==QuickFields::QFD_BRIT_LONE
						||	CSQuick1::quickdef.line[side][i][j].Duty()==QuickFields::QFD_GERM_LONE))
					num=bob_mp_lone_seats_max();
#endif
				if (squadinfo.currfrag->squadoptions[numsquads].playerallowed)
				{
					squadinfo.currfrag->squadoptions[numsquads].acperflight = num;
					squadinfo.currfrag->squadoptions[numsquads].totalac = numflights*num;
					squadinfo.currfrag->squadoptions[numsquads].somesortofduty = CSQuick1::quickdef.line[side][i][j].descID;

					squadinfo.currfrag->maxsquadoption++;
					numsquads++;
				}
			}
		}
	}

	if (!RFullPanelDial::incomms)
	{
		ResetPlayerEntry(0);
	}
	else
	{
		ResetPlayerEntry(DPlay::H2H_Player[_DPlay.mySlot].position);
	}
	ResetRemotePlayerEntry();

	PositionPilots();
}

void BoBFrag::FillSquadronsFromCamp()
{
	int side=GetSideAndSetFrag(),j;

	strcpy(MMC.PlayerName,Save_Data.CommsPlayerName);
	ResetRemotePlayerEntry();

	squadinfo.currfrag->maxsquadoption = 0;
	squadinfo.currfrag->currsquadoption = 0;

	char index=Todays_Packages.hipack;
	char sqindex=Todays_Packages.hisquad;

	ULong numsquads=Todays_Packages[index].squadlist;
	int	startcolour=0;
	if (numsquads==1)
	{
		int colourmap=Todays_Packages[index].squadlist.AcBitsFirstSquad();
		while (!(colourmap&7))
		{
			startcolour++;
			colourmap>>=3;
		}
	}

	for (j=0;j<numsquads;j++)
	{

		if (	Todays_Packages[index].squadlist[j].status>Profile::PS_ACTIVE_MIN
			&&	Todays_Packages[index].squadlist[j].status<Profile::PS_REFUELLING	)
		{

			ULong numoriginal=Todays_Packages[index].squadlist[j].numacleft;

			UWord tempform=Todays_Packages[index].squadlist[j].formtype&FORMTYPE_WING;

			SingleFormation	
				wingmanpos=Aircraft_Formations[tempform];
			int totalac=numoriginal;
			int perfl=wingmanpos->GetPerFl(totalac);
			int mso=squadinfo.currfrag->maxsquadoption;
			if (j==sqindex)
				pselectedsquadron=
					squadinfo.currfrag->currsquadoption=mso;
			{for (int c=0,currsq=Todays_Packages[index].squadlist[j].squadnum;c<j;c++)
				if (Todays_Packages[index].squadlist[c].squadnum==currsq)
					startcolour+=4;
			}
			squadinfo.currfrag->squadoptions[mso].startingcolour=startcolour;
			startcolour=0;
			squadinfo.currfrag->squadoptions[mso].acperflight = perfl;

			squadinfo.currfrag->squadoptions[mso].totalac = Todays_Packages[index].squadlist[j].numacleft;
			squadinfo.currfrag->squadoptions[mso].somesortofduty =IDS_L_AM_PATROL + Todays_Packages[index].squadlist[j].method;
			squadinfo.currfrag->squadoptions[mso].playerallowed = true;
			squadinfo.currfrag->squadoptions[mso].squadnum = Todays_Packages[index].squadlist[j].squadnum;
			squadinfo.currfrag->maxsquadoption++;
		}
	}
	ResetPlayerEntry(0);
#if BOB_LINUX
	if (getenv("BOB_TRACE_FRAG")) {
		fprintf(stderr, "[frag] FillSquadronsFromCamp: pack=%d sq=%d numsquads=%d -> maxsquadoption=%d%s\n",
			(int)index, (int)sqindex, (int)numsquads, (int)squadinfo.currfrag->maxsquadoption,
			squadinfo.currfrag->maxsquadoption ? "" : "  <- PositionPilots() will NOT run");
		for (ULong q = 0; q < numsquads && q < 8; q++)
			fprintf(stderr, "[frag]   squadron %d: status=%d (need > %d and < %d) numacleft=%d\n",
				(int)q, (int)Todays_Packages[index].squadlist[q].status,
				(int)Profile::PS_ACTIVE_MIN, (int)Profile::PS_REFUELLING,
				(int)Todays_Packages[index].squadlist[q].numacleft);
		fflush(stderr);
	}
#endif
	if (squadinfo.currfrag->maxsquadoption)
		PositionPilots();
	else
		MMC.playersquadron=-1;
}

void BoBFrag::OnSelectRlistUnitdetails(long row, long column) 
{
	if (row>0)
	{
		squadinfo.currfrag->currsquadoption = row-1;

		if (pselectedsquadron!=row-1 || pselectedsquadron==-1)
		{
			ResetPlayerEntry(-1);
		}
		else
		{
			ResetPlayerEntry(squadinfo.acnuminsquad);
		}

		if (RFullPanelDial::incomms)
		{
			ResetRemotePlayerEntry();
		}
	}
	PositionPilots();
	
}

void BoBFrag::OnClickedPilot0(int id) 
{
	int butnum = id - IDC_PILOT_0;

	pselectedsquadron=squadinfo.currfrag->currsquadoption;

	if (RFullPanelDial::incomms)
	{
		SLong sel_squad,sel_pos;

		GetSquadronAndPos(sel_squad,sel_pos,butnum);
#if BOB_LINUX
		if (getenv("BOB_TRACE_FRAG"))
			fprintf(stderr, "[frag] click slot %d -> squad=%ld pos=%ld dead=%d free=%d (mySlot=%d)\n", butnum, (long)sel_squad, (long)sel_pos,
			        (sel_squad!=-1 && sel_pos!=-1) ? (int)_DPlay.IsPilotDead(pselectedsquadron+1,sel_pos+1) : -1,
			        -1 , (int)_DPlay.mySlot);
#endif

		if (sel_squad!=-1 && sel_pos!=-1)
		{
			if (!_DPlay.IsPilotDead(pselectedsquadron+1,sel_pos+1))
			{
				bool bob_free=_DPlay.SlotFree(sel_pos,sel_squad);
#if BOB_LINUX
				bob_mp_seat_taken = bob_free;
#endif
#if BOB_LINUX
				if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[slot] seat %d: squadron %ld pos %ld -> %s\n",butnum,(long)sel_squad,(long)sel_pos,bob_free?"taken":"refused");
#endif
				if (bob_free)
				{
					ResetPlayerEntry(butnum);
					SetPlayersPosition(butnum);
  					PositionPilots();
#if BOB_LINUX
					g_mpHeldSq=(int)sel_squad; g_mpHeldPos=(int)sel_pos;
					DPlay::H2H_Player[_DPlay.mySlot].squadron=(char)sel_squad;
					DPlay::H2H_Player[_DPlay.mySlot].position=(char)sel_pos;
#endif
				}
			}
		}
	}
	else
	{
		ResetPlayerEntry(butnum);
  		PositionPilots();
	}

	SetMissSelSquadron(pselectedsquadron);
}

void BoBFrag::OnClickedUnassignflag() 
{
	if (RFullPanelDial::incomms)
	{
		pselectedsquadron=-1;
		ResetPlayerEntry(-1);
  		PositionPilots();

		SLOTPOSPACK s;

		s.PacketID=PID_SLOTINFOUPDATE;
		s.squadron=-1;
		s.position=0;
		s.PlayerID=_DPlay.myDPlayID;

		DPlay::H2H_Player[_DPlay.mySlot].squadron=-1;
		DPlay::H2H_Player[_DPlay.mySlot].position=-1;
#if BOB_LINUX
		g_mpHeldSq=-1; g_mpHeldPos=-1;
#endif

		_DPlay.SendMessageToGroup((char*)&s,sizeof(SLOTPOSPACK));
	}
}

int	BoBFrag::GetSideAndSetFrag()
{
	int side;

	if (Todays_Packages[0].packagestatus==Profile::PS_SPARE)
	{
		Node_Data.BuildTargetTable();
		if (_DPlay.PlayerCreated)
		{
			if (DPlay::H2H_Player[_DPlay.mySlot].MyTeam==DPlay::TS_RED)
			{
				squadinfo.currfrag = &squadinfo.germanfrag;
				side=1;
			}
			else
			{
				squadinfo.currfrag = &squadinfo.britfrag;
				side=0;
			}
		}
		else
		{
			if (!CSQuick1::quickdef.plside)
			{
				squadinfo.currfrag = &squadinfo.britfrag;
				side=0;
			}
			else
			{
				squadinfo.currfrag = &squadinfo.germanfrag;
				side=1;
			}
		}
	}
	else
	{
		if (Todays_Packages.localplayer==NAT_RED)
		{
			squadinfo.currfrag = &squadinfo.britfrag;
			side=0;
		}
		else
		{
			squadinfo.currfrag = &squadinfo.germanfrag;
			side=1;
		}
	}

	return side;
}

void	BoBFrag::GetSquadronAndPos(SLong& sel_squad, SLong& sel_pos, ULong plyrpos)
{
#if BOB_LINUX
	if (_DPlay.GameType==DPlay::COMMSCAMPAIGN && Todays_Packages[0].packagestatus!=Profile::PS_SPARE)
	{
		int ppos2=(int)plyrpos;
		int prev=GetPreviousSquadronNumber(squadinfo.currfrag->currsquadoption);
		if (ppos2>prev) ppos2-=prev;
		int keepsq=MMC.playersquadron, keepac=MMC.playeracnum;
		int keeph2hsq=DPlay::H2H_Player[_DPlay.mySlot].squadron, keeph2hpos=DPlay::H2H_Player[_DPlay.mySlot].position;
		MMC.playersquadron=-1;
		SetPlayersPositionCamp(ppos2);
		sel_squad=MMC.playersquadron;
		sel_pos=(sel_squad==-1) ? -1 : MMC.playeracnum;
		MMC.playersquadron=keepsq; MMC.playeracnum=keepac;
		DPlay::H2H_Player[_DPlay.mySlot].squadron=keeph2hsq; DPlay::H2H_Player[_DPlay.mySlot].position=keeph2hpos;
		return;
	}
	if (bob_mp_newkey())
	{
		int sq=-1,pos=-1;
		if ((int)plyrpos>=0 && bob_mp_qm_key(GetSideAndSetFrag(),pselectedsquadron,(int)plyrpos,sq,pos)) { sel_squad=sq; sel_pos=pos; }
		else { sel_squad=-1; sel_pos=-1; }
		return;
	}
#endif
	int side=GetSideAndSetFrag(),i,j,curr=0;
	bool found=false;

	int prev[PT_HE59];

	for (i=0;i<PT_HE59;i++)
	{
		prev[i]=0;
	}

	if (plyrpos>=0)
	{
		for (i=0;i<8;i++)
		{
			for (j=0;j<4;j++)
			{
				int numflights=CSQuick1::quickdef.line[side][i][j].flights;

				bool allowed=false;
				int side=GetSide();

				switch (CSQuick1::quickdef.line[side][i][j].actype)
				{
				case PT_SPIT_A:
				case PT_SPIT_B:
				case PT_HURR_A:
				case PT_HURR_B:
				case PT_ME109:
				case PT_ME110:
				case PT_JU87:
					allowed=true;
					break;
				case PT_DO17:
				case PT_JU88:
				case PT_HE111:
					if (!_DPlay.PlayerCreated)
					{
						allowed=true;
					}
				}

				if (numflights && allowed)
				{
					if (curr++==pselectedsquadron)
					{
						sel_squad=CSQuick1::quickdef.line[side][i][j].actype;;
						sel_pos=prev[sel_squad]+plyrpos;

						found=true;
						break;
					}
					prev[CSQuick1::quickdef.line[side][i][j].actype]+=squadinfo.currfrag->squadoptions[i].totalac;
				}
			}
			if (found)
				break;
		}
	}

	if (!found)
	{
		sel_squad=-1;
		sel_pos=-1;
	}
}




void BoBFrag::OnTimer(UINT nIDEvent) 
{
	if (nIDEvent==bobfrag_timer)
	{
#if BOB_LINUX
		if (getenv("BOB_TRACE_DPLAY")) { static unsigned long last=0; unsigned long now=timeGetTime();
			if (now-last>10000) { last=now; fprintf(stderr,"[frag] timer alive: PlayerCreated=%d FlyNowFlag=%d\n",(int)_DPlay.PlayerCreated,(int)_DPlay.FlyNowFlag); } }
#endif
		if (_DPlay.PlayerCreated)
		{
			_DPlay.UIUpdateMainSheet();

			if (_DPlay.FlyNowFlag)
			{
				if (_DPlay.UINetworkSelectFly())
				{
					KillTimer(bobfrag_timer);

					FullPanel()->OnSelectRlistbox(1,1);
					return;
				}
				else
				{
					_DPlay.FlyNowFlag=FALSE;
					_DPlay.SendStatusChange(DPlay::CPS_FRAG);
				}
			}
#if BOB_LINUX
			else if (bob_mp_armed_tick())
				return;
#endif
			else if (_DPlay.UpdateFrag)
			{
				_DPlay.UpdateFrag=FALSE;

				ResetRemotePlayerEntry();
				PositionPilots();
#if BOB_LINUX
				bob_mp_seats_log(bob_mp_seats_json());
#endif
			}
			else if (_DPlay.FragChanged)
			{

				_DPlay.FragChanged=false;

				FullPanel()->OnSelectRlistbox(0,0);
				return;
			}
		}
	}
	
#if BOB_LINUX
	if (nIDEvent==bobfrag_timer && RFullPanelDial::incomms) { bob_mp_late_tick(); bob_mp_retake_tick(this); if (bob_mp_test_tick()) return; }
	static unsigned long t_reopen = 0;
	if (nIDEvent==bobfrag_timer && g_mpSeatsReopen && RFullPanelDial::incomms && g_bobFragLive==this && !bob_scr_busy()
	    && timeGetTime()-t_reopen >= 2000) {
		t_reopen=timeGetTime();
		g_mpSeatsReopen=0;
		BobMpSeatsOpen();
	}
#endif
	CDialog::OnTimer(nIDEvent);
}

SLong	BoBFrag::GetSelectedPosition(SLong squad, SLong pos)
{
	int i;

	for(i = 0; i < squadinfo.currfrag->maxsquadoption; i++)
	{
		if (squadinfo.currfrag->squadoptions[i].squadnum==squad)
		{
			if (pos>=squadinfo.currfrag->squadoptions[i].totalac)
			{
				pos-=squadinfo.currfrag->squadoptions[i].totalac;
			}
			break;
		}
	}

	return pos;
}

void BoBFrag::OnDestroy() 
{
#if BOB_LINUX
	if (g_bobFragScr == this) g_bobFragScr = NULL;
	if (g_bobFragLive == this) {
		g_bobFragLive = NULL;
		if (RFullPanelDial::incomms) bob_scr_withdraw_named("seats");
	}
	if (g_bobMpSeatFrag == this) g_bobMpSeatFrag = NULL;
#endif
	KillTimer(bobfrag_timer);

	CDialog::OnDestroy();
	
}

int BoBFrag::GetSide()
{
	if (_DPlay.PlayerCreated)
	{
		if (DPlay::H2H_Player[_DPlay.mySlot].MyTeam==DPlay::TS_RED)
			return 1;
		else
			return 0;
	}
	else
	{
		return CSQuick1::quickdef.plside;
	}

}


void BoBFrag::OnClickedReturntoplayer() 
{
	if (pselectedsquadron>-1)
	{
		squadinfo.currfrag->currsquadoption = pselectedsquadron;

		{
			ResetPlayerEntry(squadinfo.acnuminsquad);
		}

		if (RFullPanelDial::incomms)
		{
			ResetRemotePlayerEntry();
		}
		PositionPilots();	
	}
}

#if BOB_LINUX
extern "C" int bob_flight_option(int k, int* from);
extern "C" int bob_scr_frag_menu(int idx);
extern "C" int bob_scr_frag_alive(void);
static int bobFragAlive(void) { return g_bobFragScr != NULL && bob_scr_frag_alive(); }
static void bobFragOk(const char* action) { if (bobFragAlive()) g_bobFragScr->BobScrReply(action); else { fprintf(stderr, "[screens] briefing: reply ignored, the page was left\n"); fflush(stderr); } }
static int g_bobFragFull = 0;
static void bobFragShortOk(const char* action)
{
	if (!bobFragAlive()) return;
	if (!strcmp(action, "b1")) { g_bobFragFull = 1; fprintf(stderr, "[screens] briefing: Choose the seat -> the roster\n"); fflush(stderr); g_bobFragScr->BobScrOpen(); return; }
	g_bobFragScr->BobScrReply(!strcmp(action, "b0") ? "fly" : "back");
}

bool BoBFrag::BobScrSlotName(int opt, int slot, std::string& out)
{
	FragScreenBody::SquadOptions& so = squadinfo.currfrag->squadoptions[opt];
	int formation = so.acperflight - 3; if (formation < 0) formation = 0; if (formation > 3) formation = 3;
	int per = so.acperflight ? so.acperflight : 1;
	int flightnum = so.startingcolour + slot / per, acinflight = slot % per;
	if (squadinfo.currfrag->pilotentries[slot].playerinslot == true && opt == squadinfo.currfrag->currsquadoption) { out = (const char*)(LPCTSTR)squadinfo.currfrag->pilotentries[slot].playerslotname; return true; }
	CString c;
	if (!GetSideAndSetFrag()) {
		BritSquadron* mysq = Node_Data[so.squadnum];
		if (FragScreenBody::buttonpos[formation][slot].commandposition == CP_::CP_LEADER && !flightnum) c = LoadResString(mysq->leadername);
		else if (FragScreenBody::buttonpos[formation][slot].commandposition == CP_::CP_SECOND && !flightnum) c = LoadResString(mysq->replaceleadername);
		else c = LoadResString(((mysq->squadron < SQ_LW_START) ? IDS_PHRASE_CALLEE_SN01 : IDS_PHRASE_CALLEE_LWSN01) + (flightnum * 5) + acinflight);
	} else {
		Gruppen* mysq = Node_Data[so.squadnum];
		if (FragScreenBody::buttonpos[formation][slot].commandposition == CP_::CP_LEADER && !flightnum) c = LoadResString(mysq->leadername);
		else if (FragScreenBody::buttonpos[formation][slot].commandposition == CP_::CP_SECOND && !flightnum) c = LoadResString(mysq->replaceleadername);
		else c = LoadResString(((mysq->squadron < SQ_LW_START) ? IDS_PHRASE_CALLEE_SN01 : IDS_PHRASE_CALLEE_LWSN01) + (flightnum * 5) + acinflight);
	}
	out = (const char*)(LPCTSTR)c;
	return true;
}

void BoBFrag::BobScrOpen()
{
	if (!bob_scr_wanted() || RFullPanelDial::incomms) return;
	int n = squadinfo.currfrag->maxsquadoption;
	if (n <= 0 || n > 64) return;
	bool raf = !GetSideAndSetFrag();
	bool camp = Todays_Packages[0].packagestatus != Profile::PS_SPARE;
	std::string d = std::string("{\"side\":\"") + (raf ? "raf" : "lw") + "\",\"date\":";
	bob_scr_str(d, camp ? (const char*)(LPCTSTR)GetDateName((int)MMC.currdate, DATE_LONG) : "");
	std::string title, text;
	if (camp) {
		Profile& pk = Todays_Packages[(int)Todays_Packages.hipack];
		char tt[16]; int t = pk.primarytargetETA / 60;
		snprintf(tt, sizeof tt, "%02d:%02d", (t / 60) % 24, t % 60);
		title = "Your mission";
		text = std::string("Target: ") + (const char*)(LPCTSTR)GetTargName(pk.packagetarget[0].currentid) + "\nTime over target: " + tt;
	} else {
		title = "Quick mission";
		text = "Choose the unit and your seat, then Fly.";
	}
	const std::string text_short = text;
	{
		extern int bob_aids_off();
		const int lab = bob_aids_off() ? 0 : bob_flight_option(0, 0), rec = bob_flight_option(1, 0);
		std::string l;
		if (bob_aids_off()) l = rec ? "The flight is saved for the launcher's Replay tab (the Replay Lab window is off: the host has turned aids off)" : "The Replay Lab window is off (the host has turned aids off), and recording is off";
		else if (lab && rec) l = "The Replay Lab window opens beside your flight, and the flight is saved for the launcher's Replay tab";
		else if (lab) l = "The Replay Lab window opens beside your flight (recording is off)";
		else if (rec) l = "The flight is saved for the launcher's Replay tab (the Replay Lab window is off)";
		else l = "The Replay Lab window and recording are off";
		l += camp ? "; More on the map turns them on or off." : "; the launcher's Settings turn them on or off.";
		text += "\n" + l;
	}
	d += ",\"mission\":{\"title\":"; bob_scr_str(d, title.c_str());
	d += ",\"text\":"; bob_scr_str(d, text.c_str());
	d += "},\"units\":[";
	for (int i = 0; i < n; i++) {
		FragScreenBody::SquadOptions& so = squadinfo.currfrag->squadoptions[i];
		std::string unit, ac, duty, call;
		if (raf) {
			BritSquadron* s = Node_Data[so.squadnum];
			unit = (const char*)(LPCTSTR)s->FullName(); ac = (const char*)(LPCTSTR)RESLIST(MK_SPIT_A, s->AcType());
			CString cn = s->CallName(); call = (const char*)(LPCTSTR)cn + strspn((LPCTSTR)cn, " ");
		} else {
			Gruppen* s = Node_Data[so.squadnum];
			unit = std::string((const char*)(LPCTSTR)s->ShortName()) + "/" + (const char*)(LPCTSTR)s->SubName();
			ac = (const char*)(LPCTSTR)RESLIST(MK_SPIT_A, s->AcType());
			CString cn = s->CallName(); call = (const char*)(LPCTSTR)cn + strspn((LPCTSTR)cn, " ");
		}
		CString dt; dt.LoadString(so.somesortofduty); duty = (const char*)(LPCTSTR)dt;
		if (i) d += ",";
		d += "{\"unit\":"; bob_scr_str(d, unit.c_str());
		d += ",\"aircraft\":"; bob_scr_str(d, ac.c_str());
		d += ",\"duty\":"; bob_scr_str(d, duty.c_str());
		d += ",\"callsign\":"; bob_scr_str(d, call.c_str());
		d += ",\"slots\":[";
		int slots = so.totalac; if (slots > 15) slots = 15;
		for (int k = 0; k < slots; k++) {
			std::string nm; BobScrSlotName(i, k, nm);
			if (k) d += ",";
			bob_scr_str(d, nm.c_str());
		}
		d += "]}";
	}
	int sel = squadinfo.currfrag->currsquadoption; if (sel < 0 || sel >= n) sel = 0;
	int seat = 0;
	for (int k = 0; k < FragScreenBody::FE_MAX_PILOTS; k++) if (squadinfo.currfrag->pilotentries[k].playerinslot == true) seat = k;
	d += "],\"selected\":" + std::to_string(sel) + ",\"seat\":" + std::to_string(seat);
	if (pselectedsquadron > -1) d += ",\"return\":true";
	d += "}";
	g_bobFragScr = this;
	if (n == 1 && !g_bobFragFull && !getenv("BOB_FRAG_NO_SHORT") && bob_scr_listed("msgbox")) {
		FragScreenBody::SquadOptions& so = squadinfo.currfrag->squadoptions[0];
		std::string what, slot;
		if (raf) { BritSquadron* s = Node_Data[so.squadnum]; what = std::string((const char*)(LPCTSTR)s->FullName()) + ", " + (const char*)(LPCTSTR)RESLIST(MK_SPIT_A, s->AcType()); }
		else { Gruppen* s = Node_Data[so.squadnum]; what = std::string((const char*)(LPCTSTR)s->ShortName()) + "/" + (const char*)(LPCTSTR)s->SubName() + ", " + (const char*)(LPCTSTR)RESLIST(MK_SPIT_A, s->AcType()); }
		BobScrSlotName(0, seat, slot);
		std::string q = "{\"side\":\""; q += raf ? "raf" : "lw"; q += "\",\"title\":\"Flying\",\"text\":";
		bob_scr_str(q, (std::string("Flying ") + what + (slot.empty() ? "" : ", as " + slot) + ".\n" + text_short).c_str());
		q += ",\"default\":\"b0\",\"buttons\":[{\"key\":\"b0\",\"label\":\"Fly\"},{\"key\":\"b1\",\"label\":\"Choose the seat\"},{\"key\":\"b2\",\"label\":\"Back\"}]}";
		if (bob_scr_open("msgbox", q.c_str(), 0, "b0,b1,b2,esc", bobFragShortOk, bobFragAlive)) {
			fprintf(stderr, "[screens] briefing: one unit -> the short question \"Flying %s\" (Fly / Choose the seat / Back)\n", what.c_str());
			return;
		}
	}
	if (bob_scr_open("briefing", d.c_str(), bob_scr_timeout_env(1800), "fly,back,config,return", bobFragOk, bobFragAlive))
		fprintf(stderr, "[screens] briefing: %d unit(s), selected %d, seat %d (%d bytes)\n", n, sel, seat, (int)d.size());
	else
		g_bobFragScr = NULL;
}

void BoBFrag::BobScrReply(const char* action)
{
	int n = squadinfo.currfrag->maxsquadoption;
	long unit = -1, seat = -1;
	if (!strcmp(action, "return")) {
		OnClickedReturntoplayer();
		fprintf(stderr, "[screens] briefing: Return to player -> OnClickedReturntoplayer; the roster again\n"); fflush(stderr);
		BobScrOpen();
		return;
	}
	g_bobFragFull = 0;
	if (!strcmp(action, "fly")) {
		unit = bob_scr_reply_int("unit", -1); seat = bob_scr_reply_int("seat", -1);
		if (unit < 0 || unit >= n) unit = squadinfo.currfrag->currsquadoption;
		int slots = squadinfo.currfrag->squadoptions[unit].totalac;
		if (seat < 0)
			for (int k = 0; k < FragScreenBody::FE_MAX_PILOTS; k++) if (squadinfo.currfrag->pilotentries[k].playerinslot == true) seat = k;
		if (seat < 0 || seat >= slots) seat = 0;
		OnSelectRlistUnitdetails(unit + 1, 0);
		OnClickedPilot0(IDC_PILOT_0 + (int)seat);
	}
	fprintf(stderr, "[screens] briefing: %s unit=%ld seat=%ld -> menu item %d; playersquadron=%d acnum=%d\n", action, unit, seat,
		!strcmp(action, "fly") ? 2 : !strcmp(action, "config") ? 1 : 0, (int)MMC.playersquadron, (int)MMC.playeracnum);
	fflush(stderr);
	g_bobFragScr = NULL;
	bob_scr_frag_menu(!strcmp(action, "fly") ? 2 : !strcmp(action, "config") ? 1 : 0);
}
#endif

#if BOB_LINUX
int BoBFrag::BobMpTakeSeat()
{
	if (!RFullPanelDial::incomms) return -1;
	const int me = _DPlay.mySlot;
	if (g_bobMpSeatFrag == this && DPlay::H2H_Player[me].squadron != -1 && DPlay::H2H_Player[me].position != -1) return 1;
	{
		extern int bob_mp_seat_spec_take(BoBFrag* f);
		int r = bob_mp_seat_spec_take(this);
		if (r >= 0) { if (r == 1) g_bobMpSeatFrag = this; return r; }
		extern int bob_mp_rule_seat_take(BoBFrag* f);
		r = bob_mp_rule_seat_take(this);
		if (r >= 0) { if (r == 1) g_bobMpSeatFrag = this; return r; }
	}
	const int n = squadinfo.currfrag->maxsquadoption;
	for (int u = 0; u < n; u++) {
		OnSelectRlistUnitdetails(u + 1, 0);
		int slots = squadinfo.currfrag->squadoptions[u].totalac;
		if (slots > FragScreenBody::FE_MAX_PILOTS) slots = FragScreenBody::FE_MAX_PILOTS;
		for (int k = 0; k < slots; k++) {
			if (squadinfo.currfrag->pilotentries[k].remoteplayerinslot) continue;
			bob_mp_seat_taken = false;
			OnClickedPilot0(IDC_PILOT_0 + k);
			if (bob_mp_seat_taken && DPlay::H2H_Player[me].squadron != -1 && DPlay::H2H_Player[me].position != -1) {
				g_bobMpSeatFrag = this;
				fprintf(stderr, "[mp-seat] side=%s unit=%d seat=%d squadron=%d position=%d (of %d units)\n", GetSideAndSetFrag() ? "luftwaffe" : "raf",
				        u, k, (int)DPlay::H2H_Player[me].squadron, (int)DPlay::H2H_Player[me].position, n);
				fflush(stderr);
				return 1;
			}
		}
	}
	return 0;
}
extern "C" int bob_mp_take_seat(void) { return g_bobFragLive ? g_bobFragLive->BobMpTakeSeat() : -1; }
#endif

#if BOB_LINUX
#include "BOBSCRMAP.H"
#include <fcntl.h>
#include <unistd.h>
#include <signal.h>
struct BobMpSeat {
	int side;
	int pack, sq;
	int opt, k;
	int key_sq, key_pos;
	int state;
	int holder;
	std::string unit, ac, duty, target;
	std::string call;
	std::string why;
};
static std::vector<BobMpSeat> g_mpSeats;
int bob_mp_chosen_pack = -1, bob_mp_chosen_sq = -1;
extern int bob_squad_actype(int squadnum);
extern int bob_mpcamp_guest_hostpack;
extern "C" int bob_mp_frag_press_fly(void);

struct BobQmOpt { int squadnum, qmtype, totalac, descid; };
static void bob_mp_qm_opts(int side, std::vector<BobQmOpt>& v)
{
	v.clear();
	for (int i = 0; i < 8; i++)
		for (int j = 0; j < 4; j++) {
			int nf = CSQuick1::quickdef.line[side][i][j].flights;
			if (!nf) continue;
			int raw = CSQuick1::quickdef.line[side][i][j].actype, qmtype = raw;
			if (qmtype >= PT_BADMAX && qmtype < SQ_MAX) qmtype = (int)Node_Data[SquadNum(qmtype)].AcType();
			if (qmtype < 0 || qmtype >= PT_VEHICLES) qmtype = PT_SPIT_A;
			bool ok = side == 0 ? (qmtype == PT_SPIT_A || qmtype == PT_SPIT_B || qmtype == PT_HURR_A || qmtype == PT_HURR_B)
			                    : (qmtype == PT_ME109 || qmtype == PT_ME110 || qmtype == PT_JU87
			                       || (!_DPlay.PlayerCreated && (qmtype == PT_DO17 || qmtype == PT_JU88 || qmtype == PT_HE111)));
			if (!ok) continue;
			int num = CSQuick1::ACPerFlight(PlaneTypeSelect(qmtype));
			int duty = (int)CSQuick1::quickdef.line[side][i][j].Duty();
			if (duty == QuickFields::QFD_BRIT_LONE || duty == QuickFields::QFD_GERM_LONE || duty == QuickFields::QFD_FIXED_NUM_PLAYER) num = 1;
			if (RFullPanelDial::incomms && !getenv("BOB_NO_MPQS_LONE") && (duty == QuickFields::QFD_BRIT_LONE || duty == QuickFields::QFD_GERM_LONE)) num = bob_mp_lone_seats_max();
			BobQmOpt o; o.squadnum = raw; o.qmtype = qmtype; o.totalac = nf * num; o.descid = CSQuick1::quickdef.line[side][i][j].descID;
			v.push_back(o);
		}
}
static bool bob_mp_qm_key(int side, int opt, int k, int& sq, int& pos)
{
	std::vector<BobQmOpt> v; bob_mp_qm_opts(side, v);
	if (opt < 0 || opt >= (int)v.size() || k < 0 || k >= v[opt].totalac) return false;
	sq = v[opt].squadnum; pos = k;
	for (int o = 0; o < opt; o++) if (v[o].squadnum == sq) pos += v[o].totalac;
	return true;
}
static void bob_mp_camp_key(int p, int j, int k, int& sq, int& pos)
{
	sq = (int)Todays_Packages[p][j].squadnum; pos = k;
	if (sq < SQ_LW_START) {
		if (j == 0)
			for (int q = 0; q < p; q++)
				if (Todays_Packages[q][0].instance && (int)Todays_Packages[q][0].squadnum == sq) pos += Todays_Packages[q][0].numacleft;
	} else
		for (int jj = j - 1; jj >= 0; jj--)
			if (Todays_Packages[p][jj].instance && (int)Todays_Packages[p][jj].squadnum == sq) pos += Todays_Packages[p][jj].numacleft;
}
static bool bob_mp_pack_lw(int p) { return (int)Todays_Packages[p].attackmethod >= (int)Profile::AM_LWPACKS; }
static bool bob_mp_sq_human(int squadnum)
{
	int pt = bob_squad_actype(squadnum);
	return pt < (int)PT_BRIT_NONFLY || (pt >= (int)PT_GER_FLYABLE && pt < (int)PT_GER_NONFLY);
}
static bool bob_mp_packs_engaged(int a, int b)
{
	if (a < 0 || b < 0 || a >= Profile::MAX_PACKS || b >= Profile::MAX_PACKS) return false;
	for (int r = 0; r < 2; r++, std::swap(a, b)) {
		UniqueID tgt = (UniqueID)Todays_Packages[a].packagetarget[0].currentid;
		for (int q = 0; q < (int)(ULong)Todays_Packages[b].squadlist; q++)
			if (Todays_Packages[b][q].instance && Todays_Packages[b][q].instance == tgt) return true;
	}
	return false;
}
extern int bob_mpcamp_hostpack;
static int bob_mp_host_flight(void)
{
	int p = _DPlay.Host ? bob_mpcamp_hostpack : bob_mpcamp_guest_hostpack;
	return (p >= 0 && p < Profile::MAX_PACKS) ? p : (int)Todays_Packages.hipack;
}
static std::string bob_mp_unitname(int squadnum, int lw)
{
	if (!lw) { BritSquadron* s = Node_Data[SquadNum(squadnum)]; return (const char*)(LPCTSTR)s->FullName(); }
	Gruppen* s = Node_Data[SquadNum(squadnum)];
	return std::string((const char*)(LPCTSTR)s->ShortName()) + "/" + (const char*)(LPCTSTR)s->SubName();
}
static std::string bob_mp_callname(int squadnum, int lw)
{
	if (squadnum < (int)PT_BADMAX || squadnum >= (int)SQ_MAX) return std::string();
	CString cn;
	if (!lw) { BritSquadron* s = Node_Data[SquadNum(squadnum)]; cn = s->CallName(); }
	else { Gruppen* s = Node_Data[SquadNum(squadnum)]; cn = s->CallName(); }
	const char* c = (const char*)(LPCTSTR)cn;
	return std::string(c + strspn(c, " "));
}
static void bob_mp_holder(BobMpSeat& s)
{
	s.holder = -1;
	if (s.key_sq < 0) return;
	if (g_mpHeldSq == s.key_sq && g_mpHeldPos == s.key_pos) { s.state = 1; s.holder = _DPlay.mySlot; return; }
	for (int n = 0; n < MAXPLAYERS; n++) {
		if (n == _DPlay.mySlot || !DPlay::H2H_Player[n].dpid || DPlay::H2H_Player[n].status == DPlay::CPS_NONE) continue;
		if (BobH2HSq(DPlay::H2H_Player[n]) == s.key_sq && DPlay::H2H_Player[n].position == s.key_pos) { s.state = 2; s.holder = n; return; }
	}
}
static int bob_mp_key_side(int sq)
{
	if (sq < 0) return -1;
	if (sq < (int)PT_BADMAX) return sq >= (int)PT_GER_FLYABLE ? 1 : 0;
	return sq >= (int)SQ_LW_START ? 1 : 0;
}
static int bob_mp_player_side(int n)
{
	const int sq = BobH2HSq(DPlay::H2H_Player[n]);
	if (sq >= 0 && DPlay::H2H_Player[n].position >= 0) return bob_mp_key_side(sq);
	if (n == (int)_DPlay.mySlot) return _DPlay.Side ? 0 : 1;
	const ULong t = DPlay::H2H_Player[n].MyTeam;
	return t == DPlay::TS_BLUE ? 0 : t == DPlay::TS_RED ? 1 : -1;
}
extern "C" int bob_mp_seat_rule_ok(int slot, int sq, int pos, char* why, int whylen)
{
	if (why && whylen > 0) *why = 0;
	const int rule = RFullPanelDial::incomms ? bob_mp_side_rule() : 0;
	if (!rule || sq < 0 || pos < 0) return 1;
	static const char* sn[2] = {"RAF", "Luftwaffe"};
	const int side = bob_mp_key_side(sq);
	char w[200] = "";
	if (rule == 1 && pos > 0) snprintf(w, sizeof w, "One on One has one pilot a side");
	for (int n = 0; n < MAXPLAYERS && !w[0]; n++) {
		if (n == slot || !DPlay::H2H_Player[n].dpid || DPlay::H2H_Player[n].status == DPlay::CPS_NONE) continue;
		const bool seated = BobH2HSq(DPlay::H2H_Player[n]) >= 0 && DPlay::H2H_Player[n].position >= 0;
		if (!seated && n != 0) continue;
		const int os = bob_mp_player_side(n);
		if (os < 0 || side < 0) continue;
		if (rule == 1 && os == side)
			snprintf(w, sizeof w, "One on One: %s flies for the %s, so the other pilot flies for the %s", DPlay::H2H_Player[n].name, sn[os], sn[1 - os]);
		else if (rule == 2 && os != side)
			snprintf(w, sizeof w, "in this mission every pilot flies for the %s with %s", sn[os], DPlay::H2H_Player[n].name);
	}
	if (!w[0]) return 1;
	if (why && whylen > 0) snprintf(why, whylen, "%s", w);
	return 0;
}
static void bob_mp_seats_build(void)
{
	g_mpSeats.clear();
	const bool camp = Todays_Packages[0].packagestatus != Profile::PS_SPARE;
	const int maxk = FragScreenBody::FE_MAX_PILOTS - 1;
	if (!camp) {
		for (int side = 0; side < 2; side++) {
			std::vector<BobQmOpt> v; bob_mp_qm_opts(side, v);
			for (int o = 0; o < (int)v.size(); o++) {
				std::string unit;
				if (v[o].squadnum >= PT_BADMAX && v[o].squadnum < SQ_MAX) unit = bob_mp_unitname(v[o].squadnum, side);
				else unit = std::string(side ? "Gruppe " : "Squadron ") + std::to_string(o + 1);
				CString dt; dt.LoadString(v[o].descid);
				int n = v[o].totalac < maxk ? v[o].totalac : maxk;
				for (int k = 0; k < n; k++) {
					BobMpSeat s; s.side = side; s.pack = -1; s.sq = -1; s.opt = o; s.k = k; s.state = 0;
					bob_mp_qm_key(side, o, k, s.key_sq, s.key_pos);
					s.unit = unit; s.ac = (const char*)(LPCTSTR)RESLIST(MK_SPIT_A, v[o].qmtype); s.duty = (const char*)(LPCTSTR)dt;
					s.call = bob_mp_callname(v[o].squadnum, side);
					bob_mp_holder(s);
					char why[200];
					if (s.state == 0 && !bob_mp_seat_rule_ok((int)_DPlay.mySlot, s.key_sq, s.key_pos, why, sizeof why)) { s.state = 4; s.why = why; }
					g_mpSeats.push_back(s);
				}
			}
		}
		return;
	}
	const int hostflight = bob_mp_host_flight(), hostside = (int)bob_mp_pack_lw(hostflight);
	for (int side = 0; side < 2; side++)
		for (int p = 0; p < Profile::MAX_PACKS; p++) {
			if (Todays_Packages[p].packagestatus == Profile::PS_SPARE || (int)bob_mp_pack_lw(p) != side) continue;
			if (side != hostside && !bob_mp_packs_engaged(hostflight, p) && !getenv("BOB_MP_ANY_ACTION")) continue;
			int nsq = (int)(ULong)Todays_Packages[p].squadlist, opt = 0;
			std::string target = (const char*)(LPCTSTR)GetTargName(Todays_Packages[p].packagetarget[0].currentid);
			for (int j = 0; j < nsq; j++) {
				int st = (int)Todays_Packages[p][j].status;
				bool inwin = st > (int)Profile::PS_ACTIVE_MIN && st < (int)Profile::PS_REFUELLING;
				int myopt = opt;
				if (inwin) opt++;
				int sqn = (int)Todays_Packages[p][j].squadnum;
				if (!Todays_Packages[p][j].instance || !bob_mp_sq_human(sqn) || st >= (int)Profile::PS_REFUELLING) continue;
				BobMpSeat s; s.side = side; s.pack = p; s.sq = j; s.opt = myopt; s.k = 0; s.key_sq = -1; s.key_pos = -1;
				s.unit = bob_mp_unitname(sqn, side); s.ac = (const char*)(LPCTSTR)RESLIST(MK_SPIT_A, bob_squad_actype(sqn));
				s.call = bob_mp_callname(sqn, side);
				CString dt; dt.LoadString(IDS_L_AM_PATROL + Todays_Packages[p][j].method); s.duty = (const char*)(LPCTSTR)dt;
				s.target = target;
				if (!inwin) { s.state = 3; s.holder = -1; g_mpSeats.push_back(s); continue; }
				int n = Todays_Packages[p][j].numacleft; if (n > maxk) n = maxk;
				for (int k = 0; k < n; k++) {
					s.k = k; s.state = 0;
					bob_mp_camp_key(p, j, k, s.key_sq, s.key_pos);
					bob_mp_holder(s);
					if (s.state == 0 && _DPlay.Host && side != (Todays_Packages.localplayer == NAT_RAF ? 0 : 1) && !getenv("BOB_MP_HOST_ANYSIDE")) s.state = 4;
					g_mpSeats.push_back(s);
				}
			}
		}
}
static std::string bob_mp_seatname(int k) { return k == 0 ? std::string("Leader") : "No. " + std::to_string(k + 1); }
static std::string bob_mp_who(const BobMpSeat& s)
{
	switch (s.state) {
	case 0: return "free";
	case 1: return std::string("You (") + DPlay::H2H_Player[_DPlay.mySlot].name + ")";
	case 2: return DPlay::H2H_Player[s.holder].name;
	case 3: return "not yet (takes off later)";
	default: return s.why.empty() ? "free for a guest (you fly for your own side)" : "closed to you: " + s.why;
	}
}
extern "C" int bob_mp_old_pages(void) { const char* e = getenv("BOB_MP_OLD_PAGES"); return e && *e == '1'; }
static int g_mpFlyArmed = 0;
static std::string g_mpFlyNote;
static int g_mpLateTold = 0;
extern "C" int bob_mp_lobby_alive(void);
struct BobMpWho { int slot; std::string name, seat, ac, state; int side; bool ready; };
static const char* bob_mp_state_words(int st, bool seated)
{
	switch (st) {
	case DPlay::CPS_FRAG: return seated ? "ready" : "choosing a seat";
	case DPlay::CPS_READYROOM: return "on the way to the seat list";
	case DPlay::CPS_3D: case DPlay::CPS_GAMESTARTUP: return "flying";
	case DPlay::CPS_JOINING: case DPlay::CPS_RESYNCING: return "joining the flight";
	case DPlay::CPS_DEBRIEF: return "reading the debrief";
	case DPlay::CPS_MAP: return "on the campaign map";
	default: return "busy";
	}
}
static void bob_mp_expected(std::vector<std::string>& v)
{
	v.clear();
	const char* keys[2] = {"BOB_MP_EXPECT", "BOB_MP_EXPECT_NET"};
	for (int k = 0; k < 2; k++) {
		const char* e = getenv(keys[k]);
		if (!e) continue;
		std::string s = e, cur;
		for (size_t i = 0; i <= s.size(); i++) {
			if (i == s.size() || s[i] == ',') { size_t a = cur.find_first_not_of(' '), b = cur.find_last_not_of(' ');
				if (a != std::string::npos) v.push_back(cur.substr(a, b - a + 1)); cur.clear(); }
			else cur += s[i];
		}
	}
}
static void bob_mp_people(std::vector<BobMpWho>& v, std::vector<std::string>& missing)
{
	v.clear(); missing.clear();
	for (int n = 0; n < MAXPLAYERS; n++) {
		if (!DPlay::H2H_Player[n].dpid || DPlay::H2H_Player[n].status == DPlay::CPS_NONE) continue;
		BobMpWho w; w.slot = n; w.name = DPlay::H2H_Player[n].name; w.side = bob_mp_player_side(n);
		const bool seated = BobH2HSq(DPlay::H2H_Player[n]) >= 0 && DPlay::H2H_Player[n].position >= 0;
		for (size_t i = 0; i < g_mpSeats.size(); i++)
			if (g_mpSeats[i].holder == n && (g_mpSeats[i].state == 1 || g_mpSeats[i].state == 2)) { w.seat = g_mpSeats[i].unit + ", " + bob_mp_seatname(g_mpSeats[i].k); w.ac = g_mpSeats[i].ac; break; }
		if (w.seat.empty() && seated) w.seat = "a seat";
		w.state = bob_mp_state_words((int)DPlay::H2H_Player[n].status, seated);
		w.ready = DPlay::H2H_Player[n].status == DPlay::CPS_FRAG && seated;
		if (n == (int)_DPlay.mySlot) w.name += " (you)";
		v.push_back(w);
	}
	std::vector<std::string> exp; bob_mp_expected(exp);
	for (size_t i = 0; i < exp.size(); i++) {
		bool here = false;
		for (int n = 0; n < MAXPLAYERS && !here; n++)
			if (DPlay::H2H_Player[n].dpid && DPlay::H2H_Player[n].status != DPlay::CPS_NONE && !strcasecmp(DPlay::H2H_Player[n].name, exp[i].c_str())) here = true;
		if (!here) missing.push_back(exp[i]);
	}
	const char* ns = getenv("BOB_MP_SEATS");
	int want = (_DPlay.Host && ns) ? atoi(ns) : 0;
	if (exp.empty() && want > (int)v.size()) missing.push_back(std::to_string(want - (int)v.size()) + (want - (int)v.size() == 1 ? " more pilot" : " more pilots"));
}
static int bob_mp_all_ready(std::string& why, int& blocking)
{
	bob_mp_seats_build();
	std::vector<BobMpWho> v; std::vector<std::string> missing; bob_mp_people(v, missing);
	why.clear(); blocking = 0;
	for (size_t i = 0; i < v.size(); i++) {
		if (v[i].ready) continue;
		if (!why.empty()) why += "; ";
		why += v[i].name + ": " + (v[i].slot == (int)_DPlay.mySlot && v[i].state == std::string("choosing a seat") ? "no seat yet" : v[i].state);
		blocking = 1;
	}
	for (size_t i = 0; i < missing.size(); i++) { if (!why.empty()) why += "; "; why += missing[i] + ": not in the game yet"; }
	return why.empty() ? 1 : 0;
}
static int g_mpLateOnce = 0;
static int bob_mp_host_flying(void);
static void bob_mp_late_tick(void) { if (!bob_mp_host_flying()) g_mpLateOnce = 0; }
extern "C" int bob_mp_late_once(void) { if (!bob_mp_host_flying()) g_mpLateOnce = 0; if (g_mpLateOnce) return 0; g_mpLateOnce = 1; return 1; }
static int bob_mp_host_flying(void) { return !_DPlay.Host && (DPlay::H2H_Player[0].status == DPlay::CPS_3D || DPlay::H2H_Player[0].status == DPlay::CPS_GAMESTARTUP); }
static void bob_mp_chat_lines(std::vector<std::pair<std::string, std::string> >& out, int max)
{
	out.clear();
	_DPlay.ChatBuffer.SetTempCurr();
	int guard = 0;
	while (_DPlay.ChatBuffer.GetTemp() != _DPlay.ChatBuffer.GetNext() && guard++ < 1000) {
		out.push_back(std::make_pair(std::string(_DPlay.ChatBuffer.GetTemp()->name), std::string(_DPlay.ChatBuffer.GetTemp()->chat)));
		_DPlay.ChatBuffer.UpdateTemp();
	}
	if ((int)out.size() > max) out.erase(out.begin(), out.end() - max);
}
static void bob_mp_people_tabs(BobScrTbl& t)
{
	std::vector<BobMpWho> v; std::vector<std::string> missing; bob_mp_people(v, missing);
	std::vector<std::pair<std::string, std::string> > pc;
	pc.push_back(std::make_pair("player", "Player")); pc.push_back(std::make_pair("side", "Side"));
	pc.push_back(std::make_pair("aircraft", "Aircraft"));
	pc.push_back(std::make_pair("seat", "Seat")); pc.push_back(std::make_pair("state", "Ready?"));
	t.tab("Players", pc, std::vector<bool>(pc.size(), false));
	for (size_t i = 0; i < v.size(); i++) {
		std::vector<std::string> c;
		c.push_back(v[i].name + (v[i].slot == 0 ? ", host" : "")); c.push_back(v[i].side < 0 ? "-" : v[i].side ? "Luftwaffe" : "RAF");
		c.push_back(v[i].ac.empty() ? "-" : v[i].ac);
		c.push_back(v[i].seat.empty() ? "-" : v[i].seat); c.push_back(v[i].state);
		t.row(1000 + (long)i, c); bsRowActs(t, std::vector<std::string>());
	}
	for (size_t i = 0; i < missing.size(); i++) {
		std::vector<std::string> c; c.push_back(missing[i]); c.push_back("-"); c.push_back("-"); c.push_back("-"); c.push_back("not in the game yet");
		t.row(1100 + (long)i, c); bsRowActs(t, std::vector<std::string>());
	}
	std::vector<std::pair<std::string, std::string> > cl;
	cl.push_back(std::make_pair("from", "From")); cl.push_back(std::make_pair("text", "Message"));
	t.tab("Chat", cl, std::vector<bool>(cl.size(), false));
	std::vector<std::pair<std::string, std::string> > lines; bob_mp_chat_lines(lines, 60);
	for (size_t i = 0; i < lines.size(); i++) {
		std::vector<std::string> c; c.push_back(lines[i].first); c.push_back(lines[i].second);
		t.row(2000 + (long)i, c); bsRowActs(t, std::vector<std::string>());
	}
}
static void bob_mp_page_buttons(std::string& j, bool seats, bool mine)
{
	std::string b = ",\"buttons\":[";
	if (seats && _DPlay.Host) b += "{\"key\":\"flynow\"},";
	b += "{\"key\":\"chat\"},";
	if (seats && mine) b += "{\"key\":\"mine\"},{\"key\":\"unassign\"},";
	b += "{\"key\":\"leavegame\"}]";
	j.insert(j.size() - 1, b);
}
static std::string bob_mp_seats_json(void)
{
	bob_mp_seats_build();
	const bool camp = Todays_Packages[0].packagestatus != Profile::PS_SPARE;
	int mine = -1, nfree[2] = {0, 0}, nheld = 0;
	for (size_t i = 0; i < g_mpSeats.size(); i++) {
		if (g_mpSeats[i].state == 1) mine = (int)i;
		if (g_mpSeats[i].state == 0) nfree[g_mpSeats[i].side]++;
		if (g_mpSeats[i].state <= 2 && g_mpSeats[i].state >= 1) nheld++;
	}
	std::string intro;
	const bool newpages = !bob_mp_old_pages();
	if (newpages && bob_mp_host_flying()) {
		intro = "The host's flight has already started without you. Stay here: you fly with everyone in the host's next flight, which "
		        "starts from this list when the host presses Fly again. Or Leave the game. ";
		if (!g_mpLateTold) { g_mpLateTold = 1; fprintf(stderr, "[mp-seats] late: the host is flying; this guest waits for the next flight (told on the list)\n"); fflush(stderr); }
	} else if (!bob_mp_host_flying()) g_mpLateTold = 0;
	if (newpages && _DPlay.Host && !g_mpFlyNote.empty()) intro += g_mpFlyNote + " ";
	if (newpages && _DPlay.Host && g_mpFlyArmed) {
		std::string w; int bl = 0; bob_mp_all_ready(w, bl);
		intro += "Fly as soon as everyone is ready: waiting for " + w + ". ";
	}
	if (mine >= 0) intro += "Your seat: " + g_mpSeats[mine].unit + ", " + bob_mp_seatname(g_mpSeats[mine].k) + " (" + (g_mpSeats[mine].side ? "Luftwaffe" : "RAF") + "). ";
	else intro += "You have no seat yet. ";
	const int rule = camp ? 0 : bob_mp_side_rule();
	if (rule == 1) intro += "One on One: two pilots, one for the RAF and one for the Luftwaffe; take the free seat of the side nobody flies for. ";
	else if (rule == 2) intro += "Every pilot flies for the same side as the host, as one flight of up to four; take a free seat of that side. ";
	else
	intro += (camp && _DPlay.Host && !getenv("BOB_MP_HOST_ANYSIDE")) ? "Take any free seat of your side; the other side's seats are the guests'. "
	                                                                 : "Take any free seat, on either side. ";
	intro += _DPlay.Host ? "Press Fly when every player has a seat (the Players tab says who is ready)." : "The host starts the flight when every player has a seat.";
	extern const char* bob_mp_refused_note(void);
	if (_DPlay.Host && *bob_mp_refused_note()) intro += std::string(" ") + bob_mp_refused_note();
	if (camp) {
		const int hs = (int)bob_mp_pack_lw(bob_mp_host_flight());
		bool other = false;
		for (size_t i = 0; i < g_mpSeats.size(); i++) if (g_mpSeats[i].side != hs) other = true;
		if (!other) intro += std::string(" Nothing of the ") + (hs ? "RAF" : "Luftwaffe") + " meets the host's flight this time, so every seat is on the host's side.";
	}
	BobScrTbl t;
	std::string title = camp ? "Seats in today's battle" : "Seats in this quick mission";
	t.begin((mine >= 0 && g_mpSeats[mine].side) || (mine < 0 && !_DPlay.Side) ? "lw" : "raf", title.c_str(),
	        camp ? (const char*)(LPCTSTR)GetDateName((int)MMC.currdate, DATE_LONG) : "", intro.c_str(), false);
	std::vector<std::pair<std::string, std::string> > cols;
	cols.push_back(std::make_pair("side", "Side")); cols.push_back(std::make_pair("unit", "Unit"));
	cols.push_back(std::make_pair("aircraft", "Aircraft")); cols.push_back(std::make_pair("duty", "Duty"));
	if (camp) cols.push_back(std::make_pair("target", "Target"));
	if (newpages) cols.push_back(std::make_pair("callsign", "Callsign"));
	cols.push_back(std::make_pair("seat", "Seat")); cols.push_back(std::make_pair("pilot", "Pilot"));
	t.tab("Seats", cols, std::vector<bool>(cols.size(), false));
	int rows = 0;
	for (size_t i = 0; i < g_mpSeats.size() && rows < 400; i++, rows++) {
		const BobMpSeat& s = g_mpSeats[i];
		std::vector<std::string> c;
		c.push_back(s.side ? "Luftwaffe" : "RAF"); c.push_back(s.unit); c.push_back(s.ac); c.push_back(s.duty);
		if (camp) c.push_back(s.target);
		if (newpages) c.push_back(s.call.empty() ? "-" : s.call);
		c.push_back(s.state == 3 ? "-" : bob_mp_seatname(s.k)); c.push_back(bob_mp_who(s));
		t.row((long)i, c);
		std::vector<std::string> acts;
		if (s.state == 0) acts.push_back("take");
		if (s.state == 1) acts.push_back("leave");
		bsRowActs(t, acts);
	}
	if (newpages) bob_mp_people_tabs(t);
	std::string j = t.end();
	std::vector<std::pair<std::string, std::string> > a;
	a.push_back(std::make_pair("take", "Take this seat")); a.push_back(std::make_pair("leave", "Leave this seat"));
	bsActions(j, a);
	if (newpages) bob_mp_page_buttons(j, true, mine >= 0);
	else if (_DPlay.Host) j.insert(j.size() - 1, ",\"buttons\":[{\"key\":\"flynow\"}]");
	return j;
}
std::string bob_mp_lobby_json(const char* title, const char* intro)
{
	BobScrTbl t;
	t.begin(_DPlay.Side ? "raf" : "lw", title, "", intro, false);
	if (_DPlay.PlayerCreated) bob_mp_people_tabs(t);
	else {
		std::vector<std::pair<std::string, std::string> > pc; pc.push_back(std::make_pair("player", "Player")); pc.push_back(std::make_pair("state", "State"));
		t.tab("Players", pc, std::vector<bool>(pc.size(), false));
	}
	std::string j = t.end();
	bob_mp_page_buttons(j, false, false);
	return j;
}
static std::string g_mpSeatsLast;
static void bob_mp_seats_log(const std::string& j)
{
	if (j == g_mpSeatsLast) return;
	g_mpSeatsLast = j;
	int n[5] = {0, 0, 0, 0, 0}, sides[2] = {0, 0};
	for (size_t i = 0; i < g_mpSeats.size(); i++) { n[g_mpSeats[i].state]++; if (g_mpSeats[i].state != 3) sides[g_mpSeats[i].side]++; }
	fprintf(stderr, "[mp-seats] %d rows: RAF %d seats, Luftwaffe %d; free %d, mine %d, others' %d, not yet %d, closed %d\n",
	        (int)g_mpSeats.size(), sides[0], sides[1], n[0], n[1], n[2], n[3], n[4]);
	if (getenv("BOB_TRACE_MPSEATS")) {
		for (size_t i = 0; i < g_mpSeats.size(); i++) {
			const BobMpSeat& s = g_mpSeats[i];
			fprintf(stderr, "[mp-seats]   %3d %s pack=%d sq=%d opt=%d k=%d key=%d/%d %s | %s | %s | %s\n", (int)i, s.side ? "LW " : "RAF", s.pack, s.sq, s.opt, s.k,
			        s.key_sq, s.key_pos, s.unit.c_str(), s.ac.c_str(), s.target.c_str(), bob_mp_who(s).c_str());
		}
		const char* f = getenv("BOB_MP_SEATS_JSON");
		std::string fp = f ? f : "";
		if (!fp.empty() && fp[0] != '/' && getenv("BOB_PLAYER_DIR")) fp = std::string(getenv("BOB_PLAYER_DIR")) + "/" + fp;
		if (f && *f) {
			std::string line = "{\"id\":1,\"screen\":\"seats\",\"live\":true,\"data\":" + j + "}\n";
			int fd = ::open(fp.c_str(), O_WRONLY | O_CREAT | O_TRUNC, 0644);
			if (fd < 0 || ::write(fd, line.data(), line.size()) != (ssize_t)line.size()) fprintf(stderr, "[mp-seats] cannot write %s\n", fp.c_str());
			if (fd >= 0) ::close(fd);
		}
	}
	fflush(stderr);
}
extern "C" int bob_mp_on_commsfrag(void);
static int bobSeatsAlive(void) { return g_bobFragLive != NULL && bob_mp_on_commsfrag(); }
static int g_mpLastSq = -1, g_mpLastPos = -1, g_mpRetake = 0;
extern "C" void bob_mp_flight_starts(void)
{
	if (!RFullPanelDial::incomms) return;
	if (!strcmp(bob_scr_open_name(), "seats")) { bob_scr_withdraw_named("seats"); fprintf(stderr, "[mp-seats] the flight starts: the seat list closes\n"); fflush(stderr); }
	const int sq = BobH2HSq(DPlay::H2H_Player[_DPlay.mySlot]), pos = DPlay::H2H_Player[_DPlay.mySlot].position;
	if (sq >= 0 && pos >= 0) { g_mpLastSq = sq; g_mpLastPos = pos; }
	else if (g_mpHeldSq >= 0 && g_mpHeldPos >= 0) { g_mpLastSq = g_mpHeldSq; g_mpLastPos = g_mpHeldPos; }
	fprintf(stderr, "[mp-seats] the flight starts: the seat flown is %d/%d (taken again on the next flight's list)\n", g_mpLastSq, g_mpLastPos); fflush(stderr);
	g_mpHeldSq = -1; g_mpHeldPos = -1;
	g_mpRetake = !bob_mp_old_pages();
	g_mpFlyArmed = 0; g_mpFlyNote.clear();
}
static void bob_mp_retake_tick(BoBFrag* f)
{
	if (!g_mpRetake || g_mpLastSq < 0 || !f) return;
	static unsigned long t0 = 0, t = 0; const unsigned long now = timeGetTime();
	if (DPlay::H2H_Player[_DPlay.mySlot].status != DPlay::CPS_FRAG || Inst3d::InThe3D()) { t0 = 0; return; }
	if (!t0) t0 = now;
	if (now - t0 < 3000 || now - t < 2000) return;
	t = now;
	if (now - t0 > 20000) { g_mpRetake = 0; fprintf(stderr, "[mp-seats] seat of the last flight: no longer watched\n"); fflush(stderr); return; }
	if (BobH2HSq(DPlay::H2H_Player[_DPlay.mySlot]) >= 0 && DPlay::H2H_Player[_DPlay.mySlot].position >= 0 && g_mpHeldSq >= 0) return;
	fprintf(stderr, "[mp-seats] seat of the last flight %d/%d: this player is unseated (record %d/%d, held %d/%d)\n", g_mpLastSq, g_mpLastPos,
	        BobH2HSq(DPlay::H2H_Player[_DPlay.mySlot]), (int)DPlay::H2H_Player[_DPlay.mySlot].position, g_mpHeldSq, g_mpHeldPos); fflush(stderr);
	g_mpHeldSq = -1; g_mpHeldPos = -1;
	bob_mp_seats_build();
	if (g_mpSeats.empty()) return;
	for (size_t i = 0; i < g_mpSeats.size(); i++)
		if (g_mpSeats[i].key_sq == g_mpLastSq && g_mpSeats[i].key_pos == g_mpLastPos) {
			if (g_mpSeats[i].state == 0) f->BobMpSeatTake((int)i, "the seat of the last flight");
			else if (g_mpSeats[i].state != 1) { g_mpRetake = 0; fprintf(stderr, "[mp-seats] the seat of the last flight is %s: choose another\n", bob_mp_who(g_mpSeats[i]).c_str()); fflush(stderr); }
			return;
		}
	fprintf(stderr, "[mp-seats] the seat of the last flight (%d/%d) is not in this list: choose one\n", g_mpLastSq, g_mpLastPos); fflush(stderr);
	g_mpRetake = 0;
}
static std::string bobSeatsJson(void) { std::string j = bob_mp_seats_json(); bob_mp_seats_log(j); return j; }
static void bobSeatsClose(void)
{
	if (bob_mp_old_pages()) { fprintf(stderr, "[mp-seats] the player closed the seat list (the page's own list and pilot buttons stay)\n"); fflush(stderr); return; }
	g_mpSeatsReopen = 1;
	fprintf(stderr, "[mp-seats] the player closed the seat list: it opens again (Leave the game is the way out)\n"); fflush(stderr);
}
extern "C" void bob_mp_leave_game(const char* why);
static int bob_mp_press_fly(const char* how)
{
	g_mpFlyArmed = 0;
	g_mpFlyNote.clear();
	int r = bob_mp_frag_press_fly();
	const bool still = DPlay::H2H_Player[_DPlay.mySlot].status != DPlay::CPS_3D;
	fprintf(stderr, "[mp-seats] Fly (%s) -> the page's Fly item (%s)%s\n", how, r ? "pressed" : "not on the page",
	        r && still ? ": the flight did not start" : ""); fflush(stderr);
	if (r && still) g_mpFlyNote = "The flight did not start: a pilot did not answer in time (or has no seat). Press Fly again.";
	return r;
}
static int bobFlyAskAlive(void) { return bobSeatsAlive(); }
static void bobFlyAskOk(const char* a)
{
	fprintf(stderr, "[mp-seats] not everyone is ready: answer %s\n", a); fflush(stderr);
	if (!strcmp(a, "b0")) { g_mpFlyArmed = 1; g_mpFlyNote.clear(); }
	else if (!strcmp(a, "b1")) bob_mp_press_fly("without those not in the game yet");
}
static void bob_mp_host_fly(void)
{
	std::string why; int blocking = 0;
	if (bob_mp_old_pages() || bob_mp_all_ready(why, blocking)) { bob_mp_press_fly("everyone is ready"); return; }
	std::string q = "{\"side\":\""; q += _DPlay.Side ? "raf" : "lw"; q += "\",\"title\":\"Not everyone is ready\",\"text\":";
	std::string text = "Waiting for " + why + ".\n";
	text += blocking ? "The flight starts for every pilot in the game at once, so it waits for those who are here. "
	                   "Fly when everyone is ready starts it by itself as soon as they are."
	                 : "Fly without them starts now; they fly in your next flight when they arrive (they wait at the seat list).";
	bob_scr_str(q, text.c_str());
	q += ",\"buttons\":[{\"key\":\"b0\",\"label\":\"Fly when everyone is ready\"},";
	if (!blocking) q += "{\"key\":\"b1\",\"label\":\"Fly without them\"},";
	q += "{\"key\":\"b2\",\"label\":\"Back\"}]}";
	if (bob_scr_open("msgbox", q.c_str(), 0, blocking ? "b0,b2,esc" : "b0,b1,b2,esc", bobFlyAskOk, bobFlyAskAlive))
		fprintf(stderr, "[mp-seats] Fly: not everyone is ready (%s): asked\n", why.c_str());
	else { g_mpFlyArmed = 1; fprintf(stderr, "[mp-seats] Fly: not everyone is ready (%s): flies when they are\n", why.c_str()); }
	fflush(stderr);
}
static int bob_mp_test_tick(void)
{
	static BoBFrag* page = 0; static unsigned long t0 = 0; static int done = 0;
	if (!g_bobFragLive) return 0;
	const unsigned long now = timeGetTime();
	if (page != g_bobFragLive) { page = g_bobFragLive; t0 = now; done = 0; }
	const unsigned long s = (now - t0) / 1000;
	const char* e;
	if (!(done & 1) && (e = getenv("BOB_MP_TEST_CHAT_S")) && s >= (unsigned long)atol(e)) {
		done |= 1;
		const char* t = getenv("BOB_MP_TEST_CHAT"); char buf[64]; snprintf(buf, sizeof buf, "%s", t ? t : "Ready when you are");
		_DPlay.UISendDialogue(buf); _DPlay.AddChatMessageToBuffer((DPlay::H2H_Player + _DPlay.mySlot)->name, buf);
		fprintf(stderr, "[mp-test] chat sent: \"%s\"\n", buf); fflush(stderr);
	}
	if (!(done & 2) && _DPlay.Host && (e = getenv("BOB_MP_TEST_FLY_S")) && s >= (unsigned long)atol(e)) {
		done |= 2; fprintf(stderr, "[mp-test] the host's Fly on the seat list\n"); fflush(stderr);
		bob_mp_host_fly();
		return g_bobFragLive != page;
	}
	if (!(done & 4) && (e = getenv("BOB_MP_TEST_LEAVE_S")) && s >= (unsigned long)atol(e)) {
		done |= 4; fprintf(stderr, "[mp-test] Leave the game\n"); fflush(stderr);
		bob_mp_leave_game("the harness's Leave the game");
		return 1;
	}
	if ((e = getenv("BOB_MP_TEST_KILL_S")) && s >= (unsigned long)atol(e)) { fprintf(stderr, "[mp-test] the process ends now (SIGKILL)\n"); fflush(stderr); raise(SIGKILL); }
	return 0;
}
static int bob_mp_armed_tick(void)
{
	static int auto_once = 0;
	if (!auto_once && _DPlay.Host && g_bobFragLive && bob_mp_on_commsfrag() && getenv("BOB_MP_FLY_WHEN_READY") && *getenv("BOB_MP_FLY_WHEN_READY") == '1') {
		auto_once = 1; g_mpFlyArmed = 1;
		fprintf(stderr, "[mp-seats] BOB_MP_FLY_WHEN_READY: the first flight starts by itself when every pilot holds his seat\n"); fflush(stderr);
	}
	if (!g_mpFlyArmed || !_DPlay.Host || bob_scr_busy() && strcmp(bob_scr_open_name(), "seats")) return 0;
	std::string why; int bl = 0;
	if (!bob_mp_all_ready(why, bl)) return 0;
	return bob_mp_press_fly("everyone is ready now");
}
static int bobChatAlive(void) { return bobSeatsAlive() || bob_mp_lobby_alive(); }
static std::string bobChatJson(void)
{
	BobScrForm f;
	f.begin(_DPlay.Side ? "raf" : "lw", true, "", "Say something", "A or Enter starts typing; A or Enter again sends it to every player. Esc goes back.");
	f.section("Chat");
	f.text("chat", "Message", "", 60);
	return f.end();
}
static void bobChatEvent(void)
{
	if (bob_scr_event_str("kind") != "set" || bob_scr_event_str("key") != "chat") return;
	std::string v = bob_scr_event_str("value");
	if (!v.empty() && _DPlay.PlayerCreated) {
		char buf[64]; snprintf(buf, sizeof buf, "%s", v.c_str());
		_DPlay.UISendDialogue(buf);
		_DPlay.AddChatMessageToBuffer((DPlay::H2H_Player + _DPlay.mySlot)->name, buf);
		fprintf(stderr, "[mp-seats] chat sent: \"%s\"\n", buf); fflush(stderr);
	}
	bob_scr_withdraw_named("textentry");
}
static void bobChatClose(void) {}
static int bobLeaveAlive(void) { return _DPlay.PlayerCreated || bob_mp_lobby_alive(); }
static void bobLeaveOk(const char* a)
{
	if (strcmp(a, "b0")) { fprintf(stderr, "[mp-seats] leave: stays\n"); fflush(stderr); return; }
	bob_mp_leave_game("the player's Leave the game");
}
void bob_mp_page_button(const std::string& key)
{
	if (key == "chat") {
		if (bob_scr_open_live("textentry", bobChatJson(), bobChatClose, bobChatEvent, bobChatJson, bobChatAlive))
			{ fprintf(stderr, "[mp-seats] chat: the line is open\n"); fflush(stderr); }
	} else if (key == "leavegame") {
		std::string q = "{\"side\":\""; q += _DPlay.Side ? "raf" : "lw"; q += "\",\"title\":\"Leave the game\",\"text\":";
		bob_scr_str(q, _DPlay.Host ? "Leave this game? It ends for every player, and you go back to the launcher."
		                           : "Leave this game? You go back to the launcher; the others fly on.");
		q += ",\"buttons\":[{\"key\":\"b0\",\"label\":\"Leave the game\"},{\"key\":\"b1\",\"label\":\"Stay\"}]}";
		if (!bob_scr_open("msgbox", q.c_str(), 0, "b0,b1,esc", bobLeaveOk, bobLeaveAlive)) bob_mp_leave_game("Leave the game (no question)");
	} else if (key == "mine") {
		fprintf(stderr, "[mp-seats] Return to player: the screens put the cursor on this player's seat\n"); fflush(stderr);
		if (g_bobFragLive) g_bobFragLive->BobMpReturn();
	}
}
static void bobSeatsEvent(void)
{
	std::string kind = bob_scr_event_str("kind"), key = bob_scr_event_str("key");
	long id = bob_scr_event_int("id", -1);
	fprintf(stderr, "[mp-seats] event %s %s %ld\n", kind.c_str(), key.c_str(), id); fflush(stderr);
	if (!g_bobFragLive) return;
	if (kind == "action" && key == "take") g_bobFragLive->BobMpSeatTake((int)id, "the seat list");
	else if (kind == "action" && key == "leave") g_bobFragLive->BobMpLeaveSeat();
	else if (kind == "button" && key == "unassign") g_bobFragLive->BobMpLeaveSeat();
	else if (kind == "button" && key == "flynow" && _DPlay.Host) bob_mp_host_fly();
	else if (kind == "button") bob_mp_page_button(key);
}
void BoBFrag::BobMpSeatsOpen()
{
	std::string j = bob_mp_seats_json();
	bob_mp_seats_log(j);
	if (!bob_scr_listed("seats")) return;
	if (!strcmp(bob_scr_open_name(), "seats")) bob_scr_withdraw_named("seats");
	if (bob_scr_open_live("seats", j, bobSeatsClose, bobSeatsEvent, bobSeatsJson, bobSeatsAlive))
		fprintf(stderr, "[screens] seats: sent (%d seats, %d bytes)\n", (int)g_mpSeats.size(), (int)j.size());
	else if (!bob_mp_old_pages()) g_mpSeatsReopen = 1;
	fflush(stderr);
}
void BoBFrag::BobMpLeaveSeat()
{
	OnClickedUnassignflag();
	fprintf(stderr, "[mp-seats] left the seat\n"); fflush(stderr);
	bob_mp_seats_log(bob_mp_seats_json());
}
void BoBFrag::BobFillUnitList()
{
	CRListBox* rlistbox = GETDLGITEM(IDC_RLIST_UNITDETAILS);
	rlistbox->Clear();
	for (int c = 0; c < 4; c++) rlistbox->AddColumn(100);
	rlistbox->AddString(RESSTRING(UNIT), 0); rlistbox->AddString(RESSTRING(AIRCRAFT), 1);
	rlistbox->AddString(RESSTRING(DUTY), 2); rlistbox->AddString(RESSTRING(CALLSIGN), 3);
	const int side = GetSideAndSetFrag();
	int staffel = 0; Gruppen* prevst = 0;
	for (int i = 0; i < squadinfo.currfrag->maxsquadoption; i++) {
		CString name, ac, cn, dt;
		if (!side) { BritSquadron* s = Node_Data[squadinfo.currfrag->squadoptions[i].squadnum]; name = s->FullName(); ac = RESLIST(MK_SPIT_A, s->AcType()); cn = s->CallName(); }
		else {
			Gruppen* s = Node_Data[squadinfo.currfrag->squadoptions[i].squadnum];
			if (prevst == s) staffel++; else { prevst = s; staffel = 1; }
			name = s->ShortName() + "/" + s->SubName() + CSprintf(" (%i)", staffel + (s->gruppennum * 3));
			ac = RESLIST(MK_SPIT_A, s->AcType()); cn = s->CallName();
		}
		dt.LoadString(squadinfo.currfrag->squadoptions[i].somesortofduty);
		rlistbox->AddString(name, 0); rlistbox->AddString(ac, 1); rlistbox->AddString(dt, 2);
		rlistbox->AddString((LPCTSTR)cn + strspn((LPCTSTR)cn, " "), 3);
	}
	rlistbox->SetHilightRow(squadinfo.currfrag->currsquadoption + 1);
}
void BoBFrag::BobMpRefill()
{
	GetSideAndSetFrag();
	squadinfo.currfrag->currsquadoption = 0;
	if (Todays_Packages[0].packagestatus == Profile::PS_SPARE) FillSquadronsFromQM(); else FillSquadronsFromCamp();
	BobFillUnitList();
}
int BoBFrag::BobMpSeatTake(int id, const char* why)
{
	bob_mp_seats_build();
	if (id < 0 || id >= (int)g_mpSeats.size()) { fprintf(stderr, "[mp-seats] take %d (%s): no such seat\n", id, why); fflush(stderr); return 0; }
	const BobMpSeat s = g_mpSeats[id];
	if (s.state == 1) return 1;
	const bool tryclosed = s.state == 4 && !s.why.empty() && getenv("BOB_MP_SEAT_TRY_CLOSED") && !bob_mp_tried_closed;
	if (tryclosed) { bob_mp_tried_closed = 1; fprintf(stderr, "[mp-seats] take %d (%s): %s -- asking the host anyway (BOB_MP_SEAT_TRY_CLOSED)\n", id, why, bob_mp_who(s).c_str()); fflush(stderr); }
	if (s.state != 0 && !tryclosed) { fprintf(stderr, "[mp-seats] take %d (%s): %s\n", id, why, bob_mp_who(s).c_str()); fflush(stderr); return 0; }
	const bool camp = Todays_Packages[0].packagestatus != Profile::PS_SPARE;
	const int myside = GetSideAndSetFrag();
	const bool same = s.side == myside && (!camp || s.pack == (int)Todays_Packages.hipack);
	if (!same) {
		if (g_mpHeldSq != -1) OnClickedUnassignflag();
		_DPlay.Side = s.side ? FALSE : TRUE;
		DPlay::H2H_Player[_DPlay.mySlot].MyTeam = s.side ? DPlay::TS_RED : DPlay::TS_BLUE;
		DPlay::H2H_Player[_DPlay.mySlot].squadron = -1; DPlay::H2H_Player[_DPlay.mySlot].position = -1;
		_DPlay.SendMyPlayerInfo(false);
		if (camp) {
			Todays_Packages.localplayer = s.side ? NAT_LUF : NAT_RAF;
			Todays_Packages.hipack = (char)s.pack; Todays_Packages.hisquad = (char)s.sq;
			bob_mp_chosen_pack = s.pack; bob_mp_chosen_sq = s.sq;
		}
		BobMpRefill();
		if (squadinfo.currfrag->maxsquadoption != 0 && !camp) {
			std::vector<BobQmOpt> v; bob_mp_qm_opts(s.side, v);
			if ((int)v.size() != squadinfo.currfrag->maxsquadoption) fprintf(stderr, "[mp-seats] WARNING: the page lists %d units, the seat list %d\n", squadinfo.currfrag->maxsquadoption, (int)v.size());
		}
	}
	OnSelectRlistUnitdetails(s.opt + 1, 0);
	bob_mp_seat_taken = false;
	OnClickedPilot0(IDC_PILOT_0 + s.k);
	const bool ok = bob_mp_seat_taken && g_mpHeldSq == s.key_sq && g_mpHeldPos == s.key_pos;
	if (!ok && !bob_mp_seat_taken) {
		DPlay::H2H_Player[_DPlay.mySlot].squadron = -1; DPlay::H2H_Player[_DPlay.mySlot].position = -1;
		g_mpHeldSq = -1; g_mpHeldPos = -1;
	}
	fprintf(stderr, "[mp-seat] take %d (%s): %s %s, %s, %s%s -> %s (key %d/%d, held %d/%d)\n", id, why, s.side ? "Luftwaffe" : "RAF", s.unit.c_str(),
	        s.ac.c_str(), bob_mp_seatname(s.k).c_str(), same ? "" : (camp ? " (side and package changed)" : " (side changed)"),
	        ok ? "taken" : "refused", s.key_sq, s.key_pos, g_mpHeldSq, g_mpHeldPos);
	if (ok) fprintf(stderr, "[mp-seat] side=%s unit=%d seat=%d squadron=%d position=%d pack=%d\n", s.side ? "luftwaffe" : "raf", s.opt, s.k, s.key_sq, s.key_pos, s.pack);
	fflush(stderr);
	bob_mp_seats_log(bob_mp_seats_json());
	return ok ? 1 : 0;
}
int bob_mp_seat_spec_take(BoBFrag* f)
{
	const char* sp = getenv("BOB_MP_SEAT");
	if (!sp || !*sp) return -1;
	if (!strcmp(sp, "none")) return g_mpHeldSq != -1 ? 1 : 0;
	bob_mp_seats_build();
	int want = -1;
	if (!strncmp(sp, "id:", 3)) want = atoi(sp + 3);
	else if (!strcmp(sp, "own")) {
		const bool camp = Todays_Packages[0].packagestatus != Profile::PS_SPARE;
		const int hf = bob_mp_host_flight(), myside = !_DPlay.Side;
		for (size_t i = 0; i < g_mpSeats.size() && want < 0; i++)
			if (g_mpSeats[i].state == 0 && (camp ? g_mpSeats[i].pack == hf : g_mpSeats[i].side == myside)) want = (int)i;
	}
	else {
		int side = !strncmp(sp, "lw", 2) || !strncmp(sp, "luftwaffe", 9) ? 1 : 0;
		const char* c = strchr(sp, ':');
		bool other = c && !strcmp(c + 1, "otherpack");
		int unit = (c && !other) ? atoi(c + 1) : -1;
		int hostpack = _DPlay.Host ? (int)Todays_Packages.hipack : bob_mpcamp_guest_hostpack;
		int u = -1, lastkey = -999999;
		for (size_t i = 0; i < g_mpSeats.size() && want < 0; i++) {
			const BobMpSeat& s = g_mpSeats[i];
			if (s.side != side) continue;
			int ukey = s.pack * 1000 + s.sq * 10 + s.opt * 100000;
			if (ukey != lastkey) { lastkey = ukey; u++; }
			if (s.state != 0 && !(s.state == 4 && !s.why.empty() && getenv("BOB_MP_SEAT_TRY_CLOSED") && !bob_mp_tried_closed)) continue;
			if (other && s.pack == hostpack) continue;
			if (unit >= 0 && u != unit) continue;
			want = (int)i;
		}
	}
	if (want < 0 && bob_mp_side_rule()) {
		for (size_t i = 0; i < g_mpSeats.size() && want < 0; i++) if (g_mpSeats[i].state == 0) want = (int)i;
		if (want >= 0) { fprintf(stderr, "[mp-seat] BOB_MP_SEAT=%s: no seat there under this mission's side rule; seat %d instead\n", sp, want); fflush(stderr); }
	}
	if (want < 0) return 0;
	return f->BobMpSeatTake(want, "BOB_MP_SEAT");
}
int bob_mp_rule_seat_take(BoBFrag* f)
{
	if (!bob_mp_side_rule()) return -1;
	bob_mp_seats_build();
	for (size_t i = 0; i < g_mpSeats.size(); i++)
		if (g_mpSeats[i].state == 0) return f->BobMpSeatTake((int)i, "the side rule");
	return 0;
}
#endif
