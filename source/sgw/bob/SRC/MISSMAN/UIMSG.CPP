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

#include "DOSDEFS.H"
#if defined(BOB_LINUX)
#define F_BATTLE
#include "FILES.G"
#include "UNIQUEID.H"
#include "CSTRING.H"
#include "BFNUMBER.H"
#include "RANGES.H"
#include "PACKAGE.H"
class ViewPoint;
#include "WORLDINC.H"
#include "AIRSTRUC.H"
#include "PERSONS2.H"
#include "PLANETYP.H"
#include "FLYINIT.H"
#include "MYMATH.H"
#include "MYTIME.H"
#include "MISSMAN2.H"
#include "MILES.H"
#include "../MFC/RESOURCE.H"
inline CString LoadResString(int resnum) { CString s; s.LoadString(resnum); return s; }
#endif
#include "RCHATTER.H"
#include "NODEBOB.H"
#include	"MAPSFX.H"

const IntelMsg::PVA	
IntelMsg::HIGH_SPOTTING_WOMAN=		{IntelMsg::HIGH,IntelMsg::WOMAN		,IntelMsg::SPOTTING,	SFX_AlertRaid		},
IntelMsg::HIGH_FLIGHT_WOMAN=		{IntelMsg::HIGH,IntelMsg::WOMAN		,IntelMsg::FLIGHT,		SFX_PhoneOut		},
IntelMsg::MED_MANAGEMENT_MAN=		{IntelMsg::MED,	IntelMsg::MAN		,IntelMsg::MANAGEMENT,	SFX_TeleType		},
IntelMsg::HIGH_SPOTTING_LW_WOMAN=	{IntelMsg::HIGH,IntelMsg::LWWOMAN	,IntelMsg::SPOTTING,	SFX_PhoneIn		},
IntelMsg::MED_MANAGEMENT_LW_MAN=	{IntelMsg::MED,	IntelMsg::LWMAN		,IntelMsg::MANAGEMENT,	SFX_TeleType		},
IntelMsg::MED_MANAGEMENT_LW=		{IntelMsg::MED,	IntelMsg::LUFT		,IntelMsg::MANAGEMENT,	SFX_TeleType		},
IntelMsg::HIGH_FLIGHT_LW_WOMAN=		{IntelMsg::HIGH,IntelMsg::LWWOMAN	,IntelMsg::FLIGHT			},
IntelMsg::HIGH_FLIGHT_LW=			{IntelMsg::HIGH,IntelMsg::LUFT		,IntelMsg::FLIGHT			},
IntelMsg::HIGH_SPOTTING_LW=			{IntelMsg::HIGH,IntelMsg::LUFT		,IntelMsg::SPOTTING			},
IntelMsg::HIGH_TARGET_LW_WOMAN=		{IntelMsg::HIGH,IntelMsg::LWWOMAN	,IntelMsg::TARGETSTATUS,	SFX_PhoneIn		},
IntelMsg::HIGH_TARGET_LW=			{IntelMsg::HIGH,IntelMsg::LUFT		,IntelMsg::TARGETSTATUS,	SFX_PhoneIn		},
IntelMsg::HIGH_TARGET_WOMAN=		{IntelMsg::HIGH,IntelMsg::WOMAN		,IntelMsg::TARGETSTATUS,	SFX_PhoneIn		},
IntelMsg::HIGH_ENGAGEMENT_WOMAN=	{IntelMsg::HIGH,IntelMsg::WOMAN		,IntelMsg::ENGAGEMENT			},
IntelMsg::HIGH_ENGAGEMENT_LW=		{IntelMsg::HIGH,IntelMsg::LUFT		,IntelMsg::ENGAGEMENT			},
IntelMsg::HIGH_ENGAGEMENT_LW_WOMAN=	{IntelMsg::HIGH,IntelMsg::LWWOMAN	,IntelMsg::ENGAGEMENT			},

IntelMsg::MED_ANNOUNCEMENT_EXTERNAL={IntelMsg::MED, IntelMsg::EXTERNAL, IntelMsg::ANNOUNCEMENT			};
static	ULong WhoAndWhat(UniqueID friendly,UniqueID target)
{
	int	p,sq;
	if (friendly)
		if (Persons2::GetBandFromUID(friendly)==SagBAND)
		{
			Todays_Packages.GetACSquadEntry(friendly,p,sq);
			sq=Todays_Packages[p].GetRaidIndFromSquadEntry(sq);
			p=p+(sq+1)*512+UID_BIT15;
			friendly=UniqueID(p);
		}
	if (target)
		if (Persons2::GetBandFromUID(target)==SagBAND)
		{
			Todays_Packages.GetACSquadEntry(target,p,sq);
			sq=Todays_Packages[p].GetRaidIndFromSquadEntry(sq);
			p=p+(sq+1)*512+UID_BIT15;
			target=UniqueID(p);
		}
   return (friendly+(target<<16));


}

bool	IntelBuffer::AddMessage(
			IntelMsg::PVA pva,AccelSwitches actiontype,ScriptTables script,
			UniqueID friendly,UniqueID target,const TargetIndexes&ti
			)
{
	if (&ti==NULL)
		return AddMessage(pva,actiontype,script,friendly,target,TargetIndexes());
	if 	(pva.voice != IntelMsg::EXTERNAL)
	{
		if (Todays_Packages.localplayer==NAT_RAF)
		{
			if ((pva.voice&~IntelMsg::LUFT)==0)
				return false;
		}
		else
		{
			if ((pva.voice&IntelMsg::LUFT)==0)
				return false;
		}
	}

	_Miles.UIPlayAmbient(pva.sfxTrigger);


	ScriptTables	titlescript,bodyscript;
	ULong	nochoices = ((script>>16)&0xFF)-1;

	titlescript= ScriptTables((script&0xffff)+0x10001);
	bodyscript = ScriptTables(titlescript+Math_Lib.rnd(nochoices)+1);

	PhraseBuffer bodybuffer;
	bodybuffer.phrase_count = 0;
		UWord rndval=0;
	_Radio.ExpandMessage(bodybuffer,titlescript,rndval,ti,NULL,NULL,NULL);
	int title=_Radio.PhraseToResource(bodybuffer.phrase_buffer[0]);
	int	currentwhoandwhat=WhoAndWhat(friendly,target);
	if (title==messages[latest].title)
		if (currentwhoandwhat==lastwhoandwhat)
			title=NULL;

	if (title)
	{
		lastwhoandwhat=currentwhoandwhat;
		bodybuffer.phrase_count = 0;
		latest++;
		if (latest==BUFFERSIZE)
			latest=0;
		int next=latest+1;
		if (next==BUFFERSIZE)
			next=0;
		{for (int i=0;i<Bmaxupto;i++)
			if (B[i]==latest)
				B[i]=next;
		}
		IntelMsg* slot=messages+latest;
		UWord rndval=Math_Lib.rnd();
		ItemPtr callee=NULL,trg=NULL;
		if (friendly)	callee=Persons2::ConvertPtrUID(friendly);
		if (target)		trg=Persons2::ConvertPtrUID(target);

		_Radio.ExpandMessage(bodybuffer,bodyscript,rndval,ti,callee,trg,callee);
		int i; for (i=0;i<bodybuffer.phrase_count;i++)
			slot->bodyscript[i]= bodybuffer.phrase_buffer[i];
		slot->bodyscript[i]=0;
		slot->pva=pva;
		if (pva.voice  == IntelMsg::EXTERNAL)
			slot->time=MMC.currdate/SECSPERDAY;
		else
			slot->time=MMC.currtime-HR04;
		if (target)
			slot->what=target;
		else
			slot->what=friendly;
		slot->title=title;

		VoiceType	theVoice = VoiceType(IVoiceToRVoice(slot->pva.voice));
		slot->pva.voice = IntelMsg::Voice(RVoiceToIVoice(_Radio.GetVoice(bodyscript,theVoice)));

		if (stoppedspeaking)
			SayNextMessage();
	}

	ChangeAccelOn(actiontype,friendly,target, latest);
	return !stoppedspeaking;
}
void	IntelBuffer::ChangeAccelOn(AccelSwitches actiontype,UniqueID friendly,UniqueID target, int		latest)
{
#ifndef	BOB_DEMO_VER
	bool doneone=false;
	if (actiontype)
	{
#if defined(BOB_LINUX)
		if (getenv("BOB_TEST_FLYON") && !MMC.fav.flyon[AS_TAKEOFF]) MMC.fav.flyon |= AS_TAKEOFF;
#endif
		Profile::AttackMethod	mysidemethod=Profile::AM_LWPACKS;
		if (Todays_Packages.localplayer==NAT_RAF)
			mysidemethod=Profile::AM_RAF;
		int	packf=-1,packt=-1,sqf,sqt;
		if (friendly && Persons2::ConvertPtrUID(friendly)!=NULL && Persons2::ConvertPtrUID(friendly).Status.size==AIRSTRUCSIZE)
			Todays_Packages.GetACSquadEntry(friendly,packf,sqf);
		if (target && Persons2::ConvertPtrUID(target)!=NULL && Persons2::ConvertPtrUID(target).Status.size==AIRSTRUCSIZE)
			Todays_Packages.GetACSquadEntry(target,packt,sqt);

		if (MMC.fav.decelon[actiontype])
		{
			if (packf!=-1)
				if ((Todays_Packages[packf].attackmethod&Profile::AM_GROUPMASK)==mysidemethod)
				{
					ClickPlay();
				}
			if (packt!=-1)
				if ((Todays_Packages[packt].attackmethod&Profile::AM_GROUPMASK)==mysidemethod)
				{
					ClickPlay();
				}
		}
		if (MMC.fav.flyon[actiontype])
		{
			if (packf!=-1)
				if ((Todays_Packages[packf].attackmethod&Profile::AM_GROUPMASK)==mysidemethod)
				{
					OpenTakeOffOffered(packf,sqf,	latest);
					doneone=true;
				}
			if (!doneone && packt!=-1)
				if ((Todays_Packages[packt].attackmethod&Profile::AM_GROUPMASK)==mysidemethod)
				{
#if defined(BOB_LINUX)
					OpenTakeOffOffered(packt,sqt, latest);
#else
					OpenTakeOffOffered(packf,sqf, latest);
#endif
					doneone=true;
				}

		}
			
		if (!doneone && MMC.fav.flyonfav[actiontype])
		{
			SquadNum sq[2]={SQ_MAX,SQ_MAX};
			int	psinfo[2][2]={{packf,sqf},{packt,sqt}};
			if (packf!=-1)
				sq[0]=Todays_Packages[packf][sqf].squadnum;
			if (packt!=-1)
				sq[1]=Todays_Packages[packt][sqt].squadnum;
			int pickedone=-1;
			for (int sqind=0;sqind<2;sqind++)
				if (sq[sqind]!=SQ_MAX)
				{
					SquadNum squad=sq[sqind];
					if (squad>SQ_LW_START)
					{
						if (Todays_Packages.localplayer==NAT_LUF)
						{
							Gruppen* g=Node_Data[squad];
							bool gruppeok = false;
							if (		(!MMC.fav.gruppe)
									||	(		(MMC.fav.gruppe)
											&&	(g->gruppennum==(MMC.fav.gruppe-1))
										)
								)
								gruppeok = true;
							if (gruppeok)
							{
								if (MMC.fav.geschwader >= 0)
								{
									if (MMC.fav.geschwader==g->wadernum)
									pickedone=sqind;
								}
								else
								{
									if (MMC.fav.geschwadertype!=WN_BETTERRULE)
									{
										if (MMC.fav.flotte!=LF_DET)
										{
											Geshwader* gesh=&Node_Data.geschwader[g->wadernum];
											if (MMC.fav.geschwadertype==gesh->wadername && MMC.fav.flotte==gesh->luftflotte)
												pickedone=sqind;
										}
										else
										{
											Geshwader* gesh=&Node_Data.geschwader[g->wadernum];
											if (MMC.fav.geschwadertype==gesh->wadername)
												pickedone=sqind;
										}
									}else
									{
										if (MMC.fav.flotte!=LF_DET)
										{
											Geshwader* gesh=&Node_Data.geschwader[g->wadernum];
											if (MMC.fav.flotte==gesh->luftflotte)
												pickedone=sqind;
										}else
											pickedone=sqind;

									}
								}
							}
						}
					}
					else
					{
						if (Todays_Packages.localplayer==NAT_RAF)
						{
							if (MMC.fav.squadron)
							{
								if (squad==MMC.fav.squadron)
									pickedone=sqind;
							}
							else
							{
								BritSquadron* bs=Node_Data[squad];
								if (MMC.fav.ac==0|| MMC.fav.ac== (1+bs->actype/2))
								{
									TargetSectorField* sectfield=
										TargetFighterFieldPtr(Node_Data[bs->homeairfield])->getsectoraf();
										if (MMC.fav.group)
										{
											if ((IDS_GROUP_10+MMC.fav.group-1)==sectfield->groupname)
												pickedone=sqind;
										}else
											pickedone=sqind;
								}
							}
						}
					}
				}
			if (pickedone!=-1)
			{
				OpenTakeOffOffered(psinfo[pickedone][0],psinfo[pickedone][1],	latest);
				doneone=true;
			} 	
		}
		
#if defined(BOB_LINUX)
		if (!doneone && !getenv("BOB_NO_BDG_WAKEUP"))
		{
			SquadNum want = SQ_MAX;
			if (MMC.fav.forcesquadron)
				want = SquadNum(MMC.fav.forcesquadron);
			else if (MMC.fav.flyonfav[actiontype] && Todays_Packages.localplayer==NAT_RAF && MMC.fav.squadron)
				want = SquadNum(MMC.fav.squadron);
			int packs[2] = {packf, packt};
			for (int k = 0; k < 2 && want != SQ_MAX && !doneone; k++)
				if (packs[k] != -1 && (Todays_Packages[packs[k]].attackmethod&Profile::AM_GROUPMASK)==mysidemethod)
					for (int i = 0, m = Todays_Packages[packs[k]].squadlist; i < m && !doneone; i++)
						if (Todays_Packages[packs[k]][i].squadnum == want)
						{
							if (getenv("BOB_TRACE_WAKEUP"))
								fprintf(stderr, "[wakeup] squadron %d is squad %d of package %d -> fly offered\n", (int)want, i, packs[k]);
							OpenTakeOffOffered(packs[k], i, latest);
							doneone = true;
						}
		}
#endif
		if (!doneone && MMC.fav.forcesquadron)
		{
			if (packf!=-1 && Todays_Packages[packf][sqf].squadnum==MMC.fav.forcesquadron)
			{
				OpenTakeOffOffered(packf,sqf,	latest);
				doneone=true;
			}
			elseif (packt!=-1 && Todays_Packages[packt][sqt].squadnum==MMC.fav.forcesquadron)
			{
				OpenTakeOffOffered(packt,sqt,	latest);
				doneone=true;
			}
		}
#if defined(BOB_LINUX)
		if (doneone && getenv("BOB_TRACE_TAKEOVER"))
			fprintf(stderr, "[takeover] event action=%d friendly=%d (pack %d sq %d) target=%d (pack %d sq %d) latest=%d flyon=%d flyonfav=%d\n",
				(int)actiontype, (int)friendly, packf, packf != -1 ? sqf : -1, (int)target, packt, packt != -1 ? sqt : -1, latest,
				(int)MMC.fav.flyon[actiontype], (int)MMC.fav.flyonfav[actiontype]);
#endif
		if (doneone && MMC.fav.forcesquadron)
			if (packf!=-1 && Todays_Packages[packf][sqf].squadnum==MMC.fav.forcesquadron)
				MMC.fav.forcesquadron=SQ_ZERO;
			elseif (packt!=-1 && Todays_Packages[packt][sqt].squadnum==MMC.fav.forcesquadron)
				MMC.fav.forcesquadron=SQ_ZERO;
	}
#endif
}

bool	IntelBuffer::SayNextMessage()
{
	bool saidsomething=false;
	stoppedspeaking=false;
	if (B[Bsaidupto]!=latest)
	{
		int guess=latest,bestguess=-1,bestpriority=IntelMsg::LOWEST;
		int secondbestguess=-1;
		while (guess!=B[Bsaidupto])
		{
			if (messages[guess].pva.priority>bestpriority)
			{
				bestpriority=messages[guess].pva.priority;
				secondbestguess=bestguess=guess;
			}
			else
				if (messages[guess].pva.priority==bestpriority)
					if (secondbestguess==bestguess)
						secondbestguess=guess;
			if (guess==0)
				guess=BUFFERSIZE;

			guess--;
		}
		B[Bsaidupto]=secondbestguess;
		saidsomething=SayMessage(B[Bsaidupto]);
	}
	if (!saidsomething)
		stoppedspeaking=true;
	return saidsomething;	
}

int	IntelBuffer::IVoiceToRVoice(int	IVoice)
{
	int	theVoice;

	switch (IVoice)
	{
	case IntelMsg::MAN:
		theVoice = VOICE_GROUND;
	break;
	case IntelMsg::WOMAN:
		theVoice = VOICE_FEMALE;
	break;
	case IntelMsg::EXTERNAL:
		theVoice = VOICE_SILENT;
	break;
	default:
		theVoice = VOICE_REST;
	break;
	}

	return theVoice;
}

int	IntelBuffer::RVoiceToIVoice(int	RVoice)
{
	int	theVoice;

	switch (RVoice)
	{
	case VOICE_GROUND:
		theVoice = IntelMsg::MAN;
	break;
	case VOICE_FEMALE:
		theVoice = IntelMsg::WOMAN;
	break;
	case VOICE_SILENT:
		theVoice = IntelMsg::EXTERNAL;
	break;
	default:
		theVoice = IntelMsg::PILOT;
	break;
	}

	return theVoice;
}

bool	IntelBuffer::SayMessage(int messagenum)
{
	VoiceType	theVoice;

	if (Todays_Packages.localplayer!=NAT_RAF)
		theVoice = VOICE_SILENT;
	else
	{
		switch (messages[messagenum].pva.voice)
		{
		default:
		case IntelMsg::PILOT:
			theVoice = VOICE_REST;
		break;
		case IntelMsg::MAN:
			theVoice = VOICE_GROUND;
		break;
		case IntelMsg::WOMAN:
			theVoice = VOICE_FEMALE;
		break;
		case IntelMsg::EXTERNAL:
			theVoice = VOICE_SILENT;
		break;
		}
	}

	_Radio.PlayMessage(messages[messagenum].bodyscript,theVoice);

	return true;
}
CString	IntelBuffer::MessageTitleToText(int messagenum)
{
	return LoadResString(messages[messagenum].title);
}
int	IntelBuffer::MessageTitle(int messagenum)
{
	return (messages[messagenum].title);
}
CString	IntelBuffer::MessageBodyToText(int messagenum)
{
	CString result="";
	for (int i=0;messages[messagenum].bodyscript[i];i++)
		result+=LoadResString(_Radio.PhraseToResource(messages[messagenum].bodyscript[i]));
	return result;
}

void	IntelBuffer::ChangeMessagesUID(UniqueID old,int newid)
{
	for (int i=0;i<BUFFERSIZE;i++)
		if (messages[i].what==old)
			messages[i].what=UniqueID(newid);
}

bool	ReviewBuffer::IsScriptRepeated(UnrepeatableScripts::Script script)
{
	int i=script;
	ULong mask = 1<<i;
	ULong rv = 	repeatedscripts &mask;
	return(rv!=0);						
}

bool	ReviewBuffer::SetScriptRepeated(UnrepeatableScripts::Script script)
{
	int i=script;
	ULong mask = 1<<i;
	ULong rv = 	repeatedscripts &mask;
	repeatedscripts |= mask;

	return(rv!=0);						
}
