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
#include "MIG.H"
#include "LOCKER.H"
#include "VISITORS.H"
#include "RRADIO.H"
#include "WINMOVE.H"


#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

CLockerRoom::CLockerRoom(CWnd* pParent )
	: RowanDialog(CLockerRoom::IDD, pParent)
{
	currquickmiss = 0;
}


void CLockerRoom::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_NAME,m_IDC_NAME);
	DDX_Control(pDX,IDC_RSTATICCTRL3,m_IDC_RSTATICCTRL3);
	DDX_Control(pDX,IDC_GAME_TITLE,m_IDC_GAME_TITLE);
	DDX_Control(pDX,IDC_RSTATICCTRL4,m_IDC_RSTATICCTRL4);
	DDX_Control(pDX,IDC_RSTATICCTRL24,m_IDC_RSTATICCTRL24);
	DDX_Control(pDX,IDC_RSTATICCTRL6,m_IDC_RSTATICCTRL6);
	DDX_Control(pDX,IDC_RRADIO_GAMETYPE,m_IDC_RRADIO_GAMETYPE);
	DDX_Control(pDX,IDC_RRADIO_SELECTSIDE,m_IDC_RRADIO_SELECTSIDE);
	DDX_Control(pDX,IDC_RSTATICCTRL7,m_IDC_RSTATICCTRL7);
	DDX_Control(pDX,IDC_PLAYERCHAT,m_IDC_PLAYERCHAT);
	DDX_Control(pDX,IDC_RSTATICCTRL26,m_IDC_RSTATICCTRL26);
	DDX_Control(pDX,IDC_GRPDESC,m_IDC_GRPDESC);
	DDX_Control(pDX,IDC_PILOTEDFLAG,m_IDC_PILOTEDFLAG);
	DDX_Control(pDX,IDC_GAME_TITLECOMBO,m_IDC_GAME_TITLECOMBO);
	DDX_Control(pDX,IDC_DATARATE,m_IDC_DATARATE);
	DDX_Control(pDX,IDC_SCENARIO,m_IDC_SCENARIO);

}


BEGIN_MESSAGE_MAP(CLockerRoom, CDialog)
	ON_WM_CLOSE()
	ON_WM_DESTROY()
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(CLockerRoom, CDialog)
	ON_EVENT(CLockerRoom, IDC_RRADIO_GAMETYPE, 1 , OnSelectedRradioGametype, VTS_I4)
	ON_EVENT(CLockerRoom, IDC_PILOTEDFLAG, 1 , OnClickedPilotedflag, VTS_NONE)
	ON_EVENT(CLockerRoom, IDC_NAME, 2 , OnTextChangedName, VTS_I4)
	ON_EVENT(CLockerRoom, IDC_GAME_TITLE, 2 , OnTextChangedGameTitle, VTS_I4)
	ON_EVENT(CLockerRoom, IDC_PLAYERCHAT, 2 , OnTextChangedPlayerchat, VTS_I4)
END_EVENTSINK_MAP()

void CLockerRoom::OnClickedVisitors() 
{
	RDialog::MakeTopDialog(CRect(50,50,0,0),
								DialBox(FIL_VISITORS,new CVisitorsBook)
							);		
}

void CLockerRoom::RedrawSide()
{
	CRRadio* pradio;
	pradio=GETDLGITEM(IDC_RRADIO_SELECTSIDE);

	if (_DPlay.GameType == DPlay::DEATHMATCH)
		pradio->ShowWindow(SW_HIDE);
	else
		pradio->ShowWindow(SW_SHOW);

}
void CLockerRoom::RedrawCombo()
{
	CRStatic* s=GETDLGITEM(IDC_SCENARIO);
	CRCombo* combo;
	combo=GETDLGITEM(IDC_GAME_TITLECOMBO);
	if (_DPlay.GameType == DPlay::COMMSQUICKMISSION)
	{
		combo->ShowWindow(SW_HIDE);
		s->ShowWindow(SW_HIDE);
	}else 
	{
		combo->ShowWindow(SW_SHOW);
		s->ShowWindow(SW_SHOW);
		combo->Clear();
		if (_DPlay.GameType == DPlay::DEATHMATCH)
		{
			combo->RESCOMBO(DEATHMATCH0,8)->SetIndex(currquickmiss);
		}else if (_DPlay.GameType == DPlay::TEAMPLAY)
		{
			combo->RESCOMBO(TEAMPLAY0,8)->SetIndex(currquickmiss);
		}else
		{
			combo->RESCOMBO(SCAMPAIGNSELECT1,5)->SetIndex(currquickmiss);
		}
	}

	if (_DPlay.UIPlayerType==DPlay::PLAYER_GUEST)
		combo->SetEnabled(false);

}

#if defined(BOB_LINUX)
extern "C" int bob_mp_game(int* index);
extern "C" int bob_mp_side(void);
static int bob_mp_locker_applied = 0;
extern "C" int bob_mp_matches_old(void);
static int bob_locker_button_type(long b) { return bob_mp_matches_old() ? (int)b : (int)DPlay::COMMSQUICKMISSION + (int)b; }
static int bob_locker_type_button(int t) { return bob_mp_matches_old() ? t : (t >= (int)DPlay::COMMSQUICKMISSION ? t - (int)DPlay::COMMSQUICKMISSION : 0); }
#endif
BOOL CLockerRoom::OnInitDialog() 
{
	CDialog::OnInitDialog();
	CRRadio* pradio;
	CString string;
	CREdit*	editbox;

	if (_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
	{
		_DPlay.GameType=DPlay::DEATHMATCH;
#if defined(BOB_LINUX)
		if (!bob_mp_matches_old()) _DPlay.GameType=DPlay::COMMSQUICKMISSION;
		if (!bob_mp_locker_applied)
		{
			int gi = 0, gt = bob_mp_game(&gi);
			if (gt >= 0)
			{
				_DPlay.GameType = (DPlay::GameTypes)gt;
				currquickmiss = (char)gi;
				bob_mp_locker_applied = 1;
				fprintf(stderr, "[mp-auto] Locker Room: game type %d, list index %d (BOB_MP_GAME)\n", gt, gi); fflush(stderr);
			}
		}
#endif
	}

	pradio=GETDLGITEM(IDC_RRADIO_GAMETYPE);




	if (_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
	{
#if defined(BOB_LINUX)
		if (bob_mp_matches_old())
#endif
		{
		string.LoadString(IDS_DEATHMATCH);
		pradio->AddButton(string);
		string.LoadString(IDS_TEAMPLAY);
		pradio->AddButton(string);
		}
		string.LoadString(IDS_QUICKMISSIONCOMM);
		pradio->AddButton(string);
#if defined(BOB_LINUX)
		if (!getenv("BOB_NO_COMMSCAMPAIGN"))
		{
			string.LoadString(0xEF10);
			pradio->AddButton(string);
		}
#endif

		pradio=GETDLGITEM(IDC_RRADIO_SELECTSIDE);
		pradio->AddButton(RESSTRING(RED));
		pradio->AddButton(RESSTRING(UN));
#if defined(BOB_LINUX)
		if (bob_mp_locker_applied == 1)
		{
			bob_mp_locker_applied = 2;
			GETDLGITEM(IDC_RRADIO_GAMETYPE)->SetCurrentSelection(bob_locker_type_button((int)_DPlay.GameType));
			if (bob_mp_side() >= 0) pradio->SetCurrentSelection(bob_mp_side());
		}
#endif


	}
	else
	{
		switch (_DPlay.GameType)
		{
		case DPlay::DEATHMATCH:
			string.LoadString(IDS_DEATHMATCH);
			pradio->AddButton(string);
			break;

		case DPlay::TEAMPLAY:
			string.LoadString(IDS_TEAMPLAY);
			pradio->AddButton(string);
			break;

		case DPlay::COMMSQUICKMISSION:
			string.LoadString(IDS_QUICKMISSIONCOMM);
			pradio->AddButton(string);
			break;
#if defined(BOB_LINUX)
		case DPlay::COMMSCAMPAIGN:
			string.LoadString(0xEF10);
			pradio->AddButton(string);
			break;
#endif

		default :
			_DPlay.GameType=DPlay::DEATHMATCH;
			break;
		}

		currquickmiss=_DPlay.GameIndex;

		if (_DPlay.GameType!=DPlay::DEATHMATCH)
		{
			pradio=GETDLGITEM(IDC_RRADIO_SELECTSIDE);
			pradio->AddButton(RESSTRING(RED));
			pradio->AddButton(RESSTRING(UN));
#if defined(BOB_LINUX)
			if (bob_mp_side() >= 0)
			{
				pradio->SetCurrentSelection(bob_mp_side());
				fprintf(stderr, "[mp-auto] Locker Room: guest side %s (BOB_MP_SIDE)\n", bob_mp_side() ? "Luftwaffe" : "RAF"); fflush(stderr);
			}
#endif
		}
	}
	CRCombo* combo;
	combo=GETDLGITEM(IDC_DATARATE);
	int index;

	index = 3 - _DPlay.RateDivider;
	if (index < 0)
		index = 0;
	if (index > 2)
		index = 2;
	combo->RESCOMBO(LMH_LOW,3)->SetIndex(index);

	if (_DPlay.UIPlayerType==DPlay::PLAYER_GUEST)
		combo->SetEnabled(false);


	RedrawSide();
	RedrawCombo();
	FullPanel()->ResetLoadGameOption();

	
	CRStatic* s=GETDLGITEM(IDC_GRPDESC);
	CRButton*  b=GETDLGITEM(IDC_PILOTEDFLAG);
	editbox=GetDlgItem(IDC_GAME_TITLE);

	if (_DPlay.UIPlayerType==DPlay::PLAYER_GUEST)
	{
		s->ShowWindow(SW_SHOW);
		b->ShowWindow(SW_SHOW);
		editbox->SetEnabled(false);
	}else
	{
		if (_DPlay.Lobbied)
			editbox->SetEnabled(false);
		else
			editbox->SetEnabled(true);
		s->ShowWindow(SW_HIDE);
		b->ShowWindow(SW_HIDE);
	}

	if (_DPlay.UIPlayerType==DPlay::PLAYER_HOST && !_DPlay.Lobbied)
	{
		strcpy(_DPlay.SessionName,"BoB");
	}

	if (_DPlay.SessionName[0])
	{
		editbox=GETDLGITEM(IDC_GAME_TITLE);
		editbox->SetCaption("\b\t\n\v");
		editbox->SetCaption(_DPlay.SessionName);
	}

	strcpy(_DPlay.PlayerName,Save_Data.CommsPlayerName);
	if (_DPlay.PlayerName[0])
	{
		editbox=GETDLGITEM(IDC_NAME);
		editbox->SetCaption("\b\t\n\v");
		editbox->SetCaption(_DPlay.PlayerName);
	}
	GETDLGITEM(IDC_PLAYERCHAT)->SetCaption("\b\t\n\v");

	return TRUE;
}

void CLockerRoom::OnClose() 
{
	
	CDialog::OnClose();

}
void CLockerRoom::UpDateDPlay()
{																			   
	CRRadio* radiobox;
	int selection;


	CREdit* editbox;
	CString	buffer;

	editbox=GETDLGITEM(IDC_NAME);
	buffer = editbox->GetCaption();
	if (buffer.GetLength() <= (PLAYERNAMELEN - 1))
	{
		strcpy(_DPlay.PlayerName,buffer);
		strcpy(MMC.PlayerName,buffer);
		strcpy(Save_Data.CommsPlayerName,buffer);
	}	
	editbox=GETDLGITEM(IDC_GAME_TITLE);
	buffer = editbox->GetCaption();
	if (buffer.GetLength() <= (SESSIONNAMELEN - 1))
		strcpy(_DPlay.SessionName,buffer);

	editbox=GETDLGITEM(IDC_PLAYERCHAT);
	buffer = editbox->GetCaption();
	if (buffer.GetLength() <= (PASSWORDNAMELEN - 1))
		strcpy(_DPlay.Password,buffer);
	else
	{
		strncpy(_DPlay.Password,buffer,10);
		_DPlay.Password[10]='\0';
	}
#if defined(BOB_LINUX)
	if (getenv("BOB_MP_PASSWORD")) { strncpy(_DPlay.Password,getenv("BOB_MP_PASSWORD"),10); _DPlay.Password[10]='\0'; }
	if (_DPlay.Password[0]) { setenv("BOB_NET_PASSWORD", _DPlay.Password, 1); _DPlay.Password[0] = '\0'; }
#endif

	CRCombo* combo;
	combo=GETDLGITEM(IDC_GAME_TITLECOMBO);
	int index = combo->GetIndex();
	if (_DPlay.GameType == DPlay::DEATHMATCH)
	{
		strncpy(_DPlay.GameName,RESLIST(DEATHMATCH0, index),59);
		_DPlay.GameName[59]=NULL;
		CSQuick1::quickdef.MakeDeathMatchMission(index);
	}
	else if (_DPlay.GameType == DPlay::TEAMPLAY)
	{
		strncpy(_DPlay.GameName,RESLIST(TEAMPLAY0, index),59);
		_DPlay.GameName[59]=NULL;
		CSQuick1::quickdef.MakeTeamPlayMission(index);

	}

	radiobox=GETDLGITEM(IDC_RRADIO_SELECTSIDE);
	selection=radiobox->GetCurrentSelection();

	switch (selection)
	{
	case 0:
		_DPlay.Side=TRUE;
		break;

	case 1:
		_DPlay.Side=FALSE;
		break;

	default:   
		_DPlay.Side=TRUE;
		break;

	}

	_DPlay.SideSelected=true;

	if (_DPlay.GameType==DPlay::DEATHMATCH)
		_DPlay.Side=TRUE;

	_DPlay.GameIndex=index;

	combo=GETDLGITEM(IDC_DATARATE);
	index = combo->GetIndex();

	_DPlay.RateDivider=3-index;

	if (_DPlay.RateDivider<1)
		_DPlay.RateDivider=1;
	else if (_DPlay.RateDivider>3)
		_DPlay.RateDivider=3;
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_DPLAY"))
		fprintf(stderr,"[mp] UpDateDPlay: player=\"%s\" session=\"%s\" GameType=%d GameIndex=%d Side=%d currmissnum=0x%x RateDivider=%d\n",
			_DPlay.PlayerName,_DPlay.SessionName,(int)_DPlay.GameType,(int)_DPlay.GameIndex,(int)_DPlay.Side,
			(unsigned)CSQuick1::quickdef.currmissnum,(int)_DPlay.RateDivider), fflush(stderr);
#endif
}

void CLockerRoom::OnDestroy() 
{
	UpDateDPlay();

	CDialog::OnDestroy();

}

void CLockerRoom::OnSelectedRradioGametype(long ButtonNum) 
{
	if (_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
	{
#if defined(BOB_LINUX)
		_DPlay.GameType = (DPlay::GameTypes)bob_locker_button_type(ButtonNum);
#else
		_DPlay.GameType = (DPlay::GameTypes)ButtonNum;	
#endif
		RedrawSide();
		RedrawCombo();
		FullPanel()->ResetLoadGameOption();
	}
}

void CLockerRoom::OnClickedPilotedflag() 
{
	UpDateDPlay();
		Bool res;

	if (_DPlay.UIPlayerType==DPlay::PLAYER_GUEST)
	{	 
		_DPlay.SendUpdateToVisitorsBook(&_DPlay.PlayerName[0],FALSE);
	}


	
}

void CLockerRoom::OnTextChangedName(LPTSTR text) 
{
	trunc(text,PLAYERNAMELEN - 1);	
	
}

void CLockerRoom::OnTextChangedGameTitle(LPTSTR text) 
{
	trunc(text,SESSIONNAMELEN - 1);	
	
}

void CLockerRoom::OnTextChangedPlayerchat(LPTSTR text) 
{
	 	trunc(text,PASSWORDNAMELEN -1);
}
