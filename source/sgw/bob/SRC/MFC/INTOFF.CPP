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
#include "INTOFF.H"
#if defined(BOB_LINUX)
#include "bob_screens.h"
#endif

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

 RDialog*	InterceptOffered::Make(int pack,int raid)
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_D_BLANK,new InterceptOffered(pack,raid))
			);
}


InterceptOffered::InterceptOffered(int pack,int raid, CWnd* pParent )
	: RowanDialog(InterceptOffered::IDD, pParent)
{
	p = pack;
	rd = raid;
	currreoffer=0,maxreoffer=0;

}


void InterceptOffered::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RSTATICINTERCEPTOFFERED, m_IDC_RSTATICINTERCEPTOFFERED);
	DDX_Control(pDX, IDC_DONTSHOW, m_IDC_DONTSHOW);
	DDX_Control(pDX, IDC_OK, m_IDC_OK);
}


BEGIN_MESSAGE_MAP(InterceptOffered, CDialog)
	ON_WM_DESTROY()
	ON_WM_TIMER()
END_MESSAGE_MAP()

void InterceptOffered::RefreshData(int childnum)
{
	if (childnum != -2)
	{
		int newp=childnum>>16;
		int newr=childnum&0xffff;
		if (maxreoffer==MAX_REOFFERS)
		 	RAFDirectivesResults::InterceptSanctioned(newp,newr);
		else
		{
			ReOffers[maxreoffer][0]=newp;
			ReOffers[maxreoffer][1]=newr;
			maxreoffer++;
			InitDialog();
#if defined(BOB_LINUX)
			BobScrOpen();
#endif



		}

	}
}

#if defined(BOB_LINUX)
static InterceptOffered* g_bobOffer = NULL;
static int g_bobOfferScrRe = -1;
static int bobOfferScrAlive(void) { return g_bobOffer != NULL && g_bobOffer->currreoffer == g_bobOfferScrRe; }
static void bobOfferScrOk(const char* action) { if (g_bobOffer && g_bobOffer->currreoffer == g_bobOfferScrRe) g_bobOffer->BobScrReply(action); else { fprintf(stderr, "[screens] intercept: reply ignored, the offer was left\n"); fflush(stderr); } }

void InterceptOffered::BobScrOpen()
{
	if (!bob_scr_wanted()) return;
	bob_scr_withdraw_named("intercept");
	Profile& pk = Todays_Packages.pack[p];
	std::string text, raid;
	if (!pk.raidnumentries)
		text = std::string((const char*)(LPCTSTR)RESSTRING(RAID)) + ": " + (const char*)(LPCTSTR)RESSTRING(INTERCEPTMSG);
	else {
		raid = (const char*)(LPCTSTR)CSprintf("%03i", (int)pk.raidnumentries[rd].raidnum);
		text = std::string((const char*)(LPCTSTR)RESSTRING(RAID)) + " " + raid + ": " + (const char*)(LPCTSTR)RESSTRING(INTERCEPTMSG);
	}
	int cd = countdown < 0 ? 0 : (countdown > 600 ? 600 : countdown);
	std::string d = "{\"raid\":"; bob_scr_str(d, raid.c_str());
	d += ",\"n\":" + std::to_string(currreoffer + 1) + ",\"of\":" + std::to_string(maxreoffer + 1);
	d += ",\"text\":"; bob_scr_str(d, text.c_str());
	d += ",\"countdown\":" + std::to_string(cd) + ",\"dontshow\":" + (MMC.autoscramble ? "true" : "false") + "}";
	g_bobOfferScrRe = currreoffer;
	if (bob_scr_open("intercept", d.c_str(), bob_scr_timeout_env(cd + 5), "ok,fly,task,decline", bobOfferScrOk, bobOfferScrAlive))
		fprintf(stderr, "[screens] intercept: offer %d of %d, %d s left\n", currreoffer + 1, maxreoffer + 1, cd);
}

void InterceptOffered::BobScrReply(const char* action)
{
	int ds = bob_scr_reply_bool("dontshow", MMC.autoscramble ? 1 : 0);
	if ((ds != 0) != (MMC.autoscramble != 0)) OnClickedDontshow();
	fprintf(stderr, "[screens] intercept: %s dontshow=%d -> %s\n", action, (int)(MMC.autoscramble ? 1 : 0),
		!strcmp(action, "ok") ? "OnClickedOk" : !strcmp(action, "fly") ? "OnClickedFly" : !strcmp(action, "task") ? "OnClickedTask" : "OnClickedCancel");
	fflush(stderr);
	if (!strcmp(action, "ok")) OnClickedOk();
	else if (!strcmp(action, "fly")) OnClickedFly();
	else if (!strcmp(action, "task")) OnClickedTask();
	else OnClickedCancel();
}
#endif
BOOL InterceptOffered::OnInitDialog() 
{
	countdown=60;
#if defined(BOB_LINUX)
	g_bobOffer=this;
#endif
	CDialog::OnInitDialog();
	InitDialog();
#if defined(BOB_LINUX)
	BobScrOpen();
#endif
	return TRUE;

}

void InterceptOffered::OnOK()
{
 	RAFDirectivesResults::InterceptSanctioned(p,rd);

	CloseOrRedo();
}

void InterceptOffered::CloseOrRedo()
{
	if (currreoffer!=maxreoffer)
	{
		if (MMC.autoscramble)
		{
			while (currreoffer!=maxreoffer)
			{
			 	RAFDirectivesResults::InterceptSanctioned(ReOffers[currreoffer][0],ReOffers[currreoffer][1]);
				currreoffer++;
			}

			OnCancel();

		}
		else
		{
		 	p = ReOffers[currreoffer][0];
			rd = ReOffers[currreoffer][1];
			currreoffer++;
			if (countdown<10)
				countdown=10;
			else
				countdown=60;
			InitDialog();
#if defined(BOB_LINUX)
			BobScrOpen();
#endif
		}


	}
	else
		OnCancel();
}

#if defined(BOB_LINUX)
static bool bobOfferScaffold() { static int s = -1; if (s < 0) s = getenv("BOB_MAP_TIMER") ? 1 : 0; return s != 0; }
extern "C" void bob_offer_map_tick(void) { if (g_bobOffer && bobOfferScaffold()) g_bobOffer->BobMapTick(); }
void InterceptOffered::BobMapTick()
{
	if (MMC.accelrates[MMC.ACCEL_DIALOGSPEED]<MMC.curraccelrate)
		countdown-=MMC.accelrates[MMC.ACCEL_DIALOGSPEED];
	else
		countdown-=MMC.curraccelrate;
	if (countdown<=0)
	{
		bob_scr_close_reason("timeout");
		OnOK();
	}
	else
		GETDLGITEM(IDC_OK)->SetString(CSprintf("%s: %i",(LPCTSTR)RESSTRING(OK),countdown));
}
#endif

void InterceptOffered::InitDialog() 
{
 	maptimer=SetTimer(DPlay::TIMER_MAP,1000,NULL);

	CRStatic*   s;

	Profile& pk = Todays_Packages.pack[p];

	CRButton* b;
	b = GETDLGITEM(IDC_DONTSHOW);
	b->SetPressed(MMC.autoscramble);


	s=GETDLGITEM(IDC_RSTATICINTERCEPTOFFERED);
#if BOB_LINUX
	if (!pk.raidnumentries && !getenv("BOB_NO_RAIDNUM_GUARD"))
	{
		fprintf(stderr, "[raidnum] InterceptOffered(pack=%d): no raidnumentries -- offering without a raid number\n", (int)p);
		s->SetString(CSprintf("%s: %s", (LPCTSTR)RESSTRING(RAID), (LPCTSTR)RESSTRING(INTERCEPTMSG)));
		return;
	}
#endif
	
	if (maxreoffer)
		s->SetString(
			CSprintf("%s %03i (%i/%i): %s", 
			(LPCTSTR)RESSTRING(RAID),pk.raidnumentries[rd].raidnum,currreoffer+1,maxreoffer+1,(LPCTSTR)RESSTRING(INTERCEPTMSG)));
	else
		s->SetString(
			CSprintf("%s %03i: %s", 
			(LPCTSTR)RESSTRING(RAID),pk.raidnumentries[rd].raidnum, (LPCTSTR)RESSTRING(INTERCEPTMSG)));
	
}

BEGIN_EVENTSINK_MAP(InterceptOffered, CDialog)
	ON_EVENT(InterceptOffered, IDC_DONTSHOW, 1 , OnClickedDontshow, VTS_NONE)
	ON_EVENT(InterceptOffered, IDC_FLY, 1 , OnClickedFly, VTS_NONE)
	ON_EVENT(InterceptOffered, IDC_OK, 1 , OnClickedOk, VTS_NONE)
	ON_EVENT(InterceptOffered, IDC_CANCEL, 1 , OnClickedCancel, VTS_NONE)
	ON_EVENT(InterceptOffered, IDC_TASK, 1 , OnClickedTask, VTS_NONE)
END_EVENTSINK_MAP()

void InterceptOffered::OnClickedDontshow() 
{
	if (MMC.autoscramble)
		MMC.autoscramble = false;
	else
		MMC.autoscramble = true;
}	


void InterceptOffered::OnClickedFly() 
{
	int packnum;
	packnum =  RAFDirectivesResults::InterceptSanctioned(p,rd);
	if (packnum >= 0)
	{
	 	Profile& pk = Todays_Packages.pack[packnum];
		MMC.fav.forcesquadron = pk[0].squadnum;
	}

	CloseOrRedo();
	
}

void InterceptOffered::OnClickedOk() 
{
	OnOK();
	
}

void InterceptOffered::OnClickedCancel() 
{
	CloseOrRedo();
	
}
void InterceptOffered::OnClickedTask() 
{
#ifndef	BOB_DEMO_VER

 	int packnum =  RAFDirectivesResults::InterceptSanctioned(p,rd);
	RDialog::m_pView->SetHiLightInfo(packnum, 0,UID_Null);

	TitleBarPtr().OpenRAFTask();	

#endif
	CloseOrRedo();

}

void InterceptOffered::OnDestroy() 
{
#if defined(BOB_LINUX)
	if (g_bobOffer==this) g_bobOffer=NULL;
#endif
	KillTimer(maptimer);
	CDialog::OnDestroy();
	
}

void InterceptOffered::OnTimer(UINT nIDEvent) 
{
	
	CDialog::OnTimer(nIDEvent);
#if defined(BOB_LINUX)
	if (RDialog::m_pView && RDialog::m_pView->m_currentpage != 0 && !getenv("BOB_MP2_OFFERRUNS"))
		return;
	if (bobOfferScaffold())
		return;
#endif
	if (MMC.accelrates[MMC.ACCEL_DIALOGSPEED]<MMC.curraccelrate)
		countdown-=MMC.accelrates[MMC.ACCEL_DIALOGSPEED];
	else
		countdown-=MMC.curraccelrate;
	if (countdown<=0)
	{
#if defined(BOB_LINUX)
		bob_scr_close_reason("timeout");
#endif
		OnOK();
	}
	else
		GETDLGITEM(IDC_OK)->SetString(CSprintf("%s: %i",(LPCTSTR)RESSTRING(OK),countdown));

}
