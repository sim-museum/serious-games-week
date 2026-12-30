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
#include	"FILES.G"
#include "MYERROR.H"
#include	"WORLDINC.H"
#include	"NODE.H"
#if defined(BOB_LINUX)
#include	"RANGES.H"
#include	"PACKAGE.H"
#include	"MYTIME.H"
#include	"MISSMAN2.H"
#endif
#include	"BFNUMBER.H"
#include	"PERSONS2.H"
#include	"MYMATH.H"
#include	"RANGES.H"
#include "WINMOVE.H"
#include "COMMS.H"
#include "PLANETYP.H" 
#include "NODEBOB.H"

#include "../MFC/RESOURCE.H"
#include	"GLOBREFS.H"
#include "MYERROR.H"

#include "PACKAGE.H"
#include "BITFIELD.H"
BITABLE(Profile::BetterRule);
ADDORABLE(Profile::BetterRule);
NOTABLE(Profile::BetterRule,Profile::BR_WIDESTPOSSIBLE);

typedef	Profile::AttackMethod	AttackMethod;
MAKEFIELD (AttackMethod, Profile::AM_FIELD_MIN,Profile::AM_FIELD_MAX);

struct 	SquadList
{
	typedef	Profile::Squad Squad;
	UByte		numsquadrons;
	UByte		squadronsizeentry;
	operator 		int();
	Squad&		operator[](int i)	{return list[i];}

	enum		{MAXENTRIES=1};
	Squad		list[MAXENTRIES];
	static struct	SquadSizes
	{
		int size;
		SquadList*	(*make)();
		void	(*remove)(SquadList*);
	}	squadsizes[];
};

Profile::Squad & Profile::SquadListRef::Squadron(int index)
{
	assert(pointer);
	assert(index<pointer->numsquadrons);
	return(pointer[0][index]);
}

void	Profile::Squad::Clear()
{
	instance=takeoffwp=landingwp=UID_NULL;
	formtype= FTI_SAME;
	squadnum=SQ_ZERO;
	targetindex=0;
	takeofftime=lastwptime=0;
	numbers=0;
	fightperiods=0;
 	diaryentry=-1;
	fightperiods=0;
}
void	Profile::SquadListRef::DeleteAll()
{
	if (pointer)
		SquadList::squadsizes[pointer->squadronsizeentry].remove(pointer);
	pointer=NULL;

}

Profile::Squad * Profile::SquadListRef::InsertEnd(UniqueID uid)
{
	int entry=0;
	if (pointer)
		entry=pointer->squadronsizeentry;
	if (	pointer==NULL 	|| 	pointer->numsquadrons==pointer->squadsizes[entry].size	)
	{
		assert(SquadList::squadsizes[entry+1].size);
		SquadList* newlist=SquadList::squadsizes[entry+1].make();
		newlist->squadronsizeentry=entry+1;
		for (int i=0;i<pointer->squadsizes[entry].size;i++)
			newlist[0][i]=pointer[0][i];
		newlist->numsquadrons=pointer->squadsizes[entry].size;
		if (entry)
			SquadList::squadsizes[entry].remove(pointer);
		pointer=newlist;
	}
	entry=pointer->numsquadrons++;
	pointer[0][entry].Clear();
	pointer[0][entry].instance=uid;
	return 	&pointer[0][entry];
}

Profile::Squad*		Profile::InsertSquadAt(int index,UniqueID uid)
{

	Squad*	topsq=squadlist.InsertEnd(UID_NULL);
	int		topind=squadlist.Max()-1;
	while (topind!=index)
	{
		topind--;
		SwapNeighborSquadsAt(topind);
	}
	Squad&	newsq=squadlist[index];
	newsq.Clear();
	newsq.instance=uid;
	if (uid)
	{
		info_airgrpPtr a=Persons2::ConvertPtrUID(uid);
		a->package=this;
	}
	return &newsq;
}

int	Profile::SquadListRef::Max()
{
	if (pointer)
		return pointer->numsquadrons;
	else
		return 0;
}

void	Profile::SquadListRef::Free()
{
	if (pointer)
		SquadList::squadsizes[pointer->squadronsizeentry].remove(pointer);
	pointer=NULL;
}
struct 	SquadListOneSquad:SquadList
{
	int	acnumfirst;
	static SquadList*	Make()	{return new SquadListOneSquad;}
	static void	Del(SquadList*s){delete (SquadListOneSquad*)s;}
};

struct 	SquadListEscPat:SquadList
{
	enum		{MAXENTRIES=4};
	Squad	morelist[MAXENTRIES- SquadList::MAXENTRIES];
	static SquadList*	Make()	{return new SquadListEscPat;}
	static void	Del(SquadList*s){delete (SquadListEscPat*)(s);}
};

struct 	SquadListSquad:SquadList
{
	enum		{MAXENTRIES=10};
	Squad	morelist[MAXENTRIES- SquadList::MAXENTRIES];
	static SquadList*	Make()	{return new SquadListSquad;}
	static void	Del(SquadList*s){delete (SquadListSquad*)(s);}
};

struct	SquadListBrit:SquadList
{
	enum	{MAXENTRIES=31};
	Squad	morelist[MAXENTRIES- SquadList::MAXENTRIES];
	static SquadList*	Make()	{return new SquadListBrit;}
	static void	Del(SquadList*s){delete (SquadListBrit*)(s);}
};

struct	SquadListGesch:SquadList
{
	enum	{MAXENTRIES=Profile::MAX_SQUADS};
	Squad	morelist[MAXENTRIES-SquadList::MAXENTRIES];
	static SquadList*	Make()	{return new SquadListGesch;}
	static void	Del(SquadList*s){delete (SquadListGesch*)(s);}
};
SquadList::SquadSizes	SquadList::squadsizes[]=
{
	{0},
	{SquadListOneSquad::MAXENTRIES,	SquadListOneSquad::Make,	SquadListOneSquad::Del	},
	{SquadListEscPat::MAXENTRIES,	SquadListEscPat::Make,		SquadListEscPat::Del	},
	{SquadListSquad::MAXENTRIES,	SquadListSquad::Make,		SquadListSquad::Del		},
	{SquadListBrit::MAXENTRIES,		SquadListBrit::Make,		SquadListBrit::Del		},
	{SquadListGesch::MAXENTRIES,	SquadListGesch::Make,		SquadListGesch::Del		},
	{0}
};

int	Profile::SquadListRef::AcBitsSquad(int sqline)
{
	if (sqline!=0)
		return (1<<Squadron(sqline).numacoriginal)-1;
	else
		return 	AcBitsFirstSquad();
}

bool	Profile::SquadListRef::SetAcBitsFirstSquad(int pattern)
{
	if (pointer->squadsizes[pointer->squadronsizeentry].size!=SquadListOneSquad::MAXENTRIES)
		return false;
	else
	{
		((SquadListOneSquad*)pointer)->acnumfirst=pattern;
		return true;
	}

}


int	Profile::SquadListRef::AcBitsFirstSquad()
{
	if (!pointer)
		return	0x0fff;
	if (pointer->squadsizes[pointer->squadronsizeentry].size==SquadListOneSquad::MAXENTRIES)
		return 	((SquadListOneSquad*)pointer)->acnumfirst;
	else
		return (1<<Squadron(0).numacoriginal)-1;
}
void		Profile::DeleteSquadAt(int index)
{
	Squad&	delsq=squadlist[index];
	if (delsq.instance)
	{
		info_airgrp *a=*Persons2::ConvertPtrUID(delsq.instance);
		Persons2::delUID(delsq.instance);
		delete a;
	}

	SquadNum squadnum=delsq.squadnum;
	delsq.Clear();
	int	pack;
	if (!Todays_Packages.GetSquadEntry(squadnum,pack))
		if (attackmethod<AM_LWPACKS)
		{
			BritSquadron*	sq=Node_Data[squadnum];
			if (sq->totestatus>=PS_PLANNING)
				sq->totestatus=PS_AT_5;
			sq->usedacbits=0;

			
		}
		else
		{
			Gruppen*	sq=Node_Data[squadnum];
			sq->totestatus=PS_AT_30;
			sq->periodsuntilready=0;
		}
	else
		if (attackmethod<AM_LWPACKS)
			if (index==0)
			{
				BritSquadron*	sq=Node_Data[squadnum];
				sq->usedacbits&=~squadlist.AcBitsFirstSquad(); 
			}
			else
				INT3
		else
			if (this != &Todays_Packages[pack])
				INT3;
	UniqueID*	wpref=&route;
	while (*wpref)
	{
		info_waypoint* wp=Persons2::ConvertPtrUID(*wpref);
		if (wp->applygroup.Evaluate()==index)
		{
			Persons2::delUID(*wpref);		
			*wpref=wp->nextwp;
			info_waypoint* wpnext=Persons2::ConvertPtrUID(*wpref);
			if (wpnext)
				wpnext->prevwp=wp->prevwp;
			delete wp;
		}
		else
		{
			wpref=&wp->nextwp;
		}
	}
	for (int i2=index,mi2=squadlist.Max()-1;i2<mi2;i2++)
		SwapNeighborSquadsAt(i2);
	squadlist.pointer->numsquadrons--;
	if (squadlist.Max()==1)
	{
		SquadListOneSquad* newlist=(SquadListOneSquad*)SquadList::squadsizes[1].make();
		newlist->squadronsizeentry=1;
			newlist[0][0]=squadlist[0];
		newlist->numsquadrons=1;
		newlist->acnumfirst=0; 
		SquadList::squadsizes[squadlist.pointer->squadronsizeentry].remove(squadlist.pointer);
		squadlist.pointer=newlist;
		squadlist.SetAcBitsFirstSquad(0xfff);
	}

}

void		Profile::SwapNeighborSquadsAt(int a)
{
	int	b=a+1;
	Squad&	s0=squadlist[a];
	Squad&	s1=squadlist[b];
	if (s0.squadnum==SQ_ZERO)
	{
		s0=s1;
		s1.Clear();
	}
	else
	if (s1.squadnum==SQ_ZERO)
	{
		s1=s0;
		s0.Clear();
	}
	else
	{
		Squad	spare=s0;
		s0=s1;
		s1=s0;
	}
	UniqueID*	wpref=&route;
	while (*wpref)
	{
		info_waypoint* wp=Persons2::ConvertPtrUID(*wpref);
		if (wp->applygroup.Evaluate()==a)
			wp->applygroup=b;
		elseif (wp->applygroup.Evaluate()==b)
			wp->applygroup=a;
		wpref=&wp->nextwp;
	}
	for (int r=1;raidnumentries[r].squadliststart<=b;r++)
		if (raidnumentries[r].squadliststart==a)
			raidnumentries[r].squadliststart=b;
		elseif (raidnumentries[r].squadliststart==b)
			raidnumentries[r].squadliststart=a;
}

MAKEFIELD(UniqueID,UID_NULL,IllegalSepID);
struct PackageList  Todays_Packages={NULL};

enum UniqueID  info_waypoint::NextWP(int squadline,int targetnum)
{
	UniqueID rv=nextwp;
	while (rv)
	{
		info_waypoint* wp=Persons2::ConvertPtrUID(rv);
		if (wp->applywave.Evaluate()!=ENABLE_COMPLEX_VAL)
			if (targetnum==wp->applywave.Evaluate())
				return rv;
			else
			{}
		else
		if (wp->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL)
			if (wp->applygroup.Evaluate()==squadline)
				return rv;
			else
			{}
		else
			return rv;
		rv=wp->nextwp;
	};
	return	rv;
}
void	PackageList::UpDatePackageTimes()
{
}

static	Profile::BetterRule	Type_To_Rule[]=
{
		Profile::BR_B_SPITWL	,
		Profile::BR_B_SPITWL	,
		Profile::BR_B_HURRWL	,
		Profile::BR_B_HURRWL	,

		Profile::BR_NONE,
		Profile::BR_NONE,

		Profile::BR_R_109FONLY,
		Profile::BR_R_110BONLY+Profile::BR_R_110FONLY,

		Profile::BR_R_JU87ONLY	,

		Profile::BR_R_DO17ONLY	,
		Profile::BR_R_JU88ONLY	,
		Profile::BR_R_HE111ONLY
};

Gruppen*	NodeData::FindNearestGruppen(UniqueID closepoint,WaderName wname,int minavailac,Profile::BetterRule br)
{
	Coords3D	loc=Persons2::ConvertPtrUID(closepoint)->World;
	struct	TypeOrWaderTest
	{	
		int	comparitor;
		virtual bool operator()(Gruppen*)=0;
	};
	struct	WaderTest:TypeOrWaderTest
	{
		WaderTest(WaderName i)	{comparitor=i;}
		bool operator()(Gruppen* grupp)
		{	return (Node_Data.geschwader[grupp->wadernum].wadername==comparitor);	}
	};
	struct	TypeTest:TypeOrWaderTest
	{
		TypeTest(Profile::BetterRule i)	{comparitor=i;}
		bool operator()(Gruppen* grupp)
		{	return (Type_To_Rule[Node_Data.geschwader[grupp->wadernum].aircrafttype]&comparitor)!=0;	}
	};

	WaderTest	wadertest(wname);
	TypeTest	typetest(br);
	TypeOrWaderTest* testp=(&wadertest);
	if (wname==WN_BETTERRULE)
		testp=&typetest;
	TypeOrWaderTest& test=*testp;

	Gruppen*		squadron=NULL;
	int			bestrange=0x7fffffff;
	int		rangeaddto109s=METRES30KM;
	if (Save_Data.flightdifficulty[FD_109FUEL])
		rangeaddto109s=0;
	int	mingruppac=Gruppen::MIN_GRUPPEAC,minstaffac=10;
	if (br&Profile::BR_R_ANYFIGHTER)
		mingruppac=Gruppen::MIN_GRUPPEFIGHTERS,minstaffac=12;

	if (minavailac>=60)
	{
		if (minavailac>=90)
		{
			for(Gruppen*	grupp=Node_Data.gruppe;grupp[0].squadron;grupp+=3)
			{
				if (test(grupp))
				if (	grupp[0].acavail>=mingruppac		&&!grupp[0].Busy()
					&&	grupp[1].acavail>=mingruppac		&&!grupp[1].Busy()
					&&	grupp[2].acavail>=mingruppac		&&!grupp[2].Busy()
					)
				{
					Coords3D loc2=Persons2::ConvertPtrUID(grupp[0].homeairfield)->World;
					int range0=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z);
					loc2=Persons2::ConvertPtrUID(grupp[1].homeairfield)->World;
					int range1=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z);
					loc2=Persons2::ConvertPtrUID(grupp[2].homeairfield)->World;
					int range2=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z);
					int	brt=bestrange;
					if (Node_Data.geschwader[grupp->wadernum].aircrafttype==PT_ME109)
						brt-=rangeaddto109s;
					if (range0<brt&& range1<brt&& range2<brt)
					{
						if (range0<range1)
							if (range1<range2)
								bestrange=range2;
							else
								bestrange=range1;
						else
							if (range0<range2)
								bestrange=range2;
							else
								bestrange=range0; 
						if (Node_Data.geschwader[grupp->wadernum].aircrafttype==PT_ME109)
							bestrange+=rangeaddto109s;
						squadron=grupp;
					}
				}
			}
		}
		else
		{
			for(Gruppen*	grupp=Node_Data.gruppe;grupp[1].squadron;grupp++)
			{
				if (test(grupp))
				if (	grupp[0].acavail>=mingruppac		&&!grupp[0].Busy()
					&&	grupp[0].wadernum==grupp[1].wadernum 
					&&	grupp[1].acavail>=mingruppac		&&!grupp[1].Busy()
					)
				{
					Coords3D loc2=Persons2::ConvertPtrUID(grupp[0].homeairfield)->World;
					int range0=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z);
					loc2=Persons2::ConvertPtrUID(grupp[1].homeairfield)->World;
					int range1=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z);
					int	brt=bestrange;
					if (Node_Data.geschwader[grupp->wadernum].aircrafttype==PT_ME109)
						brt-=rangeaddto109s;
					if (range0<brt&& range1<brt)
					{
						if (range0<range1)
								bestrange=range0;
							else
								bestrange=range1;
						squadron=grupp;
					}
				}
			}
		}
	}
	else
		if (minavailac<6)
		{
			for(Gruppen*	grupp=Node_Data.gruppe;grupp->squadron;grupp++)
				if (!grupp->periodsuntilready && grupp->acavail>=minavailac)
					if (test(grupp))
					{
						Coords3D loc2=Persons2::ConvertPtrUID(grupp->homeairfield)->World;
						int range=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z);
							if (!Node_Data.geschwader[grupp->wadernum].reconn)
								if (grupp->acavail<=10)
									range+=METRES100KM;
								else
									range+=METRES200KM;
						int	brt=bestrange;
						if (Node_Data.geschwader[grupp->wadernum].aircrafttype==PT_ME109)
							brt-=rangeaddto109s;
						if (range<brt)
						{
							bestrange=range;
							squadron=grupp;
						}
					}
		}
		else
		{
			if (minavailac>=Gruppen::MIN_GRUPPEAC)
				minavailac=mingruppac;
			for(Gruppen*	grupp=Node_Data.gruppe;grupp->squadron;grupp++)
				if (!grupp->periodsuntilready && grupp->acavail>=minavailac)
					if (test(grupp))
					{
						Coords3D loc2=Persons2::ConvertPtrUID(grupp->homeairfield)->World;
						int range=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z);
						int	brt=bestrange;
						if (Node_Data.geschwader[grupp->wadernum].aircrafttype==PT_ME109)
							brt-=rangeaddto109s;
						if (range<brt)
						{
							bestrange=range;
							squadron=grupp;
						}
					}
		}
	return (squadron);
}

static int Times_Per_Tote[]=
{
	SECSPERHR,
	SECSPERHR,
	30*SECSPERMIN,
	20*SECSPERMIN,
	5*SECSPERMIN,
	4*SECSPERMIN,
	2*SECSPERMIN,
	0,
	0,
	20*SECSPERMIN,
	4*SECSPERMIN,
	1*SECSPERMIN,
};

static	int	Ranges_Per_Tote[]=
{
		MILES1000,
		MILES1000,
		MILES100,
		MILES100,
		MILES15,
		MILES10,
		0,
		MILES20,
		MILES20,
		MILES100,
		MILES10,
		0,
		MILES40,
		MILES40,
		MILES40,
		MILES40,
		MILES40,
		MILES40,
		MILES40,
		MILES40,
		MILES40,
		MILES40,
		MILES40,

};

UWord	Available_Masks[]=
{
	0x0001,0x0003,0x0007,0x000f,
	0x001f,0x003f,0x007f,0x00ff,
	0x01ff,0x03ff,0x07ff,0x0fff,
	0x0fff,0x0fff,0x0fff,0x0fff,
	0x0fff,0x0fff,0x0fff,0x0fff,
	0x0fff,0x0fff,0x0fff,0x0fff,
	0x0fff,0x0fff,0x0fff,0x0fff
};
UByte	Bit_Count_Nibble[]=
{
	0,1,1,2,
	1,2,2,3,
	1,2,2,3,
	2,3,3,4
};

BritSquadron*	NodeData::FindNearestBritSquad(UniqueID closepoint,int minavailac,Profile::BetterRule br,SquadNum after)
{

	Float trgvelx = 0, trgvelz = 0;
	Coords3D	loc=Persons2::ConvertPtrUID(closepoint)->World;
	if (Persons2::GetBandFromUID(closepoint)==SagBAND)
	{
		const Coords3D corner={35*1024*1024,0,27*1024*1024};
		if (loc.X>corner.X || loc.Z<corner.Z)
		{
			info_itemS* i=Persons2::ConvertPtrUID(closepoint);
			if (i && i->Status.size==AIRSTRUCSIZE)
			{
			Math_Lib.high_sin_cos(i->hdg, trgvelx, trgvelz);
			FP deltadist = 100.0 * loc.Y / 10.0;
			loc.X += trgvelx * deltadist;
			loc.Z += trgvelz * deltadist;
					
				Coords3D w;
#if BOB_LINUX
				bool havew=true;
				if (info_airgrpPtr(*i)->wpref)
					w=Persons2::ConvertPtrUID(info_airgrpPtr(*i)->wpref)->World;
				else
				{
					int tp=0,ts=0;
					havew=false;
					if (Todays_Packages.GetACSquadEntry(closepoint,tp,ts))
					{
						info_itemS* dl=Persons2::ConvertPtrUID(Todays_Packages[tp].doglegloc);
						if (dl) { w=dl->World; havew=true; }
					}
				}
				if (havew)
				{
#else
				if (info_airgrpPtr(*i)->wpref)
					w=Persons2::ConvertPtrUID(info_airgrpPtr(*i)->wpref)->World;
				else
				{
					int tp,ts;
					Todays_Packages.GetACSquadEntry(closepoint,tp,ts);
					UniqueID doglegloc=Todays_Packages[tp].doglegloc;
					w=Persons2::ConvertPtrUID(doglegloc)->World;
				}
#endif
				w.X-=loc.X;
				w.Z-=loc.Z;
				Coords3D bottom={loc.X,loc.Y,corner.Z};
				if (w.Z)
					bottom.X+=(float(w.X)/w.Z)*(corner.Z-loc.Z);
				Coords3D right={corner.X,loc.Y,loc.Z};
				if (w.X)
					right.Z+=(float(w.Z)/w.X)*(corner.X-loc.X);
				if (bottom.X<corner.X)
					loc=bottom;
				else
				if (right.Z>corner.Z)
					loc=right;
				else
					loc=corner;
#if BOB_LINUX
				}
#endif
			}
		}
	}
	int excludegroup=IDS_GROUP_11;
	if (br&Profile::BR_B_ALLOWGRP11)
		excludegroup=0;
	enum	GroupMatch {GM_SAMEAF,GM_SAMESECT,GM_SAMEGROUP,GM_FOUND,GM_NOTFOUND};
	if (after)
	{
		if ((br&Profile::BR_B_EITHERWL)==Profile::BR_B_EITHERWL)
			br%=Type_To_Rule[BritSquadronPtr(Node_Data[after])->actype];

		GroupMatch	groupmatch=GM_NOTFOUND;
		UniqueID firstaf=Node_Data[after].homeairfield;
		UniqueID firstsector=TargetFighterFieldPtr(Node_Data[firstaf])->getsectoruid();
		UniqueID testsectaf;
		int				bestrangefound=0x40000000;
		BritSquadronPtr	bestsquadfound=NULL;
		for (BritSquadron*	brsq=Node_Data.squadron;brsq->squadron;brsq++)
			if (brsq->squadron!=after && !brsq->usedacbits && brsq->acavail>=12 && brsq->totestatus>Profile::PS_ORDER_30 && brsq->homeairfield!=UID_AF_NEWCASTLE)
			{
				if ((Type_To_Rule[brsq->actype]&br))
					if (brsq->homeairfield==firstaf)
						return brsq;
					else
						if ((testsectaf=TargetFighterFieldPtr(Node_Data[brsq->homeairfield])->getsectoruid())==firstsector)
						{
			
							Coords3D loc2=Persons2::ConvertPtrUID(brsq->homeairfield)->World;
							int range=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z)+Ranges_Per_Tote[brsq->totestatus];
							if (groupmatch>GM_SAMESECT || range<bestrangefound)
							{
								bestrangefound=range;
								groupmatch=GM_SAMESECT;
								bestsquadfound=brsq;
							}
							continue;
						}
				if (groupmatch>GM_SAMESECT)
				{
					Coords3D loc2=Persons2::ConvertPtrUID(brsq->homeairfield)->World;
					int range=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z)+Ranges_Per_Tote[brsq->totestatus];
					if (groupmatch==GM_NOTFOUND || range<bestrangefound)
					{
 						bestrangefound=range;
						groupmatch=GM_FOUND;
						bestsquadfound=brsq;
					}
				}
			}
		if (groupmatch!=GM_NOTFOUND)
			return	bestsquadfound;
	}
	elseif (minavailac>=-1 && minavailac<=12)
	{
		int bestdist=MILES1000;
		BritSquadron* best=NULL;
		if (minavailac==-1)
			minavailac=12;
		if (br & Profile::BR_B_LEADOPTNL)
		{
			for (BritSquadron*	brsq=Node_Data.squadron;brsq->squadron;brsq++)
				if ((Type_To_Rule[brsq->actype]&br) && brsq->totestatus>Profile::PS_ORDER_30 && brsq->homeairfield!=UID_AF_NEWCASTLE)
					if (excludegroup==0 || TargetFighterFieldPtr(Node_Data[brsq->homeairfield])->getsectoraf()->groupname!=excludegroup)
					{
						ULong	availbits=Available_Masks[brsq->acavail];
						availbits &= ~ brsq->usedacbits;
						int avail = Bit_Count_Nibble[availbits&15];
						avail += Bit_Count_Nibble[(availbits>>4)&15];
						avail += Bit_Count_Nibble[(availbits>>8)&15];
						if (avail>=minavailac)
						{
 							Coords3D loc2=Persons2::ConvertPtrUID(brsq->homeairfield)->World;
							int range=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z)+Ranges_Per_Tote[brsq->totestatus];
							if (range<bestdist)
							{
								bestdist=range;
								best=brsq;
							}
						}

					}
		}
		else
		{
			for (BritSquadron*	brsq=Node_Data.squadron;brsq->squadron;brsq++)
				if ((Type_To_Rule[brsq->actype]&br) && brsq->totestatus>Profile::PS_ORDER_30 && brsq->homeairfield!=UID_AF_NEWCASTLE)
					if (excludegroup==0 || TargetFighterFieldPtr(Node_Data[brsq->homeairfield])->getsectoraf()->groupname!=excludegroup)
					{
						if (brsq->usedacbits==0 && brsq->acavail>minavailac)
						{
 							Coords3D loc2=Persons2::ConvertPtrUID(brsq->homeairfield)->World;
							int range=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z)+Ranges_Per_Tote[brsq->totestatus];
							if (range<bestdist)
							{
								bestdist=range;
								best=brsq;
							}
						}


					}

		}
		if (best)
			return best;
	}
	else
	{
		int	numspitsqreq=-minavailac;
		if (numspitsqreq<0)
			numspitsqreq=minavailac/10;
		int	numhurrsqreq=0;
		if (br & Profile::BR_B_HURRTEST)
			if (br & Profile::BR_B_SPITTEST)
			{
				numhurrsqreq=numspitsqreq/2;
				numspitsqreq-=numhurrsqreq;
			}
			else
			{
				numhurrsqreq=numspitsqreq;
				numspitsqreq=0;
			}
		int				bestrangesq=MILES1000*4;
		BritSquadron*	bestsq=NULL;
		for (BritSquadron*	brsq=Node_Data.squadron;brsq->squadron;brsq++)
			if (!brsq->usedacbits && brsq->acavail>=12 && (Type_To_Rule[brsq->actype]&br) && brsq->totestatus>Profile::PS_ORDER_30&& brsq->homeairfield!=UID_AF_NEWCASTLE)
				if (excludegroup==0 || TargetFighterFieldPtr(Node_Data[brsq->homeairfield])->getsectoraf()->groupname!=excludegroup)
				{
					int	countsame[2]={0,0};
					int	reqsame[2]={numspitsqreq,numhurrsqreq};
					BritSquadron* selsquads[2][8];
					int			selsqranges[2][8];
					int		worstranges[2]={MILES1000,MILES1000};
					UniqueID	sectbase=TargetFighterFieldPtr(Node_Data[brsq->homeairfield])->getsectoruid();
					for (BritSquadron*	brsqm=brsq;brsqm->squadron;brsqm++)
						if (!brsq->usedacbits && brsq->acavail>=12 && (Type_To_Rule[brsq->actype]&br) && brsq->homeairfield!=UID_AF_NEWCASTLE)
							if (TargetFighterFieldPtr(Node_Data[brsqm->homeairfield])->getsectoruid()==sectbase)
							{
								int	typeind=0;
								if (brsq->actype>PT_SPIT_B)
									typeind++;

 								Coords3D loc2=Persons2::ConvertPtrUID(brsq->homeairfield)->World;
								int range=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z)+Ranges_Per_Tote[brsq->totestatus];
								if (countsame[typeind]==reqsame[typeind])
								{
									if (range<worstranges[typeind])
									{
										int	worstrange=worstranges[typeind];
										int overloc;
										for (overloc=0;overloc<reqsame[typeind];overloc++)
											breakif (selsqranges[typeind][overloc]==worstrange);
										selsqranges[typeind][overloc]=range;
										selsquads[typeind][overloc]=brsqm;
										for (overloc=0;overloc<reqsame[typeind];overloc++)
											if (selsqranges[typeind][overloc]>range)
												range=selsqranges[typeind][overloc];
										worstranges[typeind]=range;
									}
								}
								else
								{
									selsquads[typeind][countsame[typeind]]=brsqm;
									selsqranges[typeind][countsame[typeind]]=range;
									countsame[typeind]++;
								}
							}
					if (reqsame[0]==countsame[0]&&reqsame[1]==countsame[1])
					{
						int range=worstranges[0]+worstranges[1];
						if (bestrangesq>range)
						{
							bestsq=brsq;
							bestrangesq=range;
						}
					}
				}
		if (bestsq)
			return bestsq;
	}

	BritSquadron*	squadron=NULL;
	int			bestrange=0x7fffffff;
	if (minavailac > 12)
		minavailac = 12;
	{for (BritSquadron*	brsq=Node_Data.squadron;brsq->squadron;brsq++)
		if (!brsq->usedacbits && brsq->acavail>=minavailac && brsq->totestatus>Profile::PS_ORDER_30 && brsq->homeairfield!=UID_AF_NEWCASTLE)
			if (excludegroup==0 || TargetFighterFieldPtr(Node_Data[brsq->homeairfield])->getsectoraf()->groupname!=excludegroup)
			{
				Coords3D loc2=Persons2::ConvertPtrUID(brsq->homeairfield)->World;
				int range=Math_Lib.distance3d(loc.X-loc2.X,0,loc.Z-loc2.Z);
				if (range<bestrange)
				{
					bestrange=range;
					squadron=brsq;
				}
	}		}
	return (squadron);
}


SquadNum PackageList::FindSquad(Profile::AttackMethod duty,UniqueID doglegloc,UniqueID targetloc,int minavailac,Profile::BetterRule br,SquadNum after)
{
	if (duty<Profile::AM_LWPACKS)
	{
		Squadron* squad=Node_Data.FindNearestBritSquad(targetloc,minavailac,br,after);
		if (squad)
			return squad->squadron;
		else
			return	SQ_ZERO;
	}
	else
	{
		Profile::BetterRule	acmask;
		if (duty==Profile::AM_DECOYPATROL || duty>=Profile::AM_DETACHED)
			acmask=Profile::BR_R_ANYFIGHTER;
		elseif (duty==Profile::AM_DIVEBOMB)
			acmask=Profile::BR_R_JU87ONLY+Profile::BR_R_110BONLY;
		else
			acmask=Profile::BR_R_FLATBOMB+Profile::BR_R_110BONLY;
		br&=acmask;
		acmask%=br+Profile::BR_R_110BONLY;
		Squadron* grup=Node_Data.FindNearestGruppen(doglegloc,WN_BETTERRULE,minavailac,br);
		if (grup)
			return grup->squadron;
		if (minavailac>Gruppen::MIN_GRUPPEFIGHTERS)
			if (br&Profile::BR_R_ANYFIGHTER)
				grup=Node_Data.FindNearestGruppen(doglegloc,WN_BETTERRULE,Gruppen::MIN_GRUPPEFIGHTERS,br);
			else
				grup=Node_Data.FindNearestGruppen(doglegloc,WN_BETTERRULE,Gruppen::MIN_GRUPPEAC,br);
		if (grup)
			return grup->squadron;

		grup=Node_Data.FindNearestGruppen(doglegloc,WN_BETTERRULE,minavailac,acmask);
		if (grup)
			return grup->squadron;
		if (minavailac>Gruppen::MIN_GRUPPEFIGHTERS)
			if (br&Profile::BR_R_ANYFIGHTER)
				grup=Node_Data.FindNearestGruppen(doglegloc,WN_BETTERRULE,Gruppen::MIN_GRUPPEFIGHTERS,acmask);
			else
				grup=Node_Data.FindNearestGruppen(doglegloc,WN_BETTERRULE,Gruppen::MIN_GRUPPEAC,acmask);
		if (grup)
			return grup->squadron;
		return	SQ_ZERO;
	}
}

int PackageList::FindPackage()
{
	int p=0;
	while (p<Profile::MAX_PACKS && pack[p].packagestatus!=Profile::PS_SPARE)
		p++;
	if (p<Profile::MAX_PACKS)
		return (p);
	p=0;
	while (p<Profile::MAX_PACKS && !pack[p].route)
		p++;
	if (p<Profile::MAX_PACKS)
		return (p);
	return -1;
}

int	PackageList::GetSquadACCountFromGrupp(int requested,int available,int duty)
{
	if (requested>=10)
		if (duty>=Profile::AM_DETACHED)
			requested=12;
		else
			if (requested>=30)
				if (available<40 && available>=36)
					requested=12;
				else
					if (available>=30)
						requested=10;
					else
						requested=Gruppen::MIN_STAFFELAC;
			else
			if (requested>=20)
				if (available>=24)
					requested=12;
				else
					if (available>=20)
						requested=10;
					else
						requested=Gruppen::MIN_STAFFELAC;
			else
			if (requested>=10)
				if (available>=12)
					requested=12;
				else
					if (available>10)
						requested=10;
					else
						requested=Gruppen::MIN_STAFFELAC;
	return	requested;
}

int	Todays_Packages_NewPackage(UniqueID targ,Directives::RAF::Miss& missiondesc,int targetalt)
{
	int* actypecounts=NULL;
	int	actypecountarr[4];

	int	numhurr=missiondesc.hurr.numac;
	int	numspit=missiondesc.spit.numac;
	if (numhurr>=12)
		numhurr=-numhurr/12;
	if (numspit>=12)
		numspit=-numspit/12;
	if (numhurr>0 && numspit!=0)
		numhurr=-1;
	if (numspit>0 && numhurr!=0)
		numspit=-1;


	int numac=numhurr+numspit;
	if (numac==0)
	{
		numac=-1;
	}
	if (numac<0)
	{
		actypecountarr[PT_SPIT_A]=3;
		actypecountarr[PT_HURR_A]=3;
		actypecounts=actypecountarr;
	}


	int maxsq = Todays_Packages.SquadronsPlanned(NAT_RAF);
	maxsq = Profile::MAXRAFPLANNEDSQUADRONS - maxsq;
	int numsq;
	if (numac  > 0)
	{
		numsq = 1;
	}
	else
		numsq = - numac;

	if (numsq > maxsq)
	{
		numac = -maxsq;
	}
	if (targetalt<missiondesc.mainalt)
		targetalt=missiondesc.mainalt;
	int rv = -1;
	if (numac != 0)
		rv=Todays_Packages.NewPackage(targ,NAT_RAF,missiondesc.packageattackmethod,numac,missiondesc.acselectionrules,targetalt,actypecounts);
	if (rv!=-1)
	{
		Todays_Packages[rv].AddAttackWP(0,missiondesc.packageattackmethod,missiondesc.mainalt);
		Todays_Packages[rv].SetSubMethod(PT_SPIT_A,missiondesc.spit.what,missiondesc.spit.formation);
		Todays_Packages[rv].SetSubMethod(PT_HURR_A,missiondesc.hurr.what,missiondesc.hurr.formation);
		Todays_Packages[rv].ReorderPackage(AttackMethodField::Make());
	}
	return rv;
}

int	Todays_Packages_NewPackage(UniqueID targ,Directives::LW::Miss& missiondesc,UniqueID* secondarytrg, bool Gruppe,int* actypecounts)
{
	int attfighters, detfighters, retfighters;
	if (Gruppe)
	{
		attfighters = -(3 * missiondesc.attfighters);
		detfighters = -(3 * missiondesc.detfighters);
		retfighters = -(3 * missiondesc.retfighters);
	}else
	{
		attfighters = missiondesc.attfighters;
		detfighters = missiondesc.detfighters;
		retfighters = missiondesc.retfighters;
	}

 	int maxsq = Todays_Packages.SquadronsPlanned(NAT_LUF);
	maxsq = Profile::MAXLWPLANNEDSTAFFELN - maxsq;

	int bmbsq;
	int bombers = missiondesc.bombers;
	if (bombers==0)
		bombers=-1;
	if 	 (missiondesc.bombers < 0)
		bmbsq = - missiondesc.bombers;
	else
		bmbsq = (missiondesc.bombers+9)/10;

	int attsq;
	int detsq;
	int retsq;

	if 	 (attfighters < 0)
		attsq = - attfighters;
	else
		attsq = attfighters/12;

	if 	 (detfighters < 0)
		detsq = - detfighters;
	else
		detsq = detfighters/12;

	if 	 (retfighters < 0)
		retsq = - retfighters;
	else
		retsq = retfighters/12;
	

	int reqsq;
	reqsq =  bmbsq + attsq  + detsq + retsq;
	if (reqsq > maxsq)
	{
		if (maxsq!=0)
		{
			maxsq-=1;
			reqsq-=1;
			bmbsq = 1+ maxsq * bmbsq / reqsq;
			attsq = maxsq * attsq / reqsq;
			detsq = maxsq * detsq / reqsq;
			retsq = maxsq * retsq / reqsq;
			bombers = -bmbsq;
			attfighters =  -attsq;
			detfighters =  -detsq;
			retfighters = -retsq;

		}else
		{
			bombers = 0;
			attfighters = 0;
			detfighters = 0;
			retfighters = 0;
		}
	}
	if (bombers<-48) 	bombers=-48;
	int rv=-1;
	if (bombers)
	{
		rv=Todays_Packages.NewPackage(targ,NAT_LUF,missiondesc.bomberattackmethod,bombers,missiondesc.acselectionrules,missiondesc.mainalt,actypecounts);
		if (rv==-1)
		{
			if (missiondesc.bomberattackmethod==Profile::AM_DIVEBOMB)
				missiondesc.bomberattackmethod=Profile::AM_LEVELBOMB;
			else
				missiondesc.bomberattackmethod=Profile::AM_DIVEBOMB;
			rv=Todays_Packages.NewPackage(targ,NAT_LUF,missiondesc.bomberattackmethod,bombers,missiondesc.acselectionrules,missiondesc.mainalt,actypecounts);
		}
	}
 	if (rv!=-1)
	{
		if (secondarytrg)
		{
			Todays_Packages[rv].ShareSecondaries(secondarytrg,missiondesc.mainalt);

		}
		Todays_Packages[rv].AddNumerousEscorts(
					attfighters, detfighters, retfighters,
					missiondesc.acselectionrules,*(AttackMethodField*)&missiondesc.escortmethods,missiondesc.mainalt,actypecounts);

			Todays_Packages[rv].SetSubMethod(Profile::AM_DETACHED,missiondesc.formations[2]);
			Todays_Packages[rv].SetSubMethod(Profile::AM_ATTACHED,missiondesc.formations[1]);
			Todays_Packages[rv].SetSubMethod(Profile::AM_RETURNESCORT,missiondesc.formations[3]);
			Todays_Packages[rv].ReorderPackage(missiondesc.escortmethods);
			Todays_Packages[rv].CalcRoutePositionsAndTime();
			if (Todays_Packages[rv].break109)
			{
				Todays_Packages[rv].SetSubMethod(Profile::AM_DETACHED,Profile::SM_ANYA2A);
				Todays_Packages[rv].SetSubMethod(Profile::AM_ATTACHED,Profile::SM_ANYA2A);
			}

			Todays_Packages[rv].ReorderPackage(missiondesc.escortmethods);
	}
	else
		INT3;
	return rv;
}


void	Profile::ShareSecondaries(UniqueID* secondarytrg,int alt)
{
	int secondaries=1;
	while (		(secondaries < TargetGroup::MAXSECONDARIES)
			&&	(secondarytrg[secondaries-1])
		)
	{
		AddAttackWP(secondaries,attackmethod, alt);
		packagetarget[secondaries] = secondarytrg[secondaries-1];
		secondaries++;
	}
	ShareSecondaries(secondaries);
}

void	Profile::ReShareSecondaries()
{
	int secondaries=0;
	while (packagetarget[secondaries])
	{
		secondaries++;
	}
	ShareSecondaries(secondaries);

}

void	Profile::ShareSecondaries(int secondaries)
{
	if (attackmethod<AM_LWPACKS)
		return;
	int	bombers=0;
	int sq=0;
	for (int max=squadlist;sq<max;sq++)
		if ((squadlist[sq].method&AM_GROUPMASK)==AM_LWPACKS)
			bombers++;
	sq=0;
	while ((squadlist[sq].method&AM_GROUPMASK)!=AM_LWPACKS)
		sq++;
	for (int sec=0;secondaries;secondaries--,sec++)
		for (int bc=0,maxbc=(bombers+secondaries-1)/secondaries;bc<maxbc;bc++)
		{
			squadlist[sq].targetindex=sec;
			if (--bombers)
				do{	sq++;
				}while ((squadlist[sq].method&AM_GROUPMASK)!=AM_LWPACKS);
		}


}
int PackageList::NewPackage(UniqueID targ,Nationality nat, Profile::AttackMethod duty,int initialbombers,Profile::BetterRule br,int mainalt,int* actypecounts)
{
	int firstbomberreq=initialbombers;

	if (firstbomberreq<0)
		if (duty==Profile::AM_PATROL||duty==Profile::AM_INTERCEPT )
			firstbomberreq=12;
		else
			if (firstbomberreq<-9)
				firstbomberreq=90;
			else
				firstbomberreq=30;

	SquadNum sq;
	int p;
	TargetNoDetail*	targp=Node_Data[targ];
	UniqueID dogleg=targ;
	if (	nat!=NAT_RAF
		&&	targp 
		&&	targp->truedefenses&targp->TSS_TargetGroup 
		&& TargetGroupPtr(targp)->doglegs[0]
		)
		dogleg=TargetGroupPtr(targp)->doglegs[0];

	sq = FindSquad(duty,dogleg,targ,firstbomberreq, br);
	if (sq <= 0)
		return -1;
	p = FindPackage();
	if (p < 0)
		return p;

	pack[p].attackmethod=duty;
	pack[p].flags=0;
	int	neededraidnums;
	if (duty==Profile::AM_PATROL||duty==Profile::AM_INTERCEPT || !germanisauto)
		neededraidnums=Profile::RNEC_RAF;
	else
		neededraidnums=Profile::RNEC_LWMAXREQ;
	pack[p].raidnumentries=new Profile::RaidNumEntry[neededraidnums];
	for (int i=1;i<neededraidnums;i++)
	{
		pack[p].raidnumentries[i].squadliststart=Profile::RNEC_LISTVALISLASTREC;
		pack[p].raidnumentries[i].detector=0;
		pack[p].raidnumentries[i].raidnum=neededraidnums;
	}
	pack[p].raidnumentries[0].squadliststart=0;
	if (localplayer==nat)
	{
		pack[p].raidnumentries[0].detector=Profile::ACCONTACTBASE;
		if (nat==NAT_RAF)
			pack[p].raidnumentries[0].raidnum=++nextsortienum;
		else
			pack[p].raidnumentries[0].raidnum=++nextraidnum;
	}
	else
	{
		pack[p].raidnumentries[0].detector=0;
		pack[p].raidnumentries[0].raidnum=0;
	}

	pack[p].packagestatus=Profile::PS_PLANNED;
	pack[p].packagetarget[0]=targ;
	pack[p].doglegloc=dogleg;
	if (!mainalt)
		mainalt=FT_10000;
	pack[p].route=pack[p].MakePrimaryRoute(mainalt);
	pack[p].CountWaypoints();

	pack[p].packagetarget[0]=targ;
	pack[p].doglegloc=dogleg;

	pack[p].AddNumerousSquadrons(initialbombers,duty,sq,br,actypecounts);
	return p;
}
void	Profile::AddNumerousEscorts(int initialclosefighters,int initialfarfighters,int initialreturnfighters,Profile::BetterRule br,int* actypecounts)
{
	AddNumerousEscorts(initialclosefighters,initialfarfighters,initialreturnfighters,br,AttackMethodField::Make(),METRES3000,actypecounts);

}
AttackMethodField	Profile::AddNumerousEscorts(int initialclosefighters,int initialfarfighters,int initialreturnfighters,Profile::BetterRule br,AttackMethodField am,int alt,int* actypecounts)
{
	AddAttackWP(0,attackmethod, alt);
	if (initialclosefighters||initialfarfighters||initialreturnfighters)
	{
		AddAttackWP(-1,AM_PATROL, alt);
	}
	AddNumerousSquadrons(initialclosefighters,Profile::AM_ATTACHED,SQ_ZERO,br,actypecounts);
	AddNumerousSquadrons(initialfarfighters,Profile::AM_DETACHED,SQ_ZERO,br,actypecounts);
	AddNumerousSquadrons(initialreturnfighters,Profile::AM_RETURNESCORT,SQ_ZERO,br,actypecounts);

	SubMethod sm = SM_ANYA2A;
	if (br & BR_R_DSTRAFE)
		sm = SM_DOSTRAFFEGROUND;
	SetSubMethod(Profile::AM_DETACHED, sm);
	sm = SM_ANYA2A;
	if (br & BR_R_ASTRAFE)
		sm = SM_DOSTRAFFEGROUND;
	SetSubMethod(Profile::AM_ATTACHED, sm);

	if (attackmethod>=Profile::AM_LWPACKS)
		am=FixCloseEscortPositions(Profile::AM_LWPACKS,am);
	else
		am=FixCloseEscortPositions(Profile::AM_RAF,am);
	am=FixCloseEscortPositions(Profile::AM_ATTACHED,am);
	am=FixCloseEscortPositions(Profile::AM_DETACHED,am);
	am=FixCloseEscortPositions(Profile::AM_RETURNESCORT,am);
	return am;
}
void Profile::SetSubMethod(Profile::AttackMethod escorttype,FormationTypeIndex formation)
{
	for (int num=squadlist.Max()-1;num>=0;num--)
		if ((squadlist[num].method&AM_GROUPMASK)==escorttype)
		{
			squadlist[num].FormType() =  (squadlist[num].formtype%FORMTYPE_SQUAD)+formation;
		}
}
void Profile::SetSubMethod(Profile::AttackMethod escorttype, Profile::SubMethod sm)
{
	for (int num=squadlist.Max()-1;num>=0;num--)
		if ((squadlist[num].method&AM_GROUPMASK)==escorttype)
		{
			squadlist[num].submethod = sm;
		}
}
void Profile::SetSubMethod(PlaneTypeSelect actype, Profile::SubMethod sm,FormationTypeIndex formation)
{
	for (int num=squadlist.Max()-1;num>=0;num--)
		if ((Node_Data[squadlist[num].squadnum].AcType()&-2)==actype)
		{
			squadlist[num].submethod = sm;
			squadlist[num].FormType() =  (squadlist[num].formtype%FORMTYPE_SQUAD)+formation;
		}
}

static 	 bool	SquadUsedUpInBetterRules(Profile::BetterRule& br,int*	actypecounts,SquadNum sq,int numsquads=1)
{
	if (sq && actypecounts)
	{
		PlaneTypeSelect	pt=PlaneTypeSelect(sq);
		if (sq>=PT_BADMAX)
			pt=Node_Data[sq].AcType();
		if (pt<PT_BRIT_NONFLY)
			pt=PlaneTypeSelect(pt&-2);
		if (actypecounts[pt]<=numsquads)
		{
			br%=Type_To_Rule[pt];
			actypecounts[pt]=0;
			return true;
		}
		else
			actypecounts[pt]-=numsquads;
	}
	return false;
}

int	Profile::AddNumerousSquadrons(int initialbombers,Profile::AttackMethod duty,SquadNum sq,BetterRule br,int* actypecounts)
{
	if (initialbombers==0)	return false;
	int totalsquads=1;
	Nationality nat=NAT_RAF;
	if ((duty&Profile::AM_GROUPMASK)!=Profile::AM_RAF)
		nat=NAT_LUF;
	int numspareslots = Todays_Packages.SquadronsPlanned(nat);
	if (nat==NAT_RAF)
		numspareslots = Profile::MAXRAFPLANNEDSQUADRONS - numspareslots;
	else
		numspareslots = Profile::MAXLWPLANNEDSTAFFELN - numspareslots;
	if (numspareslots==0)
		return 0;
	if ((duty&Profile::AM_GROUPMASK)==Profile::AM_RAF)
	{
		if (sq)
			sq=AddSquadron(initialbombers,duty,0,sq);
		else
			sq=AddSquadron(initialbombers,duty,0,br);
		if (!sq) 
			return 0;
		SquadUsedUpInBetterRules(br,actypecounts,sq);
		if (initialbombers<0)
			for (;sq && initialbombers<-1;initialbombers+=1)
			{
				if (--numspareslots==0)	return totalsquads;
				sq=AddSquadron(-1,duty,0,br,sq);
				SquadUsedUpInBetterRules(br,actypecounts,sq);
				if(sq) totalsquads++;
			}
		else
			for (;sq && initialbombers>19;initialbombers-=10)
			{
				if (--numspareslots==0)	return totalsquads;
				sq=AddSquadron(-1,duty,0,br,sq);
				SquadUsedUpInBetterRules(br,actypecounts,sq);
				if(sq) totalsquads++;
			}
	}
	else
	{
		int	totalbombers=initialbombers;
		if (totalbombers<0)
			totalbombers=-10*totalbombers;
		int	allocatebombers=totalbombers;
		if (allocatebombers>90)
			allocatebombers=90;
		elseif (allocatebombers>=60)
			allocatebombers=60;
		elseif (allocatebombers>30)
			allocatebombers=30;
		if (sq)
		{
			sq=AddSquadron(allocatebombers,duty,0,sq);
			SquadUsedUpInBetterRules(br,actypecounts,sq);
		}
		else
		{
			sq=AddSquadron(allocatebombers,duty,0,br);
			SquadUsedUpInBetterRules(br,actypecounts,sq);
			while (allocatebombers>0 && !sq)
			{
				allocatebombers-=30;
				sq=AddSquadron(allocatebombers,duty,0,br);
			}
			if (allocatebombers<=0)
				return 0;
		}
		Gruppen* g=Node_Data[sq];
		if (allocatebombers>=60)
			if (g->gruppennum==Squadron::GN_3)
				allocatebombers=30;
			elseif (g->gruppennum==Squadron::GN_2)
				allocatebombers=60;
		if (!sq) return false;
		int	acpergrupp=Gruppen::MIN_GRUPPEAC;
		if ((duty&Profile::AM_GROUPMASK)!=AM_LWPACKS)
			acpergrupp=Gruppen::MIN_GRUPPEFIGHTERS;
		if (allocatebombers<30)
		{
			if (allocatebombers>=20)
			{
			if (--numspareslots==0)	return totalsquads;
				AddSquadron(-1,duty,0,sq);
				SquadUsedUpInBetterRules(br,actypecounts,sq);
				totalsquads++;
			}
		}
		else
			do{
				for (int ab=30,cb=2;ab<=allocatebombers;)
				{
					while (--cb>=0)
					{
			if (--numspareslots==0)	return totalsquads;
						AddSquadron(-1,duty,sq);
						SquadUsedUpInBetterRules(br,actypecounts,sq);
					}
			if (--numspareslots==0)	return totalsquads;
					if (AddSquadron(40,duty,sq))
						totalsquads+=1;
					ab+=30;
					cb=3;
					if (ab<=allocatebombers)
					{
						sq=SquadNum(sq+1);
						Gruppen* gr=Node_Data[sq];
						if (gr->periodsuntilready || gr->acavail<acpergrupp)
							allocatebombers-=30;
					}
					
				}
				totalbombers-=allocatebombers;
				if (totalbombers>0)
				{
					while (allocatebombers-30>=totalbombers)
					{
						allocatebombers-=30;
					}
					sq=SQ_ZERO;
					while (!sq && allocatebombers>0)
					{
			if (--numspareslots==0)	return totalsquads;
						sq=AddSquadron(allocatebombers,duty,0,br,sq);
						if (!sq)
							allocatebombers-=30;
						else
						{
							SquadUsedUpInBetterRules(br,actypecounts,sq);
							totalsquads+=1;
						}
					}
				}
			}while (totalbombers>0 && allocatebombers>0);
	}
	return	totalsquads;
}

SquadNum	Profile::AddSquadron(int numac,Profile::AttackMethod duty,SquadNum sn)
{
	return	Profile::AddSquadron(numac,duty,0,sn);
}

SquadNum	Profile::AddSquadron(int numac,Profile::AttackMethod duty,int targnum,BetterRule br,SquadNum after)
{
	if (numac<=0)
	{
		if (duty==AM_PATROL||duty==AM_INTERCEPT)
			numac=12;
		else
			if (numac<-9)
				numac=90;
			else
				numac=30;
	}
	SquadNum sn;
	{
		sn=PackageList::FindSquad(duty,doglegloc,packagetarget[targnum],numac,br,after);	
	}
	return	Profile::AddSquadron(numac,duty,targnum,sn);
}

SquadNum	Profile::AddSquadron(int numac,Profile::AttackMethod duty,int targnum,SquadNum sn)
{

	if (duty==AM_PATROL||duty==AM_INTERCEPT)
	{
		if ((numac < 0) || (numac> 12))
			numac=12;
	}
	else
	{
		if (numac<-9)
			numac=90;
		else if (numac < 0)
			numac=30;
	}




	if (!sn)
		return SQ_ZERO;
	Squadron *squad=Node_Data[sn];
	if (	numac==40
		&& (squad->acavail<40 || duty==AM_DECOYPATROL || duty >=AM_DETACHED)
		)
		return SQ_ZERO;
	if (sn>SQ_LW_START)
		numac=PackageList::GetSquadACCountFromGrupp(numac,squad->acavail,duty);

	info_airgrp* a=new info_airgrp;
	a->uniqueID.count=Persons2::assignuid(SagBAND);
	a->package=this;
	Squad* newsquad=
		(squadlist+=a->uniqueID.count);
	Persons2::tabulateUID(a);
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_SAGUID"))
		fprintf(stderr,"[saguid] squad sn=%d uid=%u -> instance=%u numac=%d (pack squads now %d)\n",
			(int)sn, (unsigned)a->uniqueID.count, (unsigned)newsquad->instance,
			(int)numac, (int)squadlist.Max());
#endif
	newsquad->SetSquad(sn);
	a->inform=
		newsquad->numacleft=
			newsquad->numacoriginal=numac;

	if ( (sn<SQ_LW_START) == (Todays_Packages.localplayer==NAT_RAF) )
		newsquad->playercansee=true;
	else
		newsquad->playercansee=false;
	newsquad->submethod=SM_ANYA2A;

	if (sn<SQ_LW_START)
	{
		int	newacmask=0;
		if (BritSquadronPtr(*squad)->usedacbits)
		{
			if (numac<3)
				for (int account=0,masktest=1;account<numac;masktest+=masktest)
				{
					if ((BritSquadronPtr(*squad)->usedacbits&masktest)==0)
					{
						newacmask+=masktest;
						account++;
				}	}
			else
				for (int account=0,masktest=7;account<numac;masktest<<=3)
					if ((BritSquadronPtr(*squad)->usedacbits&masktest)==0)
					{
						newacmask+=masktest;
						account+=3;
					}
		}
		else
			newacmask=(1<<numac)-1;
		BritSquadronPtr(*squad)->usedacbits+=newacmask;
		squadlist.SetAcBitsFirstSquad(newacmask);
	}
	else
	{
		GruppenPtr grupp=*squad;
		if (grupp->periodsuntilready==0)
			if (Node_Data.geschwader[grupp->wadernum].reconn)
				grupp->periodsuntilready=-2;
			else
				grupp->periodsuntilready=-1;
		else
			if (numac>6)
				grupp->periodsuntilready--;
		squadlist.SetAcBitsFirstSquad(0x0fff);
	}

	newsquad->method=duty;

	a->duty=duty;
	a->attmethod=0;
	a->pattern=0;
	a->radiosilence = 0;


	FormationTypeIndex	flightform,interform=FTI_SAME;
	if		(duty>=AM_ATTACHED)
				flightform=FTW_FINGER+FTS_ASTERN;
	else if	(duty>=AM_DETACHED || duty==AM_DECOYPATROL)			
				flightform=FTW_SCWARM+FTS_VIC;
	else if	(duty>=AM_LWPACKS)
		if (numac%5==0)
				flightform=FTW_LWVIC+FTS_ASTERN;
		else
				flightform=FTW_LWVIC+FTS_DIAMOND;
	else
				flightform=FTW_RAFVIC+FTS_DIAMOND;
	if (duty<AM_ATTACHED)
	{
		int		inccount=-(operator-(newsquad,squadlist)!=0);
		if (inccount<0)
		{
			Squad* possparent=newsquad-1;
			if (possparent->squadnum!=newsquad->squadnum)
			{
				inccount=0;
				for (possparent=&squadlist[0];possparent!=newsquad;possparent++)
					if ((possparent->method&-8)==(duty&-8))
						inccount=1+((possparent->formtype&FORMTYPE_COURSEPOS)>>FORMTYPE_COURSEPOS_SH);
			}
		}
		if (inccount>=0)
		{
			if (numac==10 && squad->acavail>=40)
							interform=FTIP_LEFTBACK+FTC_MAINFL+FormationTypeIndex(inccount<<FORMTYPE_COURSEPOS_SH);
			else
				if (duty<AM_LWPACKS)
							interform=FTIP_GRUPIII+FORMTYPE_INTERCHILD+FTC_RAF+FormationTypeIndex(inccount<<FORMTYPE_COURSEPOS_SH);
				else
					if (duty<AM_DETACHED)
							interform=FTIP_GRUPIII+FORMTYPE_INTERCHILD+FTC_MAINFL+FormationTypeIndex(inccount<<FORMTYPE_COURSEPOS_SH);
					else
						if ((duty&7)==0)
							interform=FTIP_GRUPIII+FORMTYPE_INTERCHILD+FTC_CEILING+FormationTypeIndex((inccount<<FORMTYPE_COURSEPOS_SH));
						else
							interform=FTIP_GRUPIII+FORMTYPE_INTERCHILD+FormationTypeIndex(FTC_RAF+((duty-AM_DETACHED)<<FORMTYPE_COURSESEL_SH)+(inccount<<FORMTYPE_COURSEPOS_SH));
		}
		else
		{
			Squad* possparent=newsquad-1;
			FormationTypeIndex pft=FormationTypeIndex(possparent->formtype);
			if (pft&FORMTYPE_INTERPAIR==FTIP_LEFTBACK)
				interform=(pft%FORMTYPE_INTERPAIR)+FTIP_ASTERN;
			else
			if (pft&FORMTYPE_INTERPAIR==FTIP_ASTERN)
				interform=(pft%FORMTYPE_INTERPAIR)+FTIP_LEFT;
			else
				interform=FormationTypeIndex(pft^FORMTYPE_INTERCHILD);
		}
	}
	else
	{
		assert(newsquad-squadlist,"Not attached to anything");
		Squad* possparent=NULL;
		int inccount=0;
		for (possparent=newsquad-1;operator-(possparent,squadlist);possparent--)
			if ((possparent->method&-8)==(newsquad->method&-8))
				inccount++;
		if ((duty&7)==0)
			interform=FTIP_ASTERN+FTC_FWDLVL+FormationTypeIndex((inccount<<FORMTYPE_COURSEPOS_SH));
		else
			interform=FTIP_GRUPIII+FTC_FWDLVL+FormationTypeIndex(((duty&7)<<FORMTYPE_INTERPAIR_SH)+(inccount<<FORMTYPE_COURSEPOS_SH));
	}


	a->form=flightform+interform;
	newsquad->FormType() = flightform+interform;
	a->bombs=0;
	a->movecode=AUTOSAG_WAITTAKEOFF;
	newsquad->takeofftime=MMC.currtime+5*SECSPERMIN+sn*5;
#if defined(BOB_LINUX)
	{ static int td=-1; if (td<0) td=getenv("BOB_TRACE_DET")?1:0; if (td) { extern void bdg_bt_line(const char*); char b[64]; snprintf(b,sizeof b,"[newsq] t=%d sn=%d tk=%d",(int)MMC.currtime,(int)sn,(int)newsquad->takeofftime); bdg_bt_line(b); } }
#endif
	newsquad->SetStatus(Profile::PS_PLANNED);
	route=MakeWayPoints(targnum,operator-(newsquad,squadlist),duty,sn);

	return sn;
}
AttackMethodField		Profile::FixCloseEscortPositions(AttackMethod escorttype,AttackMethodField amf)
{
	if (escorttype==AM_RAF)
		return	FixRAFPositions(escorttype,amf);

	if (escorttype==AM_LWPACKS || escorttype==AM_DETACHED)
		return	FixIndipendentPositions(escorttype,amf);

	int totalmain=0,totalescort=0;
	for (int num=squadlist.Max()-1;num>=0;num--)
		if ((squadlist[num].method&AM_GROUPMASK)==AM_LWPACKS)
			totalmain++;
		else if ((squadlist[num].method&AM_GROUPMASK)==escorttype)
			totalescort++;

	if (totalescort+totalmain==0)
		return	amf;	
	int	bitsneeded=(totalescort+totalmain-1)/totalmain;
	if (bitsneeded>6)
	{
		bitsneeded=6;
		totalescort-=bitsneeded*totalmain;
		for (int num=squadlist.Max()-1;totalescort>0;num--)
			if ((squadlist[num].method&AM_GROUPMASK)==escorttype)
			{
				squadlist[num].method=AM_DETACHED;
				totalescort--;
			}
		totalescort=bitsneeded*totalmain;
	}
	int bitsset=0;
	for (int i=escorttype+6;i!=escorttype;i--)
		bitsset+=amf[AttackMethod(i)];
	if (bitsset<bitsneeded)
		for (int i=escorttype+6;i!=escorttype;i--)
			if (!amf[AttackMethod(i)])
			{
				bitsset++;
				amf|=AttackMethod(i);
				breakif(bitsset==bitsneeded);
			}
	if (bitsset>bitsneeded)
		for (int i=escorttype+6;i!=escorttype;i--)
			if (amf[AttackMethod(i)])
			{
				bitsset--;
				amf%=AttackMethod(i);
				breakif(bitsset==bitsneeded);
			}
	int atfullcount=totalescort-totalmain*(bitsneeded-1);
	AttackMethodField amf2=amf;
	int	currbombercounter=0;
	Squad*	bombersquad=&squadlist[0];
	Squad*	fightersquad=&squadlist[0];
	forever
	{	
		while(currbombercounter<atfullcount)
		{
			while ((bombersquad->method&AM_GROUPMASK)!=AM_LWPACKS)
				bombersquad++;
			for (int i=escorttype+6;i!=escorttype;i--)
				if (amf2[AttackMethod(i)])
				{
					while ((fightersquad->method&AM_GROUPMASK)!=escorttype)
						fightersquad++;
					info_airgrp* a=Persons2::ConvertPtrUID(fightersquad->instance);
					a->leader=bombersquad->instance;
					fightersquad->method=AttackMethod(i);
					FormationTypeIndex interform=FormationTypeIndex((currbombercounter<<FORMTYPE_COURSESEL_SH)&FORMTYPE_COURSEPAIR);
					interform+=FormationTypeIndex(FTIP_GRUPIII+((i&7)<<FORMTYPE_INTERPAIR_SH));
					fightersquad->FormType()=interform+(fightersquad->formtype%(FORMTYPE_INTERPAIR+FORMTYPE_COURSEPAIR));
					fightersquad++;
				}
			currbombercounter++;
			bombersquad++;
		}
		if (atfullcount!=totalmain)
		{
			atfullcount=totalmain;
			for (int i=escorttype+6;i!=escorttype;i--)
				if (amf2[AttackMethod(i)])
				{
					amf2%=AttackMethod(i);
					break;
				}
		}
		else
			break;
	}
	return amf;
}
AttackMethodField	Profile::FixRAFPositions(AttackMethod flyingmethod,AttackMethodField amf)
{
	squadlist[0].FormType()=FTC_RAF;
	UniqueID leader=squadlist[0].instance;
	for (int s=1,max=squadlist,form=FTC_RAF;s<max;s++,form+=FTIP_GRUPIII)
	{
		squadlist[s].FormType()=FormationTypeIndex(form);
		info_airgrp* a=Persons2::ConvertPtrUID(squadlist[s].instance);
		a->leader=leader;
	}
	return amf;
}
AttackMethodField	Profile::FixIndipendentPositions(AttackMethod flyingmethod,AttackMethodField amf)
{
	int totalmain=0,totalbits=1;
	int	squadlistMax=squadlist;
	int previd=-1;
	flyingmethod=AttackMethod(flyingmethod&AM_GROUPMASK);
	AttackMethodField	optionsset,amfr;
	optionsset=0;
	if (flyingmethod==AM_DETACHED)
	{
		optionsset<<AM_CEILING<<AM_HIGH<<AM_FORWARD_HIGH<<AM_FORWARD<<AM_FORWARD_LOW<<AM_LATE;
		optionsset&=amf;

		totalbits=optionsset.Count();
	}
	{for (int num=0;num<squadlistMax;num++)
		if ((squadlist[num].method&AM_GROUPMASK)==flyingmethod)
			if (squadlist[num].squadnum!=previd)
			{
				previd=squadlist[num].squadnum;
				totalmain++;
	}		}

	int	flperbit=17;
	if (totalbits)	
		flperbit=totalmain/totalbits;
	while (flperbit>16)
	{
		assert (flyingmethod==AM_DETACHED,"Only get multiple bits for detached");
		for (int i=AM_CEILING;i<=AM_LATE;i++)
			if (!amf[AttackMethod(i)])
			{
				amf|=AttackMethod(i);
				break;
			}
			assert (i<=AM_LATE," More flights than methods!");
		totalbits++;
		flperbit=totalmain/totalbits;
	}
	if (totalmain==0)
		return	amf;

	int	sqnum=0;
	while (sqnum<squadlistMax && (squadlist[sqnum].method&AM_GROUPMASK)!=flyingmethod)
		sqnum++;
	int	am;
	if (flyingmethod==AM_DETACHED)
		am=AM_CEILING;
	else
		am=squadlist[sqnum].method;
	while (totalbits)
	{
		int	newlayoutcoursesel;
		if (flyingmethod==AM_DETACHED)
		{
			while (!amf[AttackMethod(am)])
				am++;
			newlayoutcoursesel=FTC_CEILING+((am-AM_CEILING)<<FORMTYPE_COURSESEL_SH);
		}
		elseif (flyingmethod==AM_LWPACKS)
			newlayoutcoursesel=FTC_MAINFL;
		else
			newlayoutcoursesel=FTC_RAF;
		flperbit=totalmain/totalbits;
		totalbits--;
		totalmain-=flperbit;
		for (int flnum=0;flnum<flperbit;flnum++)
		{
			while((squadlist[sqnum].method&AM_GROUPMASK)!=flyingmethod)
				sqnum++;

			int	newlayout=(flnum<<FORMTYPE_COURSEPOS_SH)+newlayoutcoursesel;
			int	newescform=squadlist[sqnum].formtype&FORMTYPE_INTERPAIR;
			int	wingsquad=squadlist[sqnum].formtype&FORMTYPE_WINGSQUAD;
			int	previd=squadlist[sqnum].squadnum;
			UniqueID	leadinst=squadlist[sqnum].instance;
			info_airgrp*	a=Persons2::ConvertPtrUID(leadinst);
			if (sqnum==0)
				a->leader=ENABLE_COMPLEX_VAL;
			else
				a->leader=UID_NULL;
			squadlist[sqnum].FormType()=FormationTypeIndex(newlayout+newescform+wingsquad);
			squadlist[sqnum].method=AttackMethod(am);
			for (	sqnum++;
					sqnum<squadlistMax	&&	squadlist[sqnum].squadnum==previd;	
					sqnum++
				)
			{  	
				switch (newescform)
				{
				case	FTIP_GRUPII:	newescform=FTIP_GRUPIII;	break;
				case	FTIP_GRUPIII:	newescform=FTIP_GRUPII;		break;

				case	FTIP_AHEAD:		newescform=FTIP_ASTERN;		break;
				case	FTIP_ASTERN:	newescform=FTIP_LEFT;		break;
				case	FTIP_LEFT:		newescform=FTIP_LEFTBACK;	break;	
				case	FTIP_LEFTBACK:	newescform=FTIP_AHEAD;		break;

				case	FTIP_ABOVE:		newescform=FTIP_BELOW;		break;
				case	FTIP_BELOW:		newescform=FTIP_ABOVE;		break;
				}

				a=Persons2::ConvertPtrUID(squadlist[sqnum].instance);
				a->leader=leadinst;
				squadlist[sqnum].FormType()=FormationTypeIndex(newlayout+newescform+wingsquad);
				squadlist[sqnum].method=AttackMethod(am);
			}

		}
		am++;
	}
	return	amf;
}
bool	PackageList::FlyableAircraftAvailable()
{
	bool	avail = false;
	return(avail);
}





UniqueID	Profile::MakeWayPoints(int targetnum,int squadinpack,Profile::AttackMethod duty,SquadNum sq)
{

	UniqueID	tof,tol,ipf,ipl,ldf,ldl;
	GetKeyMainWPs(tof,tol,ipf,ipl,ldf,ldl);
	UniqueID takeoff=Node_Data[sq].homeairfield;

	squadlist[squadinpack].takeoffwp=InsertWpBetween(tof,tol,takeoff,wpatakeoffno,squadinpack,ENABLE_COMPLEX_VAL, SGR_WPC_TakeOff, METRES00);
	squadlist[squadinpack].landingwp=InsertWpBetween(ldf,ldl,takeoff,wpalandingno,squadinpack,ENABLE_COMPLEX_VAL,SGR_WPC_Landing, FT_3000);
	info_waypointPtr(Persons2::ConvertPtrUID(squadlist[squadinpack].landingwp))->range=METRES2500;
	return tof;
}
UniqueID	Profile::AddAttackWP(int targetnum,Profile::AttackMethod duty,int alt)
{
	UniqueID newwp;
	if (targetnum==-1)
		duty=AM_PATROL;
	switch (duty)
	{
	case	AM_INTERCEPT:
	case	AM_RECON:
	case	AM_DIVEBOMB:
	case	AM_LEVELBOMB:
	case	AM_CHAINBOMB:
		{
			BFieldWaypointActions act=wpbombno;
			switch (duty)
			{
			case	AM_INTERCEPT:	act=wpengagetargetno;alt=METRES500;	break;
			case	AM_RECON:		act=wpreccyno;			break;
			default:				act=wpbombno;			break;	
			}
			UniqueID	tof,tol,ipf,ipl,ldf,ldl;
			GetKeyMainWPs(tof,tol,ipf,ipl,ldf,ldl);
			Coords3D	c3d;
			newwp=InsertWpBetween(ipf,ipl,SavedGlobrefs(SGR_Pack_Target+targetnum),act,ENABLE_COMPLEX_VAL,targetnum,UID_NULL,SGR_WPC_Target,alt);
			info_waypoint*	w=*Persons2::ConvertPtrUID(newwp);
			w->range=METRES7000;
			wpsused++;

	
		}
	break;
	default:
		{
			UniqueID	tof,tol,ipf,ipl,ldf,ldl;
			GetKeyMainWPs(tof,tol,ipf,ipl,ldf,ldl);
			UniqueID newendwp=	InsertWpBetween(ipf,ipl,UID_NULL,wpstartloopno,	ENABLE_COMPLEX_VAL,targetnum,SGR_WPC_PatrolS,alt);
			{
				info_waypoint*	wp1=*Persons2::ConvertPtrUID(newendwp);
				wp1->target=ENABLE_COMPLEX_VAL;
				wp1->position.MakeIcptGRExpr(SGR_WPP_EstPoint,SGR_WPP_IP,false);
				wp1->position[1][1]=alt;
				wp1->position[2][1]=METRES7000;
				wp1->position[2][2]=ANGLES_100Deg;
			}
			newwp=		InsertWpBetween(newendwp,ipl,UID_NULL,wpstoploopchkno,	ENABLE_COMPLEX_VAL,targetnum,SGR_WPC_PatrolE,alt);
			{
				info_waypoint*	wp0=*Persons2::ConvertPtrUID(newwp);
				wp0->position.MakeIcptGRExpr(SGR_WPP_EstPoint,SGR_WPP_IP,false);
				wp0->target=ENABLE_COMPLEX_VAL;
				wp0->position[1][1]=alt;
				wp0->position[2][1]=METRES7000;
				wp0->position[2][2]=ANGLES_260Deg;
			}
			wpsused++;
			wpsused++;
		}
	}
	return	newwp;
}
UniqueID	Profile::MakePrimaryRoute(int Y)
{

	UniqueID rv=UID_Null;
	if (attackmethod>AM_LWPACKS)
	{
		rv=MakeInterceptWP(SGR_WPP_Egress,SGR_Pack_Takeoff,			70,rv,SGR_WPP_BombDisperse,Y/2,wpdisperseno);

		rv=MakeInterceptWP(SGR_WPP_Egress,SGR_WPP_BombDisperse,		70,rv,SGR_WPP_EscDisperse,Y,wpdisperseno);
	}
	else
	{
		rv=MakeInterceptWP(SGR_WPP_Egress,SGR_Pack_Takeoff,		70,rv,SGR_WPP_EscDisperse,Y,wpdisperseno);
	}
	rv=MakeInterceptWP(SGR_WPP_EstPoint,SGR_Pack_Takeoff,		METRES15KM,rv,SGR_WPP_Egress,Y);
	if (attackmethod>AM_LWPACKS)
		info_waypointPtr(Persons2::ConvertPtrUID(rv))->position[2][2]=ANGLES_90Deg;
	else
		info_waypointPtr(Persons2::ConvertPtrUID(rv))->position[2][2]=ANGLES_60Deg;
	rv=MakeInterceptWP(SGR_Pack_Target,SGR_Pack_BlankZero,		METRES100,rv,SGR_WPP_Target,Y);
		info_waypointPtr(Persons2::ConvertPtrUID(rv))->applywave=-2;

	rv=MakeInterceptWP(SGR_Pack_Target,SGR_Pack_BlankZero,		70,rv,SGR_WPP_EstPoint,Y);
		info_waypointPtr(Persons2::ConvertPtrUID(rv))->applywave=-2;

	Ranges	iprange=METRES15KM;
	if (attackmethod<=AM_DIVEBOMB)
		iprange=METRES10KM;

	if (doglegloc!=packagetarget[0].currentid)
	{
		rv=MakeInterceptWP(SGR_WPP_EstPoint,SGR_WPP_DogLeg,			iprange,rv,SGR_WPP_IP,Y);
		rv=MakeInterceptWP(SGR_Pack_DogLeg,SGR_Pack_BlankZero,		METRES1000,rv,SGR_WPP_DogLeg,Y);
	}
	else
	{
		rv=MakeInterceptWP(SGR_WPP_EstPoint,SGR_Pack_Takeoff,	iprange,rv,SGR_WPP_IP,Y);
		rv=MakeInterceptWP(SGR_WPP_IP,SGR_Pack_Takeoff,		10,rv,SGR_WPP_DogLeg,Y);
	}

	if (attackmethod>AM_LWPACKS)
	{
		rv=MakeInterceptWP(SGR_WPP_DogLeg,SGR_WPP_BombRendezvous,	50,rv,SGR_WPP_EscRendezvous,Y);
		rv=MakeInterceptWP(SGR_WPP_DogLeg,SGR_Pack_Takeoff,			50,rv,SGR_WPP_BombRendezvous,Y/2);
	}
	else
	{
		rv=MakeInterceptWP(SGR_WPP_DogLeg,SGR_Pack_Takeoff,		60,rv,SGR_WPP_EscRendezvous,Y);
	}
	return	rv;
}

UniqueID	Profile::MakeInterceptWP(SavedGlobrefs a,SavedGlobrefs b,Ranges distance,UniqueID next,SavedGlobrefs as,int deltaalt,BFieldWaypointActions action )
{
	return 	MakeInterceptWP(a,b,-distance,next,as,deltaalt,action);
}
UniqueID	Profile::MakeInterceptWP(SavedGlobrefs a,SavedGlobrefs b,int percent,	UniqueID next,SavedGlobrefs as,int deltaalt,BFieldWaypointActions action )
{
	UniqueID rv;
	info_waypoint* wp0=new info_waypoint;
	wp0->range=METRES100;
	if (b)
	{
		wp0->position.MakeIcptGRExpr(a,b,(percent>=0));
		wp0->position[1][1]=deltaalt;
		if (percent<0)
			wp0->position[2][1]=-percent;
		else
			wp0->position[2][1]=percent;
		wp0->position[2][2]=0;
	}
	else
	{
		wp0->position.MakeAngWorldPos(a,deltaalt);
		wp0->position[2][0]=-percent;
	}
	wp0->nextwp=next;
	wp0->uniqueID.count=
		rv=Persons2::assignuid(WayPointBAND);
	info_waypoint *wp;
	if (action!=wpacnoactionno)
		wp0->wpact=action;
	Persons2::tabulateUID(wp0);
	if (as!=SGR_Pack_BlankZero)
		wp0->uid=-as;
	if (next)
	{
		wp0=*Persons2::ConvertPtrUID(next);
		wp0->prevwp=rv;
	}
	return rv;
}

bool	Profile::GetKeyMainWPs(UniqueID& firsttakeoff,UniqueID &takeoffarea,UniqueID& targetarea,UniqueID& regrouparea,UniqueID& landingarea,UniqueID& lastlanding)
{
	UniqueID u=route;
	if (!u) 
		return false;
	info_waypoint* w=*Persons2::ConvertPtrUID(u);
	if (w->applygroup.Evaluate()==ENABLE_COMPLEX_VAL)
	{
		firsttakeoff=UID_NULL;
	}
	else
	{
		firsttakeoff=u;
		while (w->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL)
		{
			u=w->NextWP(-1);
			w=*Persons2::ConvertPtrUID(u);
		}
	}
	takeoffarea=u;
	while(w->uid.Evaluate()!=-SGR_WPP_IP)
		w=*Persons2::ConvertPtrUID(u=w->nextwp);
	targetarea=u;
	
	do{
		u=w->NextWP(-1);
		w=*Persons2::ConvertPtrUID(u);
	}while (w->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL);

	regrouparea=u;

	while(w->uid.Evaluate()!=-SGR_WPP_BombDisperse && w->uid.Evaluate()!=-SGR_WPP_EscDisperse)
		w=*Persons2::ConvertPtrUID(u=w->nextwp);
	landingarea=u;
	lastlanding=UID_NULL;
	while (w)
	{
		if (w->uid.Evaluate()==-SGR_WPP_BombDisperse)
			landingarea=u;
		else
			if (!w->nextwp)
				lastlanding=u;
		w=*Persons2::ConvertPtrUID(u=w->nextwp);
	}
		
	return true;


}

UniqueID	Profile::FindSquadWpBetween(UniqueID wp1,UniqueID wp2,int group)
{
	UniqueID u=wp1;
	info_waypoint *w=*Persons2::ConvertPtrUID(u);

	forever
	{
		if (group==w->applygroup.Evaluate())
					return(u);
		if (u==wp2)	
			return(UID_Null);
		w=*Persons2::ConvertPtrUID(u=w->nextwp);
	}
}
UniqueID	Profile::FindTargetWpBetween(UniqueID wp1,UniqueID wp2,SavedGlobrefs targnum)
{

	UniqueID u=wp1;
	info_waypoint *w=*Persons2::ConvertPtrUID(u);

	forever
	{
		if (targnum==w->target)
					return(u);
		if (u==wp2)	
			return(UID_Null);
		w=*Persons2::ConvertPtrUID(u=w->nextwp);
	}
}

UniqueID	Profile::FindSquadWpAfter(UniqueID wp1,UniqueID wp2,int group)
{
	UniqueID u=wp1;
	if (!u || u==wp2)
		return UID_Null;
	info_waypoint *w=*Persons2::ConvertPtrUID(u);
	w=*Persons2::ConvertPtrUID(u=w->nextwp);
	forever
	{
		if (group==w->applygroup.Evaluate())
					return(u);
		if (u==wp2)	
			return(UID_Null);
		w=*Persons2::ConvertPtrUID(u=w->nextwp);
	}
}
UniqueID	Profile::FindTargetWpAfter(UniqueID wp1,UniqueID wp2,SavedGlobrefs targnum)
{
	UniqueID u=wp1;
	if (!u || u==wp2)
		return UID_Null;
	info_waypoint *w=*Persons2::ConvertPtrUID(u);
	w=*Persons2::ConvertPtrUID(u=w->nextwp);
	forever
	{
		if (targnum==w->target)
					return(u);
		if (u==wp2)	
			return(UID_Null);
		w=*Persons2::ConvertPtrUID(u=w->nextwp);
	}
}

void	Profile::RemoveWpBetween(UniqueID&wp1,UniqueID&wp2,UniqueID wptoremove)
{
	if (!wptoremove)
		return;
	info_waypoint *w=*Persons2::ConvertPtrUID(wptoremove);
	info_waypoint *wn=*Persons2::ConvertPtrUID(w->nextwp);
	info_waypoint *wp=*Persons2::ConvertPtrUID(w->prevwp);
	wn->prevwp=w->prevwp;
	wp->nextwp=w->nextwp;
	if (wp1==wptoremove)
		if (wp2==wp1)
			wp2=wp1=w->prevwp;
		else
			wp1=w->nextwp;
	else
		if (wp2==wptoremove)
			wp2=w->prevwp;
	delete(w);
	Persons2::delUID(wptoremove);
}

UniqueID	Profile::InsertWpBetween(UniqueID&wp1,UniqueID&wp2,SavedGlobrefs targetref,BFieldWaypointActions a,int group,int wave,UniqueID targetuid,SavedGlobrefs setgr,int alt)
{
	info_waypoint *w=new info_waypoint;
	UniqueID rv=
		w->uniqueID.count=Persons2::assignuid(WayPointBAND);
	Persons2::tabulateUID(w);

	if (a)
	{
		w->wpact=a;
	}

	if (targetref)
		if (targetref==SGR_WPP_Target || targetref==SGR_WPC_Target || targetref==SGR_WPP_EstPoint)
		{

			w->position.MakeAngWorldPos(targetref,100000);
		}
		else
		{

			w->position.MakeAbsWorldPos(alt);
			w->target=new GlobRefExpr(targetref);
		}
	else
	if (targetuid)
		if (Persons2::getbandfromUID(targetuid)==WayPointBAND)
			w->position.MakeRelWorldPos(targetuid);
		else
		{
			w->position.MakeAbsWorldPos(alt);
			w->target=targetuid;
		}
	else
	{
		w->position.MakeAbsWorldPos(alt);
		w->target=new GlobRefExpr(SGR_Pack_Target);
	}

	w->range=METRES100;
	if (setgr)
		w->uid=-setgr;
	w->applygroup=group;
	w->applywave=wave;
	UniqueID	pu;
	pu=wp1;
	if (wp1==NULL)
	{
		wp1=rv;
		info_waypoint *wp=*Persons2::ConvertPtrUID(wp2);
		wp->prevwp=rv;
		w->nextwp=wp2;
		w->prevwp=UID_NULL;
	}
	else
	if (wp2==NULL)
	{
		info_waypoint *wp=*Persons2::ConvertPtrUID(pu);
		wp->nextwp=rv;
		w->prevwp=wp2;
		w->nextwp=UID_NULL;
		wp2=rv;
	}
	else
	{
		info_waypoint *wp=*Persons2::ConvertPtrUID(pu);
		w->nextwp=wp->nextwp;
		wp->nextwp=rv;
		w->prevwp=pu;
		info_waypoint *wn=*Persons2::ConvertPtrUID(w->nextwp);
		if (wn)
			wn->prevwp=rv;


		if (a && wp1==wp2)
		{
			if (wp->wpact.Evaluate()==0 || wp->wpact.Evaluate()==GOT_UNDEFINED_VAL)
				wp1=rv;
			wp2=rv;
		}
	}
	return rv;
}
int	Profile::CalcRoutePositionsAndTime(int preferredtime,SavedGlobrefs faketo,bool allowETArecalc)
{
	if (faketo==SGR_Pack_BlankZero)
	{
		if (packagetarget[1].operator UniqueID()<SagBAND || packagetarget[1].operator UniqueID()>=SagBANDEND)
			if (packagetarget[2].operator UniqueID()<SagBAND || packagetarget[2].operator UniqueID()>=SagBANDEND)
				faketo=SGR_WPP_DogLeg;
	}


	RecalcRoutePositions();
	int absrvtime;
	int slowestsq;
	primarytargetETA = FindEarliestPrimaryTargetETA(absrvtime,slowestsq);
	if (UniqueID(packagetarget[0])<SagBANDEND || preferredtime > primarytargetETA)
	{
		int delta=primarytargetETA-preferredtime; 
		absrvtime-=delta;
		primarytargetETA -=delta; 
	}
	else
		if (preferredtime)
			NOP;
	int slowestsq_totime = CalcWPAbsTimes(absrvtime,slowestsq );
	if(SetPredictedPointFromETA(faketo,!allowETArecalc))
	{
		RecalcRoutePositions();
		bool timingok=CalcWPTimes();
		if(!timingok && packagestatus<PS_TAKINGOFF)
		{
			primarytargetETA=primarytargetETA+MMC.currtime+SECSPERMIN*2-squadlist[slowestsq].takeofftime;
			SetPredictedPointFromETA(faketo,true);
			RecalcRoutePositions();
			timingok=CalcWPTimes();
			while(!timingok)
			{
				primarytargetETA+=SECSPERMIN;
				SetPredictedPointFromETA(faketo,true);
				RecalcRoutePositions();
				timingok=CalcWPTimes();
			}


		}
	}
	int fuel;
	SquadNum sq;
	if ((sq=CalcFuel(UID_NULL, fuel, fuel,false))!=SQ_ZERO)
		if (	!Todays_Packages.squelchfuelwarning 
			&& (Todays_Packages.localplayer==NAT_RAF)==(attackmethod<AM_LWPACKS)
			)
		Todays_Packages.MessageBoxFuelWarning(sq);

	return	(slowestsq_totime);
}
void	Profile::RecalcRoutePositionsAndTime()
{
	RecalcRoutePositions();
	CalcWPTimes();


}
void	Profile::RecalcRoutePositions()
{
	SetTargetGlobrefs();
	RecalcPrimaryPositions();

}

void	Profile::SetTargetGlobrefs(bool fixconvoys)
{

	Persons2::SetLoc(SGR_Pack_DogLeg,doglegloc);
	Persons2::SetLoc(SGR_Pack_Takeoff,packagetakeoff);
	for (int gr=0;gr<=9;gr++)
		if (packagetarget[gr])
			Persons2::SetLoc(SGR_Pack_Target+gr,packagetarget[gr]);
		else
			Persons2::SetLoc(SGR_Pack_Target+gr,0);

}

void	Profile::RecalcPrimaryPositions()
{
	{
		Persons2::SetLoc(SGR_Pack_Takeoff,packagetakeoff);
	}
	SetGlobRefsForRoute(route);
	RepositionSubWaypoints(route);
}

#if BOB_LINUX
static void bob_dump_expr(EventVal& e, int depth)
{
	if (depth > 8) { fprintf(stderr, "..."); return; }
	if (!e.complex) { fprintf(stderr, "%d", e.value); return; }
	Expr* x = e.complex;
	if (x->type == Expr::EXPR_GLOB) {
		int g = ((GlobRefExpr*)x)->globrefind;
		fprintf(stderr, "GR[%d]=%d", g, Persons2::GetLoc(g));
		return;
	}
	if (x->type == Expr::EXPR_ICPT) {
		Coords3D d = {0, 0, 0};
		UniqueID rv = x->EvalW(d);
		fprintf(stderr, "<icpt rv=%d d=(%d,%d,%d) len=%d>", (int)rv, d.X, d.Y, d.Z, x->Evaluate(0));
	}
	fprintf(stderr, "%s{", x->FnName());
	for (int i = 0; i < x->Arguments() && i < 12; i++) {
		EventVal* a = x->ArgLine(i);
		if (i) fprintf(stderr, ", ");
		if (a) bob_dump_expr(*a, depth + 1); else fprintf(stderr, "null");
	}
	fprintf(stderr, "}");
}
static void bob_dump_route_globrefs(UniqueID wpuidstart, int passes, bool failed)
{
	fprintf(stderr, "[wpfix] route %d: %s after %d pass(es)\n", (int)wpuidstart,
	        failed ? "UNRESOLVED waypoint(s)" : "resolved", passes);
	for (int gr = SGR_Pack_Takeoff; gr <= SGR_Pack_Target9; gr++)
		fprintf(stderr, "%sPack[%d]=%d", gr == SGR_Pack_Takeoff ? "[wpfix]   " : " ", gr, Persons2::GetLoc(gr));
	fprintf(stderr, "\n");
	int n = 0;
	for (UniqueID wpuid = wpuidstart; wpuid && n < 64; n++) {
		info_waypoint* w = *Persons2::ConvertPtrUID(wpuid);
		if (!w) { fprintf(stderr, "[wpfix]   wp %d: NULL\n", (int)wpuid); break; }
		int code = w->uid.Evaluate();
		bool keyed = (w->uid != GOT_UNDEFINED_VAL && w->uid > -SGR_WPP_Landing);
		bool done = keyed && Persons2::GetLoc(-w->uid) != GOT_UNDEFINED_VAL;
		fprintf(stderr, "[wpfix]   wp %d uid=%d act=%d %s pos=", (int)wpuid, code, w->wpact.Evaluate(),
		        !keyed ? "(not keyed)" : done ? "ok" : "FAILED");
		bob_dump_expr(w->position, 0);
		{ Coords3D c = {0, 0, 0}; UniqueID rv = w->position.EvalW(c);
		  fprintf(stderr, " evalw=%d world=(%d,%d,%d)", (int)rv, w->World.X, w->World.Y, w->World.Z); }
		fprintf(stderr, " target=");
		bob_dump_expr(w->target, 0);
		fprintf(stderr, "\n");
		wpuid = w->nextwp;
	}
	fflush(stderr);
}
#endif
void	Profile::SetGlobRefsForRoute(UniqueID wpuidstart)
{
	for (int gr=SGR_WPP_TakeOff;gr<=SGR_WPP_Msg9;gr++)
			Persons2::SetLoc(gr,GOT_UNDEFINED_VAL);

	bool donesome,failedsome;
	int	passes=0;
	do{
		passes++;
		donesome=failedsome=false;
		UniqueID wpuid=wpuidstart;
		while (wpuid)
		{
			info_waypoint* w=*Persons2::ConvertPtrUID(wpuid);
			if (w->uid!=GOT_UNDEFINED_VAL && w->uid>-SGR_WPP_Landing)
				if (Persons2::GetLoc(-w->uid)==GOT_UNDEFINED_VAL)
				{
					w->World.X=w->World.Y=w->World.Z=0;
					UniqueID failiure=w->position.EvalW(w->World);
					if (!failiure)
					{
						if (w->target!=GOT_UNDEFINED_VAL || w->target.complex)
							if (w->target.Evaluate()!=GOT_UNDEFINED_VAL)
							{
								COORDS3D& base=
									Persons2::ConvertPtrUID(UniqueID(w->target.Evaluate()))->World;
								w->World.X+=base.X;
								w->World.Y+=base.Y;
								w->World.Z+=base.Z;
								Persons2::SetLoc(-w->uid,w->uniqueID.count);
								donesome=true;
							}
							else
								failedsome=true;
						else
						{
							Persons2::SetLoc(-w->uid,w->uniqueID.count);
							donesome=true;
						}
					}
					else
						failedsome=true;

				}
			wpuid=w->nextwp;
		}
	}while (donesome);
#if BOB_LINUX
	if (failedsome || getenv("BOB_TRACE_WPFIX"))
		bob_dump_route_globrefs(wpuidstart, passes, failedsome);
#endif
	if (failedsome)	
		_Error.EmitSysErr("Couldn't fix up recursive waypoints after %i passes",passes); 
}

bool	Profile::SetPredictedPointFromETA(SavedGlobrefs faketo,bool recalcfromETA)
{
	info_itemSPtr p=Persons2::ConvertPtrUID(packagetarget[0]);
	if (p->Status.size>=MOBILESIZE) 
		if (recalcfromETA || p->Status.size<AIRSTRUCSIZE)
		{
			int	ptetadelta=0;
			if (attackmethod==AM_PATROL)
				ptetadelta=30*SECSPERMIN;
			info_grndgrpPtr g=*p;
			Coords3D startpos=p->World;
			int	starttime=MMC.currtime;
			info_waypointPtr w=Persons2::ConvertPtrUID(g->wpref);
			if (!w && p->Status.size==AIRSTRUCSIZE)
			{
				int p,s;
				if (Todays_Packages.GetACSquadEntry(packagetarget[0],p,s))
				{
					w=Persons2::ConvertPtrUID(Todays_Packages[p].route);
					starttime=Todays_Packages[p][s].takeofftime;
				}

			}
			int	sqnum=-10,trgnum=-10;
			if (w)
			{
				if (w->World.Y==0x80000000)
					w->position.EvalW(w->World);
				ULong d;
				UWord hw;
				Math_Lib.InterceptHdg(startpos.X,startpos.Z,w->World.X,w->World.Z,d,hw);
				if (faketo)
					forever
					{
						int	eta=w->etas.Evaluate();
						if ((eta)==ENABLE_COMPLEX_VAL)
						{
							int	vel=w->vel.Evaluate();
								vel=g->GetCruiseAt(startpos);
							eta=starttime+d/vel;
						}
					breakif (eta>primarytargetETA+ptetadelta);
						starttime=eta;
						startpos=w->World;
						info_waypointPtr w2=w;
						w=Persons2::ConvertPtrUID(w->NextWP(sqnum,trgnum));
						if (w)
						{
							if (w->World.Y==0x80000000)
								w->position.EvalW(w->World);
							Math_Lib.InterceptHdg(startpos.X,startpos.Z,w->World.X,w->World.Z,d,hw);
					breakif (w2->uid== -faketo);
						}
						else
						{
							break;
						}

					}

				if (w==NULL && faketo && p->Status.size>=AIRSTRUCSIZE)
				{


					
					startpos=g->World;
					starttime=MMC.currtime;
					w=Persons2::ConvertPtrUID(g->wpref);
					if (w)
					{
						Math_Lib.InterceptHdg(startpos.X,startpos.Z,w->World.X,w->World.Z,d,hw);
					}
				}
				Angles h=Angles(hw);
				int	time=primarytargetETA+ptetadelta-starttime;
				if (w==NULL || time<0)
					time=0;
				Float sh,ch;
				Math_Lib.high_sin_cos(h,sh,ch);
				int cruisevel=g->GetCruiseAt(startpos);
				int	dist=cruisevel*time;
				if (dist>METRES200KM)
					dist=METRES200KM;
			if((p->Status.size >= AIRSTRUCSIZE) && (dist > d))
				dist = d;
				Coords3D	estloc=startpos;
				estloc.X+=dist*sh;
				estloc.Z+=dist*ch;
				UniqueID wu=route;
				info_waypointPtr wp=NULL; 
				while (wu)
				{
					wp=Persons2::ConvertPtrUID(wu);
					breakif(wp->uid.Evaluate()==-SGR_WPP_EstPoint);
					wu=wp->nextwp;
				}
				assert(wu && wp && wp->uid.Evaluate()==-SGR_WPP_EstPoint)
				sh=Math_Lib.DistanceSquared(estloc.X-wp->World.X,estloc.Z-wp->World.Z);
				wp->World.X=estloc.X;
				wp->World.Z=estloc.Z;
				wp->etas=primarytargetETA;
				wp->position.MakeAbsWorldPos();
				wp->position.RecalcDeltasToMatch(estloc);
				return true;
			}
			else
				return false;
		}
		else
		{
			
			int	sqnum=-10,trgnum=-10;
			info_grndgrpPtr g=*p;
			UniqueID wu=g->wpref;
			int	starttime=MMC.currtime;
			{int p,s;
			if (Todays_Packages.GetACSquadEntry(packagetarget[0],p,s))
			{
				sqnum=s;
				trgnum=Todays_Packages[p][s].targetindex;
				if (!wu)
					wu=(Todays_Packages[p].route);
				if (Todays_Packages[p][s].takeofftime>starttime)
					starttime=Todays_Packages[p][s].takeofftime;
				
			}}
			UniqueID buwu=wu;
			info_waypointPtr w=Persons2::ConvertPtrUID(wu);
			int bustarttime=starttime;
			if (w)
			{
				int	intercepttime;
				Coords3D startpos=p->World;

				if (faketo)
				{
					int	starttime=MMC.currtime;
					ULong d;
					UWord hw;
					Math_Lib.InterceptHdg(startpos.X,startpos.Z,w->World.X,w->World.Z,d,hw);
					int localstarttime=starttime;
					while(wu)
					{
						info_waypointPtr w2=Persons2::ConvertPtrUID(wu);
						int	eta=w2->etas.Evaluate();
						if ((eta)==ENABLE_COMPLEX_VAL)
						{
							int	vel=w2->vel.Evaluate();
								vel=g->GetCruiseAt(startpos);
							eta=localstarttime+d/vel;
						}
						localstarttime=eta;
						
						wu=w2->NextWP(sqnum,trgnum);
						if (w2->uid.Evaluate()==-faketo)
						{
							startpos=w2->World;
							w=Persons2::ConvertPtrUID(wu);
							Math_Lib.InterceptHdg(startpos.X,startpos.Z,w->World.X,w->World.Z,d,hw);
							starttime=localstarttime;
							break;
						}
						Math_Lib.InterceptHdg(startpos.X,startpos.Z,w2->World.X,w2->World.Z,d,hw);
					}
#if BOB_LINUX
					if (getenv("BOB_TRACE_PREDPT"))
						fprintf(stderr,"[predpt] faketo=%d walk %s: startpos=(%d,%d,%d) tgtWorld=(%d,%d,%d) firstwp=%d\n",
						        (int)faketo, wu ? "found" : "ran out", startpos.X,startpos.Y,startpos.Z,
						        p->World.X,p->World.Y,p->World.Z,(int)buwu);
					if (getenv("BOB_TRACE_PREDPT")) {
						int tp=-1,ts=-1;
						bool got=Todays_Packages.GetACSquadEntry(packagetarget[0],tp,ts);
						info_waypointPtr fw=Persons2::ConvertPtrUID(buwu);
						fprintf(stderr,"[predpt]   raid entry got=%d pack=%d sq=%d packstatus=%d sqstatus=%d"
						        " takeofftime=%d now=%d movecode=%d wpref=%d firstwp uid=%d act=%d\n",
						        (int)got,tp,ts,got?(int)Todays_Packages[tp].packagestatus:-1,
						        got?(int)Todays_Packages[tp][ts].status:-1,got?(int)Todays_Packages[tp][ts].takeofftime:-1,
						        (int)MMC.currtime,(int)((info_airgrpPtr)g)->movecode,(int)g->wpref,
						        fw?fw->uid.Evaluate():0,fw?fw->wpact.Evaluate():0);
						for (UniqueID u=buwu; u; ) { info_waypointPtr x=Persons2::ConvertPtrUID(u); if(!x)break;
							fprintf(stderr,"[predpt]     raidwp %d uid=%d act=%d World=(%d,%d,%d)\n",(int)u,
							        x->uid.Evaluate(),x->wpact.Evaluate(),x->World.X,x->World.Y,x->World.Z);
							u=x->nextwp; }
					}
#endif
					if (!wu)
						faketo=SGR_Pack_BlankZero;
					intercepttime=starttime;
				}
				if (!faketo)
				{	
					wu=buwu;
					w=Persons2::ConvertPtrUID(wu);
					starttime=bustarttime;
					startpos=p->World;

					ULong d;
					UWord hw;
					Math_Lib.InterceptHdg(startpos.X,startpos.Z,w->World.X,w->World.Z,d,hw);

					ANGLES targetheading=Angles(hw);
					int	targetvel=g->GetCruiseAt(startpos);
					Coords3D		interceptorstartpos;
					info_airgrpPtr	interceptoritem=Persons2::ConvertPtrUID(squadlist[0].instance);
					if (packagestatus>Profile::PS_ACTIVE_MIN)
						interceptorstartpos=interceptoritem->World;
					else
						interceptorstartpos=Persons2::ConvertPtrUID(squadlist[0].Squadron().homeairfield).World;
					ANGLES directheading,directpitch;
					SLong interceptorrange;
					
					Math_Lib.HighIntercept(startpos.X-interceptorstartpos.X,startpos.Y-interceptorstartpos.Y,startpos.Z-interceptorstartpos.Z,interceptorrange,directheading,directpitch);
					directpitch=directpitch+directpitch;
					int	interceptorvel=interceptoritem->GetCruiseAt(interceptorstartpos,directpitch);
					ANGLES headingdiff=targetheading-directheading;
					Float	s,c;
					Math_Lib.high_sin_cos(headingdiff,s,c);
					interceptorrange*=c*targetvel/(Float(targetvel)+interceptorvel);
					if(interceptorrange<0)
						interceptorrange=-interceptorrange;
					Float ratio=Float(interceptorrange)/d;
#if BOB_LINUX
					if (d==0 && !getenv("BOB_NO_STALEINTERCEPT_GUARD"))
						ratio=0;
#endif
#if BOB_LINUX
					if (getenv("BOB_TRACE_PREDPT"))
						fprintf(stderr,"[predpt] triangulate: tgt=%d World=(%d,%d,%d) wu=%d w->World=(%d,%d,%d) d=%u"
						        " tvel=%d ivel=%d irange=%d ratio=%g istart=(%d,%d,%d) status=%d\n",
						        (int)UniqueID(packagetarget[0]),p->World.X,p->World.Y,p->World.Z,(int)wu,
						        w->World.X,w->World.Y,w->World.Z,(unsigned)d,targetvel,interceptorvel,
						        (int)interceptorrange,(double)ratio,interceptorstartpos.X,interceptorstartpos.Y,
						        interceptorstartpos.Z,(int)packagestatus);
#endif
					startpos.X+=(w->World.X-startpos.X)*ratio;
					startpos.Z+=(w->World.Z-startpos.Z)*ratio;
					intercepttime=starttime+interceptorrange/targetvel;
				}
				UniqueID wu=route;
				info_waypointPtr wp=NULL; 
				while (wu)
				{
					wp=Persons2::ConvertPtrUID(wu);
					breakif(wp->uid.Evaluate()==-SGR_WPP_EstPoint);
					wu=wp->nextwp;
				}
				assert(wu && wp && wp->uid.Evaluate()==-SGR_WPP_EstPoint);
				Float sh=Math_Lib.DistanceSquared(startpos.X-wp->World.X,startpos.Z-wp->World.Z);
				wp->World.X=startpos.X;
				wp->World.Y=startpos.Y;
				wp->World.Z=startpos.Z;
				wp->position.MakeAbsWorldPos();
				wp->position.RecalcDeltasToMatch(startpos);
				primarytargetETA=intercepttime;
				wp->etas=intercepttime;
				return true;
			}
			else
				return false;

		}

	else
		return false;

}

void	Profile::RepositionSubWaypoints(UniqueID wpuid)
{
	while (wpuid)
	{
		info_waypoint* w=*Persons2::ConvertPtrUID(wpuid);
		if (w->uid==GOT_UNDEFINED_VAL || w->uid<-SGR_WPP_Landing)
		{
			w->World.X=w->World.Y=w->World.Z=0;
			w->position.EvalW(w->World);
			if (w->target.Evaluate()!=GOT_UNDEFINED_VAL && w->target.Evaluate()!=UID_NULL)
			{
				COORDS3D& base=
					Persons2::ConvertPtrUID(UniqueID(w->target.Evaluate()))->World;
				w->World.X+=base.X;
				w->World.Y+=base.Y;
				w->World.Z+=base.Z;
			}
		}
		wpuid=w->nextwp;
	}
}
Float Profile::RelDensity(SLong alt)
{
	Float reldensity;
	reldensity = 1 - 8.9117e-7* alt + 2.2625e-13 * alt * alt;

	return(reldensity);
}

int Profile::CalcFuel(struct COORDS3D * last,const struct COORDS3D * wp,int leadtype,int esctype, SWord StoresDrag)
{
	SLong horitime, climbtime;
	int newY=CalcHoriAndClimbTime(last, wp, horitime, climbtime, leadtype, esctype, StoresDrag);
	int lastY = last->Y;
	int wpY= wp->Y;

	last->Y=newY;

	SLong deltaY = wpY - lastY;

	Float FuelUsageRate;
	FuelUsageRate = 0.75*1.3;
	
	int type=(esctype);
	ClassPtr actype;
	actype = Plane_Type_Translate[type][0];

	SLong alt = lastY;
	if (deltaY > 10000)
		alt = wpY;
	Float usage = FuelUsageRate * horitime * actype->fuelaboff;
	usage = usage * 100;

	if (deltaY > 10000)
		  FuelUsageRate = 0.9;
	else if (deltaY < -10000)
		  FuelUsageRate = 0.1;
	else
		FuelUsageRate = 0.75; 

	if(actype->version == 2)
		FuelUsageRate *= 0.65;
 	Float climbusage = FuelUsageRate * climbtime * actype->fuelaboff;
	climbusage = climbusage* 100;


	return	(usage + climbusage);

}
int Profile::CalcHoriAndClimbTime(const struct COORDS3D * last,const struct COORDS3D * wp,SLong& horitime,SLong& climbtime,int type, int esctype, SWord StoresDrag)
{
	int lastY = last->Y;
	int wpY= wp->Y;

	SLong x = wp->X - last->X;
	SLong y = wpY - lastY;
	SLong z = wp->Z - last->Z;
	SLong dist = Math_Lib.Distance2d(x,z);
	type=(type);
	ClassPtr actype;
	actype = Plane_Type_Translate[type][0];

	UWord p = (UWord) (actype->bestclimbpitch.a);
	
	p *= (9000 - StoresDrag) / 9000;
	p -= StoresDrag / 10;

	Float pitch = ((Float)p);
	pitch = 0.9 * pitch * (1.0 - 0.5 * (Float(lastY) + Float(wpY)) / Float(actype->abs_ceiling));
	pitch = pitch / 10430.37835047;
	Float sinpitch = FSin (pitch);
	Float cospitch = FCos (pitch);
	Float climbdist = y / sinpitch;
	Float  hclimbdist;
	Float  horidist;

	if (climbdist < 0)
		climbdist = - climbdist;

	if (climbdist < dist)
	{
		hclimbdist = (climbdist *  cospitch);
		horidist = dist - hclimbdist;
	}else
	{
		climbdist = dist;
		horidist = 0;
	}
	
	climbtime = (100 * climbdist) / (actype->bestclimbvel);

	int ResCruiseVel = actype->cruisevel;

	{
		FP VelFraction = 1.0 - FP(StoresDrag) * 0.00006;
		FP fMaxVel	   = FP(ResCruiseVel) * VelFraction;
		ResCruiseVel = fMaxVel;
	}

	SLong MaxAlt = wp->Y;
	if(last->Y > wp->Y) 
		MaxAlt = last->Y;

	if((Save_Data.flightdifficulty [FD_WINDEFFECTS]))
	{
		SLong wx, wy, wz;
		MMC.Sky.GetWind(MaxAlt, wx, wy, wz);
		
		FP WindComp = 0;
		if(dist)
			WindComp = ((FP)x * (FP)wx + (FP)z * (FP)wz) / (FP)dist;
		ResCruiseVel += WindComp;
	}


	horitime = (100 * horidist) / (ResCruiseVel);		

	if(last->Y == 0)
		climbtime += 120;

	int retval = wp->Y;
	if((climbdist == dist) && (wp->Y > last->Y))
		retval = last->Y + dist * sinpitch;
	if(retval < FT_5000) retval = FT_5000;
	return(retval);
}


int Profile::ValidateTime(CString* buffer, int packnum, int wavenum)
{
	
	int time = 0;
		return(time);

}
int Profile::CalcTime(struct COORDS3D * last,const struct COORDS3D * wp,int type, int esctype, SWord StoresDrag)

{
	SLong horitime, climbtime;
	int newY= CalcHoriAndClimbTime(last, wp, horitime, climbtime, type, esctype, StoresDrag);
	last->Y=newY;

	int time = horitime+climbtime;
	return	(time);

}

bool PackageList::AcAvailable(AMType* amtype,int actype, int actype2,int& acnum, int& squadnum, bool includecommitted)
{
	int	mingruppeac=Gruppen::MIN_GRUPPEAC;
	if (actype2==FIGHTER)
		mingruppeac=Gruppen::MIN_GRUPPEFIGHTERS;
	if (includecommitted && (amtype->acnum>0 || amtype->squadnum!=0))
	{
		if (amtype->squadnum<3)
		{
			if ((acnum=Node_Data[SquadNum(amtype->squadtype)].acavail)>=mingruppeac)
			{
				squadnum=3;
				acnum=0;
			}
			else
				squadnum=0;
		}
		else
		{	acnum=0;squadnum=amtype->squadnum;	}

	}
	else
	{
		acnum = 0;
		squadnum = 0;
	}
	int sqcommitted = squadnum+(acnum/10);

	int j = 0;
	ULong acbits=0;
	if (actype2==FIGHTER)
		if (actype==MIXED)
			acbits=(1<<PT_ME109)|(1<<PT_ME110);
		else
			acbits=(1<<actype);
	else
		if (actype==MIXED)
			acbits=(1<<PT_HE111)|(1<<PT_DO17)|(1<<PT_JU88);
		else
			acbits=(1<<actype)|(1<<actype2);

	bool wantreconn=(Todays_Packages.taskdata.attackmethod == Profile::AM_RECON ) && (actype2!=FIGHTER);
	while (Node_Data.gruppe[j].squadron != SQ_ZERO)
	{
		Gruppen* g  = Node_Data[Node_Data.gruppe[j].squadron];

		if  (	((1<<g->AcType())&acbits)
 			&&	(!g->Busy())
			&&	( wantreconn == Node_Data.geschwader[g->wadernum].reconn)
			)
		{
			int numingruppe=g->acavail;
			if (numingruppe>=mingruppeac)
				squadnum+=3;
			else
				if (numingruppe>acnum)
					acnum=numingruppe;
		}
		j++;
	}
	if (squadnum)
		acnum=-1;
	else
		if (acnum*3>=mingruppeac)
		{
			squadnum=acnum*3/mingruppeac;
			acnum=-1;
		}
	if (wantreconn)
		if (squadnum || acnum>3)
		{
			squadnum=0;
			acnum=3;
		}

	bool avail = false;
	if (amtype->acnum >0)
	{
		if ((acnum > amtype->acnum) ||  (squadnum > 0))
			avail = true;
	}else 
		if (squadnum >= amtype->squadnum)
			avail = true;

	if (acnum == -1)
	{
	 	int maxsq = - sqcommitted + Todays_Packages.SquadronsPlanned(NAT_LUF);
		maxsq = Profile::MAXLWPLANNEDSTAFFELN - maxsq;
		if (squadnum > maxsq)
			squadnum = maxsq;
	}

	return avail;
}
void	PackageList::SetTaskData()
{
	CheckHilightValid();
 	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
	Todays_Packages.taskdata.targetnum = 0;
	while (pk.packagetarget[Todays_Packages.taskdata.targetnum].currentid)
		Todays_Packages.taskdata.targetnum++;

	Todays_Packages.taskdata.strike.acnum = 0;
	Todays_Packages.taskdata.returned.acnum = 0;
	Todays_Packages.taskdata.attached.acnum = 0;
	Todays_Packages.taskdata.detached.acnum = 0;
	Todays_Packages.taskdata.strike.realacnum = 0;
	Todays_Packages.taskdata.returned.realacnum = 0;
	Todays_Packages.taskdata.attached.realacnum = 0;
	Todays_Packages.taskdata.detached.realacnum = 0;
	Todays_Packages.taskdata.strike.squadnum = 0;
	Todays_Packages.taskdata.returned.squadnum = 0;
	Todays_Packages.taskdata.attached.squadnum = 0;
	Todays_Packages.taskdata.detached.squadnum = 0;

	 Todays_Packages.taskdata.attackmethod = pk.attackmethod;

	int j; for (j = 0; j < STRIKEOPTIONS;j++)
	   Todays_Packages.taskdata.strikeactypes[j] = NOTDEFINED;
	for (j = 0; j < ESCORTOPTIONS;j++)
	   Todays_Packages.taskdata.escortactypes[j] = NOTDEFINED;
	int i=0, gruppe, actype;
	while ( i <  MAX_METHODS)
	{
		Todays_Packages.taskdata.returned.attackmethods[i] = false;
		Todays_Packages.taskdata.attached.attackmethods[i] = false;
		Todays_Packages.taskdata.detached.attackmethods[i] = false;
		i++;
	}

	i = 0;
	while (i < pk.squadlist)
	{
		if (pk[i].method == pk.attackmethod)
		{
				Todays_Packages.taskdata.strike.realacnum +=  pk[i].numacoriginal;
				Todays_Packages.taskdata.strike.squadtype=pk[i].squadnum;
				if (	(Todays_Packages.taskdata.strike.acnum != -1))
				{

					if (pk[i].numacoriginal >= 10)
					{
						Todays_Packages.taskdata.strike.acnum = -1;
						Todays_Packages.taskdata.strike.squadnum++;
					}else if (Todays_Packages.taskdata.strike.acnum)
					{
						Todays_Packages.taskdata.strike.acnum = -1;
						Todays_Packages.taskdata.strike.squadnum += 2;
					}else
						Todays_Packages.taskdata.strike.acnum = pk[i].numacoriginal;
				}else
					Todays_Packages.taskdata.strike.squadnum++;
				gruppe = pk[i].squadnum;
				actype = Node_Data[(SquadNum)gruppe].AcType();
				if (Todays_Packages.taskdata.mixedstrikeset)
				{
					Todays_Packages.taskdata.strikeactypes[0] = MIXED;
				}else
				{
					if 	(	(Todays_Packages.taskdata.strikeactypes[0] == NOTDEFINED)
							||	(Todays_Packages.taskdata.strikeactypes[0] == actype)
						)
						Todays_Packages.taskdata.strikeactypes[0] = Node_Data[(SquadNum)gruppe].AcType();
					else
						Todays_Packages.taskdata.strikeactypes[0] = MIXED;
				}
		}
		if (pk[i].method >= Profile::AM_RETURNESCORT)
		{
				if (!Todays_Packages.taskdata.returned.acnum)
						Todays_Packages.taskdata.returned.formtype = pk[i].formtype;

				Todays_Packages.taskdata.returned.realacnum +=  pk[i].numacoriginal;
					Todays_Packages.taskdata.returned.squadtype=pk[i].squadnum;
				if ((Todays_Packages.taskdata.returned.acnum != -1))
				{
					if (pk[i].numacoriginal >= 10)
					{
						Todays_Packages.taskdata.returned.acnum = -1;
						Todays_Packages.taskdata.returned.squadnum++;
					}else if (Todays_Packages.taskdata.returned.acnum)
					{
						Todays_Packages.taskdata.returned.acnum = -1;
						Todays_Packages.taskdata.returned.squadnum += 2;
					}else
						Todays_Packages.taskdata.returned.acnum = pk[i].numacoriginal;
				}else
					Todays_Packages.taskdata.returned.squadnum++;
				gruppe = pk[i].squadnum;
				actype = Node_Data[(SquadNum)gruppe].AcType();
				if (Todays_Packages.taskdata.mixedescortset)
				{
					Todays_Packages.taskdata.escortactypes[0] = MIXED;
				}else
				{
					if 	(	(Todays_Packages.taskdata.escortactypes[0] == NOTDEFINED)
							||	(Todays_Packages.taskdata.escortactypes[0] == actype)
						)
						Todays_Packages.taskdata.escortactypes[0] = actype;
					else
						Todays_Packages.taskdata.escortactypes[0] = MIXED;
				}
				if ((pk[i].method - Profile::AM_RETURNESCORT)	 < MAX_METHODS)
					Todays_Packages.taskdata.returned.attackmethods[pk[i].method - Profile::AM_RETURNESCORT] = true;
		}
		else if (pk[i].method >= Profile::AM_ATTACHED)
		{

				if (!Todays_Packages.taskdata.attached.acnum)
						Todays_Packages.taskdata.attached.formtype = pk[i].formtype;
				Todays_Packages.taskdata.attached.realacnum +=  pk[i].numacoriginal;
				Todays_Packages.taskdata.attached.squadtype=pk[i].squadnum;
				if ( (Todays_Packages.taskdata.attached.acnum != -1))
				{
					if (pk[i].numacoriginal >= 10)
					{
						Todays_Packages.taskdata.attached.acnum = -1;
						Todays_Packages.taskdata.attached.squadnum++;
					}else if (Todays_Packages.taskdata.attached.acnum)
					{
						Todays_Packages.taskdata.attached.acnum = -1;
						Todays_Packages.taskdata.attached.squadnum += 2;
					}else
						Todays_Packages.taskdata.attached.acnum = pk[i].numacoriginal;
				}else
					Todays_Packages.taskdata.attached.squadnum++;
 				gruppe = pk[i].squadnum;
				actype = Node_Data[(SquadNum)gruppe].AcType();
				if (Todays_Packages.taskdata.mixedescortset)
				{
					Todays_Packages.taskdata.escortactypes[0] = MIXED;
				}else
				{
					if 	(	(Todays_Packages.taskdata.escortactypes[0] == NOTDEFINED)
							||	(Todays_Packages.taskdata.escortactypes[0] == actype)
						)
						Todays_Packages.taskdata.escortactypes[0] = actype;
					else
						Todays_Packages.taskdata.escortactypes[0] = MIXED;
				}

				
				if ((pk[i].method - Profile::AM_ATTACHED)	 < MAX_METHODS)
					Todays_Packages.taskdata.attached.attackmethods[pk[i].method - Profile::AM_ATTACHED] = true;
		}
		else if (pk[i].method >= Profile::AM_DETACHED)
		{
				if (!Todays_Packages.taskdata.detached.acnum)
						Todays_Packages.taskdata.detached.formtype = pk[i].formtype;
				Todays_Packages.taskdata.detached.realacnum +=  pk[i].numacoriginal;
				Todays_Packages.taskdata.detached.squadtype=pk[i].squadnum;
				if ( (Todays_Packages.taskdata.detached.acnum != -1))
				{
					if (pk[i].numacoriginal >= 10)
					{
						Todays_Packages.taskdata.detached.acnum = -1;
						Todays_Packages.taskdata.detached.squadnum++;
					}else if (Todays_Packages.taskdata.detached.acnum)
					{
						Todays_Packages.taskdata.detached.acnum = -1;
						Todays_Packages.taskdata.detached.squadnum += 2;
					}else
						Todays_Packages.taskdata.detached.acnum = pk[i].numacoriginal;
				}else
					Todays_Packages.taskdata.detached.squadnum++;

								gruppe = pk[i].squadnum;
					actype = Node_Data[(SquadNum)gruppe].AcType();
				if (Todays_Packages.taskdata.mixedescortset)
				{
					Todays_Packages.taskdata.escortactypes[0] = MIXED;
				}else
				{

						if 	(	(Todays_Packages.taskdata.escortactypes[0] == NOTDEFINED)
								||	(Todays_Packages.taskdata.escortactypes[0] == actype)
							)
							Todays_Packages.taskdata.escortactypes[0] = actype;
						else
							Todays_Packages.taskdata.escortactypes[0] = MIXED;
				}

				if ((pk[i].method - Profile::AM_DETACHED)	 < MAX_METHODS)
					Todays_Packages.taskdata.detached.attackmethods[pk[i].method - Profile::AM_DETACHED] = true;
			
		}
		i++;
	}


	i = 1;
	int acnum, squadnum;
	if (Todays_Packages.taskdata.strikeactypes[0] != MIXED)
		if (Todays_Packages.taskdata.strikeactypes[0]>=PT_GER_NONFLY)
		{
			if (AcAvailable(&Todays_Packages.taskdata.strike, MIXED, NOTDEFINED,acnum, squadnum, true))
				Todays_Packages.taskdata.strikeactypes[i++] = MIXED;
		}
		else
		{
			if(AcAvailable(&Todays_Packages.taskdata.strike, MIXED, NOTDEFINED,acnum, squadnum, false))
				Todays_Packages.taskdata.strikeactypes[i++] = MIXED;
		}		

	if (	(Todays_Packages.taskdata.strikeactypes[0] != PT_DO17)
		&&	(AcAvailable(&Todays_Packages.taskdata.strike, PT_DO17, PT_DO17,acnum, squadnum, false))
		)
		Todays_Packages.taskdata.strikeactypes[i++]	= PT_DO17;

	if (	(Todays_Packages.taskdata.strikeactypes[0] != PT_HE111)
		&&	(AcAvailable(&Todays_Packages.taskdata.strike, PT_HE111, PT_HE111, acnum, squadnum, false))
		)
		Todays_Packages.taskdata.strikeactypes[i++]	= PT_HE111;

	if (	(Todays_Packages.taskdata.strikeactypes[0] != PT_JU87)
		&&	(AcAvailable(&Todays_Packages.taskdata.strike, PT_JU87, PT_JU87, acnum, squadnum, false))
		)
		Todays_Packages.taskdata.strikeactypes[i++]	= PT_JU87;

	if (	(Todays_Packages.taskdata.strikeactypes[0] != PT_JU88)
		&&	(AcAvailable(&Todays_Packages.taskdata.strike, PT_JU88,PT_JU88, acnum, squadnum, false))
		)
		Todays_Packages.taskdata.strikeactypes[i++]	= PT_JU88;

	if (	(Todays_Packages.taskdata.strikeactypes[0] != PT_ME110)
		&&	(AcAvailable(&Todays_Packages.taskdata.strike, PT_ME110, PT_ME110,acnum, squadnum, false))
		)
		Todays_Packages.taskdata.strikeactypes[i++]	= PT_ME110;
	AcAvailable(&Todays_Packages.taskdata.strike, Todays_Packages.taskdata.strikeactypes[0], 
				Todays_Packages.taskdata.strikeactypes[0], acnum, squadnum, true); 

	Todays_Packages.taskdata.strike.maxac = acnum;
	Todays_Packages.taskdata.strike.maxsquad = squadnum;

	int fighters = 0;
	int fightersquads = 0;
		
	if (Todays_Packages.taskdata.returned.acnum <= 0)
	{
		fightersquads +=Todays_Packages.taskdata.returned.squadnum;
	}else
		fighters +=Todays_Packages.taskdata.returned.acnum;

	if (Todays_Packages.taskdata.attached.acnum <= 0)
		fightersquads +=Todays_Packages.taskdata.attached.squadnum;
	else
		if (fightersquads || fighters)
			fightersquads++;
		else
			fighters=Todays_Packages.taskdata.attached.acnum;

	if (Todays_Packages.taskdata.detached.acnum <= 0)
		fightersquads +=Todays_Packages.taskdata.detached.squadnum;
	else
		if (fightersquads || fighters)
			fightersquads++;
		else
			fighters +=Todays_Packages.taskdata.detached.acnum;
	if (fighters && fightersquads)
		fightersquads++;
	if (fightersquads)
		fighters = -1;

	Todays_Packages.taskdata.totalfighter.squadnum = fightersquads;
	Todays_Packages.taskdata.totalfighter.acnum = fighters;
	Todays_Packages.taskdata.totalfighter.realacnum = 
		Todays_Packages.taskdata.returned.realacnum +
		Todays_Packages.taskdata.attached.realacnum +
		Todays_Packages.taskdata.detached.realacnum;

	i =1;
	if (Todays_Packages.taskdata.escortactypes[0] != MIXED)
		if (fighters>0 || fightersquads>0)
			Todays_Packages.taskdata.escortactypes[i++] = MIXED;
		else
			Todays_Packages.taskdata.escortactypes[0]=PT_ME109;
	else
		Todays_Packages.taskdata.mixedescortset=true;
	int othertype=PT_ME109;
	if (Todays_Packages.taskdata.escortactypes[0]==othertype)
		othertype=PT_ME110;
	if (AcAvailable(&Todays_Packages.taskdata.totalfighter, othertype,	FIGHTER, acnum, squadnum, false))
		Todays_Packages.taskdata.escortactypes[i++] = othertype;
	if (Todays_Packages.taskdata.escortactypes[0] == MIXED)
		if (AcAvailable(&Todays_Packages.taskdata.totalfighter, PT_ME110,	FIGHTER, acnum, squadnum, false))
			Todays_Packages.taskdata.escortactypes[i++] = PT_ME110;

	int escorttype = Todays_Packages.taskdata.escortactypes[0];
	if ((escorttype == -1))
		escorttype=MIXED;

	AcAvailable(&Todays_Packages.taskdata.totalfighter, escorttype, 
		FIGHTER, acnum, squadnum, true);
	Todays_Packages.taskdata.attached.maxac = acnum;
	Todays_Packages.taskdata.attached.maxsquad = squadnum;

	 Todays_Packages.taskdata.attackmethod = pk.attackmethod;
		
}



bool PackageList::RAFAcAvailable(AMType* amtype,int actype, int actype2,int& acnum, int& squadnum, bool includecommitted)
{
	if (includecommitted)
	{
		acnum = amtype->acnum;
		squadnum = amtype->squadnum;
	}
	else
	{
		acnum = 0;
		squadnum = 0;
	}
	int sqcommitted = squadnum;


	int j = 0;
	while (Node_Data.squadron[j].squadron != SQ_ZERO)
	{
		Squadron* sq  = Node_Data[Node_Data.squadron[j].squadron];
		if  (	(		(actype == sq->AcType())
					||	(actype2 == sq->AcType())
					||	(actype == MIXED)
				 )
 			&&	(!sq->Busy())
			)
		{
			if (acnum == 0)
			{
				acnum = sq->acavail;
			}else
			{
				squadnum++;
				acnum = -1;
			}

		}
		j++;
	}
	bool avail = false;

	if (acnum == -1)
	{
	 	int maxsq = - sqcommitted +Todays_Packages.SquadronsPlanned(NAT_RAF);
		maxsq = Profile::MAXRAFPLANNEDSQUADRONS - maxsq;
		if (squadnum > maxsq)
			squadnum = maxsq;
	}

	return avail;
}
bool	Profile::IncreaseSubSquadronToSquadron(Profile::AttackMethod attackmethod)
{
 	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];

	BetterRule	br;
	if (attackmethod == Profile::AM_DETACHED)
		br = BR_B_SPITONLY;
	else
		br = BR_B_HURRONLY;

	bool sqfound = false;
	int  i = 0, actype;

	int sqnum = 0;
	while (i < pk.squadlist)
	{
		Squadron* sq = Node_Data[(SquadNum)pk[i].squadnum];

		actype = sq->AcType();
		if(
			(
				(		(actype == PT_SPIT_A)
					||	(actype == PT_SPIT_B)
				)
				&&
				(attackmethod == AM_DETACHED)
			)
			||
			(
				(		(actype == PT_HURR_A)
					||	(actype == PT_HURR_B)
				)
				&&
				(attackmethod == AM_ATTACHED)
			)
		)
		{
			sqfound = true;
			sqnum++;
		}
		i++;
	}
	
	if (sqnum ==1)
	{

		i = 0;
		while (i < pk.squadlist)
		{
			Squadron* sq = Node_Data[(SquadNum)pk[i].squadnum];

			actype = sq->AcType();
			if(
				(
					(		(actype == PT_SPIT_A)
						||	(actype == PT_SPIT_B)
					)
					&&
					(attackmethod == AM_DETACHED)
				)
				||
				(
					(		(actype == PT_HURR_A)
						||	(actype == PT_HURR_B)
					)
					&&
					(attackmethod == AM_ATTACHED)
				)
			)
			{
				if (pk[i].numacoriginal < 12)
				{
 					DeleteNumerousSquadrons(br);
 					AddNumerousSquadrons(-1,(Profile::AttackMethod)this->attackmethod,SQ_ZERO,br);
				}
			}
			i++;
		}
	}
	return(sqfound);

}

void	PackageList::SetRAFTaskData()
{

 	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];

	Todays_Packages.taskdata.attached.acnum = 0;
	Todays_Packages.taskdata.detached.acnum = 0;
	Todays_Packages.taskdata.attached.squadnum = 0;
	Todays_Packages.taskdata.detached.squadnum = 0;

	int i=0, squadron, actype;
	while ( i <  MAX_METHODS)
	{
		Todays_Packages.taskdata.attached.attackmethods[i] = false;
		Todays_Packages.taskdata.detached.attackmethods[i] = false;
		i++;
	}

	i = 0;
	while (i < pk.squadlist)
	{
		Squadron* sq = Node_Data[(SquadNum)pk[i].squadnum];

		actype = sq->AcType();
		if	(		(actype == PT_SPIT_A)
				||	(actype == PT_SPIT_B)
			)
		{
			if (	(Todays_Packages.taskdata.detached.acnum != -1))
			{
				if (pk[i].numacoriginal >= 12)
				{
					if (Todays_Packages.taskdata.detached.acnum > 0)
						Todays_Packages.taskdata.detached.squadnum++;

					Todays_Packages.taskdata.detached.acnum = -1;

					Todays_Packages.taskdata.detached.squadnum++;
				}else if (Todays_Packages.taskdata.detached.acnum)
				{
					Todays_Packages.taskdata.detached.acnum = -1;
					Todays_Packages.taskdata.detached.squadnum +=2;
				}else
					Todays_Packages.taskdata.detached.acnum = pk[i].numacoriginal;
			}else
				Todays_Packages.taskdata.detached.squadnum++;

		}else
		{
			if (	(Todays_Packages.taskdata.attached.acnum != -1))
			{
				if (pk[i].numacoriginal >= 12)
				{
					if (Todays_Packages.taskdata.attached.acnum > 0)
						Todays_Packages.taskdata.attached.squadnum++;
					Todays_Packages.taskdata.attached.acnum = -1;
					Todays_Packages.taskdata.attached.squadnum++;
				}else if (Todays_Packages.taskdata.attached.acnum)
				{
					Todays_Packages.taskdata.attached.acnum = -1;
					Todays_Packages.taskdata.attached.squadnum +=2;
				}else
					Todays_Packages.taskdata.attached.acnum = pk[i].numacoriginal;
			}else
				Todays_Packages.taskdata.attached.squadnum++;
		}

		i++;
	}

	int acnum, squadnum;
	RAFAcAvailable(&Todays_Packages.taskdata.detached, PT_SPIT_A, PT_SPIT_B, acnum, squadnum, true);
	Todays_Packages.taskdata.detached.maxac = acnum;
	Todays_Packages.taskdata.detached.maxsquad = squadnum;

	RAFAcAvailable(&Todays_Packages.taskdata.attached, PT_HURR_A, PT_HURR_B, acnum, squadnum, true);
	Todays_Packages.taskdata.attached.maxac = acnum;
	Todays_Packages.taskdata.attached.maxsquad = squadnum;

		
}


void	PackageList::DeletePack(int p)
{
	if (pack[p].route)
		InvalidateRoute(&pack[p],true,true);
	if (hipack==p)
		hipack= -1;

	pack[p].DeleteNumerousSquadrons(Profile::AM_RAF);
	pack[p].DeleteNumerousSquadrons(Profile::AM_LWPACKS);
	pack[p].DeleteNumerousSquadrons(Profile::AM_DETACHED);
	pack[p].DeleteNumerousSquadrons(Profile::AM_ATTACHED);
	pack[p].DeleteNumerousSquadrons(Profile::AM_RETURNESCORT);

	pack[p].PackageComplete();
	ClearPack(p);

}






void	PackageList::ClearPack(int p)
{
	delete[] pack[p].raidnumentries;
	pack[p].raidnumentries=NULL;
	pack[p].flags=0;
	pack[p].packagetakeoff = UID_NULL;							
	pack[p].packagetarget[0] = UID_NULL;
	pack[p].packagetarget[1] = UID_NULL;
	pack[p].packagetarget[2] = UID_NULL;
	pack[p].packagetarget[3] = UID_NULL;
	pack[p].packagetarget[4] = UID_NULL;
	pack[p].packagetarget[5] = UID_NULL;
	pack[p].packagetarget[6] = UID_NULL;
	pack[p].packagetarget[7] = UID_NULL;
	pack[p].packagetarget[8] = UID_NULL;
	pack[p].packagetarget[9] = UID_NULL;
	pack[p].doglegloc = UID_NULL;
	pack[p].packagestatus=Profile::PS_SPARE;
	pack[p].wpsused=0;
	pack[p].route=UID_NULL;
	pack[p].squadlist.Free();


}

void	PackageList::WipeAll()
{
	for (int p=0;p<Profile::MAX_PACKS;p++)
		ClearPack(p);
	nextraidnum=0,nextsortienum=0;
 	oldhipack=0, hipack=0, oldhisquad=0, hisquad=0;
	hiwp=UID_NULL;
}




void Profile::CalcRangeBrgFromPrev(UniqueID wpuid, ULong& range, ULong& brg)
{

	info_waypoint* wp=*Persons2::ConvertPtrUID(wpuid);
	info_waypoint* prevwp=*Persons2::ConvertPtrUID(wp->prevwp);

	if (wp->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL)
		while (prevwp && prevwp->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL && prevwp->applygroup.Evaluate()!=wp->applygroup.Evaluate())
			prevwp=*Persons2::ConvertPtrUID(prevwp->prevwp);
	if (wp->applywave.Evaluate()!=ENABLE_COMPLEX_VAL)
		while (prevwp && prevwp->applywave.Evaluate()!=ENABLE_COMPLEX_VAL && prevwp->applywave.Evaluate()!=wp->applywave.Evaluate())
			prevwp=*Persons2::ConvertPtrUID(prevwp->prevwp);
	UWord sbrg;
	if (prevwp!=NULL)
		Math_Lib.InterceptHdg(prevwp->World.X, prevwp->World.Z, wp->World.X, wp->World.Z, range, sbrg);
	else
	{
		info_waypoint* nextwp=*Persons2::ConvertPtrUID(wp->nextwp);

		if (wp->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL)
			while (nextwp && nextwp->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL && nextwp->applygroup.Evaluate()!=wp->applygroup.Evaluate())
				nextwp=*Persons2::ConvertPtrUID(nextwp->nextwp);
		if (wp->applywave.Evaluate()!=ENABLE_COMPLEX_VAL)
			while (nextwp && nextwp->applywave.Evaluate()!=ENABLE_COMPLEX_VAL && nextwp->applywave.Evaluate()!=wp->applywave.Evaluate())
				nextwp=*Persons2::ConvertPtrUID(nextwp->nextwp);
		if (nextwp!=NULL)
			Math_Lib.InterceptHdg(wp->World.X, wp->World.Z, nextwp->World.X, nextwp->World.Z, range, sbrg);
	}
	range = range/Save_Data.dist.longcm;
	brg = sbrg *360/65536;


}

int Profile::FindEarliestPrimaryTargetETA(int& absrvtime, int& slowestsq)
{
	int i=0;
	int targettime = 0, slowestrvtoeta = 0;
	int rvtime = 0;
	int lastrvtime = 0;
	
	while (i < squadlist)
	{
		CalcWPRelTimes(i, targettime, rvtime);

		if (slowestrvtoeta < (targettime - rvtime))
		{
			slowestrvtoeta  = targettime - rvtime;
			slowestsq = i;
		}

		Squadron* sq = Node_Data[(SquadNum)squadlist[i].squadnum];
		int preptime=0;
		if (sq->totestatus<PS_ACTIVE_MIN)
			if (sq->squadron>SQ_LW_START)
				preptime=SECSPERMIN*30;
			else
				preptime=Times_Per_Tote[sq->totestatus];

		if ((preptime + rvtime) > lastrvtime)
			lastrvtime = preptime + rvtime;

		i++;
	}

	absrvtime = MMC.currtime +  lastrvtime;
	return(MMC.currtime + lastrvtime + slowestrvtoeta );

}

int	Profile::Squad::FixTakeOffTime(int absrvtime,int rvtime)
{
		WaypointOffsetSub wos;
		AirStruc::GenWaypointOffsetSub(formtype,wos,(method&AM_GROUPMASK)==AM_ATTACHED);
		int waypointdelta=wos.deltatime/100;
		int wishtotime=	(absrvtime-rvtime) -waypointdelta ;
		UniqueID home=Squadron().homeairfield;
		enum	{WINDOW=5,INSIDE=2};
		int	deltatime=-INSIDE;
		for (bool retry=true;retry;deltatime+=WINDOW)
		{
			retry=false;
			for (int p=0;p<Profile::MAX_PACKS;p++)
				for (int s=0,ms=Todays_Packages[p].squadlist;s<ms;s++)
					if (&Todays_Packages[p][s]!=this)
						if (Todays_Packages[p][s].Squadron().homeairfield==home)
							if (	Todays_Packages[p][s].takeofftime>wishtotime+deltatime
								&&  Todays_Packages[p][s].takeofftime<wishtotime+deltatime+WINDOW
								)
								retry=true;
		}
		deltatime=deltatime-WINDOW+INSIDE;

		takeofftime = wishtotime+deltatime;

		UniqueID wpuid = takeoffwp;
		info_waypoint* wp=Persons2::ConvertPtrUID(wpuid);
		wp->etas = takeofftime;
		::Squadron&	sq=Squadron();
		rvtime=takeofftime;
		if (sq.totestatus<PS_ACTIVE_MIN)
			if (sq.squadron>SQ_LW_START)
				rvtime-=SECSPERMIN*30;
			else
				rvtime-=Times_Per_Tote[sq.totestatus];
	return rvtime;
}

void Profile::CalcWPRelTimes(int sqnum, int& targettime, int& rvtime)
{
	int i=0;
	COORDS3D last,next;
	int lasttime=0;
		int dtime;

	SWord StoresDrag = 0;
	targettime = 0;

	Squadron* sq = Node_Data[(SquadNum)squadlist[sqnum].squadnum];

	UniqueID	tof,tol,ipf,ipl,ldf,ldl;
	GetKeyMainWPs(tof,tol,ipf,ipl,ldf,ldl);
	WaypointOffsetSub wos;
	AirStruc::GenWaypointOffsetSub(squadlist[sqnum].formtype,wos,(squadlist[sqnum].method&AM_GROUPMASK)==AM_ATTACHED);
	int deltawpalt=wos.deltavert;
	int targindex=squadlist[sqnum].targetindex;

	UniqueID wpuid = squadlist[sqnum].takeoffwp;

	info_waypoint* wp=*Persons2::ConvertPtrUID(wpuid);
	wp->etas = 0;
	last=wp->World;
	wpuid = wp->NextWP(sqnum,targindex);
	while (wpuid)
	{
		wp=*Persons2::ConvertPtrUID(wpuid);
		if (squadlist[sqnum].method>=AM_ESCORTTYPES)
			if (wp->uid==-SGR_WPP_BombRendezvous)
			{
				wpuid = wp->NextWP(sqnum,targindex);
				wp=*Persons2::ConvertPtrUID(wpuid);
				if (squadlist[sqnum].method>=AM_RETURNESCORT)
				{
					rvtime=targettime=-1;
					while (wp->uid!=-SGR_WPP_EscDisperse)
					{
						wpuid = wp->NextWP(sqnum,targindex);
						wp=*Persons2::ConvertPtrUID(wpuid);
					}
				}
			}
			else if (squadlist[sqnum].method<AM_RETURNESCORT && wp->uid==-SGR_WPP_BombDisperse)
			{
				wpuid = wp->NextWP(sqnum,targindex);
				wp=*Persons2::ConvertPtrUID(wpuid);
			}
		int actype = sq->AcType();
		next=wp->World;
		if (wp->nextwp)
			next.Y+=deltawpalt;
		dtime=Profile::CalcTime(&last,&next,actype,actype,StoresDrag);

		wp->etas = lasttime + dtime;
		if 	(wpuid == ipf)
			targettime = wp->etas;
		if (WPType(wpuid) == IDS_WP_ESCREND)
			rvtime = wp->etas;
		lasttime = wp->etas;
		last.X = wp->World.X;
		last.Z = wp->World.Z;
		i++;
		wpuid = wp->NextWP(sqnum,targindex);
	}
}

int Profile::CalcWPAbsTimes(int absrvtime, int slowestsq)
{

	int i=0;
	int targettime = 0;
	int rvtime = 0;
	UniqueID	tof,toarea,trguid,regroupuid,ldarea,ldl;
	GetKeyMainWPs(tof,toarea,trguid,regroupuid,ldarea,ldl);

	int maxbodywps=0;
	UniqueID ref=toarea;
	info_waypointPtr wp,ipwp,egwp,trgwp=NULL,estwp=NULL;
	for (wp=Persons2::ConvertPtrUID(ref);ref!=ldarea;wp=Persons2::ConvertPtrUID(ref=wp->nextwp))
	{
		if (wp->applywave==0 &&	wp->uid==-SGR_WPC_Target)
				trgwp=wp;
		else
		if (wp->uid==-SGR_WPP_EstPoint)
				estwp=wp;
		maxbodywps++;
	}
	if(!estwp) estwp=trgwp;
	ipwp=Persons2::ConvertPtrUID(trguid);
	egwp=Persons2::ConvertPtrUID(regroupuid);
	Coords3D	backupworldpos;
	if (trgwp)
	{
		backupworldpos=trgwp->World;
		trgwp->World.X=	estwp->World.X;
		trgwp->World.Z=	estwp->World.Z;
	}

	int*	wpdeltas=new int[maxbodywps];
	int*	wpmindeltas=new int[maxbodywps];
	{for (int i=0;i<maxbodywps;i++) wpdeltas[i]=0;}
	{for (int i=0;i<maxbodywps;i++) wpmindeltas[i]=0x70000000;}
	int		trgregroupdelta=0;
	SquadNum lastsquadnum=SQ_ZERO;

	{for (int i=0,max=squadlist;i < max;i++)
		if (squadlist[i].squadnum!=lastsquadnum)
		{
			lastsquadnum=squadlist[i].squadnum;
			int bodywps=0;
			ref=toarea;
			for (wp=Persons2::ConvertPtrUID(ref);ref!=ldarea;wp=Persons2::ConvertPtrUID(ref=wp->nextwp))
				wp->etas=ENABLE_COMPLEX_VAL;
			CalcWPRelTimes(i, targettime, rvtime);
			if (squadlist[i].method<AM_RETURNESCORT)
			{
				ref=toarea;
				wp=Persons2::ConvertPtrUID(ref);
				info_waypointPtr towp=Persons2::ConvertPtrUID(squadlist[i].takeoffwp);
				int	lasttime=wp->etas;
				towp->etas=-wp->etas;
				bodywps=0;
				if (lasttime==ENABLE_COMPLEX_VAL)
				{
					bodywps++;
					wp=Persons2::ConvertPtrUID(ref=wp->nextwp);
					lasttime=wp->etas;
					towp->etas=wp->etas;
				}
				bool quitloop=false;
				for (wp=Persons2::ConvertPtrUID(ref=wp->nextwp);!quitloop;wp=Persons2::ConvertPtrUID(ref=wp->nextwp))
				{
					quitloop=(ref==ldarea);
					int newtime=wp->etas;
					if (newtime!=ENABLE_COMPLEX_VAL)
					{
						int deltatime=newtime-lasttime;
						if (wpdeltas[bodywps]<deltatime)
							wpdeltas[bodywps]=deltatime;
						if (wpmindeltas[bodywps]>deltatime)
							wpmindeltas[bodywps]=deltatime;
						lasttime=newtime;
					}
					bodywps++;
				}
				towp=Persons2::ConvertPtrUID(squadlist[i].landingwp);
				towp->etas=towp->etas.Evaluate()-lasttime;
				int	deltatrgtime=egwp->etas.Evaluate()-ipwp->etas.Evaluate();
				if (deltatrgtime>trgregroupdelta)
					trgregroupdelta=deltatrgtime;
			}
			else
			{
				ref=toarea;
				wp=Persons2::ConvertPtrUID(ref);
				int	lasttime=wp->etas;
				while (lasttime==ENABLE_COMPLEX_VAL)
				{
					bodywps++;
					wp=Persons2::ConvertPtrUID(ref=wp->nextwp);
					lasttime=wp->etas;
				}
				info_waypointPtr towp=Persons2::ConvertPtrUID(squadlist[i].takeoffwp);
				towp->etas=lasttime;
				wp=Persons2::ConvertPtrUID(ref=wp->nextwp);
				int newtime=wp->etas;
				int deltatime=newtime-lasttime;
				if (wpdeltas[bodywps]<deltatime)
					wpdeltas[bodywps]=deltatime;
				if (wpmindeltas[bodywps]>deltatime)
					wpmindeltas[bodywps]=deltatime;
				towp=Persons2::ConvertPtrUID(squadlist[i].landingwp);
				towp->etas=towp->etas.Evaluate()-newtime;
			}
		}
		else
		{
			info_waypointPtr towp=Persons2::ConvertPtrUID(squadlist[i].takeoffwp);
			towp->etas=ENABLE_COMPLEX_VAL;
	}	}

	{for (int i=0;i<maxbodywps;i++)		wpdeltas[i]=(wpdeltas[i]+wpmindeltas[i])/2;}
	if (trgwp)
		trgwp->World=backupworldpos;

	wp=Persons2::ConvertPtrUID(toarea);
	int	bmbrvtime=absrvtime;
	if (wp->uid.Evaluate()==-SGR_WPP_BombRendezvous)
		bmbrvtime-=wpdeltas[0];

	int currtime=bmbrvtime;
	int	bodywps=0;
	wp=Persons2::ConvertPtrUID(ref=toarea);
	wp->etas=currtime;
	for (wp=Persons2::ConvertPtrUID(ref=wp->nextwp);ref!=trguid;wp=Persons2::ConvertPtrUID(ref=wp->nextwp))
	{
		currtime=currtime+wpdeltas[bodywps++];
		wp->etas=currtime;
	}
	currtime=currtime+wpdeltas[bodywps++];
	wp->etas=currtime;							
	int	targettimes[15]={0};
	int	iptime=currtime;
	for (wp=Persons2::ConvertPtrUID(ref=wp->nextwp);ref!=regroupuid;wp=Persons2::ConvertPtrUID(ref=wp->nextwp))
	{
		int newtargetref=wp->applywave.Evaluate()+5;
		int	newtime;
		if (targettimes[newtargetref]==0)
			newtime=wpdeltas[bodywps++]+iptime;
		else
			newtime=wpdeltas[bodywps++]+targettimes[newtargetref];
		wp->etas=newtime;
		targettimes[newtargetref]=newtime;
	}

	bodywps++;
	if (attackmethod == AM_PATROL)
		trgregroupdelta=HR01;
	currtime=iptime+trgregroupdelta;
	wp->etas=currtime;
	for (wp=Persons2::ConvertPtrUID(ref=wp->nextwp);ref!=ldarea;wp=Persons2::ConvertPtrUID(ref=wp->nextwp))
	{
		currtime=currtime+wpdeltas[bodywps++];
		wp->etas=currtime;
	}
	int prevwptime=currtime;
	currtime=currtime+wpdeltas[bodywps++];
	wp->etas=currtime;
	int	lasttotime=-1,lastlandtime=-1;
	int	slowestsqtakeofftime=bmbrvtime;
	for (int s=0,m=squadlist;s<m;s++)
	{
		info_waypointPtr	takewp=Persons2::ConvertPtrUID(squadlist[s].takeoffwp);
		info_waypointPtr	landwp=Persons2::ConvertPtrUID(squadlist[s].landingwp);
		if (takewp->etas!=ENABLE_COMPLEX_VAL)
		{
				lasttotime=takewp->etas;
				lastlandtime=landwp->etas;
		}
		int actualtakeofftime;
		if (squadlist[s].method>AM_RETURNESCORT)
		{
			actualtakeofftime=squadlist[s].FixTakeOffTime(prevwptime,lasttotime);
			landwp->etas=lastlandtime+currtime;
		}
		else
		if (lasttotime>0)
		{
			actualtakeofftime=squadlist[s].FixTakeOffTime(absrvtime,lasttotime);
			landwp->etas=lastlandtime+prevwptime;
		}
		else
		{
			actualtakeofftime=squadlist[s].FixTakeOffTime(bmbrvtime,-lasttotime);
			landwp->etas=lastlandtime+currtime;
		}
		if (actualtakeofftime<slowestsqtakeofftime)
			slowestsqtakeofftime=actualtakeofftime;
		lastlandtime+=10;
	}
	delete[]wpdeltas;
	delete[]wpmindeltas;
   return(slowestsqtakeofftime);
}

bool Profile::CalcWPTimes()
{
	int absrvtime;
	int targettime = 0;
	int rvtime = 0;
	int slowestsq;

	int earliesteta=FindEarliestPrimaryTargetETA(absrvtime,  slowestsq);
	CalcWPRelTimes(slowestsq, targettime, rvtime);
	absrvtime =  primarytargetETA - targettime + rvtime;
	int earliesttakeoff=CalcWPAbsTimes(absrvtime, slowestsq);
	return (earliesttakeoff>=MMC.currtime);

}

bool	Profile::Remove109ReturnWP()
{
	UniqueID	udogleg=route;
	info_waypointPtr wp=Persons2::ConvertPtrUID(udogleg);
	while(wp->uid.Evaluate()!=-SGR_WPP_DogLeg)
		wp=Persons2::ConvertPtrUID(udogleg=wp->nextwp);
	UniqueID	uIP=udogleg,ureturn=UID_NULL,preureturn=UID_NULL;
	while(wp->uid.Evaluate()!=-SGR_WPP_IP)
	{	
		if (!ureturn)
			preureturn=uIP;
		wp=Persons2::ConvertPtrUID(uIP=wp->nextwp);

		if (wp->uid.Evaluate()==-SGR_WPC_FighterLimit)
			ureturn=uIP;
	}
	break109=false;
	if (ureturn)
	{
		info_waypointPtr	returnwp=Persons2::ConvertPtrUID(ureturn);
		info_waypointPtr wp=Persons2::ConvertPtrUID(preureturn);
		wp->nextwp=returnwp->nextwp;
		wp=Persons2::ConvertPtrUID(returnwp->nextwp);
		wp->prevwp=preureturn;
		Persons2::delUID(ureturn);
		delete returnwp;
		wpsused--;
		return true;
	}
	else
		return false;
}
bool	Profile::Insert109ReturnWP(int reqdistcm)
{
	UniqueID	udogleg=route;
	info_waypointPtr wp=Persons2::ConvertPtrUID(udogleg);
	break109=true;
	while(wp->uid.Evaluate()!=-SGR_WPP_DogLeg)
		wp=Persons2::ConvertPtrUID(udogleg=wp->nextwp);
	int distdogip=0;
	UniqueID	uIP=udogleg,ureturn=UID_NULL,preureturn=UID_NULL;
	while(wp->uid.Evaluate()!=-SGR_WPP_IP)
	{	
		Coords3D	lastpos=wp->World;
		if (!ureturn)
			preureturn=uIP;
		wp=Persons2::ConvertPtrUID(uIP=wp->nextwp);
		Coords3D	nextpos=wp->World;
		distdogip+=Math_Lib.distance3d(lastpos.X-nextpos.X,lastpos.Z-nextpos.Z,0);

		if (wp->uid.Evaluate()==-SGR_WPC_FighterLimit)
			ureturn=uIP;
	}
	if (reqdistcm<METRES500)
		reqdistcm=METRES500;
	if (distdogip>METRES1000)
		distdogip-=METRES500;
	else
		distdogip/=2;
	if (reqdistcm>=distdogip)
		reqdistcm=distdogip;
	info_waypointPtr returnwp;
	if (ureturn)
	{
		returnwp=Persons2::ConvertPtrUID(ureturn);
		info_waypointPtr wp=Persons2::ConvertPtrUID(preureturn);
		wp->nextwp=returnwp->nextwp;
		wp=Persons2::ConvertPtrUID(returnwp->nextwp);
		wp->prevwp=preureturn;
	}
	else
	{
		returnwp=new info_waypoint;
		wpsused++;
		ureturn=
			returnwp->uniqueID.count=Persons2::assignuid(WayPointBAND);
		Persons2::tabulateUID(returnwp);
		returnwp->position.MakeIcptGRExpr(SGR_WPP_IP,SGR_WPP_DogLeg,false);
		returnwp->position[2][2]=0;
		returnwp->position[1][1]=0;
		returnwp->position[2][1]=0;
		returnwp->uid=-SGR_WPC_FighterLimit;
		returnwp->wpact=WP_fighterlimit;
		returnwp->range=METRES100;
	}

	UniqueID	uafter=udogleg;
	wp=Persons2::ConvertPtrUID(uafter);
	distdogip=0;
	ANGLES	hdg=ANGLES_0Deg;
	while(distdogip<=reqdistcm)
	{
		Coords3D	lastpos=wp->World;
		preureturn=uafter;
		wp=Persons2::ConvertPtrUID(uafter=wp->nextwp);
		Coords3D	nextpos=wp->World;
		distdogip+=Math_Lib.distance3d(lastpos.X-nextpos.X,lastpos.Z-nextpos.Z,0)+1;
		hdg=Math_Lib.arctan(lastpos.X-nextpos.X,lastpos.Z-nextpos.Z);
	}

	{
		returnwp->nextwp=uafter;
		returnwp->prevwp=preureturn;
		wp->prevwp=ureturn;
		info_waypointPtr wpp=Persons2::ConvertPtrUID(preureturn);
		wpp->nextwp=ureturn;
	}
	{
		returnwp->World=wp->World;
		Float	s,c;
		Math_Lib.high_sin_cos(hdg,s,c);
		distdogip-=reqdistcm;
		returnwp->World.X+=s*distdogip;
		returnwp->World.Z+=c*distdogip;
	}
	returnwp->position.RecalcDeltasToMatch(returnwp->World);
	return (reqdistcm>METRES500);

}

bool	Profile::RemoveOverExtendedFlights()
{

	int reqfueltime, fueltime;
	int i = 0;
	int goodmain=0;
	int goodesc=0;
	int badones=0;
	SquadNum	badlist[100]={SQ_ZERO};
	SquadNum	lastbad=SQ_ZERO;
	SquadNum	lastbadmain=SQ_ZERO;
	for(;i <squadlist;i++)
	{
		if (squadlist[i].squadnum!=lastbad)
		{
			lastbad=squadlist[i].squadnum;
			if  (CalcFuel(i, -3, UID_NULL, reqfueltime, fueltime))
				if (squadlist[i].method < AM_ESCORTTYPES)
					goodmain++;
				else
					goodesc++;
			else
				if (squadlist[i].method < AM_ESCORTTYPES)
					lastbadmain=
						badlist[badones++]=
							lastbad;
				else
					if (squadlist[i].Squadron().AcType()!=PT_ME109)
						badlist[badones++]=lastbad;
					else
						if (Calc109FuelShortCut(i)>0)
							goodesc++;
						else
							badlist[badones++]=lastbad;
		}
	}
	if (goodmain!=0)
		lastbadmain=SQ_ZERO;
	else
		INT3;
	for (int bad=0;bad<badones;bad++)
	{
		lastbad=badlist[bad];
		if (lastbad!=lastbadmain)
			for(int i=squadlist.Max()-1;i>=0;i--)
				if (squadlist[i].squadnum==lastbad)
					DeleteSquadAt(i);
	}
	return badones!=0;
}

SquadNum Profile::CalcFuel(UniqueID uid, int& strikereqfueltime, int& escortreqfueltime,bool usetargets)	
{

	SquadNum fuelok = SQ_ZERO;
	bool escortfuelok = true;
	int reqfueltime, fueltime;
	strikereqfueltime = -1;
	escortreqfueltime = -1;
	bool somestrikeok=false;
	int i = 0;
	cancelsquad=SQ_ZERO;
	while (i <squadlist)
	{
		int targnum=-3;
		if (usetargets)
			targnum=squadlist[i].targetindex;

		if  (		!CalcFuel(i,targnum, uid, reqfueltime, fueltime)	
			)
		{
			if (squadlist[i].method < AM_ESCORTTYPES)
			{
				fuelok = squadlist[i].squadnum;
				cancelsquad=fuelok;
			}
			else if (squadlist[i].method < AM_RETURNESCORT)
 				escortfuelok = false;

		}
		else
			if (squadlist[i].method < AM_ESCORTTYPES)
				somestrikeok=true;

		if (squadlist[i].method < AM_ESCORTTYPES)
		{
			if 	(		(reqfueltime != -1)
					&&
						(		(reqfueltime < strikereqfueltime)
							||	(strikereqfueltime == -1)
						)
				)
			{
				strikereqfueltime = reqfueltime;
			}
		}else	
		{
			if 	(		(reqfueltime != -1)
					&&
						(		(reqfueltime < escortreqfueltime)
							||	(escortreqfueltime == -1)
						)
				)
			{
				escortreqfueltime = reqfueltime;
			}
		}

		i++;
	}
	if (!somestrikeok)
		cancelsquad=SQ_MAX;
	if (!escortfuelok)
	{
		int lowestreqfueltime = 10000;
		int lowestsq = -1;
		i = 0;
		while (i <squadlist)
		{
			Squadron* sq = Node_Data[(SquadNum)squadlist[i].squadnum];
			int type = sq->AcType();
			if (type == PT_ME109)
			{
				int ti = squadlist[i].targetindex;
				CalcFuel(i, -3, uid, reqfueltime, fueltime);
				if (lowestreqfueltime > fueltime)
				{
					lowestreqfueltime = fueltime;
					lowestsq = i;
				}
			}
			i++;
		}
		if (lowestreqfueltime != 10000)
		{
			Float remainfuel = Calc109FuelShortCut(lowestsq);
			if (remainfuel < 0)
				remainfuel = 0;
			remainfuel = remainfuel*0.7;
			ClassPtr actype;
			actype = Plane_Type_Translate[PT_HE111][0];
			int distance = actype->cruisevel* 0.60 * remainfuel ;
			bool	acceptable=Insert109ReturnWP(distance);
			CalcWPTimes();
		}
		else
			Remove109ReturnWP();

	}
	else
		Remove109ReturnWP();

   return (fuelok);

}

bool Profile::CalcFuel(int sqnum, UniqueID uid, int& reqfueltime, int& fueltime)
{
	return CalcFuel(sqnum,squadlist[sqnum].targetindex,uid,reqfueltime,fueltime);
}
	
bool Profile::CalcFuel(int sqnum, int trgnum, UniqueID uid, int& reqfueltime, int& fueltime)	
{
	COORDS3D last;
		int dtime;

	SWord StoresDrag = 0;

	Squadron* sq = Node_Data[(SquadNum)squadlist[sqnum].squadnum];
	int type = sq->AcType();
	ClassPtr actype;
	actype = Plane_Type_Translate[type][0];


	int fuel = 0;
	fuel = actype->maxintfuel*1000;
	if (type==PT_ME109 &&  Save_Data.flightdifficulty[FD_109FUEL])
		fuel*=1.75;

	int reqfuel = fuel;
	int orgfuel = reqfuel;

	fuel = fuel - 1000000;

	UniqueID wpuid = squadlist[sqnum].takeoffwp;
  	if (wpuid == uid)
		reqfuel = fuel;
	info_waypoint* wp=*Persons2::ConvertPtrUID(wpuid);
	last=wp->World;
	wpuid = wp->NextWP(sqnum,trgnum);

	type = sq->AcType();
	Coords3D faketarget;
	while (wpuid)
	{
		wp=*Persons2::ConvertPtrUID(wpuid);

		if (wp->uid==-SGR_WPP_BombRendezvous && squadlist[sqnum].method>=AM_ESCORTTYPES)
		{
			wpuid = wp->NextWP(sqnum,trgnum);
			wp=*Persons2::ConvertPtrUID(wpuid);
		}
		if (wp->uid==-SGR_WPP_IP && squadlist[sqnum].targetindex==0)
			faketarget=Persons2::ConvertPtrUID(wp->NextWP(-2,-2)).World;
		if (wp->uid==-SGR_WPC_Target && squadlist[sqnum].targetindex==0)
		{
			faketarget.Y=wp->World.Y;
 			fuel -=Profile::CalcFuel(&last, &faketarget, type, type, StoresDrag);
		}
		else
 			fuel -=Profile::CalcFuel(&last, &wp->World, type, type, StoresDrag);
 		if (wpuid == uid)
			reqfuel = fuel;

		last.X=wp->World.X;
		last.Z=wp->World.Z;
		wpuid = wp->NextWP(sqnum,trgnum);

	}

	if (orgfuel != reqfuel)
	{
		reqfueltime = reqfuel/(0.75* actype->fuelaboff);
		reqfueltime = reqfueltime / 6000;
		if (reqfueltime < 0)
			reqfueltime = 0;
	}else
			reqfueltime = -1;

	fueltime = fuel/(0.75* actype->fuelaboff);
	fueltime = fueltime/6000;
	fueltime = fueltime - 5;

	if (fueltime > 0)
		return (true);
	else
		return(false);

}

Float Profile::Calc109FuelShortCut(int sqnum)	
{

	COORDS3D last;
		int dtime;

	SWord StoresDrag = 0;

	Squadron* sq = Node_Data[(SquadNum)squadlist[sqnum].squadnum];
	int type = sq->AcType();
	int escortee=type;
	ClassPtr actype;
	actype = Plane_Type_Translate[type][0];


	int fuel = 0;
	fuel = actype->maxintfuel*1000;
	if (type==PT_ME109 &&  Save_Data.flightdifficulty[FD_109FUEL])
		fuel*=1.75;

	fuel = fuel - 1000000;

	UniqueID wpuid = squadlist[sqnum].takeoffwp;
 	info_waypoint* wp=*Persons2::ConvertPtrUID(wpuid);
	last=wp->World;
	wpuid = wp->NextWP(sqnum,-9);
 	wp=*Persons2::ConvertPtrUID(wpuid);
	type = sq->AcType();
	while (wpuid)
	{
		if (wp->uid==-SGR_WPP_BombRendezvous || wp->uid==-SGR_WPP_BombDisperse)
		{
			wpuid = wp->NextWP(sqnum,-9);
			wp=*Persons2::ConvertPtrUID(wpuid);
		}

		

 		fuel -=Profile::CalcFuel(&last, &wp->World, escortee, type, StoresDrag);

		last.X=wp->World.X;
		last.Z=wp->World.Z;

			if (wp->uid==-SGR_WPP_DogLeg)
			do{
				escortee=type;
				wpuid = wp->NextWP(sqnum,-9);
				if (wpuid)
					wp=*Persons2::ConvertPtrUID(wpuid);		
			}while (wpuid && wp->uid!=-SGR_WPP_BombDisperse && wp->uid!=-SGR_WPP_EscDisperse);
			else
				wpuid = wp->NextWP(sqnum,-9);
			if (wpuid)
				wp=*Persons2::ConvertPtrUID(wpuid);
	}


	Float fueltime = fuel/(0.75* actype->fuelaboff);
	fueltime = fueltime/6000;
	fueltime = fueltime - 10;

	return(fueltime);
}

bool Profile::GetPackageFromWP(UniqueID req_wpuid,int& pack,int& squad,int& target)
{
 	for (pack=0;pack<Profile::MAX_PACKS;pack++)
	{
		if (Todays_Packages.pack[pack].packagestatus!=PS_SPARE)
		{
			info_waypoint* wp;
			UniqueID u=Todays_Packages.pack[pack].route;
			while (u)
			{
				wp=*Persons2::ConvertPtrUID(u);
				if ( u == req_wpuid)
				{
					if (&squad!=NULL)
						if (wp->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL)
							squad=wp->applygroup.Evaluate();
						else
							squad=-1;
					if (wp->applywave.Evaluate()!=ENABLE_COMPLEX_VAL)
					{
						int t=wp->applywave.Evaluate();
						if (&squad!=NULL && squad==-1)
						{
							for (int i=Todays_Packages.pack[pack].squadlist.Max()-1;i>=0;i--)
								if (Todays_Packages.pack[pack][i].targetindex==t)
									squad=i;
						}
						if (&target!=NULL)
							target=t;
					}
					return (true);
				}
	   			u=wp->nextwp;
			}
		}
	}
	return (false);
}

UniqueID	Profile::Squad::SetSquad(SquadNum newsquadnum)
{

	squadnum=newsquadnum;
	UniqueID base=Node_Data[newsquadnum].homeairfield;
	if (instance && instance!=IllegalSepID)
	{
		info_airgrpPtr a=Persons2::ConvertPtrUID(instance);
			a->type=squadnum;
			a->knownposition=
				a->World=
					Persons2::ConvertPtrUID(base)->World;
	}
	if (takeoffwp && takeoffwp !=IllegalSepID)
	{
		info_waypointPtr w=Persons2::ConvertPtrUID(takeoffwp);
			w->target=base;
	}
	if (landingwp && landingwp !=IllegalSepID)
	{
		info_waypointPtr w=Persons2::ConvertPtrUID(landingwp);
			w->target=base;
	}

	fuelleft=50000000;
	if((instance) && (instance != IllegalSepID))
	{
		info_airgrpPtr a = Persons2::ConvertPtrUID(instance);
		int	ptype = a->type.Evaluate();
		if(ptype > SQ_BR_START)
			ptype = Node_Data[SquadNum(ptype)].AcType();
		PlaneInit* pi = Plane_Type_Translate[ptype];
		WheeledType* wi = (WheeledType*)pi;
		fuelleft = wi->maxintfuel * 1000;
		if((Save_Data.flightdifficulty[FD_109FUEL]) && (fuelleft == 29900000))
			fuelleft = wi->maxintfuel * 1750;
	}

	return base;
}

int Profile::WPType(UniqueID u)
{
		int text = IDS_INSERTEDWAYPOINT;
		info_waypoint *wp;
		wp = *Persons2::ConvertPtrUID(u);
		if (wp)
		{
			if (wp->uid == GOT_UNDEFINED_VAL)
			{
				if (		(wp->applygroup != GOT_UNDEFINED_VAL)
						||	(wp->applywave != GOT_UNDEFINED_VAL)
					)
				{
						int action=wp->wpact.Evaluate();
						if (action==ENABLE_COMPLEX_VAL)
							action=wpacnoactionno;
						if (action != wpacnoactionno)
							text = 	IDS_L_WPACTION_NONE + action;
				}

			}else
			{
				int uid = -(int)wp->uid;
				if (uid>=SGR_WPP_TakeOff && uid<=SGR_WPP_Landing)
				{
					text=(uid-SGR_WPP_TakeOff+IDS_WP_TAKEOFF);
				}
				else
				if (uid>=SGR_WPP_Msg0 && uid<=SGR_WPP_Msg9)
				{
					text=(uid-SGR_WPP_Msg0+IDS_L_WP_MSG0);
				}
				else
				switch (uid)
				{
					case	SGR_WPC_TakeOff:	text=IDS_WP_TAKEOFF;	break;	
					case	SGR_WPC_Target:		text=IDS_WP_TARGET;		break;
					case	SGR_WPC_PatrolS:	text=IDS_WP_PATROLSTART;break;
					case	SGR_WPC_PatrolE:	text=IDS_WP_PATROLEND;	break;
					case	SGR_WPC_Landing:	text=IDS_WP_LAND;		break;
					case	SGR_WPC_FighterLimit:text=IDS_WP_109BREAK;	break;
				}

			}
		}
		return(text);
}




int	Profile::CountWaypoints()
{
	if (!route)
		return 0;
	int	rv=1;
	for (info_waypoint* wp=*Persons2::ConvertPtrUID(route);
			wp->nextwp;wp=*Persons2::ConvertPtrUID(wp->nextwp))
		rv++;
	return rv;
}

int	 PackageList::UsedWaypoints()
{
	int	rv=0;
	for (int packnum=0;packnum<Profile::MAX_PACKS;packnum++)
		rv+=pack[packnum].wpsused;
	return rv;
} 

bool	PackageList::CanAddMoreWaypoints(int	packnum)
{
	if (pack[packnum].wpsused>180)
		return false;
	else
	if (UsedWaypoints()>MaxWaypoints())
		return false;
	else
		return true;
}

void	Profile::PackageComplete()
{

	UniqueID* u=&route;
	if (*u)
		Todays_Packages.InvalidateRoute(this);
	packagestatus=PS_COMPLETE;

	while (*u)
	{
		info_waypoint *w=*Persons2::ConvertPtrUID(*u);
			Persons2::delUID(*u);
			*u=w->nextwp;
			delete w;
	}
	wpsused=0;
	int raidline=0;
	int	raidadd=UID_BIT15;
	if (attackmethod>=AM_LWPACKS)
			raidadd=UID_BIT15+UID_BIT14;
	int	raidalias=raidnumentries[raidline].raidnum+raidadd;
	int	packalias=UID_BIT14+((this-Todays_Packages.pack)<<5);

	for (int i=0,max=squadlist;i<max;i++)
	{
		Todays_Packages.ChangeMessagesUID(squadlist[i].instance,packalias);
		Node_Data.intel.ChangeMessagesUID(squadlist[i].instance,raidalias);
		if (squadlist[i].instance==raidnumentries[raidline+1].squadliststart)
		{
			raidalias=raidnumentries[++raidline].raidnum+raidadd;
			packalias++;
		}
		info_airgrp *a=*Persons2::ConvertPtrUID(squadlist[i].instance);
		Persons2::delUID(squadlist[i].instance);
		squadlist[i].instance=UID_NULL;
		squadlist[i].playercansee=false;
		squadlist[i].squaddetected=false;
		delete a;
	}
	ApplyFlyingLossesDiary();

}

void	PackageList::ChangeMessagesUID(UniqueID old,int newid)
{
	for (int p=0;p<Profile::MAX_PACKS;p++)
		if (pack[p].packagestatus!=Profile::PS_SPARE)
		{
			for (int t=0;t<Profile::MAX_TARGETS;t++)
				if (pack[p].packagetarget[t]==old)
				{
					pack[p].packagetarget[t]=UniqueID(newid);
					UniqueID wpu=pack[p].route;
					for (info_waypointPtr wp=Persons2::ConvertPtrUID(wpu);wpu;wp=Persons2::ConvertPtrUID(wpu=wp->nextwp))
					{
						if (wp->target.UsesGlobRef(SGR_Pack_Target+t) || wp->position.UsesGlobRef(SGR_Pack_Target+t))
						{
							wp->target=ENABLE_COMPLEX_VAL;
							wp->position.MakeAbsWorldPos(wp->World.Y);
							wp->position[0][0]=wp->World.X;
							wp->position[0][2]=wp->World.Z;
						}
					}
				}
			UniqueID wpu=pack[p].route;
			for (info_waypointPtr wp=Persons2::ConvertPtrUID(wpu);wpu;wp=Persons2::ConvertPtrUID(wpu=wp->nextwp))
			{

				if (wp->target.UsesUID(old) || wp->position.UsesUID(old))
				{
					wp->target=ENABLE_COMPLEX_VAL;
					wp->position.MakeAbsWorldPos(wp->World.Y);
					wp->position[0][0]=wp->World.X;
					wp->position[0][2]=wp->World.Z;
				}
			}
			for (int s=0,max=pack[p].squadlist;s<max;s++)
			{
				info_airgrpPtr ag=Persons2::ConvertPtrUID(pack[p][s].instance);
				if (ag && ag->target.UsesUID(old,true))
				{
					ag->target=0;
				}


			}
		}
		else
		{
			assert (	pack[p].squadlist.pointer==NULL	&&	pack[p].raidnumentries==NULL
					&&	pack[p].route==UID_NULL			&&	pack[p].wpsused==0);

		}
}

void	Profile::Squad::SetStatus(PackageStatus stat)
{
	status=stat;
	if (stat>PS_PLANNING)
	{
		::Squadron& s=Node_Data[squadnum];

		if (stat>PS_ACTIVE_MIN)
		{
			if (s.periodstatus>=Squadron::NO_FLYING)
				s.periodstatus=Squadron::NO_ACTION;
			s.totestatus=stat;
		}
		else
			switch (s.totestatus)
			{
				case	PS_SPARE:
				case	PS_ORDER_30:
				case	PS_AT_30:
				case	PS_PLAN_30:		s.totestatus=PS_PLAN_30;	break;

				case	PS_ORDER_5:
				case	PS_ORDER_2:
				case	PS_AT_5:
				case	PS_PLAN_5:		s.totestatus=PS_PLAN_5;	break;

				case	PS_AT_2:
				case	PS_PLAN_2:		s.totestatus=PS_PLAN_2;	break;


				default:				s.totestatus=PS_PLAN_5;	break;
			}

	}
}

void	Profile::SquadComplete(int sqline)
{
	Todays_Packages.InvalidateIcon(squadlist[sqline].instance);
	SquadNum	squadnum=SquadNum(squadlist[sqline].squadnum);
	squadlist[sqline].status=PS_COMPLETE;
	squadlist[sqline].playercansee=false;
	squadlist[sqline].squaddetected=false;
	::Squadron*	sq=Node_Data[squadnum];
	squadlist[sqline].squadnum=SQ_ZERO;
	int	pack;
	if (!Todays_Packages.GetSquadEntry(squadnum,pack))
	{
		if (squadnum>SQ_LW_START)
			sq->totestatus=PS_COMPLETE;
		else
		{
			sq->totestatus=PS_AT_5;
		}
	}
	squadlist[sqline].squadnum=squadnum;
	UniqueID leadinst=squadlist[sqline].instance,inst;
	for (int i=0,max=squadlist;i<max;i++)
		if ((inst=squadlist[i].instance)!=UID_NULL)
		{
			info_airgrpPtr ag=Persons2::ConvertPtrUID(inst);
			if (ag->leader.Evaluate()==leadinst)
				ag->leader=ENABLE_COMPLEX_VAL;
		}
}
	
bool	PackageList::GetSquadEntry(SquadNum s,int&pk,int&sq)
{
	for (int i=0;i<Profile::MAX_PACKS;i++)
		if (pack[i].packagestatus!=Profile::PS_COMPLETE)
		{
			Profile&p=pack[i];
			for (int j=p.squadlist.Max()-1;j>=0;j--)
				if (s==p[j].squadnum)
				{
					pk=i;
					if (&sq!=NULL)
						sq=j;
					return true;
				}
		}
	return false;
}

bool	Profile::GetACSquadEntry(UniqueID ac,int&sq)
{
		for (int j=squadlist.Max()-1;j>=0;j--)
			if (ac==squadlist[j].instance)
			{
				sq=j;
				return true;
			}
		return false;

}
bool	PackageList::GetACSquadEntry(UniqueID ac,int&pk,int&sq)
{
	if (ac&UID_BIT14)
	{
		assert ((ac&UID_BIT15)==0);
		int raid=ac&0x1f;
		int p=(ac>>5)&0x1ff;
		pk=p;
		if (&sq!=NULL)
			sq=pack[p].RaidNumEntriesMinSq(raid);
		return true;
	}
	info_airgrpPtr a=Persons2::ConvertPtrUID(ac);
	if (a)
	{
		Profile* prof=a->package;
		if (prof)
		{
			pk=(prof-pack);
			Profile&p=*prof;
			int j;
			if (p.GetACSquadEntry(ac,j))
			{
				if (&sq!=NULL)
					sq=j;
				return true;
			}
		}
	}
	return false;
}
int		Profile::GetRaidIndFromSquadEntry(int sqentry)
{
	int i;
	for (i=1;raidnumentries[i].squadliststart<=sqentry;i++)
	{}
	return i-1;
}

int		Profile::RaidNumEntriesMaxSq(int entry)
{
	int	rv=raidnumentries[entry+1].squadliststart;
	if (rv>squadlist.Max())
		rv=squadlist.Max();
	return rv-1;
}
int		Profile::CountRaid(int squadentry)
{
	int r=GetRaidIndFromSquadEntry(squadentry);
	int min=RaidNumEntriesMinSq(r);
	int max=RaidNumEntriesMaxSq(r);
	int count=0;
	for (;min<=max;min++)
		if (squadlist[min].playercansee)
			count+=squadlist[min].numacleft;
	return count;
}


bool	PackageList::GetWPTargEntry(UniqueID s,int&pk,int&trg)
{
	for (int i=0;i<Profile::MAX_PACKS;i++)
	{
		Profile&p=pack[i];
		info_waypoint* wp;
		for (UniqueID u=p.route;u;)
		{
			wp=Persons2::ConvertPtrUID(u);
			if (u==s)
			{
				if (&trg!=NULL)
				{
					if (wp->target.Evaluate()!=GOT_UNDEFINED_VAL && wp->target.Evaluate()!=UID_NULL)
					{
						u=UniqueID(wp->target.Evaluate());
						trg=WPTS_LOCALTAKEOFF;
						if (p.doglegloc==u)
							trg=WPTS_DOGLEG;
						if (p.packagetakeoff==u)
							trg=WPTS_MAINTAKEOFF;
						for (int j=0;j<Profile::MAX_TARGETS;j++)
							if (p.packagetarget[j]==u)
								trg=j;
					}
					else
						trg=WPTS_NONE;
				}
				pk=i;
				return true;
			}
			u=wp->nextwp;
		}
	}
	return false;
}

bool	PackageList::GetTargEntry(UniqueID u,int&pk,int&trg)
{
	for (int i=0;i<Profile::MAX_PACKS;i++)
	{
		Profile&p=pack[i];
		for (int j=0;j<Profile::MAX_TARGETS;j++)
			if (p.packagetarget[j]==u)
			{
				pk=i;
				if (&trg!=NULL)
					trg=j;
			}
	}
	return false;
}

bool	Profile::SquadListRef::AllInStatus(PackageStatus s)
{
	bool anyinstatus=false;
	for (int i=Max()-1;i>=0;i--)
		if (Squadron(i).instance)
			if (Squadron(i).status!=s)
				return false;
			else
				anyinstatus=true;
	return anyinstatus;
}
bool	Profile::SquadListRef::AnyInStatus(PackageStatus s)
{
	for (int i=Max()-1;i>=0;i--)
		if (Squadron(i).instance && Squadron(i).status==s)
			return true;
	return false;
}
bool	Profile::SquadListRef::AnyMainInStatus(PackageStatus s)
{
	for (int i=Max()-1;i>=0;i--)
		if (Squadron(i).instance && Squadron(i).method<Profile::AM_ESCORTTYPES && Squadron(i).status==s)
			return true;
	return false;
}
bool	Profile::SquadListRef::AllMainInStatus(PackageStatus s)
{
	bool anyinstatus=false;
	for (int i=Max()-1;i>=0;i--)
		if (Squadron(i).instance && Squadron(i).method<Profile::AM_ESCORTTYPES)
			if (Squadron(i).status!=s)
				return false;
			else
				anyinstatus=true;
	return anyinstatus;
}

void	Profile::FixPackageStatus()
{
	if (squadlist[0].status<=PS_ACTIVE_MIN && squadlist.AllInStatus(squadlist[0].status))
		packagestatus=squadlist[0].status;
	else
	if (squadlist.AnyInStatus(PS_TAKINGOFF))
		packagestatus=PS_TAKINGOFF;
	else
	if (squadlist.AnyInStatus(PS_FORMING))
		packagestatus=PS_FORMING;
	else
	if (squadlist.AllInStatus(PS_INCOMING))
		packagestatus=PS_INCOMING;
	else
	if (squadlist.AnyInStatus(PS_TARGETAREA))
		packagestatus=PS_TARGETAREA;
	else
	if (squadlist.AnyInStatus(PS_DETAILRAID))
		packagestatus=PS_DETAILRAID;
	else
	if (squadlist.AnyInStatus(PS_ENEMYSIGHTED))
		packagestatus=PS_ENEMYSIGHTED;
	else
	if (squadlist.AnyInStatus(PS_TAKINGOFF))
		packagestatus=PS_TAKINGOFF;
	else
	if (squadlist.AllInStatus(PS_OUTGOING))
		packagestatus=PS_OUTGOING;
	else
	if (squadlist.AnyInStatus(PS_LANDING))
		packagestatus=PS_LANDING;
	else
	if (squadlist.AnyInStatus(PS_REFUELLING))
	{
		packagestatus=PS_REFUELLING;
	}
	else
	if (squadlist.AnyInStatus(PS_COMPLETE))
	{
		int r=0;
		for (int s=0,max=squadlist;s<max;s++)
		{
			if (raidnumentries[r+1].squadliststart==s)
				r++;
			if (squadlist[s].Squadron().totestatus!=PS_COMPLETE && squadlist[s].Squadron().totestatus!=PS_AT_5)
			{
				SquadComplete(s);
				Todays_Packages.ChangeMessagesUID(squadlist[s].instance,UID_BIT14+((this-Todays_Packages.pack)<<5)+r);
				if (squadlist[s].Squadron().totestatus==PS_COMPLETE || squadlist[s].Squadron().totestatus==PS_AT_5)
					squadlist[s].ApplyFlyingLosses(squadlist.AcBitsSquad(s));
			}
		}
		if (squadlist.AllInStatus(PS_COMPLETE))
			if (packagestatus!=PS_COMPLETE)
				PackageComplete();

	}
}

Squadron&	Profile::Squad::Squadron()
{
	return Node_Data[SquadNum(squadnum)];

}

AttackMethodField	Profile::ReorderPackage(AttackMethodField am)
{
	if (attackmethod>=Profile::AM_LWPACKS)
		am=FixCloseEscortPositions(Profile::AM_LWPACKS,am);
	else
		am=FixCloseEscortPositions(Profile::AM_RAF,am);
	am=FixCloseEscortPositions(Profile::AM_DETACHED,am);
	am=FixCloseEscortPositions(Profile::AM_ATTACHED,am);
	am=FixCloseEscortPositions(Profile::AM_RETURNESCORT,am);
	
	struct Order
	{
		UByte	fore[MAX_SQUADS],back[MAX_SQUADS];
		int	nextgoodsquad;
		int maxsquad;
		void	WrapUp(int find)
		{
			int b=back[find];
			for (int reorder=find-1;reorder>=nextgoodsquad;reorder--)
			{
				back[reorder+1]=back[reorder];
				fore[back[reorder]]=reorder+1;
			}
			back[nextgoodsquad]=b;
			fore[b]=nextgoodsquad;
			nextgoodsquad++;
		}
	} order;
	order.maxsquad=squadlist;
	for (int i=0;i<order.maxsquad;i++)
		order.fore[i]=order.back[i]=i;
	order.nextgoodsquad=0;
	for (int trg=0;trg<MAX_TARGETS;trg++)
	{
		int find;
		for (find=order.nextgoodsquad;find<order.maxsquad;find++)
			if (squadlist[order.back[find]].method<AM_DETACHED && squadlist[order.back[find]].targetindex==trg)
				order.WrapUp(find);
		for (find=order.nextgoodsquad;find<order.maxsquad;find++)
			if ((squadlist[order.back[find]].method&AM_GROUPMASK)==AM_ATTACHED && (squadlist[order.back[find]].submethod&SM_DOSTRAFFEGROUND))
			{
				info_airgrpPtr ap=Persons2::ConvertPtrUID(squadlist[order.back[find]].instance);
				int leadsq;
				if (!GetACSquadEntry(UniqueID(ap->leader.Evaluate()),leadsq))
					_Error.EmitSysErr("Leader not in squad?");
				if (squadlist[leadsq].targetindex==trg)
				{
					squadlist[order.back[find]].targetindex=trg;
					order.WrapUp(find);
				}
			}
		if (trg==0)
		for (int esctype=AM_DETACHED;esctype<AM_ATTACHED;esctype++)
			for (find=order.nextgoodsquad;find<order.maxsquad;find++)
				if ((squadlist[order.back[find]].method)==esctype && (squadlist[order.back[find]].submethod&SM_DOSTRAFFEGROUND))
				{
					squadlist[order.back[find]].targetindex=trg;
					order.WrapUp(find);
				}

	}
	int find;
	for (find=order.nextgoodsquad;find<order.maxsquad;find++)
		if ((squadlist[order.back[find]].method&AM_GROUPMASK)==AM_ATTACHED && !(squadlist[order.back[find]].submethod&SM_DOSTRAFFEGROUND))
		{
			squadlist[order.back[find]].targetindex=-1;
			order.WrapUp(find);
		}
	for (int esctype=AM_DETACHED;esctype<AM_ATTACHED;esctype++)
		for (int find=order.nextgoodsquad;find<order.maxsquad;find++)
			if (squadlist[order.back[find]].method==esctype)
			{
				if (!(squadlist[order.back[find]].submethod&SM_DOSTRAFFEGROUND))
				{
					squadlist[order.back[find]].targetindex=-1;
					order.WrapUp(find);
				}
			}
	for (find=order.nextgoodsquad;find<order.maxsquad;find++)
		if ((squadlist[order.back[find]].method&AM_GROUPMASK)==AM_RETURNESCORT)
			{
				squadlist[order.back[find]].targetindex=-3;
				order.WrapUp(find);
			}
	assert(order.nextgoodsquad==order.maxsquad);
	{	Profile::Squad* sqlist=new Profile::Squad[order.maxsquad];
		for (find=0;find<order.maxsquad;find++)
			sqlist[find]=squadlist[order.back[find]];
		for (find=0;find<order.maxsquad;find++)
			squadlist[find]=sqlist[find];
		delete[] sqlist;
	}
	int wpcount=0;
	for (info_waypointPtr wp=Persons2::ConvertPtrUID(route);wp;wp=Persons2::ConvertPtrUID(wp->nextwp))
	{
		wpcount++;
		if (wp->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL)
			wp->applygroup=order.fore[wp->applygroup.Evaluate()];
	}
	wpsused=wpcount;

	RecostRaidList();
	FixTakeOffUID();
	return am;
}

int	Profile::RecostRaidList()
{
	bool	nearescortused=false;
	AttackMethodField		farescorts={0};
	typedef UByte	Targets;

	MAKEFIELD(Targets,0,15);
	TargetsField	targetsusedbits={0};	
	bool	returnescortused=false;
	for (int i=0,max=squadlist;i<max;i++)
	{
		switch (squadlist[i].method&AM_GROUPMASK)
		{
		case AM_RAF:
		case AM_LWPACKS:
			targetsusedbits|=Targets(squadlist[i].targetindex);	
		break;
		case AM_DETACHED:
			farescorts|=squadlist[i].method;
		break;
		case AM_ATTACHED:
			nearescortused=true;
		break;
		case AM_RETURNESCORT:
			returnescortused=true;
		break;
		}
	}
	int totalraids=targetsusedbits.Count()+farescorts.Count()+nearescortused+returnescortused;
	RaidNumEntry* rne2=new RaidNumEntry[totalraids+2];

	rne2[0].squadliststart=0;
	for (int i=0;i<=totalraids+1;i++)
	{
		rne2[i].squadliststart=RNEC_LISTVALISLASTREC;
		rne2[i].raidnum=totalraids;
		rne2[i].detector=0;
		rne2[i].prevpositions[0].Y=-1;
	}
	if (raidnumentries)
	{
		rne2[0].raidnum=raidnumentries[0].raidnum;
		rne2[0].detector=raidnumentries[0].detector;
		rne2[0].squadliststart=raidnumentries[0].squadliststart;
	}
	delete [] raidnumentries;
	raidnumentries=rne2;
	return RemakeRaidList(false,false);
}

int	Profile::RemakeRaidList(bool splitbombers,bool splitfighters)
{
	if (Todays_Packages.localplayer==NAT_RED && attackmethod>=AM_LWPACKS)
	{
		int currentry=0;
		int	lastentry=0;
		int	currtarget=squadlist[0].targetindex;
		bool	gotattached=false;
		bool	doneattdeb=false;
		int maxentries=0;
		for (maxentries=0;raidnumentries[maxentries].squadliststart!=RNEC_LISTVALISLASTREC;maxentries++)
		{}
		if (raidnumentries[maxentries].squadliststart==RNEC_LISTVALISLASTREC)
			maxentries=raidnumentries[maxentries].raidnum;
		else
			INT3;
		AttackMethod	lastescortpos=AM_LWPACKS;
		for (int s=0,sm=squadlist.Max();s<sm;s++)
		{
			Squad& sq=squadlist[s];
			switch (sq.method&AM_GROUPMASK)
			{
			case AM_LWPACKS:
			{
				assert (!doneattdeb,"Allocated a slot for returning fighters, but more bombers");
				if (sq.targetindex!=currtarget)
				{
					currtarget=sq.targetindex;
					currentry++;
					if (splitbombers)
					{
						lastentry=currentry;
						if (raidnumentries[currentry].squadliststart==RNEC_LISTVALISLASTREC)
							raidnumentries[currentry].raidnum=0;
						raidnumentries[currentry].squadliststart=s;
					}
				}
			}
			break;
			case AM_ATTACHED:
			{
				if (sq.targetindex<0 && lastescortpos!= AM_ATTACHED)
					if (splitfighters)
					{
						doneattdeb=true;
						lastentry++;
						while(lastentry<=currentry)
						{
							raidnumentries[lastentry].raidnum=0;
							raidnumentries[lastentry].squadliststart=s;
							lastentry++;
						}
						currentry++;
						if (raidnumentries[currentry].squadliststart==RNEC_LISTVALISLASTREC)
							raidnumentries[currentry].raidnum=0;
						raidnumentries[currentry].squadliststart=s;
						lastescortpos=AM_ATTACHED;
					}
					else
					{
						lastescortpos=AM_ATTACHED;
						currentry++;
					}
			}
			break;
			case AM_DETACHED:
			{
				if (lastescortpos!=sq.method)
				{
					if (lastescortpos==AM_LWPACKS)
					{
						lastentry++;
						while(lastentry<=currentry)
						{
							raidnumentries[lastentry].raidnum=0;
							raidnumentries[lastentry].squadliststart=s;
							lastentry++;
						}
					}
					lastescortpos=sq.method;
					currentry++;
					if (raidnumentries[currentry].squadliststart==RNEC_LISTVALISLASTREC)
						raidnumentries[currentry].raidnum=0;
					raidnumentries[currentry].squadliststart=s;
				}
			}
			break;
			case AM_RETURNESCORT:
			{
				if (lastescortpos==AM_LWPACKS)
				{
					if (gotattached)
						currentry++;
					lastescortpos=AM_RETURNESCORT;
					lastentry++;
					while(lastentry<=currentry)
					{
						raidnumentries[lastentry].raidnum=0;
						raidnumentries[lastentry].squadliststart=s;
						lastentry++;
					}
				}
				currentry++;
				if (raidnumentries[currentry].squadliststart==RNEC_LISTVALISLASTREC)
					raidnumentries[currentry].raidnum=0;
				raidnumentries[currentry].squadliststart=s;
			}
			break;
			}
		}
		if (currentry>maxentries)
			INT3;

		for (int r=0;r<=currentry;r++)
			if (raidnumentries[r].squadliststart<squadlist.Max())
			{
				raidnumentries[r].firstsquaddiaryentry=squadlist[raidnumentries[r].squadliststart].diaryentry;
			}
		return currentry+1;
	}
	return 1;
}

UniqueID	Profile::FixTakeOffUID()
{
	if (attackmethod>=AM_LWPACKS)
	{
		int	flagsum=0,bombersum=0;
		for (int sq=0,sqmax=squadlist;sq<sqmax;sq++)
			if (squadlist[sq].method<AM_ESCORTTYPES)
				bombersum|=Node_Data[squadlist[sq].Squadron().homeairfield].truedefenses;
			else
				flagsum|=Node_Data[squadlist[sq].Squadron().homeairfield].truedefenses;
		flagsum|=bombersum;
		int	currentbaseflags=0;
		flagsum &=Target::MASK_OTHER;
		currentbaseflags &= Target::MASK_OTHER;
		if (packagetakeoff)
			currentbaseflags=Node_Data[packagetakeoff].truedefenses;
		if (currentbaseflags==Target::DEF_LW_SE)
			return packagetakeoff;

		if (bombersum&Target::DEF_LW_SE)
			flagsum=Target::DEF_LW_SE;
		else
			if (flagsum!=Target::DEF_LW_NE&&flagsum!=Target::DEF_LW_C&&flagsum!=Target::DEF_LW_SW)
				flagsum=0;
		if (flagsum==0)
			packagetakeoff=UID_AF_Amiens;
		else
			if (currentbaseflags!=flagsum)
				for (int sq=0,sqmax=squadlist;sq<sqmax;sq++)
					if (squadlist[sq].method<AM_ESCORTTYPES)
						if (flagsum&Node_Data[squadlist[sq].Squadron().homeairfield].truedefenses)
							return packagetakeoff=squadlist[sq].Squadron().homeairfield;
		return packagetakeoff;
	}
	else
	{
		if (!packagetakeoff)
			packagetakeoff=squadlist[0].Squadron().homeairfield;
		return packagetakeoff;
	}


}

bool Profile::UnitIsFighter(int j, bool me110isbomber)
{
	Squadron* sq  = Node_Data[Node_Data.gruppe[j].squadron];
	PlaneTypeSelect actype = sq->AcType(); 
	if  (		(actype == PT_ME109)
			||	((actype == PT_ME110)	&&	(!me110isbomber))
		)
			return (true);
	else
			return(false);

}
bool Profile::UnitIsBomber(int j, bool me110isbomber)
{
	Squadron* sq  = Node_Data[Node_Data.gruppe[j].squadron];
	PlaneTypeSelect actype = sq->AcType(); 
	if  (		(actype == PT_JU88)
			||	((actype == PT_ME110)	&&	(me110isbomber))
			||	(actype == PT_DO17)
			||	(actype == PT_HE111)
			||	(actype == PT_JU87)
		)
			return (true);
	else
			return(false);

}
bool Profile::StraffRequired(int attackmethod)
{
	bool straf = false;
	for (int num= squadlist.Max()-1;num>=0;num--)
		if  (	((squadlist[num].method&Profile::AM_GROUPMASK)==attackmethod)
			&&	(squadlist[num].submethod == Profile::SM_DOSTRAFFEGROUND)
			)
			straf = true;
	return(straf);
}
int Profile::FindAttackMethod(PlaneTypeSelect actype)
{
	int am = 0;
	for (int num= squadlist.Max()-1;num>=0;num--)
		if ((Node_Data[squadlist[num].squadnum].AcType()&-2)==actype)
		{
			 am =squadlist[num].submethod&SM_ATTACKMETHODSALL;
			 if ((am < SM_DIVEANDZOOM)	||	(am > SM_ATTACKMETHODSALL))
				 am = SM_INDIVIDUAL;
			 am =(am - SM_DIVEANDZOOM)/SM_DIVEANDZOOM;
			 break;
		}
	return(am);
}
int Profile::FindPreferredTarget(PlaneTypeSelect actype)
{
	int am = 0;
	for (int num= squadlist.Max()-1;num>=0;num--)
		if ((Node_Data[squadlist[num].squadnum].AcType()&-2)==actype)
		{
			 am =squadlist[num].submethod&SM_ACCHOICE;
			 break;
		}
	return(am);
}
void	Profile::DeleteNumerousSquadrons(Profile::AttackMethod attackmethod, int delsq)
{
	int i =squadlist - 1;
	while (	(i >= 0)	&&	(delsq > 0)	)
	{
		if ((attackmethod&Profile::AM_GROUPMASK) == (squadlist[i].method&Profile::AM_GROUPMASK))
		{
			DeleteSquadAt(i);
			delsq--;
		}
		i--;
	}


}
void	Profile::DeleteNumerousSquadrons(BetterRule	br, int delsq)
{
	int i =squadlist - 1;
	while (	(i >= 0)	&&	(delsq > 0)	)
	{
		Squadron* sq = Node_Data[(SquadNum)squadlist[i].squadnum];
		int actype = sq->AcType();

		if  (	(	(		(actype == PT_SPIT_A)
						||	(actype == PT_SPIT_B)
					)
					&&
					(br & BR_B_SPITTEST)
				)
				||
				(	(		(actype == PT_HURR_A)
						||	(actype == PT_HURR_B)
					)
					&&
					(br & BR_B_HURRTEST)
				)
			)
		{
			DeleteSquadAt(i);
			delsq--;
		}
		i--;
	}


}

int Profile::FirstSquadofMethod(Profile::AttackMethod attackmethod)
{
	int i = 0;
	while	(		(i < squadlist)
				&&	((attackmethod&Profile::AM_GROUPMASK) != (squadlist[i].method&Profile::AM_GROUPMASK))
			)
			i++;
	return(i);
}
int Profile::FirstSquadNotofMethod(Profile::AttackMethod attackmethod)
{
	int i = 0;
	while	(		(i < squadlist)
				&&	((attackmethod&Profile::AM_GROUPMASK) == (squadlist[i].method&Profile::AM_GROUPMASK))
			)
			i++;
	return(i);
}


void Profile::CompleteSquadron(Profile::AttackMethod attackmethod)	
{
	int i = FirstSquadofMethod((Profile::AttackMethod)attackmethod);
	if (i < squadlist)
	{
		SquadNum sqnum = squadlist[i].squadnum;
		attackmethod = squadlist[i].method;
		int index = squadlist[i].targetindex;

 		DeleteSquadAt(i);
		AddSquadron(-1, (Profile::AttackMethod)attackmethod, packagetarget[index].currentid,sqnum);
		Todays_Packages.SetTaskData();
	}

}
void Profile::CompleteGroup(Profile::AttackMethod attackmethod, int currsquads)	
{
	int i = FirstSquadofMethod((Profile::AttackMethod)attackmethod);
	if (i < squadlist)
	{
 		Profile::BetterRule	br = FindBetterRule();
		SquadNum sqnum = squadlist[i].squadnum;
		attackmethod = squadlist[i].method;

 		DeleteNumerousSquadrons((Profile::AttackMethod)attackmethod);
		AddNumerousSquadrons(Gruppen::MIN_STAFFELAC*(currsquads+1),(Profile::AttackMethod)attackmethod,sqnum,br);
		Todays_Packages.SetTaskData();
	}
}

void Profile::ResetAcNumbers(Profile::AttackMethod attackmethod, int orggrp, int reqgrp, int deltaac)
{
	int i = FirstSquadofMethod((Profile::AttackMethod)attackmethod);
	int deltagrp = reqgrp - orggrp;
	BetterRule	br;
	SquadNum sqnum;
	if (i < squadlist)
	{
		sqnum = squadlist[i].squadnum;
		attackmethod = squadlist[i].method;
 		br = FindBetterRule();
	}else
	{
		br = Profile::BR_WIDESTPOSSIBLE;
		sqnum = SQ_ZERO;
	}
	SubMethod reqsubmethod=SM_ANYA2A;
	int am=(attackmethod&AM_GROUPMASK);
	if (attackmethod>AM_ESCORTTYPES)
	{
		for (int s=0,m=squadlist;s<m;s++)
			if ((squadlist[s].method&AM_GROUPMASK)==am)
			{
				reqsubmethod=squadlist[s].submethod;
				break;
			}
	}
	if (orggrp < 1)
		DeleteNumerousSquadrons((Profile::AttackMethod)attackmethod);
	if (deltagrp > 0)
		AddNumerousSquadrons(-(3*deltagrp),(Profile::AttackMethod)attackmethod,SQ_ZERO,br);
	if (deltagrp < 0)
		DeleteNumerousSquadrons((Profile::AttackMethod)attackmethod, -(3 * deltagrp));
	if (reqgrp < 1 && deltaac > 0)
		AddNumerousSquadrons(deltaac,(Profile::AttackMethod)attackmethod,sqnum,br);
	SetSubMethod((Profile::AttackMethod)am,reqsubmethod);
	Todays_Packages.CheckHilightValid();
}
void Profile::RAFResetAcNumbers(Profile::BetterRule brattackmethod, int orgsq, int reqsq, int newnumac)
{
	int deltasq = reqsq - orgsq;
	BetterRule	br=brattackmethod;
	SquadNum sqnum;

	sqnum = SQ_ZERO;

	if (orgsq < 1)
		DeleteNumerousSquadrons(br);
	int numspitsq=0,numhurrsq=0;
	for (int s=0,m=squadlist;s<m;s++)
		if (squadlist[s].Squadron().AcType()<PT_HURR_A)
			numspitsq++;
		else
			numhurrsq++;
	if ((br&BR_B_EITHERWL)==BR_B_EITHERWL)
		while (deltasq>0)
			if (numspitsq<numhurrsq)
			{
				AddNumerousSquadrons(-1,attackmethod,SQ_ZERO,BR_B_SPITWL+Profile::BR_B_ALLOWGRP11);
				deltasq--;
				numspitsq++;
			}
			else
			{
				AddNumerousSquadrons(-1,attackmethod,SQ_ZERO,BR_B_HURRWL+Profile::BR_B_ALLOWGRP11);
				deltasq--;
				numhurrsq++;
			}
	else
		if (deltasq > 0)
			AddNumerousSquadrons(-deltasq,attackmethod,SQ_ZERO,br);
	if ((br&BR_B_EITHERWL)==BR_B_EITHERWL)
		while (deltasq < 0)
			if (numspitsq>numhurrsq)
			{
				DeleteNumerousSquadrons(BR_B_SPITWL, 1);
				deltasq++;
				numspitsq--;
			}
			else
			{
				DeleteNumerousSquadrons(BR_B_HURRWL, 1);
				deltasq++;
				numhurrsq--;
			}
	else
		if (deltasq<0)
		{
			if ((br&BR_B_EITHERWL)==BR_B_SPITWL && numhurrsq)
				if (numhurrsq> -deltasq)
				{
					DeleteNumerousSquadrons(BR_B_HURRWL,-deltasq);
				}
				else
				{
					DeleteNumerousSquadrons(BR_B_HURRWL,numhurrsq);
					DeleteNumerousSquadrons(br,-deltasq-numhurrsq);
				}
			elseif ((br&BR_B_EITHERWL)==BR_B_HURRWL && numspitsq)
				if (numspitsq> -deltasq)
				{
					DeleteNumerousSquadrons(BR_B_SPITWL,-deltasq);
				}
				else
				{
					DeleteNumerousSquadrons(BR_B_SPITWL,numspitsq);
					DeleteNumerousSquadrons(br,-deltasq-numspitsq);
				}
			else
				DeleteNumerousSquadrons(br,-deltasq);
		}

	if (	(reqsq < 1)	&&	(newnumac >0))
		if (newnumac==1)
			AddNumerousSquadrons(newnumac,(Profile::AttackMethod)this->attackmethod,sqnum,br);
		else
			AddNumerousSquadrons(newnumac,(Profile::AttackMethod)this->attackmethod,sqnum,BetterRule(BR_B_LEADOPTNL+br));
}
Profile::BetterRule	 Profile::FindBetterRule()
{
	BetterRule br =  BR_NONE;
	if (StraffRequired(Profile::AM_DETACHED))
			 br |= BR_R_DSTRAFE;
	if (StraffRequired(Profile::AM_ATTACHED))
			 br |=  BR_R_ASTRAFE;

	int i = 0;
	while	(i < squadlist)
	{
		int	gruppe = squadlist[i].squadnum;
		switch(Node_Data[(SquadNum)gruppe].AcType())
		{
		 	case	PT_ME110:
			{
				if	(AM_LWPACKS == (squadlist[i].method&Profile::AM_GROUPMASK))
					br |=  BR_R_110BONLY;
				else
					br |=  BR_R_110FONLY;
				break;
			}
			case	PT_JU87:
			{
				br |= BR_R_JU87ONLY;
				break;
			}
			case	PT_DO17:
			{
				br |= BR_R_DO17ONLY;
				break;
			}
			case	PT_JU88:
			{
				br |= BR_R_JU88ONLY;
				break;
			}
			case	PT_HE111:
			{
				br |= BR_R_HE111ONLY;
				break;
			}
			case	PT_ME109:
			{
				br |= BR_R_109FONLY;
				break;
			}
			default:
			{
				break;
			}
		}
		i++;

	}
	return (br);
}
Profile::BetterRule	 Profile::RAFFindBetterRule()
{

	BetterRule br =  Profile::BR_B_ALLOWGRP11;
	int i = 0;
	int count = 0;
	while	(i < squadlist)
	{
		count += squadlist[i].numacoriginal;
		switch(Node_Data[squadlist[i].squadnum].AcType())
		{
		 	case	PT_SPIT_A:
		 	case	PT_SPIT_B:
			{
				br |=  BR_B_SPITWL;
				break;
			}
		 	case	PT_HURR_A:
		 	case	PT_HURR_B:
			{
				br |=  BR_B_HURRWL;
				break;
			}
		}
 		i++;

	}
	if (count != 1)
		br |=  BR_B_LEADOPTNL;

	return (br);
}
void	Profile::ReassignTo(UniqueID newtarget,bool immediate)
{	

	packagetarget[0]=newtarget;
	UniqueID uw=route,ip=UID_NULL,eg=UID_NULL,revec=UID_NULL,delayvec=UID_NULL,pastta;
	while (uw)
	{
		info_waypointPtr wp=Persons2::ConvertPtrUID(uw);
		if (wp->uid.Evaluate()==-SGR_WPP_IP)
			ip=uw;
		if (wp->uid.Evaluate()==-SGR_WPP_Egress)
			eg=uw;
		if (ip==NULL)	
			revec=uw;
		uw=wp->nextwp;
	}
	pastta=eg;
	if (immediate)
		eg=ip;
	else
	{

		uw=ip;
		info_waypointPtr wp=Persons2::ConvertPtrUID(uw);
		do{
			uw=wp->nextwp;
			wp=Persons2::ConvertPtrUID(uw);
		}while (uw!=eg && wp->wpact.Evaluate()!=wpstartloopno);
		if (uw!=eg)
		{
			UniqueID after=revec;
			while (uw!=eg && wp->wpact.Evaluate()!=wpstoploopchkno)
			{
				wp=Persons2::ConvertPtrUID(uw);
				UniqueID ip2=ip;
				revec=InsertWpBetween(revec,ip2,SGR_Pack_BlankZero,BFieldWaypointActions(wp->wpact.Evaluate()),ENABLE_COMPLEX_VAL,wp->applywave.Evaluate());
				info_waypoint*	w=*Persons2::ConvertPtrUID(revec);
				w->World=wp->World;
				w->position.MakeAbsWorldPos(wp->World.Y);
				w->position.RecalcDeltasToMatch(wp->World);
				uw=wp->nextwp;
			}
			UniqueID ip2=ip;
			delayvec=InsertWpBetween(revec,ip2,UID_NULL,wpacnoactionno,ENABLE_COMPLEX_VAL,ENABLE_COMPLEX_VAL);
			info_waypoint*	w=*Persons2::ConvertPtrUID(delayvec);
			w->World=wp->World;
			w->position.MakeAbsWorldPos(wp->World.Y);
			w->position.RecalcDeltasToMatch(wp->World);

			revec=after;
		}

	}
	for (int sq=0,sqmax=squadlist;sq<sqmax;sq++)
		if (squadlist[sq].status<PS_ACTIVE_MAX)
		{
			if (squadlist[sq].status>PS_FORMING)
			{
				info_airgrpPtr a=Persons2::ConvertPtrUID(squadlist[sq].instance);
				uw=a->wpref;
				while (uw && uw!=ip && uw!=eg)
				{
					info_waypointPtr wp=Persons2::ConvertPtrUID(uw);
					uw=wp->nextwp;
				}
				if (!uw)
					a->wpref=ip;
				elseif (uw!=ip)
				{
					a->wpref=revec;
				}
				a->movecode=AUTOSAG_FOLLOWWP;
				squadlist[sq].status=PS_OUTGOING;
				a->target=UID_NULL;
			}
			squadlist[sq].method=AM_INTERCEPT;
		}
	if (attackmethod==AM_PATROL)
	{
		uw=ip;
		info_waypointPtr wp=Persons2::ConvertPtrUID(uw);
		uw=wp->nextwp;
		wp->nextwp=pastta;
		while (uw!=pastta)
		{
			info_waypointPtr wp=Persons2::ConvertPtrUID(uw);
			Persons2::delUID(uw);
			uw=wp->nextwp;
			delete wp;
		}
		UniqueID newwp=InsertWpBetween(ip,eg,SGR_Pack_BlankZero,wpacnoactionno,ENABLE_COMPLEX_VAL,-2,IllegalSepID,SGR_WPP_EstPoint);
		info_waypoint*	w=*Persons2::ConvertPtrUID(newwp);
		w->target=ENABLE_COMPLEX_VAL;
		info_itemS*	i=*Persons2::ConvertPtrUID(newtarget);
		w->World=i->World;
		w->position.RecalcDeltasToMatch(w->World);
		newwp=InsertWpBetween(ip,eg,SGR_Pack_Target,wpengagetargetno,ENABLE_COMPLEX_VAL,0);
		w=*Persons2::ConvertPtrUID(newwp);w->range=METRES7000;
	}
	attackmethod=AM_INTERCEPT;
	int timetobeginintercept=CalcRoutePositionsAndTime(0,SGR_WPP_DogLeg);
	if (delayvec)
	{
		info_waypointPtr wp=Persons2::ConvertPtrUID(delayvec);
		wp->etas=timetobeginintercept;
	}
	CountWaypoints();
}
void	Profile::ReturnHome()
{
	UniqueID uw=route,escdp=UID_NULL,bombdp=UID_NULL;
	while (uw)
	{
		info_waypointPtr wp=Persons2::ConvertPtrUID(uw);
		if (wp->uid.Evaluate()==-SGR_WPP_EscDisperse)
			escdp=uw;
		elseif (wp->uid.Evaluate()==-SGR_WPP_BombDisperse)
			bombdp=uw;
		uw=wp->nextwp;
	}
	if (escdp==UID_NULL)
		escdp=bombdp;
	if (bombdp==UID_NULL)
		bombdp=escdp;
	assert (escdp!=UID_NULL,"No disperse waypoints?");
	for (int sq=0,sqmax=squadlist;sq<sqmax;sq++)
		if (squadlist[sq].status<PS_ACTIVE_MAX)
			if (squadlist[sq].status<=PS_FORMING)
			{
				info_airgrpPtr a=Persons2::ConvertPtrUID(squadlist[sq].instance);
				a->wpref=squadlist[sq].landingwp;
				assert (a->wpref);
				a->movecode=AUTOSAG_FOLLOWWP;
				a->target=UID_NULL;
				squadlist[sq].status=PS_OUTGOING;
			}
			else
			{
				info_airgrpPtr a=Persons2::ConvertPtrUID(squadlist[sq].instance);
				a->movecode=AUTOSAG_FOLLOWWP;
				a->target=UID_NULL;
				squadlist[sq].status=PS_OUTGOING;
				for (uw=escdp;uw && uw!=a->wpref;)
				{
					info_waypointPtr wp=Persons2::ConvertPtrUID(uw);
					uw=wp->nextwp;
				}
				if (uw==UID_NULL)
					if (squadlist[sq].method<AM_DETACHED)
						a->wpref=bombdp;
					else
						a->wpref=escdp;
				assert (a->wpref);
			}
}
char*	PackageList::RaidFormatString(int packnum, int raid)
{
	char* raidletter;
	if (pack[packnum].attackmethod>=Profile::AM_LWPACKS)
	{
		if (localplayer!=NAT_RAF)
				raidletter="R%03i";
		else
			if (pack[packnum].raidnumentries[raid].detector)
				raidletter="H%03i";
			else
				raidletter="X%03i";
	}else
	{
		raidletter="F%03i";
	}
	return(raidletter);
}
int	PackageList::SquadronsPlanned(int nationality)
{
	int sqplanned = 0;
	int sagplanned = 0;
	for (int p=0;p<Profile::MAX_PACKS;p++)
	{
		if (	(		(pack[p].packagestatus!=Profile::PS_SPARE)
					&&	(pack[p].packagestatus!=Profile::PS_COMPLETE)
				)
				&&
	   			(	(		(pack[p].attackmethod>=Profile::AM_LWPACKS)
						&&	(nationality != NAT_RAF)
					)
					||
					(
							(pack[p].attackmethod < Profile::AM_LWPACKS)
						&&	(nationality == NAT_RAF)
					)
				)
			)
		{
			Profile& pk = pack[p];
			sqplanned += pk.squadlist;
			int m=pk.squadlist;
			if (m)
				sagplanned++;
			if (nationality != NAT_RAF)
				for (int s=1;s<m;s++)
					if (pack[p][s].squadnum!=pack[p][s-1].squadnum)
						sagplanned++;
		}

	}
	if (nationality != NAT_RAF)
		sagplanned*=2;
	if (nationality != NAT_RAF)
		if (sagplanned>sqplanned)
			sqplanned=sagplanned;
	return (sqplanned);
}
int	PackageList::BiggestRAFSquadronOnDay()
{
	int biggestsq = 0;

	for (int p=0;p<Profile::MAX_PACKS;p++)
	{
		if (	(		(pack[p].packagestatus!=Profile::PS_SPARE)
				)
				&&
	   			(pack[p].attackmethod < Profile::AM_LWPACKS)
			)
		{
			Profile& pk = Todays_Packages.pack[p];
			if (pk.squadlist > biggestsq)
			biggestsq = pk.squadlist;
		}

	}
	return (biggestsq);
}

bool	PackageList::LondonTargetted()
{
	bool londontargetted = false;
	int pack=0;

	while (pack < Profile::MAX_PACKS)
	{
		if 	(Todays_Packages.pack[pack].packagestatus!=Profile::PS_SPARE)
		{
		 	Profile& pk = Todays_Packages.pack[pack];
			if  (		(pk.attackmethod >= Profile::AM_LWPACKS)
				)
			{
				int targetnum = 0;
				while (pk.packagetarget[targetnum].currentid)
				{
					TargetGroup* trg;
					trg = Node_Data[(UniqueID)pk.packagetarget[targetnum].currentid];
					if (trg->London())
						londontargetted = true;
					targetnum++;
				}
			}
		}
		pack++;
	}
	return(londontargetted);
}
bool	PackageList::TargetDamaged(int uidbandstart, int uidbandend)
{
	int trgstatus = TargetStatus(uidbandstart, uidbandend);
	if (		(trgstatus > 25)
			&&	(trgstatus <100)
		)
			return (true);
	else
			return (false);
}
bool	PackageList::TargetDestroyed(int uidbandstart, int uidbandend)
{
	if (TargetStatus(uidbandstart, uidbandend) >= 100)
			return (true);
	else
			return (false);
}
int	PackageList::TargetStatus(int uidbandstart, int uidbandend)
{
	int pack=0;
	int trgstatus = 0;
	while (pack < Profile::MAX_PACKS)
	{
		if 	(Todays_Packages.pack[pack].packagestatus!=Profile::PS_SPARE)
		{
		 	Profile& pk = Todays_Packages.pack[pack];
			if  (		(pk.attackmethod >= Profile::AM_LWPACKS)
				)
			{
				int targetnum = 0;
				while (pk.packagetarget[targetnum].currentid)
				{
					if (		(pk.packagetarget[targetnum].currentid >= uidbandstart)
							&&	(pk.packagetarget[targetnum].currentid > uidbandend)
						)
					{
						TargetGroup* trg;
						trg = Node_Data[(UniqueID)pk.packagetarget[targetnum].currentid];
						if (trg->knownstatus > trgstatus)
							 trgstatus = trg->knownstatus;
					}
					targetnum++;
				}
			}
		}
		pack++;
	}
	return(trgstatus);
}

bool PackageList::ThousandAcRaid(int& escortratio2)
{
	bool thousandac = false;
	escortratio2 = false;
	int pack=0;
	
	while (pack < Profile::MAX_PACKS)
	{
		if (Todays_Packages.pack[pack].packagestatus!=Profile::PS_SPARE)
		{
			int totalac = 0;
			int escortac = 0;
		 	Profile& pk = Todays_Packages.pack[pack];
			if  (pk.attackmethod >= Profile::AM_LWPACKS)
			{
				int i=0;
				while (i < pk.squadlist)
				{
					totalac += pk[i].numacoriginal;
					if (pk[i].method != pk.attackmethod)
						escortac += pk[i].numacoriginal;
					i++;
				}
			}
			if (totalac >= 1000)
				thousandac = true;
			if (	(totalac/3) < escortac/2)
				escortratio2 = true;
		}
		pack++;
	}
	return (thousandac);

}
void	Profile::ChangeStrikeAcType(int actype)
{
	BetterRule br =  BR_NONE;
 	if (StraffRequired(Profile::AM_DETACHED))
			 br |= BR_R_DSTRAFE;
	if (StraffRequired(Profile::AM_ATTACHED))
			 br |=  BR_R_ASTRAFE;

	switch(actype)
	{
	 	case	PT_ME110:
		{
			br |=  BR_R_110BONLY;
			attackmethod = AM_DIVEBOMB;
			break;
		}
		case	PT_JU87:
		{
			br |= BR_R_JU87ONLY;
			attackmethod = AM_DIVEBOMB;
			break;
		}
		case	PT_DO17:
		{
			br |= BR_R_DO17ONLY;
			attackmethod = AM_LEVELBOMB;
			break;
		}
		case	PT_JU88:
		{
			br |= BR_R_JU88ONLY;
			attackmethod = AM_LEVELBOMB;
			break;
		}
		case	PT_HE111:
		{
			br |= BR_R_HE111ONLY;
			attackmethod = AM_LEVELBOMB;
			break;
		}
	}
	int grpreq, acreq=0; 
	if (	(Todays_Packages.taskdata.strike.acnum >=0)	||	(Todays_Packages.taskdata.strike.squadnum <3))
	{
		grpreq = 0;
	}else
		grpreq = Todays_Packages.taskdata.strike.squadnum/3;
	if (grpreq < 1)
	{
		if (Todays_Packages.taskdata.strike.acnum >=0)
			acreq = Todays_Packages.taskdata.strike.acnum;
		else
			acreq = Todays_Packages.taskdata.strike.squadnum * 10 ;
	}


	DeleteNumerousSquadrons(attackmethod);
	if (grpreq > 0)
		AddNumerousSquadrons(-(3*grpreq),attackmethod,SQ_ZERO,br);
	else
		AddNumerousSquadrons(acreq,attackmethod,SQ_ZERO,br);

	ReShareSecondaries();
	AttackMethodField	am=ScanAttackMethods();
	ReorderPackage(am);
	CalcRoutePositionsAndTime(primarytargetETA);
	
}
AttackMethodField	Profile::ScanAttackMethods()
{
	AttackMethodField rv={0};
	if (attackmethod<AM_LWPACKS)
		return rv;

	for (int s=0,m=squadlist;s<m;s++)
		rv|=squadlist[s].method;

	return rv;
}
void	Profile::SquadSetFormType::operator =(FormationTypeIndex newval)
{
	formtype=newval;
	info_airgrpPtr ag=*Persons2::ConvertPtrUID(instance);
	if (ag)
		ag->form=newval;
}

int	PackageList::HandleLaterEvents()
{
	int	earliesttime=0x1000000;

	for (int i=0;i<Profile::MAX_PACKS;i++)
		if (pack[i].packagestatus!=Profile::PS_SPARE && pack[i].packagestatus<Profile::PS_OUTGOING)
		if (pack[i].attackmethod>Profile::AM_LWPACKS && !pack[i].packagehasbeenintercepted)
			if (localplayer!=NAT_RAF || MMC.autoscramble)
			{
				for (int re=0;pack[i].raidnumentries[re].squadliststart!=Profile::RNEC_LISTVALISLASTREC;re++)
					if (pack[i].raidnumentries[re].squadliststart!=pack[i].raidnumentries[re+1].squadliststart)
					{
						Directives::RAF::MissTypes  mt =RAFDirectivesResults::RAFInterceptType(i,0);
						if (MMC.directives.raf.current.sanctioned[mt])
						{
							RAFDirectivesResults::InterceptSanctioned(i,re);
							earliesttime++;
						}
					}
			}
			else
			{
				Directives::RAF::MissTypes  mt =RAFDirectivesResults::RAFInterceptType(i,0);
				if (MMC.directives.raf.current.sanctioned[mt])
				{
					info_waypointPtr wp=Persons2::ConvertPtrUID(pack[i].route);
					info_waypointPtr wpprev=Persons2::ConvertPtrUID(wp->NextWP(-1));
					wp=Persons2::ConvertPtrUID(wpprev->NextWP(-1));
					int unseen;
					while (wpprev->uid!=-SGR_WPP_IP)
					{
						breakif(Node_Data.GroundVisible(wp->World,&unseen) || unseen==IllegalBAND);
						wpprev=wp;
						wp=Persons2::ConvertPtrUID( wp->NextWP(-1) );
						if ( wp == NULL )
							break;
					}
					int ETA=wpprev->etas.Evaluate();
					if ( wp!=NULL )
					{
						Coords3D pickpoint=wpprev->World,pickpoint2=wp->World;
						float range=Math_Lib.DistanceSquared(pickpoint.X-pickpoint2.X,pickpoint.Z-pickpoint2.Z);
						if (	ETA!=wp->etas.Evaluate() 
							&&	wpprev->uid!=-SGR_WPP_IP 
							&&	!Node_Data.GroundVisible(wpprev,&unseen) 
							&&	unseen!=IllegalBAND
							)
						{
							while (range>=METRES5000*METRES5000)
							{
								Coords3D midpick;
								midpick.X=(pickpoint.X+pickpoint2.X)/2;
								midpick.Y=(pickpoint.Y+pickpoint2.Y)/2;
								midpick.Z=(pickpoint.Z+pickpoint2.Z)/2;
								if (Node_Data.GroundVisible(midpick,&unseen) || unseen==IllegalBAND)
									pickpoint2=midpick;
								else
									pickpoint=midpick;
								range=Math_Lib.DistanceSquared(pickpoint.X-pickpoint2.X,pickpoint.Z-pickpoint2.Z);
							}
							if (pickpoint.X-wpprev->World.X!=0)
								ETA+=(wp->etas.Evaluate()-wpprev->etas.Evaluate())
									*Float(pickpoint.X-wpprev->World.X)
									/(wp->World.X-wpprev->World.X);
							elseif (pickpoint.Z-wpprev->World.Z!=0)
								ETA+=(wp->etas.Evaluate()-wpprev->etas.Evaluate())
									*Float(pickpoint.Z-wpprev->World.Z)
									/(wp->World.Z-wpprev->World.Z);
						}
					}
					if (ETA<earliesttime)
						earliesttime=ETA;
				}
			}
	MMC.earliestquit3dtimecs=earliesttime*100;
	return earliesttime&0x3fffffff;
}
