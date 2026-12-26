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

#include	"DOSDEFS.H"
#if defined(BOB_LINUX)
#define F_BATTLE
#include	"FILES.G"
#include	"UNIQUEID.H"
#include	"CSTRING.H"
#include	"BFNUMBER.H"
#include	"RANGES.H"
#include	"PACKAGE.H"
#include	"PERSONS2.H"
#include	"PLANETYP.H"
#include	"MYTIME.H"
#include	"REPLAY.H"
#include	"MILES.H"
#include	"../MFC/RESOURCE.H"
#endif
#include	"WORLDINC.H"
#include	"PACKAGE.H"
#include	"MISSMAN2.H"
#include	"SQDDIARY.H"
#include	"NODEBOB.H"
#include	"BSTREAM.H"
#include	"3DCOM.H"
#include	"VIEWSEL.H"
#include	"RCHATTER.H"
#include	"MESSENGN.H"

Diary	Squad_Diary;

#if defined(BOB_LINUX) && (defined(__LP64__) || defined(_WIN64))
#include <stdint.h>
#pragma pack(push,1)
struct DiaryMasterDisk
{
	uint32_t playertable;	 int playertablenext, playertablemax;
	uint32_t squadtable;	 int squadtablenext, squadtablemax;
	uint32_t intercepttable; int intercepttablenext, intercepttablemax;
	uint32_t gruppentable;	 int gruppentablenext, gruppentablemax;
	uint32_t raidpacktable;	 int raidpacknext, raidpackmax;
	uint32_t raidgrouptable; int raidgroupnext, raidgroupmax;
	uint32_t playerdescspace; int prevplayerdesc, nextplayerdesc, maxplayerdesc;
	bool	 playerIsGruppen;
};
#pragma pack(pop)
static_assert(sizeof(DiaryMasterDisk) == 89, "Diary::Master i386 file image is 89 bytes");
static_assert(sizeof(Diary::Master) - 7 * (sizeof(void*) - 4) == 89, "Diary::Master drifted from its i386 file layout");
#define DMD_P(f)	d.f = (uint32_t)(uintptr_t)dptr->f
#define DMD_I(f)	d.f = dptr->f
#define DMD_R(f)	dptr->f = d.f
#endif

BOStream&	operator<<(BOStream&	bo, Diary::Master* dptr)
{
#if defined(BOB_LINUX) && (defined(__LP64__) || defined(_WIN64))
	{	DiaryMasterDisk d;
		DMD_P(playertable); DMD_I(playertablenext); DMD_I(playertablemax);
		DMD_P(squadtable); DMD_I(squadtablenext); DMD_I(squadtablemax);
		DMD_P(intercepttable); DMD_I(intercepttablenext); DMD_I(intercepttablemax);
		DMD_P(gruppentable); DMD_I(gruppentablenext); DMD_I(gruppentablemax);
		DMD_P(raidpacktable); DMD_I(raidpacknext); DMD_I(raidpackmax);
		DMD_P(raidgrouptable); DMD_I(raidgroupnext); DMD_I(raidgroupmax);
		DMD_P(playerdescspace); DMD_I(prevplayerdesc); DMD_I(nextplayerdesc); DMD_I(maxplayerdesc);
		DMD_I(playerIsGruppen);
		bo.write((char*)&d,sizeof(d));
	}
#else
	bo.write((char*)dptr,sizeof(*dptr));
#endif
	bo.write((char*)dptr->gruppentable,dptr->gruppentablemax*sizeof(dptr->gruppentable[0]));
	bo.write((char*)dptr->squadtable,dptr->squadtablemax*sizeof(dptr->squadtable[0]));
	bo.write((char*)dptr->intercepttable,dptr->intercepttablemax*sizeof(dptr->intercepttable[0]));
	bo.write((char*)dptr->raidgrouptable,dptr->raidgroupmax*sizeof(dptr->raidgrouptable[0]));
	bo.write((char*)dptr->raidpacktable,dptr->raidpackmax*sizeof(dptr->raidpacktable[0]));
	bo.write((char*)dptr->playertable,dptr->playertablemax*sizeof(dptr->playertable[0]));
	bo.write((char*)dptr->playerdescspace,dptr->maxplayerdesc*sizeof(dptr->playerdescspace[0]));
	return bo;
}

BIStream&	operator>>(BIStream&	bi, Diary::Master* dptr)
{
#if defined(BOB_LINUX) && (defined(__LP64__) || defined(_WIN64))
	{	DiaryMasterDisk d;
		bi.read((char*)&d,sizeof(d));
		DMD_R(playertablenext); DMD_R(playertablemax);
		DMD_R(squadtablenext); DMD_R(squadtablemax);
		DMD_R(intercepttablenext); DMD_R(intercepttablemax);
		DMD_R(gruppentablenext); DMD_R(gruppentablemax);
		DMD_R(raidpacknext); DMD_R(raidpackmax);
		DMD_R(raidgroupnext); DMD_R(raidgroupmax);
		DMD_R(prevplayerdesc); DMD_R(nextplayerdesc); DMD_R(maxplayerdesc);
		DMD_R(playerIsGruppen);
	}
#else
	bi.read((char*)dptr,sizeof(*dptr));
#endif
	dptr->gruppentable = new Diary::Gruppen[dptr->gruppentablemax];
	if (dptr->gruppentable)
		bi.read((char*)dptr->gruppentable,dptr->gruppentablemax*sizeof(Diary::Gruppen));

	dptr->squadtable = new Diary::Squadron[dptr->squadtablemax];
	if (dptr->squadtable)
		bi.read((char*)dptr->squadtable,dptr->squadtablemax*sizeof(Diary::Squadron));

	dptr->intercepttable = new Diary::Intercept[dptr->intercepttablemax];
	if (dptr->intercepttable)
		bi.read((char*)dptr->intercepttable,dptr->intercepttablemax*sizeof(Diary::Intercept));

	dptr->raidgrouptable = new Diary::RaidGroup[dptr->raidgroupmax];
	if (dptr->raidgrouptable)
		bi.read((char*)dptr->raidgrouptable,dptr->raidgroupmax*sizeof(Diary::RaidGroup));

	dptr->raidpacktable = new Diary::RaidPack[dptr->raidpackmax];
	if (dptr->raidpacktable)
		bi.read((char*)dptr->raidpacktable,dptr->raidpackmax*sizeof(Diary::RaidPack));

	dptr->playertable = new Diary::Player[dptr->playertablemax];
	if (dptr->playertable)
		bi.read((char*)dptr->playertable,dptr->playertablemax*sizeof(Diary::Player));

	dptr->playerdescspace = new char[dptr->maxplayerdesc];
	if (dptr->playerdescspace)
		bi.read((char*)dptr->playerdescspace,dptr->maxplayerdesc*sizeof(char));
	
	return bi;
}



static	int	endStatusLookUp[]=
{
	{IDS_L_EFS_NULL},
	{IDS_EFS_LandedOK},
	{IDS_EFS_LandedOtherAF},
	{IDS_EFS_LandedField},
	{IDS_EFS_DitchedField},
	{IDS_EFS_ACLOST},
	{IDS_EFS_KIA},
	{IDS_EFS_BadCrashAF},
	{IDS_EFS_PILOTLOST},
	{IDS_EFS_Parachute}
};

void	Diary::Load(BIStream&	loadfile)
{
	delete diaryptr;

	diaryptr = new Diary::Master;
	if (diaryptr)
		loadfile>>diaryptr;
}

void	Diary::Save(BOStream&	savefile)
{
	if (diaryptr)
	{

		NewDay_RaidPack();
		NewDay_RaidGroup();
		NewDay_Gruppen();
		NewDay_Intercept();
		NewDay_Squad();
		NewDay_Player();
		NewDay_Desc(D1DAY_PLAYERDESC);

		savefile<<diaryptr;
	}
}

void	Diary::New()
{
	diaryptr = new Diary::Master;
	if (diaryptr)
	{
		NewDay_RaidPack();
		NewDay_RaidGroup();
		NewDay_Gruppen();
		NewDay_Intercept();
		NewDay_Squad();
	}

	NewSession();

	isQuickMission = false;
}

void	Diary::NewDay_RaidPack()
{
	if ((diaryptr->raidpackmax-diaryptr->raidpacknext) < D1DAY_RAIDPACK)
	{
		SLong	newamount = diaryptr->raidpackmax+D1DAY_RAIDPACK;

		RaidPack*	tmpptr = new RaidPack[newamount];
		if (tmpptr)
		{
			RaidPack*	oldptr = diaryptr->raidpacktable;
			SLong		oldmax = diaryptr->raidpackmax;

			diaryptr->raidpacktable = tmpptr;
			diaryptr->raidpackmax = newamount;

			for (int i=0; i < oldmax; i++)
				tmpptr[i] = oldptr[i];

			delete [] oldptr;
		}
	}
}

void	Diary::NewDay_RaidGroup()
{
	if ((diaryptr->raidgroupmax-diaryptr->raidgroupnext) < D1DAY_RAIDGRP)
	{
		SLong	newamount = diaryptr->raidgroupmax+D1DAY_RAIDGRP;

		RaidGroup*	tmpptr = new RaidGroup[newamount];
		if (tmpptr)
		{
			RaidGroup*	oldptr = diaryptr->raidgrouptable;
			SLong		oldmax = diaryptr->raidgroupmax;

			diaryptr->raidgrouptable = tmpptr;
			diaryptr->raidgroupmax = newamount;

			for (int i=0; i < oldmax; i++)
				tmpptr[i] = oldptr[i];

			delete [] oldptr;
		}
	}
}

void	Diary::NewDay_Gruppen()
{
	if ((diaryptr->gruppentablemax-diaryptr->gruppentablenext) < D1DAY_GRUPPEN)
	{
		SLong	newamount = diaryptr->gruppentablemax+D1DAY_GRUPPEN;

		Gruppen*	tmpptr = new Gruppen[newamount];
		if (tmpptr)
		{
			Gruppen*	oldptr = diaryptr->gruppentable;
			SLong		oldmax = diaryptr->gruppentablemax;

			diaryptr->gruppentable = tmpptr;
			diaryptr->gruppentablemax = newamount;

			for (int i=0; i < oldmax; i++)
				tmpptr[i] = oldptr[i];

			delete [] oldptr;
		}
	}
}

void	Diary::NewDay_Intercept()
{
	if ((diaryptr->intercepttablemax-diaryptr->intercepttablenext) < D1DAY_INTERCEPT)
	{
		SLong	newamount = diaryptr->intercepttablemax+D1DAY_INTERCEPT;

		Intercept*	tmpptr = new Intercept[newamount];
		if (tmpptr)
		{
			Intercept*	oldptr = diaryptr->intercepttable;
			SLong		oldmax = diaryptr->intercepttablemax;

			diaryptr->intercepttable = tmpptr;
			diaryptr->intercepttablemax = newamount;

			for (int i=0; i < oldmax; i++)
				tmpptr[i] = oldptr[i];

			delete [] oldptr;
		}
	}	
}

void	Diary::NewDay_Squad()
{
	if ((diaryptr->squadtablemax-diaryptr->squadtablenext) < D1DAY_SQUAD)
	{
		SLong	newamount = diaryptr->squadtablemax+D1DAY_SQUAD;

		Squadron*	tmpptr = new Squadron[newamount];
		if (tmpptr)
		{
			Squadron*	oldptr = diaryptr->squadtable;
			SLong		oldmax = diaryptr->squadtablemax;

			diaryptr->squadtable = tmpptr;
			diaryptr->squadtablemax = newamount;

			for (int i=0; i < oldmax; i++)
				tmpptr[i] = oldptr[i];

			delete [] oldptr;
		}
	}
}

void	Diary::NewDay_Player()
{
	if ((diaryptr->playertablemax-diaryptr->playertablenext) < D1DAY_PLAYER)
	{
		SLong	newamount = diaryptr->playertablemax+D1DAY_PLAYER;

		Player*	tmpptr = new Player[newamount];
		if (tmpptr)
		{
			Player*	oldptr = diaryptr->playertable;
			SLong	oldmax = diaryptr->playertablemax;

			diaryptr->playertable = tmpptr;
			diaryptr->playertablemax = newamount;

			for (int i=0; i < oldmax; i++)
				tmpptr[i] = oldptr[i];

			delete [] oldptr;
		}
	}
}

int		Diary::NewDay_Desc(int	nochars)
{
	if ((diaryptr->maxplayerdesc-diaryptr->nextplayerdesc) < D1DAY_PLAYERDESC)
	{
		if (diaryptr->maxplayerdesc < 65536)
		{
			SLong	newamount = diaryptr->maxplayerdesc+nochars;

			char*	tmpptr = new char[newamount];
			if (tmpptr)
			{
				char*	oldptr = diaryptr->playerdescspace;
				SLong	oldmax = diaryptr->maxplayerdesc;

				diaryptr->playerdescspace = tmpptr;
				diaryptr->maxplayerdesc = newamount;

				for (int i=0; i < oldmax; i++)
					tmpptr[i] = oldptr[i];

				tmpptr[oldmax] = 0;

				delete []oldptr;
			}
		}
		else
			diaryptr->nextplayerdesc = 0;
	}

	return diaryptr->nextplayerdesc;
}

bool	Diary::AllocateGruppen(SLong	squadno, UWord raidgroupindex, ULong&	index)
{
	int		realindex;
	bool	retval = false;
	bool	foundone = false;

	for (realindex = diaryptr->raidgrouptable[raidgroupindex].firstgruppenrec; realindex <= diaryptr->gruppentablenext; realindex++)
	{
		if (squadno == diaryptr->gruppentable[realindex].squadnum)
		{
			foundone = true;
			break;
		}
	}

	if (!foundone)
	{
		retval = true;

		diaryptr->gruppentablenext++;
	
		realindex = diaryptr->gruppentablenext;
		if (realindex >= diaryptr->gruppentablemax)
			NewDay_Gruppen();

		diaryptr->gruppentable[realindex].diaryraidgroupindex = raidgroupindex;
		diaryptr->gruppentable[realindex].squadnum = squadno;
	}

	index = realindex;

	return retval;
}

int		Diary::AllocateSquadron(SLong intercept, SLong squadnum)
{
	ULong	realindex;

	diaryptr->squadtablenext++;
	realindex = diaryptr->squadtablenext;

	if (realindex >= diaryptr->squadtablemax)
		NewDay_Squad();

	diaryptr->squadtable[realindex].diaryinterceptindex = UWord(intercept);
	diaryptr->squadtable[realindex].squadnum = squadnum;

	return realindex;
}

int		Diary::AllocateIntercept(SLong raidgroup, SLong takeOffTime)
{
	int		index;

		diaryptr->intercepttablenext++;
		index = diaryptr->intercepttablenext;

		if (index >= diaryptr->intercepttablemax)
			NewDay_Intercept();

		diaryptr->intercepttable[index].diaryraidindex = UWord(raidgroup);
		diaryptr->intercepttable[index].firstsquadronrec = UWord(diaryptr->squadtablenext+1);
		diaryptr->intercepttable[index].takeofftime = takeOffTime;

	return index;
}

int		Diary::AllocateIntercept(RaidGroup* groupptr, SLong takeOffTime)
{
	if (groupptr)
	{
		int	rubbishfix = diaryptr->raidpacktable[groupptr->diaryraidpackindex].firstraidgrouprec;

		return AllocateIntercept(rubbishfix,takeOffTime);
	}
	
	return -1;
}

int		Diary::AllocateRaidPack()
{
	SLong	index;

	diaryptr->raidpacknext++;
	index = diaryptr->raidpacknext;
	if (index >= diaryptr->raidpackmax)
		NewDay_RaidPack();

	diaryptr->raidpacktable[index].firstraidgrouprec = diaryptr->raidgroupnext+1;
	diaryptr->raidpacktable[index].firstinterceptrec = diaryptr->intercepttablenext+1;

	return index;
}

int		Diary::AllocateRaidGroup(SLong	raidpack)
{
	SLong	index;

	diaryptr->raidgroupnext++;
	index = diaryptr->raidgroupnext;
	if (index >= diaryptr->raidgroupmax)
		NewDay_RaidGroup();

	diaryptr->raidgrouptable[index].diaryraidpackindex = UWord(raidpack);
	diaryptr->raidgrouptable[index].firstgruppenrec = DIARY_EMPTYINDEX;

	return diaryptr->raidgroupnext;
}

int		Diary::AllocatePlayer(SLong	diaryentry,bool isLW)
{
	SLong	index;

	diaryptr->playertablenext++;
	index = diaryptr->playertablenext;
	if (index >= diaryptr->playertablemax)
		NewDay_Player();

	diaryptr->playerIsGruppen = isLW;

	diaryptr->playertable[index].diarysquadindex = UWord(diaryentry&DIARYMASK);
	diaryptr->playertable[index].descriptionstringindex = UWord(AllocateDesc());

	return index;
}

int		Diary::AllocateDesc()
{
	SLong	index;

	diaryptr->prevplayerdesc = diaryptr->nextplayerdesc;
	diaryptr->nextplayerdesc += D1DAY_PLAYERDESC;
	index = diaryptr->nextplayerdesc;
	if (index >= diaryptr->maxplayerdesc)
		index = NewDay_Desc(D1DAY_PLAYERDESC);

	return index;
}

void	Diary::CreateEntry(PackageList	&packlist, SLong packno)
{
	isQuickMission = false;

	if (packlist[packno].attackmethod >= Profile::AM_LWPACKS)
		CreateLWEntry(&packlist[packno]);
	else
		CreateRAFEntry(&packlist[0],packno);
}

void	Diary::CreateLWEntry(Profile*	theProfile)
{
	if (!_Replay.Playback)
	{
		SLong			raidpack = AllocateRaidPack();
		UniqueID		doglegloc = theProfile->doglegloc;
		int				nosquads = theProfile->squadlist;
		Profile::Squad*	squaddy = &theProfile->squadlist[0];
		const SLong			maxtargets = Profile::MAX_TARGETS+Profile::MAX_NEGTARGETS;
		SLong			raidgroup;
		SLong			raidgroupsize;
		UWord			raidgroupids[maxtargets];

		diaryptr->raidpacktable[raidpack].doglegpos = UWord(doglegloc);
		diaryptr->raidpacktable[raidpack].date = UWord(MMC.currdate / SECSPERDAY);
		diaryptr->raidpacktable[raidpack].takeofftime = MMC.currtime;

		if (raidgroupids)
		{
			ULong	gruppenindex;
			UWord	raidgroupno;

			for (SLong trgno = 0; trgno < maxtargets; trgno++)
			{
				raidgroupids[trgno]=0xffff;

			}

			{
				for (int squadcnt = 0; squadcnt < nosquads; squadcnt++)
				{
					int trgno=squaddy->targetindex+Profile::MAX_NEGTARGETS;
					if ((squaddy->method & Profile::AM_GROUPMASK) == Profile::AM_DETACHED)
						trgno = -2 + Profile::MAX_NEGTARGETS;

					raidgroupno = raidgroupids[trgno];
					if (raidgroupno==0xffff)
					{
						raidgroupids[trgno] = 
							raidgroupno =
								AllocateRaidGroup(raidpack);

						diaryptr->raidgrouptable[raidgroupno].target = theProfile->packagetarget[trgno].currentid; 
						diaryptr->raidgrouptable[raidgroupno].targettime = theProfile->primarytargetETA + theProfile->playerETAdelta;
						diaryptr->raidgrouptable[raidgroupno].firstgruppenrec = diaryptr->gruppentablenext + 1;

						MissType	misstype = MT_RECON;

						switch (squaddy->method)
						{
						case Profile::AM_PATROL:
						case Profile::AM_INTERCEPT:
							break;
						case Profile::AM_RECON:
							misstype = MT_RECON;
							break;
						case Profile::AM_DIVEBOMB:
						case Profile::AM_LEVELBOMB:
							misstype = MT_RAID;
							break;
						default:
						{
							if (squaddy->method >= Profile::AM_DETACHED)
							{
								if (squaddy->method < Profile::AM_ATTACHED)
									misstype = MT_ESCORT;
								else
									misstype = MT_CLOSEESCORT;
							}
						}
						break;
						}

						diaryptr->raidgrouptable[raidgroupno].misstype = misstype;
					}
					
					AllocateGruppen(squaddy->squadnum,raidgroupno,gruppenindex);

					diaryptr->gruppentable[gruppenindex].noaclaunched += squaddy->numacoriginal;

					squaddy->diaryentry = gruppenindex | GRUPPENMASK;
					squaddy++;
				}
			}
			theProfile->firstsquaddiaryentry=theProfile->squadlist[0].diaryentry;
		}
	}
}

void	Diary::CreateRAFEntry(Profile*	startProfile, SLong packno)
{
	if (!_Replay.Playback)
	{
		Profile*		thisProfile = &startProfile[packno];
		int				nosquads = thisProfile->squadlist;
		int				tmpnosquads;
		Profile::Squad*	squaddy = &thisProfile->squadlist[0];
		Profile::Squad*	tmpSquad;
		Profile*		tmpProfile;
		ULong			gruppenindex;
		UWord			raidgroupno;
		int				interceptno = -1;
		int				acIndex = 0;

		if (nosquads)
		{
			UniqueID	target = thisProfile->packagetarget[1];

			{
				int	lwpack,sqnum;
				UniqueID	trguid = target;

				int uidband=Persons2::getbandfromUID(trguid);	
				if (uidband != SagBAND)
				{
					trguid = thisProfile->packagetarget[0];
					uidband=Persons2::getbandfromUID(trguid);	
				}

				if (uidband == SagBAND)
				{
					if (Todays_Packages.GetACSquadEntry(trguid,lwpack,sqnum))
					{
						Profile& lwpk = Todays_Packages.pack[lwpack];
					
						tmpSquad = &lwpk.squadlist[sqnum];
								gruppenindex = tmpSquad->diaryentry;
								if (gruppenindex != 0xFFFFFFFF)
								{
									raidgroupno = diaryptr->gruppentable[gruppenindex&DIARYMASK].diaryraidgroupindex;
									interceptno = AllocateIntercept(raidgroupno,squaddy->takeofftime);

									acIndex = lwpk.squadlist.AcBitsFirstSquad();
									diaryptr->intercepttable[interceptno].leadthere = ((acIndex&1)==1);
								}
					}
				}
			}

			if (interceptno < 0)
			{
				RaidPack*	patrolpack = GetFirstRaidPack(MMC.currdate);
				RaidGroup*	patrolgrp = GetFirstRaidGroup(patrolpack);

				interceptno = AllocateIntercept(patrolgrp,MMC.currtime);

				diaryptr->intercepttable[interceptno].waspatrolinitially = true;
			}
		}

		for (int squadcnt = 0; squadcnt < nosquads; squadcnt++)
		{
			squaddy->diaryentry = AllocateSquadron(interceptno,squaddy->squadnum);

			diaryptr->squadtable[squaddy->diaryentry].takeoffairfield = UniqueID(squaddy->Squadron().homeairfield);
			diaryptr->squadtable[squaddy->diaryentry].noaclaunched += squaddy->numacoriginal;

			squaddy++;
		}
	}
}

SquadronBase*	Diary::GruppenSearch(SquadronBase*	ptr, UWord squadno,DSearchDir sdir)
{
	Gruppen*		gptr = (Gruppen*)ptr;
	SquadronBase*	newgptr = NULL;

	if (sdir == DSEARCH_BACK)
	{
		while (gptr > diaryptr->gruppentable)
		{
			gptr--;
			if (gptr->squadnum == squadno)
			{
				newgptr = (SquadronBase*)gptr;
				break;
			}
		}
	}
	else
	{
		while (gptr <= &diaryptr->gruppentable[diaryptr->gruppentablenext])
		{
			gptr++;
			if (gptr->squadnum == squadno)
			{
				newgptr = (SquadronBase*)gptr;
				break;
			}
		}
	}

	return newgptr;
}

SquadronBase*	Diary::SquadronSearch(SquadronBase*	ptr, UWord squadno,DSearchDir sdir)
{
	Squadron*		sptr = (Squadron*)ptr;
	SquadronBase*	newsptr = NULL;

	if (sdir == DSEARCH_BACK)
	{
		while (sptr > diaryptr->squadtable)
		{
			sptr--;
			if (sptr->squadnum == squadno)
			{
				newsptr = (SquadronBase*)sptr;
				break;
			}
		}
	}
	else
	{
		while (sptr <= &diaryptr->squadtable[diaryptr->squadtablenext])
		{
			sptr++;
			if (sptr->squadnum == squadno)
			{
				newsptr = (SquadronBase*)sptr;
				break;
			}
		}
	}

	return newsptr;
}

SquadronBase*		Diary::FindLast(SquadNum	squadno)
{
	SquadronBase*	newptr = NULL;
	SquadronBase*	ptr;

	if (squadno >= SQ_LW_START)
	{
		ptr = (SquadronBase*)&diaryptr->gruppentable[diaryptr->gruppentablenext+1];

		newptr = GruppenSearch(ptr,squadno);
	}
	else
	{
		ptr = (SquadronBase*)&diaryptr->squadtable[diaryptr->squadtablenext+1];

		newptr = SquadronSearch(ptr,squadno);
	}

	return newptr;
}

SquadronBase*		Diary::FindPrev(SquadronBase*	ptr)
{
	SquadronBase*	newptr = NULL;

	if (ptr)
	{
		if (ptr->squadnum >= SQ_LW_START)
			newptr = GruppenSearch(ptr,ptr->squadnum);
		else
			newptr = SquadronSearch(ptr,ptr->squadnum);
	}

	return newptr;
}

SquadronBase*		Diary::FindFirst(SquadNum	squadno)
{
	SquadronBase*	newptr = NULL;
	SquadronBase*	ptr;

	if (squadno >= SQ_LW_START)
	{
		ptr = (SquadronBase*)diaryptr->gruppentable;

		newptr = GruppenSearch(ptr,squadno,DSEARCH_FORWARD);
	}
	else
	{
		ptr = (SquadronBase*)diaryptr->squadtable;

		newptr = SquadronSearch(ptr,squadno,DSEARCH_FORWARD);
	}

	return newptr;
}

SquadronBase*		Diary::FindNext(SquadronBase*	ptr)
{
	SquadronBase*	newptr = NULL;

	if (ptr)
	{
		if (ptr->squadnum >= SQ_LW_START)
			newptr = GruppenSearch(ptr,ptr->squadnum,DSEARCH_FORWARD);
		else
			newptr = SquadronSearch(ptr,ptr->squadnum,DSEARCH_FORWARD);
	}

	return newptr;
}

Diary::RaidGroup*	Diary::GetRaidGroup(SquadronBase*	ptr)
{
	RaidGroup*	grpptr = NULL;

	if (ptr)
	{
		if (ptr->squadnum >= SQ_LW_START)
			grpptr = &diaryptr->raidgrouptable[((Gruppen*)ptr)->diaryraidgroupindex];
		else
		{
			Intercept*	intptr = &diaryptr->intercepttable[((Squadron*)ptr)->diaryinterceptindex];
			grpptr = &diaryptr->raidgrouptable[intptr->diaryraidindex];
		}
	}
		
	return grpptr;
}

Diary::RaidPack*	Diary::GetRaidPack(Diary::RaidGroup*	ptr)
{
	if (ptr)
		return &diaryptr->raidpacktable[ptr->diaryraidpackindex];

	return NULL;
}

Diary::RaidGroup*	Diary::GetFirstRaidGroup(Diary::RaidPack*	ptr)
{
	if (ptr && (ptr->firstraidgrouprec != DIARY_EMPTYINDEX))
		return &diaryptr->raidgrouptable[ptr->firstraidgrouprec];

	return NULL;
}

Diary::RaidGroup*	Diary::GetNextRaidGroup(Diary::RaidGroup*	ptr)
{
	if (ptr)
	{
		UWord	raidpack = ptr->diaryraidpackindex;

		ptr++;
		if (	(ptr->diaryraidpackindex != DIARY_EMPTYINDEX)
			&&	(ptr->diaryraidpackindex == raidpack)			)
			return ptr;
	}	

	return NULL;
}

Diary::Intercept*	Diary::GetFirstIntercept(Diary::RaidGroup*	ptr)
{
	Intercept*	iptr = NULL;
	if (ptr)
	{
		RaidPack*	rpackptr = GetRaidPack(ptr);
		if (rpackptr)
		{
			if (rpackptr->firstinterceptrec != DIARY_EMPTYINDEX)
			{
				iptr = &diaryptr->intercepttable[rpackptr->firstinterceptrec];
				if (iptr->diaryraidindex == DIARY_EMPTYINDEX)
					iptr = NULL;
			}
		}
	}

	return iptr;
}

Diary::Intercept*	Diary::GetIntercept(SquadronBase*	ptr)
{
	Intercept*	iptr = NULL;

	if (ptr && (ptr->squadnum < SQ_LW_START))
	{
		Squadron*	sptr = (Squadron*)ptr;
		if (sptr->diaryinterceptindex != DIARY_EMPTYINDEX)
			iptr = &diaryptr->intercepttable[sptr->diaryinterceptindex];
	}

	return iptr;
}

Diary::Intercept*	Diary::GetNextIntercept(Diary::Intercept*	ptr)
{
	if (ptr)
	{
		UWord	raidgrp = ptr->diaryraidindex;

		ptr++;
		if (	(ptr->diaryraidindex != DIARY_EMPTYINDEX)
			&&	(ptr->diaryraidindex == raidgrp)			)
			return ptr;
	}

	return NULL;
}

Diary::Gruppen*		Diary::GetFirstSquadron(Diary::RaidGroup*	ptr)
{
	Gruppen*	gptr = NULL;

#if BOB_LINUX
	if (ptr && (ptr->firstgruppenrec != DIARY_EMPTYINDEX) && (int)ptr->firstgruppenrec < diaryptr->gruppentablenext)
#else
	if (ptr && (ptr->firstgruppenrec != DIARY_EMPTYINDEX))
#endif
	{
		gptr = &diaryptr->gruppentable[ptr->firstgruppenrec];
		if (gptr->diaryraidgroupindex == DIARY_EMPTYINDEX)
			gptr = NULL;
	}

	return gptr;
}

Diary::Squadron*	Diary::GetFirstSquadron(Diary::Intercept*	ptr)
{
	Squadron*	sptr = NULL;

	if (ptr && (ptr->firstsquadronrec != DIARY_EMPTYINDEX))
	{
		sptr = &diaryptr->squadtable[ptr->firstsquadronrec];
		if (sptr->diaryinterceptindex == DIARY_EMPTYINDEX)
			sptr = NULL;
	}

	return sptr;
}

Diary::Gruppen*		Diary::GetNextSquadron(Diary::Gruppen*	ptr)
{
	if (ptr)
	{
		UWord	raidgrpno = ptr->diaryraidgroupindex;

		ptr++;
		if (	(ptr->diaryraidgroupindex == DIARY_EMPTYINDEX)
			||	(ptr->diaryraidgroupindex != raidgrpno)	)
			ptr = NULL;
	}

	return ptr;
}

Diary::Squadron*	Diary::GetNextSquadron(Diary::Squadron*	ptr)
{
	if (ptr)
	{
		UWord	interceptno = ptr->diaryinterceptindex;

		ptr++;
		if (	(ptr->diaryinterceptindex == DIARY_EMPTYINDEX)
			||	(ptr->diaryinterceptindex != interceptno)		)
			ptr = NULL;
	}

	return ptr;
}

Diary::Player*	Diary::CreatePlayer(SquadronBase*	sptr)
{

	Player*			playerptr = NULL;
	if (!_Replay.Playback)
	{
		if (sptr)
		{
			SLong	newplayer;
			ULong	diaryindex;
			bool	isLW = (sptr->squadnum>=SQ_LW_START);

			if (isLW)
			{
				diaryindex = (UByteP(sptr) - UByteP(diaryptr->gruppentable))/sizeof(Gruppen);
				diaryindex |= GRUPPENMASK;
			}
			else
				diaryindex = (UByteP(sptr) - UByteP(diaryptr->squadtable))/sizeof(Squadron);

			newplayer = AllocatePlayer(SLong(diaryindex),isLW);
			if (newplayer > -1)
				playerptr = &diaryptr->playertable[diaryptr->playertablenext];

			lastplayerstatus = EFS_NULL;
		}
	}

	toBeKilled = 0;

	return playerptr;
}

Diary::Player*		Diary::GetFirstPlayer(SquadronBase*	ptr)
{
	Player*	retval = NULL;
	if (ptr)
	{
		Player*			tmpptr = GetFirstPlayer();
		SquadronBase*	tmpsquad;

		while (tmpptr)
		{
			tmpsquad = GetSquadron(tmpptr);
			if (!tmpsquad)
				break;
			else
			{
				if (tmpsquad == ptr)
				{
					retval = tmpptr;
					break;
				}
				else
					tmpptr++;
			}
		}
	}
	return retval;
}

Diary::Player*		Diary::GetNextPlayerInSq(Diary::Player*	ptr)
{
	Player*	retval = NULL;
	if (ptr)
	{
		SquadronBase* sptr = GetSquadron(ptr);
		if (sptr)
		{
			UWord	squadnum = sptr->squadnum;
			Player*	tmpptr = ptr;

			while (sptr)
			{
				tmpptr++;
				sptr = GetSquadron(tmpptr);
				if (sptr)
				{
					if (sptr->squadnum == squadnum)
					{
						retval = tmpptr;
						break;
					}
				}
			}
		}
	}
	return retval;
}

Diary::Player*		Diary::GetFirstPlayer()
{
	Player*	retval = NULL;
	if (diaryptr->nextplayerdesc != -1)
		retval = diaryptr->playertable;

	return retval;
}

Diary::Player*		Diary::GetFirstPlayerInDay(int day)
{
	Player*			retval = NULL;
	Player*			tmpptr;
	SquadronBase*	sptr;
	RaidPack*		rptr;

	tmpptr = GetFirstPlayer();
	if (tmpptr)
	{
		do
		{
			sptr = GetSquadron(tmpptr);
			if (sptr)
			{
				rptr = GetRaidPack(GetRaidGroup(sptr));
				if (rptr)
				{
					if (rptr->date == day)
					{
						retval = tmpptr;
						break;
					}
				}
			}
			tmpptr++;
		}
		while (sptr);
	}

	return retval;
}

Diary::Player*		Diary::GetNextPlayerInDay(Diary::Player*	ptr)
{
	Player*	retval = NULL;
	if (ptr)
	{
		RaidPack*	rptr = GetRaidPack(GetRaidGroup(GetSquadron(ptr)));
		if (rptr)
		{
			int	day = rptr->date;
			while (rptr)
			{
				ptr++;
				rptr = GetRaidPack(GetRaidGroup(GetSquadron(ptr)));
				if (rptr)
				{
					if (rptr->date == day)
					{
						retval = ptr;
						break;
					}
				}
			}
		}
	}
	return retval;
}

Diary::Player*		Diary::GetNextPlayerAll(Diary::Player*	ptr)
{
	if (ptr)
	{
		ptr++;
		if (ptr->diarysquadindex == DIARY_EMPTYINDEX)
			ptr = NULL;
	}
	return ptr;
}

SquadronBase*		Diary::GetSquadron(Diary::Player*	ptr)
{
	SquadronBase*	retval = NULL;
	if (ptr)
	{
		if (ptr->diarysquadindex != DIARY_EMPTYINDEX)
		{
			if (diaryptr->playerIsGruppen)
				retval = (SquadronBase*)&diaryptr->gruppentable[ptr->diarysquadindex];
			else
				retval = (SquadronBase*)&diaryptr->squadtable[ptr->diarysquadindex];
		}
	}
	return retval;
}

char*		Diary::GetDiaryText(Diary::Player*	ptr)
{
	char*	textptr = NULL;
	if (ptr)
	{
		if (ptr->descriptionstringindex != DIARY_EMPTYINDEX)
			textptr = &diaryptr->playerdescspace[ptr->descriptionstringindex];
	}
	return textptr;
}

int	Diary::TextBufferSize(Player*	ptr, int& editablechars)
{
	int		nochars = 0;
	
	editablechars = 0;
	char*	textptr = GetDiaryText(ptr);
	if (textptr)
	{
		if (ptr->descriptionstringindex == diaryptr->nextplayerdesc)
			editablechars = nochars = 0xFFFF - ptr->descriptionstringindex;
		else
		{
			ptr++;
			char*	nexttextptr = GetDiaryText(ptr);
			if (nexttextptr)
				nochars = nexttextptr-textptr;
			else
				editablechars = nochars = 0xFFFF - (textptr-diaryptr->playerdescspace);
		}

		if (nochars < 0)
			nochars = 0;
	}
	return nochars;
}

int			Diary::DiaryEditable(Diary::Player*	ptr)
{
	int		nocharsleft = 0;
	int		nocharseditable = 0;

	nocharsleft = TextBufferSize(ptr,nocharseditable);
	if (nocharsleft)
	{
		char*	textptr = GetDiaryText(ptr);
	 	while (*textptr)
	 	{
	 		nocharsleft--;
	 		textptr++;
		}
	}
	if (!nocharseditable)
		nocharsleft = nocharseditable;

	return nocharsleft;
}

void		Diary::SetDiaryText(Player* ptr,const char* externalcopy)
{
	char*	textptr = GetDiaryText(ptr);
	if (textptr && externalcopy)
	{
		int	nce;
		int buffersize = TextBufferSize(ptr,nce);
		if (buffersize)
		{
			int	nocharsneeded = strlen(externalcopy);
 			if (nocharsneeded >= buffersize)
				nocharsneeded = buffersize-1;

			if (	(buffersize > D1DAY_PLAYERDESC)
				&&	(ptr->descriptionstringindex == diaryptr->nextplayerdesc)	)
			{

				int	realbuffersize = diaryptr->maxplayerdesc-diaryptr->nextplayerdesc;
				if (nocharsneeded > realbuffersize)
				{
					int	newsize = nocharsneeded-realbuffersize;
					int	descsize = newsize;
					descsize /= D1DAY_PLAYERDESC;
					descsize *= D1DAY_PLAYERDESC;
					if (descsize < newsize)
						descsize += D1DAY_PLAYERDESC;

					diaryptr->nextplayerdesc += descsize;
					diaryptr->nextplayerdesc = NewDay_Desc(descsize);

					textptr = GetDiaryText(ptr);
 				}
 			}

			memcpy(textptr,externalcopy, nocharsneeded);
			textptr[nocharsneeded] = 0;
		}
	}
}

Diary::RaidPack*	Diary::GetFirstRaidPack(int	date)
{
	RaidPack*	ptr = NULL;
	int			index;
	int			searchdate = date / SECSPERDAY;

	for (index = 0; index <= diaryptr->raidpacknext; index++)
	{
		if (diaryptr->raidpacktable[index].date == searchdate)
		{
			ptr = &diaryptr->raidpacktable[index];
			break;
		}
	}

	return ptr;
}

void	Diary::CreateDailyRaidGroup(int date)
{
	if (!_Replay.Playback)
	{
		SLong			raidpack = AllocateRaidPack();
		SLong			raidgroup;

		diaryptr->raidpacktable[raidpack].doglegpos = 0;
		diaryptr->raidpacktable[raidpack].date = UWord(date / SECSPERDAY);
		diaryptr->raidpacktable[raidpack].takeofftime = 0;

		raidgroup = AllocateRaidGroup(raidpack);
		
		diaryptr->raidgrouptable[raidgroup].target = (UniqueID)0; 
		diaryptr->raidgrouptable[raidgroup].targettime = 0;
		diaryptr->raidgrouptable[raidgroup].misstype = MT_PATROL;
	}
}

Diary::RaidGroup*	Diary::GetRaidGroup(Intercept*	ip)
{
	Diary::RaidGroup*	ptr = NULL;

#if BOB_LINUX
	if (ip && ip->diaryraidindex != DIARY_EMPTYINDEX && (int)ip->diaryraidindex <= diaryptr->raidgroupnext)
#else
	if (ip)
#endif
		ptr = &diaryptr->raidgrouptable[ip->diaryraidindex];

	return ptr;
}

SquadronBase*		Diary::GetDiaryPtr(ULong	diaryindex)
{
	SquadronBase*	ptr = NULL;
	if (diaryindex != 0xFFFFFFFF)
	{
		ULong			diaryindexbody = diaryindex&DIARYMASK;

		if (diaryindex & GRUPPENMASK)
			ptr = (SquadronBase*)&diaryptr->gruppentable[diaryindexbody];
		else
			ptr = (SquadronBase*)&diaryptr->squadtable[diaryindexbody];
	}
	return ptr;
}

void		Diary::UpdatePlayerLog(EndFlightStatus	result)
{
	if (result > lastplayerstatus)
		lastplayerstatus = result;
}

void		Diary::UpdatePlayerLog(AirStruc*	ac)
{
	if (ac && !_Replay.Playback)
	{
		Player*	pptr = GetFirstPlayer(ac->ai.diaryptr);
		if (pptr)
		{
			ULong			diaryindex = pptr->diarysquadindex&DIARYMASK;
			SquadronBase*	foundptr;

			if (diaryptr->playerIsGruppen)
				foundptr = (SquadronBase*)&diaryptr->gruppentable[diaryindex];
			else
				foundptr = (SquadronBase*)&diaryptr->squadtable[diaryindex];

			if (foundptr == ac->ai.diaryptr)
			{
				AircraftAnimData*	adptr = (AircraftAnimData*)ac->Anim;

				pptr->specificdamage[DIARY_LEFTWING] = (adptr->LEFTWINGOUT+adptr->LEFTWINGIN)>>1;
				pptr->specificdamage[DIARY_RIGHTWING] = (adptr->RIGHTWINGOUT+adptr->RIGHTWINGIN)>>1;
				pptr->specificdamage[DIARY_ENGINE] = (adptr->ENGINELEFT+adptr->ENGINERIGHT)>>1;
				pptr->specificdamage[DIARY_TAIL] = adptr->TAIL + ((adptr->FINLEFT+adptr->FINRIGHT)>>1);
				pptr->specificdamage[DIARY_CANOPY] = adptr->CANOPY;
				pptr->specificdamage[DIARY_FUSELAGE] = adptr->OTHER;

				pptr->howendedmission = lastplayerstatus;
			}
			else
				_Error.EmitSysErr(__FILE__"Player not matched!");
		}
	}
}

void	Diary::SetAC(void*	itm, animptr&	adptr)
{
	if (!toBeKilled)
	{
		if (((ItemPtr)itm)->Status.size == AIRSTRUCSIZE)
		{
			if (current_ac != itm)
			{
				if (current_ac)
					INT3;

				current_ac = AirStrucPtr(itm);

				MinAnimData*	mad = (MinAnimData*)adptr;
				if (mad->IsInvisible)
					current_itemstate = DEAD;
				else
					current_itemstate = mad->itemstate;

				current_adptr = adptr;
				current_pilotcount = SHAPE.GetTotalPilots(current_ac,adptr);
			}
		}
		else
			current_ac = NULL;
	}

	current_depth++;
}

void	Diary::SetACState(int	newState)
{
	if (current_ac)
	{
		MinAnimData*	mad = (MinAnimData*)current_adptr;
		if (mad->itemstate < UByte(newState))
			mad->itemstate = UByte(newState);
	}
}

void	Diary::SetKilledAC(void*	itm, animptr&	adptr)
{
	if (!current_ac)
		SetAC(itm,adptr);
	else
		current_depth++;

	toBeKilled++;
}

void	Diary::UpdateKilledAC()
{
	if (toBeKilled)
	{
		toBeKilled--;

		UpdateACDamage();
	}
}

void	Diary::UpdateACDamage()
{
	if (current_ac && !_Replay.Playback && !toBeKilled)
	{
		MinAnimData*	mad = (MinAnimData*)current_adptr;
		SquadronBase*	ptr = current_ac->ai.diaryptr;

		if (ptr)
		{
			switch (current_itemstate)
			{
			case ALIVE:
			{
				if (mad->itemstate > ALIVE)
				{
					if (mad->itemstate >= DYING)
						ptr->AddKilled(current_ac,current_pilotcount);
					else
						ptr->AddDamage();
				}
			break;
			}
			case DAMMAGED:
			{
				if (mad->itemstate >= DYING)
				{
					if (ptr->numacdamaged > 0)
						ptr->numacdamaged--;

					ptr->AddKilled(current_ac,current_pilotcount);
				}
			break;
			}
			}
		}

		current_itemstate = mad->itemstate;
	}

	if (current_depth)
	{
		current_depth--;
		if (!current_depth)
			current_ac = NULL;
	}
	else
		current_ac = NULL;
}

void	Diary::AddKill(void*	achitter, AirStruc* acHit)
{
	if (achitter && acHit && ((ItemPtr)achitter)->Status.size == AIRSTRUCSIZE && !_Replay.Playback)
	{
		AirStrucPtr		acHitter = (AirStrucPtr)achitter;
		SquadronBase*	ptr = acHitter->ai.diaryptr;
		UByteP			kills;

		if (acHitter->nationality != acHit->nationality)
		{
			SLong	index = acHit->classtype->planetext;

			if (ptr->squadnum >= SQ_LW_START)
			{
				kills = ((Gruppen*)ptr)->kills;
				index -= PT_BRIT_FLYABLE;

				index /= 2;
			}
			else
			{
				kills = ((Squadron*)ptr)->kills;
				index -= PT_GER_FLYABLE;
			}

			if (acHitter->AcIsPlayer())
			{
				Player*	pptr = GetFirstPlayer(ptr);
				if (pptr)
					pptr->kills[index]++;
			}

			kills[index]++;
		}
	}
}

void	SquadronBase::AddKilled(AirStruc*	ac, const int&	current_pilotcount)
{
	if (this && ac && !_Replay.Playback)
	{
		numpilotslost+=current_pilotcount;
		numlosses++;

		if (ac->fly.originalformpos == 0)
			leaderkilled = LK_1ST;
		else
		{
			if (leaderkilled == LK_NONE)
				leaderkilled = LK_OTHER;
		}

		if (	(numlosses >= noaclaunched)
			&&	(squadnum >= SQ_LW_START)	)
		{
			Diary::RaidGroup*	ptr = Squad_Diary.GetRaidGroup(this);
			if (ptr)
				if (ptr->missresult<MR_LOSTLEAVETARG)
					ptr->missresult = MR_LOSTAPPRTARG;
				else
					ptr->missresult = MR_LOSTLEAVETARG;
		}

		_DPlay.UpdateDeadPilots(ac);
	}
}

void	SquadronBase::CreditClaim(PlaneTypeSelect pt,int number)
{
	if (squadnum >= SQ_LW_START)
	{
		Diary::Gruppen* g=(Diary::Gruppen*)this;
		assert(pt<PT_GER_FLYABLE);
		if (pt<PT_BRIT_NONFLY)
			g->kills[pt/2]+=number;
	}
	else
	{
		Diary::Squadron* s=(Diary::Squadron*)this;
		assert(pt>=PT_GER_FLYABLE && pt<PT_VEHICLES);
		s->kills[pt-PT_GER_FLYABLE]+=number;
	}
}
void	SquadronBase::AddDamage()
{
	if (this)
		numacdamaged++;
}

void	SquadronBase::AddEjected(AirStrucPtr ac, int numpilots)
{
	if (this)
	{
		numpilotslost-=numpilots;

		_DPlay.UpdateDeadPilots(ac);
	}
}

void	Diary::ArrivedAtTarget(AirStruc*	ac, void*	target)
{
	if (ac && target && vp && !_Replay.Playback)
	{
		ItemBase*		theTarget = (ItemBase*)target;
		SquadronBase*	ptr = ac->ai.diaryptr;
		RaidGroup*		groupptr = GetRaidGroup(ptr);
		SLong			time = vp->TimeOfDay();

		if (groupptr)
		{
			time /= 100;
			if (ptr->squadnum >= SQ_LW_START)
			{
				RaidPack*	rpack = GetRaidPack(groupptr);
				if (rpack)
				{
					groupptr->attackheight = theTarget->World.Y / 100;
					groupptr->targettime = time;
					groupptr->target = theTarget->uniqueID.count;
				}
			}
			else
			{
				Intercept*	iptr = GetIntercept(ptr);
				if (iptr)
				{
					if (	iptr->waspatrolinitially
						&&	theTarget->Status.size == AIRSTRUCSIZE	)
					{
						SquadronBase*	sptr = AirStrucPtr(*theTarget)->ai.diaryptr;
						if (	sptr
							&& (sptr->squadnum >= SQ_LW_START)	)
						{
							iptr->intercepttime = 0;
							iptr->diaryraidindex = ((Gruppen*)sptr)->diaryraidgroupindex;
						}
					}

					UpdateIntercept(iptr,ItemPtr(theTarget),time);
				}
			}
		}
	}
}

void	Diary::UpdateIntercept(Intercept*	iptr, ItemPtr	theTarget, const int& interceptTime)
{
	if (iptr && !iptr->intercepttime && theTarget && !_Replay.Playback)
	{
		SLong	uid, direction, range;

		iptr->interceptheight = theTarget->World.Y; 
		iptr->intercepttime = interceptTime;

		_Radio.GetPlaceDesc(theTarget->World,uid,direction,range);

		direction >>= 12;
		range /= 100000;

		iptr->interceptloc = ((uid<<INT_UID_SHIFT)&INT_UID_MASK)
							|((direction<<INT_DIR_SHIFT)&INT_DIR_MASK)
							|((range<<INT_RANGE_SHIFT)&INT_RANGE_MASK);
	}
}

void	Diary::RaidResult(AirStruc* ac, MissResult	theResult)
{
#pragma	message(__HERE__ "Jim: Call RaidResult")
	if (ac->ai.diaryptr && (ac->ai.diaryptr->squadnum >= SQ_LW_START) && !_Replay.Playback)
	{
		RaidGroup*		ptr = GetRaidGroup(ac->ai.diaryptr);
		if (ptr)
		{
			if ((theResult != MR_NULL) && (theResult > ptr->missresult))
				ptr->missresult = theResult;
		}
	}
}

void	Diary::HitTarget(void* hitter, void* target, void* groupptr)
{
	ItemPtr	theHitter = (ItemPtr)hitter;	
	if (theHitter && (theHitter->Status.size == AIRSTRUCSIZE) && !_Replay.Playback)
	{
		SquadronBase*	sptr = ((AirStrucPtr)theHitter)->ai.diaryptr;
		if (sptr && (sptr->squadnum >= SQ_LW_START))
		{
			RaidGroup*	rptr = GetRaidGroup(sptr);
			ItemPtr		theTarget = (ItemPtr)target;
			int			targUID = theTarget->SGT;

			if (!targUID)	targUID = theTarget->uniqueID.count;

			if (rptr && (rptr->target == targUID))
			{
				if (SHAPE.SufficientDamage(theTarget,groupptr))
					if (rptr->missresult == MR_ATTACKSLIGHTDAMAGE)
						rptr->missresult = MR_ATTACKSUCCESS;
					else
						rptr->missresult = MR_ATTACKSLIGHTDAMAGE;
				else
					if (rptr->missresult<MR_ATTACKNODAMAGE)
						rptr->missresult =MR_ATTACKNODAMAGE;
			}
		}
	}
}

void	Diary::EmptyDiary()
{
	delete diaryptr;
	New();
}

void	Diary::CreateQuickEntry(ULong*, ULong*, ULong*, int, UWord	target)
{
	if (!_Replay.Playback)
	{
		SLong			raidpack = AllocateRaidPack();
		SLong			raidgroup;
		SLong			raidgroup2;
		SLong			raidgroupsize;
		ULong			gruppenindex;
		SLong			interceptno;
		int				squadno;

		diaryptr->raidpacktable[raidpack].doglegpos = target;
		diaryptr->raidpacktable[raidpack].date = UWord(MMC.currdate / SECSPERDAY);
		diaryptr->raidpacktable[raidpack].takeofftime = MMC.currtime;

		raidgroup = AllocateRaidGroup(raidpack);
		
		diaryptr->raidgrouptable[raidgroup].target = (UniqueID)target; 
		diaryptr->raidgrouptable[raidgroup].targettime = 0;
		diaryptr->raidgrouptable[raidgroup].misstype = MT_ESCORT;
		diaryptr->raidgrouptable[raidgroup].firstgruppenrec = diaryptr->gruppentablenext + 1;

		interceptno = AllocateIntercept(raidgroup,MMC.currtime);

		for (squadno=PT_GER_FLYABLE; squadno < PT_LW_BOMBERS; squadno++)
			AllocateGruppen(Node_Data[SquadNum(squadno)].squadron,raidgroup,gruppenindex);

		for (squadno=PT_BRIT_FLYABLE; squadno < PT_GER_FLYABLE; squadno++)
			AllocateSquadron(interceptno,Node_Data[SquadNum(squadno)].squadron);

		for (squadno=PT_LW_BOMBERS; squadno < PT_VEHICLES; squadno++)
			AllocateGruppen(Node_Data[SquadNum(squadno)].squadron,raidgroup,gruppenindex);
	}

	isQuickMission = true;
}

void	Diary::CreateTransfer(void*	bsquad)
{
	if (!_Replay.Playback)
	{
		BritSquadron*	squaddy = (BritSquadron*)bsquad;

		RaidPack*	patrolpack = GetFirstRaidPack(MMC.currdate);
		RaidGroup*	patrolgrp = GetFirstRaidGroup(patrolpack);
		int			interceptno = AllocateIntercept(patrolgrp,MMC.currtime);
		int			newentry = AllocateSquadron(interceptno,squaddy->squadron);

		if (newentry != -1)
		{
			diaryptr->squadtable[newentry].noaclaunched = squaddy->ACTotal();
			diaryptr->squadtable[newentry].wastransfer = true;
			diaryptr->squadtable[newentry].takeoffairfield = UniqueID(squaddy->homeairfield);
		}
	}
}

void	Diary::SetLandingTime(SquadronBase*	ptr)
{
	if (vp && !_Replay.Playback)
		SetLandingTime(ptr,vp->TimeOfDay()/100);
}

void	Diary::SetLandingTime(SquadronBase*	ptr, int landingTime)
{
	if (ptr->squadnum < SQ_LW_START)
	{
		Squadron* sptr = (Squadron*)ptr;

		sptr->landingtime = landingTime;
	}
}

void	Diary::SetLandingTime(ULong entry)
{
	SquadronBase*	ptr;
	ULong			base = entry&DIARYMASK;
	if (entry & GRUPPENMASK)
		ptr = &diaryptr->gruppentable[base];
	else
		ptr = &diaryptr->squadtable[base];

	SetLandingTime(ptr,MMC.currtime);
}

void	Diary::SetDisperseTime(SquadronBase*	ptr, int timeOfDay)
{
	if (ptr->squadnum >= SQ_LW_START)
	{
		RaidPack* rptr = GetRaidPack(GetRaidGroup(ptr));
	
		rptr->dispersetime= timeOfDay;
	}
}

void	Diary::SetDisperseTime(SquadronBase*	ptr)
{
	if (vp && !_Replay.Playback)
		SetDisperseTime(ptr,vp->TimeOfDay()/100);
}

void	Diary::SetDisperseTime(ULong	entry)
{
	SquadronBase*	ptr;
	ULong			base = entry&DIARYMASK;
	if (entry & GRUPPENMASK)
		ptr = &diaryptr->gruppentable[base];
	else
		ptr = &diaryptr->squadtable[base];

	SetDisperseTime(ptr,MMC.currtime);
}

void	SquadronBase::KillPilot()
{
	if (this)
		numpilotslost++;
}

void	Diary::ArrivedAtTarget(ULong	diaryIndex, void*	target)
{
	SquadronBase*	ptr = GetDiaryPtr(diaryIndex);

	if (ptr && target && !_Replay.Playback)
	{
		ItemBase*		theTarget = (ItemBase*)target;
		RaidGroup*		groupptr = GetRaidGroup(ptr);
		SLong			time = MMC.currtime;

		if (groupptr)
		{
			if (ptr->squadnum >= SQ_LW_START)
			{
				RaidPack*	rpack = GetRaidPack(groupptr);
				if (rpack)
				{
					groupptr->attackheight = theTarget->World.Y / 100;
					groupptr->targettime = time;
					groupptr->target = theTarget->uniqueID.count;
				}
			}
			else
			{
				Intercept*	iptr = GetIntercept(ptr);
				if (iptr)
				{
					if (	iptr->waspatrolinitially
						&&	theTarget->Status.size == AIRSTRUCSIZE	)
					{
						info_airgrp*	iac = (info_airgrp*)theTarget;
						Profile*		pk = iac->package;

						for (int s=0, max=pk->squadlist; s < max; s++)
						{
							if (pk->squadlist[s].instance == theTarget->uniqueID.count)
							{
								SquadronBase*	sptr = GetDiaryPtr(pk->squadlist[s].diaryentry);
								if (sptr->squadnum >= SQ_LW_START)
								{
									iptr->intercepttime = 0;
									iptr->diaryraidindex = ((Gruppen*)sptr)->diaryraidgroupindex;
								}

								break;
							}
						}
					}

					UpdateIntercept(iptr,ItemPtr(theTarget),time);
				}
			}
		}
	}
}

void	Diary::FillEndOfDayReport(Player* ptr)
{
}

void	Diary::AddTrainingReport(const int&	theScript)
{
	trainingReport = theScript;
}

void	Diary::New3DSession()
{
	NewSession();
}

void	Diary::Enter3D(ViewPoint* thevp)
{
	vp = thevp;
}

void	Diary::NewSession()
{
	toBeKilled = 0;

	vp = NULL;
	current_depth = 0;
	current_ac = NULL;
	current_itemstate = 0;
	current_pilotcount = 1;
	current_adptr = ANIM_NULL;

	trainingReport = SCRIPT_NULL;
}

void	Diary::Player::DamageReport(CString&	theString)
{
	bool acdamage = false;
	int maxdam = 0, maxdamtype;
	for(int i = 0; i < DIARY_MAXDAMAGE; i++)
		if (specificdamage[i] >50)
		{
			acdamage = true;
			if (specificdamage[i] > maxdam)
			{
				maxdam = specificdamage[i];
				maxdamtype = i;
			}
		}

	if (	acdamage
		&&	(howendedmission < EFS_BadCrashAF)	)
	{
		if (maxdam < 200)
			theString.LoadString(IDS_L_DIARYDAM_LEFTWING+maxdamtype);
		else
			theString.LoadString(IDS_L_DIARYDEST_LEFTWING+maxdamtype);
	}
	else
	{
		if (howendedmission != EFS_NULL)
			theString.LoadString(endStatusLookUp[howendedmission]);
		else
			theString = "";
	}
}

Diary::Player*	Diary::GetFirstPlayerInRaid(SquadronBase*	sptr,RaidGroup*	rgrp)
{
	Player*			retval = NULL;
	Player*			tmppptr;
	SquadronBase*	tmpsptr;

	tmppptr = GetFirstPlayer();
	if (tmppptr)
	{
		do
		{
			tmpsptr = GetSquadron(tmppptr);
			if (tmpsptr == sptr)
			{
				if (GetRaidGroup(tmpsptr)==rgrp)
				{
					retval = tmppptr;
					break;
				}
			}
			tmppptr++;
		}
		while (tmpsptr);
	}

	return retval;
}

void	Diary::GetMissResult(SquadronBase*	sptr,RaidGroup*	raidgroup, CString& missString)
{
	Player*	pptr = GetFirstPlayerInRaid(sptr,raidgroup);
	if (pptr)
	{
		if (isQuickMission)
		{
			if (pptr->howendedmission != EFS_NULL)
				missString.LoadString(endStatusLookUp[pptr->howendedmission]);
			else
				missString = "";
		}
		else
			missString.LoadString(IDS_L_MR_NULL+raidgroup->missresult);
	}
	else
		missString = "";
}
