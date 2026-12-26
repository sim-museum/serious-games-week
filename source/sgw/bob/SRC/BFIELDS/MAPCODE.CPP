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
#define		F_COMMON  
#include	"UNIQUEID.H"
#include	"BFNUMBER.H"
#include	"PERSONS2.H"
#include	"WORLD.H"
#include	"FILEMAN.H"
#include "SAVEGAME.H"
#include	"MISSMAN2.H"
#include	"MYTIME.H"
#include	"SKY.H"
#include	"BSTREAM.H"
#include	"CSTRING.H"
#include	"NODEBOB.H"
#include <stdarg.h>
#include "REPLAY.H"
#include "MONOTXT.H"

ItemBasePtr	WorldStuff::pItem[WorldStuff::PITEMTABLESIZE];
ItemBasePtr WorldStuff::pMapItemHead;
extern CString		CSprintf(const char* format,...);
inline	CString	LoadResString(int resnum)
{
	CString s;
	s.LoadString(resnum);
	return s;
};

void	Persons4::StartUpMapWorld(bool loadpackages, char* name)
{
	pItem=WorldStuff::pItem;
	{	for (int i=0;i<PITEMTABLESIZE;i++)
		{	delete(pItem[i]);
			pItem[i]=NULL;
		}
	}
	{
		Persons4	Persons_4;
		Persons_4.InitTables();
		Persons_4.LoadSubPiece(NULL,FIL_1_MAINWLD,0,LOAD);
	}
	Node_Data.LoadConvoys();

	if(loadpackages)
	{
		char buffer[fileman::pathnamesize];
		if (name && !_Replay.MapPlayback)
		{
			BIStream bis(File_Man.namenumberedfile(
				File_Man.fakefile(FIL_SAVEGAMEDIR,name),buffer));
			if (bis.is_open())
				Todays_Packages.LoadGame(bis);
		}
		else
		{
			BIStream bis(File_Man.namenumberedfile(
				File_Man.fakefile(FIL_SAVEGAMEDIR,"Package.dat"),buffer));
			if (bis.is_open())
				Todays_Packages.LoadGame(bis);
		}
		Persons3::RestoreAircraftPositions();
	}

}

void	NodeData::LoadConvoys()
{
	const int	daynum=(MMC.currdate-JUL10th1940)/SECSPERDAY;
	int	bfnum=0;
#if BOB_LINUX
	if (getenv("BOB_TRACE_CONVOY")) { int n=0; for(TargetConvoy* c=convoylist;c&&c->uid;c++)n++;
		fprintf(stderr,"[convoy] LoadConvoys: convoylist=%p terminated at %d (daynum=%d)\n",(void*)convoylist,n,daynum); }
#endif
	for (TargetConvoy* convoy=convoylist;convoy->uid;convoy++)
	{
		int dateslot=0;
		if (convoy->keydates[0]!=daynum)
			for (dateslot=1;convoy->keydates[dateslot];dateslot++)
				breakif(convoy->keydates[dateslot]==daynum);
		if (	convoy->keydates[dateslot]==daynum 
			&&	(dateslot==0 || daynum!=0)	)
			{
				Persons4	Persons_4;
				if (convoy->wpnum!=-1)
				{
					GR_ItemInfoOverride=convoy->uid;
					GR_ItemWpOverride=convoy->wpnum;
					GR_ItemXOverride=convoy->X;
					GR_ItemZOverride=convoy->Z;
				}
				else
				{
					GR_ItemInfoOverride=UID_NULL;
				}
				Persons_4.LoadSubPiece(NULL,convoy->detailbattlefield,bfnum++,Persons4::LOAD);
				info_itemSPtr pi=Persons2::ConvertPtrUID(convoy->uid);
				if (convoy->wpnum==-1)
				{
					pi->position.EvalW(pi->World);
					convoy->wpnum=0;
				}
				else
				{
					pi->World.X=convoy->X;
					pi->World.Y=0;
					pi->World.Z=convoy->Z;


				}

			}
		else
			convoy->wpnum=-1;
	}
	assert(bfnum<=Persons2::RELOADABLEBOUNDARY," Too many convoys loaded today");
}

void	Persons4::ShutDownMapWorld()
{
	if (pItem)
		for (int i=0;i<PITEMTABLESIZE;i++)
			if (pItem[i])
			{
				delete pItem[i];
				pItem[i]=NULL;
			}
	pItem=WorldStuff::pItem;
}

void	PackageList::SaveGame(BOStream& bos)
{
	BuildReorderTable();
	bos<<germanisauto<<britishisauto;
	bos<<(ULong&)localplayer;
	bos<<nextraidnum<<nextsortienum;
 	bos<<oldhipack<<hipack<<oldhisquad<<hisquad;
	bos<<(ULong&)hiwp;

	for (int packs=0;packs<Profile::MAX_PACKS;packs++)
			SaveBin(&pack[packs],bos);
}

void	PackageList::FixupAircraft(int packnum)
{
		int group;
		int i;

	UniqueID u=pack[packnum].route;
	if (Persons2::ConvertPtrUID(u))
	while (u)
	{
		info_waypoint*	w=Persons2::ConvertPtrUID(u);
		if (	w->target.complex
			&&	w->target.complex->UsesGlobRef()
			&&	w->target.complex->UsesGlobRef()>=SGR_Pack_Target
			&&	w->target.complex->UsesGlobRef()<=SGR_Pack_Target9
			)
			pack[packnum].packagetarget[w->target.complex->UsesGlobRef()-SGR_Pack_Target].targetwaypoint=u;
		else
			if (w->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL)
			{
				if (w->wpact.Evaluate()==wpatakeoffno)
					pack[packnum].squadlist[w->applygroup.Evaluate()].takeoffwp=u;
				else
				if (w->wpact.Evaluate()==wpalandingno)
					pack[packnum].squadlist[w->applygroup.Evaluate()].landingwp=u;
			}
		u=w->nextwp;

	}
	{for (int i=0,m=pack[packnum].squadlist;i<m;i++)
	{
		info_airgrpPtr a=Persons2::ConvertPtrUID(pack[packnum].squadlist[i].instance);
		a->knownposition=a->World;
		a->knowntime=a->lasttime=MMC.currtime;
		assert(a," Just loaded. What's going on?");
		a->package=&pack[packnum];
#if BOB_LINUX
		{	AirStrucPtr as=(AirStrucPtr)a;
			if (as->Status.size>=AIRSTRUCSIZE)
				as->fly.leadflight=as->fly.nextflight=as->fly.expandedsag=NULL;
		}
		if (getenv("BOB_TRACE_SAG"))
			fprintf(stderr,"[sag] FixupAircraft pack=%d squad=%d squadnum=%d\n",
				packnum,i,(int)pack[packnum].squadlist[i].squadnum);
#endif
		if (a->wpref)
		{
			info_waypointPtr w=Persons2::ConvertPtrUID(a->wpref);
			if (w->applygroup!=ENABLE_COMPLEX_VAL)
			{
				if(	w->target.Evaluate()!=pack[packnum].squadlist[i].Squadron().homeairfield)
					INT3;
			}
		}

	}}
		pack[packnum].RecalcRoutePositions();
}

void	PackageList::LoadGame(BIStream& bis)
{
	bis>>germanisauto>>britishisauto;
	bis>>(ULong&)localplayer;
	bis>>nextraidnum>>nextsortienum;
 	bis>>oldhipack>>hipack>>oldhisquad>>hisquad;
	bis>>(ULong&)hiwp;
	for (int p=0;p<Profile::MAX_PACKS;p++)
		ClearPack(p);

	enum	{SIZ=32*1024,SIZ2=2*SIZ};
	char* buffer=new char[SIZ2];
	bis.read(buffer,SIZ2);
	int fsize=bis.gcount();
	bool	fend=(fsize<SIZ2);
	char* ind=buffer;
	char* last=buffer+fsize;
	int packnum=0;
	Persons4	Persons_4;
	while (ind<last)
	{	assert (packnum<Profile::MAX_PACKS);
		pack[packnum].DecodePackage(ind,true);
#if BOB_LINUX
		if (getenv("BOB_TRACE_SAG")) {
			int m=(int)pack[packnum].squadlist;
			for (int si=0; si<m; si++)
				fprintf(stderr,"[sag] LoadGame.decode pack=%d squad=%d squadnum=%d status=%d wpsused=%d\n",
					packnum,si,(int)pack[packnum].squadlist[si].squadnum,
					(int)pack[packnum].packagestatus,(int)pack[packnum].wpsused);
		}
#endif
		while (*ind++)
		{}
		if (ind>buffer+SIZ && !fend)
		{
			int copysize=SIZ2-(ind-buffer);
			memcpy(buffer,ind,copysize);
			bis.read(buffer+copysize,SIZ2-copysize);
			fsize=bis.gcount();
			fend=(fsize!=SIZ2-copysize);
			last=buffer+copysize+fsize;
			ind=buffer;
		}

		pack[packnum].SetTargetUIDs();
		if (pack[packnum].wpsused)
		{	char* bupind=ind;
			ind=bupind;
			Persons_4.LoadSubPiece(NULL,ind,Persons4::LOADEDBFS+packnum,Persons4::LOAD);
			UniqueID wpu=UniqueID(GR_lastroutefirstwaypoint);
			pack[packnum].route=wpu;
			pack[packnum].CountWaypoints();
		}
		packnum++;
		if (ind>buffer+SIZ && !fend)
		{
			int copysize=SIZ2-(ind-buffer);
			memcpy(buffer,ind,copysize);
			bis.read(buffer+copysize,SIZ2-copysize);
			fsize=bis.gcount();
			fend=(fsize!=SIZ2-copysize);
			last=buffer+copysize+fsize;
			ind=buffer;
		}

	}
	for (packnum=0;packnum<Profile::MAX_PACKS;packnum++)
		if (pack[packnum].wpsused)
			FixupAircraft(packnum);
#if BOB_LINUX
	for (packnum=0;packnum<Profile::MAX_PACKS;packnum++)
		if (pack[packnum].packagestatus!=Profile::PS_SPARE)
			pack[packnum].RecostRaidList();
#endif
	Todays_Packages.SetVisibilityFlags();
	delete[] buffer;
}

static FileNum	targetdetail1,targetdetail2;
void Persons4::InitViewFromMap(UniqueID trg_uid)
{
	WorldStuff::pMapItemHead=NULL;

	if (pItem)
		for (int i=0;i<PITEMTABLESIZE;i++)
			if (pItem[i]!=NULL && pItem[i]->uniqueID.count==trg_uid)
				WorldStuff::pMapItemHead=pItem[i];
	targetdetail1=Node_Data.CheckTargetLoaded( trg_uid,false);
	targetdetail2=Node_Data.CheckTargetLoaded( trg_uid,true);
	if (WorldStuff::pMapItemHead)
	{
		((itemptr)WorldStuff::pMapItemHead)->Next=NULL;
		SLong ix=WorldStuff::pMapItemHead->World.X,
				iz=WorldStuff::pMapItemHead->World.Z;

		for (int i=0;i<PITEMTABLESIZE;i++)
		{
			SLong d;
			if (pItem[i]!=NULL && i!=trg_uid &&
				pItem[i]->Status.size!=WAYPOINTSIZE &&
				(d=Math_Lib.Distance2d(pItem[i]->World.X-ix,pItem[i]->World.Z-iz))<1000000)
			{
				((itemptr)pItem[i])->Next=((itemptr)WorldStuff::pMapItemHead)->Next;
				((itemptr)WorldStuff::pMapItemHead)->Next=(itemptr)pItem[i];
			}
		}
	}

	pItem=WorldStuff::pItem;
}

void Persons4::ShutDownViewFromMap()
{
	itemptr ip=itemptr(WorldStuff::pMapItemHead);
	while (ip)
	{
		itemptr np=ip->Next;
		ip->World.Y=0;
		ip->Next=(itemptr)-1;
		ip=np;
	}
	if (targetdetail1)
		DeleteBFItems(targetdetail1);
	if (targetdetail2)
		DeleteBFItems(targetdetail2);
	targetdetail1= targetdetail2 = FIL_NULL;
}
