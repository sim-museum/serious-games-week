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
#include	"MYERROR.H"

	#define F_GRAFIX
	#define F_SOUNDS
	#define F_BATTLE
#include "FILES.G"
#include	"UNIQUEID.H"
#include	"WORLDINC.H"
#include	"BITFIELD.H"
#if defined(BOB_LINUX)
#include	"CSTRING.H"
#include	"BFNUMBER.H"
#include	"RANGES.H"
#include	"PACKAGE.H"
#include	"MYMATH.H"
#include	"NODE.H"
#include	"compat_winuser.h"
#endif

#include	"MISSMAN2.H"

#include	"BSTREAM.H"
#include	"SAVEGAME.H"
#include	"ANALOGUE.H"
#include	"PERSONS2.H"
#include	"3DCOM.H"
#include	"MYTIME.H"
#include	"MILES.H"
#include	<string.h>
#include	<ctype.h>
#include	"GROUPITT.H"
#include	"REPLAY.H"
#include "GAMESET.H"
#include	"NODEBOB.H"
#include	"SQDDIARY.H"

SaveData	Save_Data;
DeadStream	Dead_Stream={0};
char	date[]="Rowan Savegame: " __DATE__ ;
char	date2[]="Rowan Savegame: " __DATE__ ;
#if BOB_LINUX
bool bob_savegame_stamp_is_own_build(const char* d)
{
	static const char kPrefix[] = "Rowan Savegame: ";
	const size_t plen = sizeof(kPrefix) - 1;
	if (!d || strncmp(d, kPrefix, plen) != 0) return false;
	const char* t = d + plen;
	size_t n = strlen(t);
	while (n && (t[n-1] == '\n' || t[n-1] == ' ')) n--;
	if (n != 11) return false;
	if (!isupper((unsigned char)t[0]) || !islower((unsigned char)t[1]) || !islower((unsigned char)t[2])) return false;
	if (t[3] != ' ' || t[6] != ' ') return false;
	if (!(t[4] == ' ' || isdigit((unsigned char)t[4])) || !isdigit((unsigned char)t[5])) return false;
	for (int i = 7; i < 11; i++) if (!isdigit((unsigned char)t[i])) return false;
	return true;
}

bool bob_savegame_stream_version_ok(BIStream& bis, const char* what)
{
	char stamp[64];
	const size_t slen = strlen(date2);
	memset(stamp, 0, sizeof(stamp));
	bis.seekg(1, ios::beg);
	bis.read(stamp, (slen < sizeof(stamp) - 1) ? (int)slen : (int)(sizeof(stamp) - 1));
	bis.clear();
	bis.seekg(0, ios::beg);

	if (strcmp(stamp, date2) == 0)
		return true;
	if (bob_savegame_stamp_is_own_build(stamp)) {
		fprintf(stderr, "[savegame] build date differs (%s != %s) -- same port, loading\n", stamp, date2);
		return true;
	}
	if (getenv("BOB_ANY_SAVE_VERSION")) {
		fprintf(stderr, "[savegame] FOREIGN save version (\"%s\") -- forced by BOB_ANY_SAVE_VERSION\n", stamp);
		return true;
	}
	fprintf(stderr,
		"[savegame] REFUSING \"%s\": written by a different version of the game\n"
		"           (stamp \"%s\", this build \"%s\"). Its campaign layout is not ours to\n"
		"           read -- loading it corrupts memory. Nothing was loaded.\n"
		"           BOB_ANY_SAVE_VERSION=1 forces the attempt.\n",
		what ? what : "(savegame)", stamp, date2);
	return false;
}
#endif
inline	CString	LoadResString(int resnum)
{
	CString s;
	s.LoadString(resnum);
	return s;
};
extern void GetDriverAndMode(int&,int&,int&,int&);
#include	"../MFC/RESOURCE.H"

#ifdef NDEBUG
#define AfxTrace
#endif

static	BOStream& operator  <<  (BOStream& bos,RunTimeDevDesc& devdesc)
{
	 bos<<devdesc.devid.Data1;
	 if (devdesc.devid.Data1)
	 {
		 bos<<devdesc.devid.Data2<<devdesc.devid.Data3;
		 bos.write((char*)devdesc.devid.Data4,8);
		 bos<<(char)devdesc.useff;
		 bos<<(char)devdesc.ismouse;
		 bos.write(devdesc.axismaps,devdesc.MAXMAPS);
		 bos.write(devdesc.sh_axismaps,devdesc.MAXMAPS);
		 bos.write(devdesc.hatmaps,devdesc.MAXMAPS);
	 }
	 return	bos;
}

static	BIStream& operator  >>  (BIStream& bis,RunTimeDevDesc& devdesc)
{
	 bis>>devdesc.devid.Data1;
	 if (devdesc.devid.Data1)
	 {
		 bis>>devdesc.devid.Data2>>devdesc.devid.Data3;
		 bis.read((char*)devdesc.devid.Data4,8);
		 bis>>(char&)devdesc.useff;
		 bis>>(char&)devdesc.ismouse;
		 bis.read(devdesc.axismaps,devdesc.MAXMAPS);
		 bis.read(devdesc.sh_axismaps,devdesc.MAXMAPS);
		 bis.read(devdesc.hatmaps,devdesc.MAXMAPS);
	 }
	 return bis;
}

BOStream& operator	<<	(BOStream& bos,Analogue::Tuning& tuning)
{
	bos.write((UByte*)&tuning,sizeof(tuning));
	return(bos);
}
BIStream& operator	>>	(BIStream& bis,Analogue::Tuning& tuning)
{
	bis.read((UByte*)&tuning,sizeof(tuning));
	return(bis);
}

	BOStream& operator	<<	(BOStream& bos,Analogue& analogue)
{
	for (int dev=0;dev<20;dev++)
		bos<<analogue.runtimedevices[dev];	
	for (int au=0;au<AU_MAX;au++)
	{
		bos<<analogue.tune[au];
	}
	bos<<analogue.FF_gun;
	bos<<analogue.FF_buffet;
	bos<<analogue.FF_aerodynamic;
	bos<<analogue.FF_airframe;
	return(bos);

}

	BIStream& operator	>>	(BIStream& bis,Analogue& analogue)
{
	for (int dev=0;dev<20;dev++)
		bis>>analogue.runtimedevices[dev];	
	for (int au=0;au<AU_MAX;au++)
	{
		bis>>analogue.tune[au];
	}
	bis>>analogue.FF_gun;
	bis>>analogue.FF_buffet;
	bis>>analogue.FF_aerodynamic;
	bis>>analogue.FF_airframe;
	analogue.LoadGame();
	return(bis);
	
}

BOStream& operator	<<	(BOStream& bos,SaveDataSoftware& savedata)
{
	bos.write((char*)&savedata,sizeof(SaveDataSoftware));
	return(bos);
}
BIStream& operator	>>	(BIStream& bos,SaveDataSoftware& savedata)
{
	bos.read((char*)&savedata,sizeof(SaveDataSoftware));
	return(bos);
}
BOStream& operator	<<	(BOStream& bos,SaveData& savedata)
{
	bos<<date2;
	bos.write("\n\0x26\0x04",4);
	bos.write((char*)&savedata,sizeof(SaveDataLoad));
	char z=0;
	bos<<savedata.lastsavegame<<z;
	bos<<savedata.lastreplayname<<z;
	bos<<savedata.lastpackname<<z;
	bos<<_Analogue;
	return(bos);

}
BIStream& operator	>>	(BIStream& bis,SaveData& savedata)
{
	bis>>date;
	int dummy;
	bis>>dummy;
#if BOB_LINUX
	bool bobDateOk = (strcmp(date,date2)==0);
	if (!bobDateOk && !getenv("BOB_NO_PREFS_LOAD")) {
		if (getenv("BOB_TRACE_PREFS"))
			fprintf(stderr,"[prefs] version string differs (%s != %s) -- loading anyway\n", date, date2);
		bobDateOk = true;
	}
	if (bobDateOk)
#else
	if (strcmp(date,date2)==0)
#endif
	{
		bis.read((char*)&savedata,sizeof(SaveDataLoad));
		char buffer[180];
		char b=-1;
		int i; for (i=0;b;buffer[i++]=b)
			bis>>b;
		savedata.lastsavegame=buffer;
		for (b=-1,i=0;b;buffer[i++]=b)
			bis>>b;
		savedata.lastreplayname=buffer;
		for (b=-1,i=0;b;buffer[i++]=b)
			bis>>b;
		savedata.lastpackname=buffer;
		bis>>_Analogue;

		_Miles.SetGlobalVolumes(savedata.vol.sfx,savedata.vol.music,savedata.vol.engine,savedata.vol.anim,TRUE);
		Save_Data.successfulLoad=true;
	}
	else Save_Data.successfulLoad=false;

	return(bis);
	
}

BOStream& operator	<<	(BOStream& bos,DeadStream & deadstream)
{
	bos<<deadstream.olddaytime;
	for (DeadStream::DeadBlock* curr=deadstream.firstblock;curr;curr=curr->nextblock)
	{
		bos<<ULong(curr->SGT);
		bos<<curr->dataused;
		bos.write(curr->data,curr->dataused);
	}
		bos<<-1;
	return(bos);
}
BIStream& operator	>>	(BIStream& bis,DeadStream & deadstream)
{
	deadstream.ClrWorldDead();
	DeadStream::DeadBlock** curr=&deadstream.firstblock;
	bis>>deadstream.olddaytime;
	int uid;
	bis>>uid;
	while (uid!=-1)
	{
		curr[0]=new DeadStream::DeadBlock(UniqueID(uid));
		bis>>curr[0][0].dataused;
		bis.read(curr[0][0].data,curr[0][0].dataused);
		curr=&curr[0][0].nextblock;
		bis>>uid;
	}
	curr[0]=NULL;
	return(bis);
}

static	BOStream& operator	<<	(BOStream& bos,Campaign& campaign)
{
	bos<<date2;
	bos.write("\n\0x26\0x04",4);
	bos<<campaign.garbage;
	bos.write((char*)&campaign+sizeof(CampaignPtrs),sizeof(Campaign)-sizeof(CampaignPtrs));
 	bos<<Dead_Stream;
	return(bos);

}

static	BIStream& operator	>>	(BIStream& bis,Campaign& campaign)
{
	bis>>date;
	int dummy;
	bis>>dummy;
#if BOB_LINUX
	extern bool bob_savegame_stamp_is_own_build(const char*);
	if (strcmp(date,date2))
	{
		if (bob_savegame_stamp_is_own_build(date))
			fprintf(stderr,"[savegame] build date differs (%s != %s) -- same port, loading\n",date,date2);
		else if (getenv("BOB_ANY_SAVE_VERSION"))
			fprintf(stderr,"[savegame] FOREIGN save version (%s != %s) -- forced by BOB_ANY_SAVE_VERSION\n",date,date2);
		else
		{
			fprintf(stderr,"[savegame] REFUSING this save: it was written by a different version of the\n"
			               "           game (%s), not by this build (%s). Its campaign layout\n"
			               "           is not ours to read; loading it corrupts memory.\n"
			               "           BOB_ANY_SAVE_VERSION=1 forces the attempt.\n", date, date2);
			bis.setstate(ios::failbit);
			return(bis);
		}
	}
#else
	if (strcmp(date,date2))
#ifndef NDEBUG
		if (::MessageBox(NULL,"Savegame dates differ: Press OK to load it anyway.\nIf you press OK and the savegame is not compatible then BAD THINGS will happen!\n"
			"I'm sure you're wondering whether I cleared 5 bytes or 6\n"
			"To be honest in all the confusion, I can't remember either\n"
			"But as this is a 500MHz Pentium - the biggest F* up in the world, you may not want to risk it...\n"
			"Do you feel lucky, punk? Well, do you?",date,	MB_OKCANCEL)==IDCANCEL)
#endif
			_Error.ReallyEmitSysErr("Savegame version dates differ %s != %s",date,date2);
#endif
#if BOB_LINUX
	if (getenv("BOB_TRACE_SAVEOFF")) {
		fprintf(stderr, "[loadoff] Campaign-head @ %ld (sizeof Campaign-CampaignPtrs = %ld)\n",
			(long)bis.tellg(), (long)(sizeof(Campaign)-sizeof(CampaignPtrs)));
		fflush(stderr);
	}
#endif
	bis>>campaign.garbage;
	bis.read((char*)&campaign+sizeof(CampaignPtrs),sizeof(Campaign)-sizeof(CampaignPtrs));
#if BOB_LINUX
	if (getenv("BOB_TRACE_SAVEOFF")) {
		fprintf(stderr, "[loadoff] Campaign-body @ %ld\n", (long)bis.tellg()); fflush(stderr);
	}
#endif
 	bis>>Dead_Stream;
	strcpy(Save_Data.CommsPlayerName,campaign.PlayerName);
	return(bis);
	
}

BOStream& operator	<<	(BOStream& bos,MissMan& miss_man)
{

	strcpy(miss_man.camp.CommsPassword,_DPlay.Password);
#if BOB_LINUX
	const bool _so = getenv("BOB_TRACE_SAVEOFF") != 0;
#	define _SOFF(tag) do { if (_so) { fprintf(stderr, "[saveoff] %-14s @ %ld\n", tag, (long)bos.tellp()); fflush(stderr);} } while (0)
#else
#	define _SOFF(tag) do {} while (0)
#endif
	_SOFF("start");
	bos<<(SByte&) miss_man.currcampaignnum;
	_SOFF("currcampaign");
	bos<<miss_man.camp;
	_SOFF("Campaign");
	Node_Data.Save(bos);
	_SOFF("Node_Data");
	bos<<(SaveDataSoftware&)Save_Data;
	_SOFF("Save_Data");
	Squad_Diary.Save(bos);
	_SOFF("Squad_Diary");
	Todays_Packages.SaveGame(bos);
	_SOFF("Todays_Packages");
#undef _SOFF
	return(bos);
}

BIStream& operator	>>	(BIStream& bis,MissMan& miss_man)
{

	if (!_Replay.Playback)
	{
		if (Persons2::pItemSet())
			for (int p=0;p<Profile::MAX_PACKS;p++)
				Todays_Packages.ClearPack(p);
	}

	Persons4::ShutDownMapWorld();
#if BOB_LINUX
	if (getenv("BOB_TRACE_SAVEOFF")) { fprintf(stderr,"[loadoff] start @ %ld\n",(long)bis.tellg()); fflush(stderr); }
#endif
	bis>>(SByte&) miss_man.currcampaignnum;
	bis>>miss_man.camp;
	strcpy(_DPlay.Password,miss_man.camp.CommsPassword);
	Node_Data.BuildTargetTable();
	Node_Data.Load(bis);
	bis>>(SaveDataSoftware&)Save_Data;
	Squad_Diary.Load(bis);
	Persons4::StartUpMapWorld();
	Todays_Packages.LoadGame(bis);
	Node_Data.SetPlayerInfoLevel();
	return(bis);
}

CON	DeadStream::DeadBlockItterator::DeadBlockItterator
	(DeadBlockPtr& deadbase,UniqueID sgt)
{
	lastuniqueID=UID_NULL;
	base=&deadbase;
	SGT=sgt;
	newpage=false;
	if (!deadbase)
	{
		newpage=true;
		curr=
			deadbase=new DeadBlock(SGT);
	}
	else
		if (sgt==UID_NULL)
		{
			if (deadbase->SGT!=UID_NULL)
			{
				newpage=true;
				curr=new DeadBlock(sgt);
				curr->nextblock=deadbase;
				deadbase=curr;
			}
			else
				curr=deadbase;
		}
		else
		{
			DeadBlock* page=deadbase;
			while(page->nextblock && page->SGT!=sgt)
				page=page->nextblock;
			if (page->SGT==sgt)
				curr=page;
			else
			{
				newpage=true;
				curr=
					page->nextblock=
						new DeadBlock(sgt);
			}
		}
	off=0;
}

DES	DeadStream::DeadBlockItterator::~DeadBlockItterator()
{
	DeleteTempBlock();
}

void	DeadStream::DeadBlockItterator::DeleteTempBlock()
{
	if (newpage && off==0)
	{
		if (*base==curr)
		{
			*base=curr->nextblock;
		}
		else
		{
			DeadBlock* tmp=*base;
			while (tmp->nextblock!=curr)
				tmp=tmp->nextblock;
			tmp->nextblock=curr->nextblock;
		}
		DeadBlock* tmp=curr;
		curr=tmp->nextblock;
		delete tmp;
	}
	newpage=false;

}
UniqueID	DeadStream::DeadBlockItterator::NextSGT()
{
	DeleteTempBlock();
	if (!curr)
		return UID_NULL;
	while (curr && curr->SGT==SGT)
		curr=curr->nextblock;
	if (!curr)
		return UID_NULL;
	SGT=curr->SGT;
	off=0;
	lastuniqueID=UID_NULL;
	return SGT;
}

bool	DeadStream::DeadBlockItterator::SkipToSGT(UniqueID sgt)
{
	DeleteTempBlock();
	if (!curr)
		return false;
	while (curr && curr->SGT!=sgt)
		curr=curr->nextblock;
	if (!curr)
		return false;
	SGT=sgt;
	off=0;
	lastuniqueID=UID_NULL;
	return true;
}

bool	DeadStream::DeadBlockItterator::PutInfo(void* src,int count)
{
	if (count+off>maxblocksize)
	{
		off=count;
		DeadBlock* tmp=new DeadBlock(SGT);
		tmp->nextblock=curr->nextblock;
		curr->nextblock=tmp;
		curr=tmp;
		memcpy(tmp->data,src,count);
		tmp->dataused=off;
		return true;
	}
	else
	{
		memcpy(curr->data+off,src,count);
		off+=count;
		curr->dataused=off;
		return false;
	}
}

void	DeadStream::DeadBlockItterator::GetInfo(void* trg,int count)
{
	if (count+off>maxblocksize)
	{
		curr=curr->nextblock;
		assert(SGT==curr->SGT);
		off=0;
	}
	memcpy(trg,curr->data+off,count);
	off+=count;
}

int	DeadStream::DeadBlockItterator::SkipCountedInfo()
{
	int count=GetWord();
	if (count+off>maxblocksize)
	{
		curr=curr->nextblock;
		assert(SGT==curr->SGT);
		off=0;
	}
	off+=count;
	return count;

}

void	DeadStream::DeadBlockItterator::NextDeadElt(UByte&di1b,int&diplc,char*&dipld)
{
	lastnumelts--;
	char firstbyte=GetByte();
	if (((MinAnimData&)firstbyte).IsInvisible)
	{
		((MinAnimData&)firstbyte).IsInvisible=FALSE;
		di1b=firstbyte;
		int count=GetWord();
		if (count+off>maxblocksize)
		{
			curr=curr->nextblock;
			assert(SGT==curr->SGT);
			off=0;
		}
		diplc=count;
		dipld=curr->data+off;
		off+=count;
	}
	else
	{
		di1b=firstbyte;
		diplc=0;
		dipld=NULL;
	}
}

void	DeadStream::DeadBlockItterator::NextEltClearDamage()
{
	char firstbyte=GetByte();
	((MinAnimData&)firstbyte).itemstate=0;
	curr->data[off-1]=firstbyte;
	if (((MinAnimData&)firstbyte).IsInvisible)
		SkipCountedInfo();
}


void	DeadStream::DeadBlockItterator::SetNextDeadElt(char di1b,int diplc,char* dipld)
{
	if (diplc<0 || diplc>maxblocksize-8)
	{
		static int warned=0;
		if (!warned++) fprintf(stderr,"[deadstream] element anim payload size %d dropped (shape/anim mismatch)\n",diplc);
		diplc=0;
	}
	if (diplc)
	{
		((MinAnimData&)di1b).IsInvisible=TRUE;
		PutByte(di1b);
		PutCountedInfo(dipld,diplc);
	}
	else
	{
		((MinAnimData&)di1b).IsInvisible=FALSE;
		PutByte(di1b);
	}
}
void	DeadStream::DeadBlockItterator::SkipNextDeadElt()
{
	lastnumelts--;
	char firstbyte=GetByte();
	if (((MinAnimData&)firstbyte).IsInvisible)
		SkipCountedInfo();
}

UniqueID	DeadStream::DeadBlockItterator::SkipItem()
{
	if (lastuniqueID)
		while (lastnumelts)
			SkipNextDeadElt();
	else
		if (off)
			return (UniqueID)lastuniqueID;
	lastuniqueID=GetWord();
	if (lastuniqueID)
	{
		
		lastStatus=GetWord();
		lastshape=GetWord();
		lastnumelts=GetByte();
	}
	return (UniqueID)lastuniqueID;
}

bool	DeadStream::DeadBlockItterator::SkipToItem(UniqueID trg)
{
	if (trg==lastuniqueID)
		return true;
	do
		SkipItem();
	while (lastuniqueID!=UID_NULL && lastuniqueID!=trg);
	return (trg==lastuniqueID);
}

void	DeadStream::ClrWorldDead()
{
	DeadBlockPtr tmp=firstblock;
	firstblock=NULL;
	while (tmp)
	{
		DeadBlockPtr tmp2=tmp->nextblock;
		delete tmp;
		tmp=tmp2;
	}
}

bool	DeadStream::ClearForSGT(UniqueID sgt)
{
	DeadBlockPtr* p=&firstblock;
	while (*p && p[0][0].SGT!=sgt)
		p=&p[0][0].nextblock;
	if (*p)
	{
		DeadBlockPtr tmp=*p;
		while (tmp && tmp->SGT==sgt)
		{
			DeadBlockPtr tmp2=tmp->nextblock;
			delete tmp;
			tmp=tmp2;
		}
		*p=tmp;
		return true;
	}
	else
		return false;
}

bool	DeadStream::DontRecordBand(UniqueID u)
{
	UniqueIDBand	b=Persons2::getbandfromUID(u);
	return(		b==BritAAASiteBAND
			||	b==BarrageBalloonBAND
		
		);
}
bool	DeadStream::MainWorldBand(UniqueID u)
{
	UniqueIDBand	b=Persons2::getbandfromUID(u);
	return(		b==BritAAALargeBAND
			||	b==BritBridgeBAND
			||	b==RunwaySBAND
			||	b==RunwayEBAND
			||	b==AfStaffBAND
			||	b==AfStoresBAND
			||	b==AfFieldBAND
			);
}

void	DeadStream::SetWorldDead(WorldStuff* world)
{
	MAKEFIELD(UniqueID,UID_NULL,IllegalSepID);
	UniqueIDField	issgt;
	issgt=0;
	ClearForSGT(UID_NULL);
	{
		DeadBlockItterator b(firstblock,UID_NULL);
		for (int i=0;i<WorldStuff::PITEMTABLESIZE;i++)
			if (world->pItem[i])
			{
				ItemBasePtr t1=world->pItem[i];
				if (t1->Status.size!=WAYPOINTSIZE && t1->Status.size<MOBILESIZE)
				{
					ItemPtr	tmp=*t1;
					if (	tmp->SGT &&	!MainWorldBand(UniqueID(i)))
						issgt|=tmp->SGT;
					else
						if (tmp->Anim != NULL)
						{
							bool	nonzero=(tmp->Status.deadtime!=0);
							{
								GroupItterator g(tmp->shape,tmp->Anim);
								if (g.NumElts())
								{	nonzero|=(g.status!=0);
									if (!nonzero)
										while(g++) nonzero|=(g.status!=0);	}
							}
							if (nonzero)
							{
								if (tmp->SGT)
									tmp=tmp;
								GroupItterator g(tmp->shape,tmp->Anim);
								int elts=g.NumElts();
								b.PutWord((short)tmp->uniqueID.count);
								b.PutWord((short&)tmp->Status);
								b.PutWord((short&)tmp->shape);
						if (elts==-1)
							elts=elts;
								b.PutByte(elts);
								if (elts)
									do{
										assert	(elts--);
										b.SetNextDeadElt(g.AnimDataByte(),g.PostLauncherDataSize(),g.PostLauncherDataLoc());
									}while (g++);
								assert(elts==0);
			}	}		}	}
		b.PutWord(0);
	}
	for (int sgt=0;sgt<WorldStuff::PITEMTABLESIZE;sgt++)
		if (issgt[(UniqueID)sgt])
		{
			bool wrote=false;
			int band=0,uidnum=0;
			ClearForSGT(UniqueID(sgt));
			DeadBlockItterator b(firstblock,UniqueID(sgt));
			for (int i=0;i<WorldStuff::PITEMTABLESIZE;i++)
				if (world->pItem[i])
				{
					ItemBasePtr t1=world->pItem[i];
					if (t1->Status.size!=WAYPOINTSIZE && t1->Status.size<MOBILESIZE)
					{
						ItemPtr	tmp=*t1;
						if (	tmp->SGT==sgt
							&&	!MainWorldBand(UniqueID(i))
							&&	!DontRecordBand(UniqueID(i))
							)
							if (tmp->Anim != NULL)
							{
								bool	nonzero=(tmp->Status.deadtime!=0);
								{
									GroupItterator g(tmp->shape,tmp->Anim);
									if (g.NumElts())
									{
										nonzero|=(g.status!=0);
										if (!nonzero)
											while(g++)
												nonzero|=(g.status!=0);
									}
								}

								int uidval=Persons2::getbandfromUID(UniqueID(tmp->uniqueID.count));
								if (uidval==band)
									uidnum++;
								else
									uidnum=band=uidval;

								if (nonzero)
								{
									wrote=true;
									b.PutWord(uidnum);
									b.PutWord((short&)tmp->Status);
									b.PutWord((short&)tmp->shape);
									GroupItterator g(tmp->shape,tmp->Anim);
									int elts=g.NumElts();
						if (elts==-1)
							elts=elts;
  									b.PutByte(elts);
									do	b.SetNextDeadElt(g.AnimDataByte(),g.PostLauncherDataSize(),g.PostLauncherDataLoc());
									while (g++);
				}	}		}	}
			if (wrote)
				b.PutWord(0);
		}
}
void	DeadStream::GetWorldDead(WorldStuff* world)
{
	UniqueID SGT=UID_NULL;
	DeadBlockItterator	b(firstblock,UID_NULL);
	int targuid=b.GetWord();
	while(targuid)
	{
		ItemPtr t1=*world->pItem[targuid];
		if (t1 && InfoItemFlagPtr(t1)->Minus1!=-1)
		{
			assert(t1->SGT==UID_NULL || MainWorldBand(UniqueID(targuid)));
			(short&)t1->Status=b.GetWord();
			int shapenum=b.GetWord();
			assert(shapenum==t1->shape);

			int tst;
			if (t1->Anim==NULL)
				tst=SHAPE.SetAnimData(t1,0);
			else
				tst=SHAPE.GetAnimDataSize(t1->shape);
			GroupItterator g(t1->shape,t1->Anim);
			char count=b.GetByte();
			do{
				UByte	first;
				int		datalen;
				char*	src;
				b.NextDeadElt(first,datalen,src);
				g.AnimDataByte()=first;
				assert(datalen==0 || g.PostLauncherDataSize()==datalen);
				memcpy(g.PostLauncherDataLoc(),src,datalen);
				assert(count--);
			}while (g++);
		}
		else
		{
			b.GetWord();
			b.GetWord();
			char count=b.GetByte();
			while (count--)
				b.SkipNextDeadElt();
		}
		targuid=b.GetWord();
	}
	SGT=b.NextSGT();
	while(SGT)
	{
		int i; for (i=0;i<WorldStuff::PITEMTABLESIZE;i++)
			if (!MainWorldBand(UniqueID(i)))
				if (world->pItem[i])
				{
					ItemBasePtr t1=world->pItem[i];
					if (t1->Status.size!=WAYPOINTSIZE && t1->Status.size!=AIRSTRUCSIZE && InfoItemFlagPtr(t1)->Minus1!=-1)
					{
						ItemPtr	tmp=*t1;
						if (tmp->SGT==SGT)
							break;
					}
				}

		if (i!=WorldStuff::PITEMTABLESIZE)
		{

			int targuid=b.GetWord();
			int band=0,bandcount=0,lastuid=0;
			while(targuid)
			{
				int targband=Persons2::getbandfromUID(UniqueID(targuid));
				int targbandMAX=Persons2::getbandMAXfromUID(UniqueID(targuid));
				targuid-=targband;
				if (targband!=band)
				{
					band=targband;
					bandcount=0;
					lastuid=band;
				}
				ItemPtr p=NULL;
				for (int skip=targuid-bandcount,u=lastuid;skip>=0;u++)
				{
					p=NULL;
					breakif(u==targbandMAX);
					p=*world->pItem[u];
					if (p && p->SGT==SGT)
						skip--;
				}
				if (p && InfoItemFlagPtr(p)->Minus1!=-1)
				{
					(short&)p->Status=b.GetWord();
					int shapenum=b.GetWord();
					assert(shapenum==p->shape);
					int tst;
					if (p->Anim==NULL)
						tst=SHAPE.SetAnimData(p,0);
					else
						tst=SHAPE.GetAnimDataSize(p->shape);

					GroupItterator g(p->shape,p->Anim);
					char count=b.GetByte();
					do{
						UByte	first;
						int		datalen;
						char*	src;
						b.NextDeadElt(first,datalen,src);
						g.AnimDataByte()=first;
						assert(datalen==0 ||g.PostLauncherDataSize()==datalen);
						memcpy(g.PostLauncherDataLoc(),src,datalen);
						assert(count--);
					}while (g++);
					lastuid=p->uniqueID.count+1;

				}
				else
				{
					b.GetWord();
					b.GetWord();
					char count=b.GetByte();
					while (count--)
						b.SkipNextDeadElt();
					lastuid=targbandMAX-1;
				}
				bandcount=targuid+1;
				targuid=b.GetWord();
			}
		}
		SGT=b.NextSGT();
	};
}

static bool	QuickRevivableBand(int	targuid)
{
	return (targuid>=AfFieldBAND && targuid<AfNoScoreBAND);
}
static bool	RevivableBand(int targuid)
{
	return (targuid>=AfStoresBAND && targuid<AfNoScoreBAND);
}
void	DeadStream::ReviveWorld(const int repairpointsinperiod,int repairbridgepointsinperiod)
{

	if (repairpointsinperiod>7)
	{
		int rpip=repairpointsinperiod;
		int rpbpip=repairbridgepointsinperiod;
		while (rpip>7)
		{
			if (rpbpip>0)
				ReviveWorld(7,1);
			else
				ReviveWorld(7,0);
			rpip-=7;
			rpbpip-=1;
		}
		if (rpbpip)
 			ReviveWorld(rpip,1);
		else
			ReviveWorld(rpip,0);
		return;
	}


	if (firstblock)
	{

		struct	DamagedSGT
		{
			FIRSTFIELD(ULong,	UniqueID,uniqueid,13)
				BITFIELD(			ULong,pointsleft,14,17)
				BITFIELD(			ULong,eltsleft,18,24);
				LASTFIELD(			ULong,revivableeltsleft,25,31);
		};
		enum	{MAX_DAMAGELIST=400};
		int	usedentries=0;
		DamagedSGT	damagelist[MAX_DAMAGELIST];
		{
			DeadBlockItterator	src(firstblock,UID_NULL);
			int targuid;
			UniqueID SGT;
			while ((targuid=src.GetWord())!=UID_NULL)
			{
				ItemPtr p=*Persons2::ConvertPtrUID(UniqueID(targuid));
				if (p && p->SGT)
					SGT=p->SGT;
				else
					SGT=(UniqueID)targuid;

				int entry; for (entry=0;entry<usedentries;entry++)
					breakif (damagelist[entry].uniqueid==SGT);
				if (entry==usedentries)
				{
					usedentries++;
					damagelist[entry].uniqueid=SGT;
					damagelist[entry].eltsleft=0;
					damagelist[entry].revivableeltsleft=0;
				}

				UWord status=src.GetWord();
				UWord shape=src.GetWord();
				int	numelts=src.GetByte();
				while (numelts--)
				{	char v=src.GetByte();
					MinAnimData firstbyte=(MinAnimData&)v;
					if (firstbyte.itemstate || QuickRevivableBand(targuid))
					{
						damagelist[entry].eltsleft=damagelist[entry].eltsleft+1;
						if (firstbyte.repair)
							if (	firstbyte.itemstate!=DEAD	||	RevivableBand(targuid)	)
								damagelist[entry].revivableeltsleft=damagelist[entry].revivableeltsleft+1;
					}
					if (firstbyte.IsInvisible)
						src.SkipCountedInfo();
				}
				
			}
			while ((SGT=src.NextSGT())!=UID_NULL)
			{
				int entry; for (entry=0;entry<usedentries;entry++)
					breakif (damagelist[entry].uniqueid==SGT);
				if (entry==usedentries)
				{
					usedentries++;
					damagelist[entry].uniqueid=SGT;
					damagelist[entry].eltsleft=0;
					damagelist[entry].revivableeltsleft=0;
				}
				while ((targuid=src.GetWord())!=UID_NULL)
				{
					UWord status=src.GetWord();
					UWord shape=src.GetWord();
					int	numelts=src.GetByte();
					while (numelts--)
					{	char v=src.GetByte();
						MinAnimData firstbyte=(MinAnimData&)v;
						if (firstbyte.itemstate || QuickRevivableBand(targuid))
						{
							damagelist[entry].eltsleft=damagelist[entry].eltsleft+1;
							if (firstbyte.repair)
								if (	firstbyte.itemstate!=DEAD	||	RevivableBand(targuid)	)
									damagelist[entry].revivableeltsleft=damagelist[entry].revivableeltsleft+1;
								else
									INT3;
						}
						if (firstbyte.IsInvisible)
							src.SkipCountedInfo();
					}
				}
			}
			int entry; for (entry=0;entry<usedentries;entry++)
			{
				if (Persons2::getbandfromUID(damagelist[entry].uniqueid)==BritBridgeBAND)
					damagelist[entry].pointsleft=repairbridgepointsinperiod;
				else
					damagelist[entry].pointsleft=repairpointsinperiod;
			}
		}

		DeadBlock* newlist=NULL;

		{
			DeadBlockItterator	src(firstblock,UID_NULL);
			int targuid;
			UniqueID SGT;
			Math_Lib.ResetRndCount();
			{
				DeadBlockItterator  trg(newlist,UID_NULL);
				bool reallyput=false;
				while ((targuid=src.GetWord())!=UID_NULL)
				{
					ItemPtr p=*Persons2::ConvertPtrUID(UniqueID(targuid));
					if (p && p->SGT)
						SGT=p->SGT;
					else
						SGT=(UniqueID)targuid;

					int entry; for (entry=0;entry<usedentries;entry++)
						breakif (damagelist[entry].uniqueid==SGT);
					if (damagelist[entry].eltsleft==0)
					{
						UWord status=src.GetWord();
						UWord shape=src.GetWord();
						int	numelts=src.GetByte();
						while (numelts--)
						{
							char v=src.GetByte();
							MinAnimData firstbyte=(MinAnimData&)v;
							if (firstbyte.IsInvisible)
								src.SkipCountedInfo();
						}
					}
					else
					{

						UWord status=src.GetWord();
						UWord shape=src.GetWord();
						int	numelts=src.GetByte();
						reallyput=true;
						trg.PutWord(targuid);
						trg.PutWord(status);
						trg.PutWord(shape);
						if (numelts==-1)
							numelts=numelts;
						trg.PutByte(numelts);

						while (numelts--)
						{
							UByte stat;
							int datalen;
							char* data;
							src.NextDeadElt(stat,datalen,data);
							MinAnimData firstbyte=(MinAnimData&)stat;
							if (firstbyte.itemstate)
							{
								if (!firstbyte.repair && !QuickRevivableBand(targuid))
									firstbyte.repair=1;
								else
									if (firstbyte.itemstate!=DEAD || RevivableBand(targuid))
									{
										if (Math_Lib.rnd()*damagelist[entry].eltsleft<damagelist[entry].pointsleft*65536)
										{
											firstbyte.itemstate--;
											if (QuickRevivableBand(targuid))
												damagelist[entry].pointsleft=0;
											else
												damagelist[entry].pointsleft=damagelist[entry].pointsleft-1;
											stat=(char&)firstbyte;
										}
										damagelist[entry].revivableeltsleft=damagelist[entry].revivableeltsleft-1;
									}
								damagelist[entry].eltsleft=damagelist[entry].eltsleft-1;
							}
							trg.SetNextDeadElt(stat,datalen,data);
						}
					}
				}
				if (reallyput)
					trg.PutWord(UID_NULL);
			}


			while ((SGT=src.NextSGT())!=UID_NULL)
			{
				int entry; for (entry=0;entry<usedentries;entry++)
					breakif (damagelist[entry].uniqueid==SGT);
				if (damagelist[entry].eltsleft)
				{
					Math_Lib.ResetRndCount();
					DeadBlockItterator  trg(newlist,SGT);
					while ((targuid=src.GetWord())!=UID_NULL)
					{
						if (damagelist[entry].eltsleft==0)
						{
							UWord status=src.GetWord();
							UWord shape=src.GetWord();
							int	numelts=src.GetByte();
							while (numelts--)
							{
								char v=src.GetByte();
								MinAnimData firstbyte=(MinAnimData&)v;
								if (firstbyte.IsInvisible)
									src.SkipCountedInfo();
							}
						}
						else
						{
							UWord status=src.GetWord();
							UWord shape=src.GetWord();
							int	numelts=src.GetByte();
							trg.PutWord(targuid);
							trg.PutWord(status);
							trg.PutWord(shape);
						if (numelts==-1)
							numelts=numelts;
							trg.PutByte(numelts);

							while (numelts--)
							{
								UByte stat;
								int datalen;
								char* data;
								src.NextDeadElt(stat,datalen,data);
								MinAnimData firstbyte=(MinAnimData&)stat;
								if (firstbyte.itemstate)
								{
									if (!firstbyte.repair&&!QuickRevivableBand(targuid))
										firstbyte.repair=1;
									else
										if (firstbyte.itemstate!=DEAD || RevivableBand(targuid))
										{
											if (Math_Lib.rnd()*damagelist[entry].eltsleft<damagelist[entry].pointsleft*65536)
											{
												firstbyte.itemstate--;
												if (QuickRevivableBand(targuid))
													damagelist[entry].pointsleft=0;
												else
													damagelist[entry].pointsleft=damagelist[entry].pointsleft-1;
												stat=(char&)firstbyte;
											}
											damagelist[entry].revivableeltsleft=damagelist[entry].revivableeltsleft-1;
										}
									damagelist[entry].eltsleft=damagelist[entry].eltsleft-1;
								}
								trg.SetNextDeadElt(stat,datalen,data);
							}

						}
					}
					trg.PutWord(0);
				}
				else
				{
					if ((targuid=src.GetWord())!=UID_NULL)
					{
						DeadBlockItterator  trg(newlist,SGT);
						trg.PutWord(0);
					}
				}
			}
		}
		ClrWorldDead();
		firstblock=newlist;
		olddaytime++;
	}
}

bool	DeadStream::DeadBlockItterator::MoveOwnerOfRestOfListToEndOf(DeadStream::DeadBlock* second)
{
	DeleteTempBlock();
	while(second->nextblock)
		second=second->nextblock;
	second->nextblock=curr;
	if (*base==curr)
	{
		*base=NULL;
		return false;
	}
	else
	{
		second=*base;
		while(second->nextblock!=curr)
			second=second->nextblock;
		second->nextblock=NULL;	
		curr=NULL;
		return true;
	}

}

void	DeadStream::FakeDamage(UniqueID targuid,ULong newpercent,bool clearifreducedamage)
{	
	if (newpercent>100)
		newpercent=100;
	newpercent*=7.5;
	static UniqueIDBand	testbands[]=
	{IllegalBAND,AfHangarBAND,AfFieldBAND,AfStaffBAND,AfStoresBAND,NULL_BAND};
	struct	DamagabeItems
	{
		UniqueID		instance;
		ShapeNum		shape;
		int				order;
		struct	DL
		{
			UWord	weight:11,
					state:2,
					repair:1;

		};
		DL	damagelevels[64];
	} damagableitems[5][8]={UID_NULL};
	int	damagecounts[6]={0};
	int	totaldamagelevel[6]={0};
	int	reqdamagelevel[6]={0};
	{limitscope
		damagableitems[0][0].instance=targuid;
		info_itemSPtr it=Persons2::ConvertPtrUID(targuid);
		if (it->Status.size!=ItemSize)
			return;
		damagableitems[0][0].shape=ShapeNum(it->shape.Evaluate());
		reqdamagelevel[0]=newpercent;
	}
	testbands[0]=Persons2::GetBandFromUID(targuid);
	{for (int damagablecount=1,tb=0;testbands[tb];tb++,damagablecount=0)
	{
 
		UniqueIDBand tbv=testbands[tb];
		UniqueIDBand db=tbv;
		if (tb==0)	
			db=NULL_BAND;
		for (int u=tbv;Persons2::GetBandFromUID(UniqueID(u))==tbv;u++)
		{
			info_itemSPtr it=Persons2::ConvertPtrUID(UniqueID(u));
			if (it && it->SGT==targuid)
			{
				damagableitems[tb][damagablecount].instance=UniqueID(u);
				damagableitems[tb][damagablecount].shape=ShapeNum(it->shape.Evaluate());
				reqdamagelevel[tb]+=newpercent*(0.7+0.003*Math_Lib.rnd(100));
				damagablecount++;
			}
		}

		damagableitems[tb][damagablecount].instance=UID_NULL;
		damagecounts[tb]=damagablecount;
	}}

	{limitscope
	UniqueID s;
	int order=0x10000;
	for (DeadBlockItterator	b(firstblock,UID_NULL);(s=b.SkipItem())!=UID_NULL;)
	{
		int tb,te=0;
		bool mbreak=false;
		for (tb=0;!mbreak && testbands[tb];tb++)
			for (te=0;!mbreak && te<damagecounts[tb];te++)
				if (damagableitems[tb][te].instance==s)
					mbreak=true;
		if (mbreak)
		{
			tb--;
			te--;
			damagableitems[tb][te].order=order;	
			GroupItterator g(ShapeNum(b.lastshape));
			int w;
			int totalweight=0;
			for (w=0;g;w++)
			{
				UByte	di1b;
				int		diplc;
				char*	dipld;

				b.NextDeadElt(di1b,diplc,dipld);

				damagableitems[tb][te].damagelevels[w].state=((MinAnimData&)di1b).itemstate;
				damagableitems[tb][te].damagelevels[w].repair=((MinAnimData&)di1b).repair;
				damagableitems[tb][te].damagelevels[w].weight=g.DamageWeight();
				totalweight+=g.DamageWeight();
				totaldamagelevel[tb]+=((MinAnimData&)di1b).itemstate*g.DamageWeight();
				g++;
			}
			for (;w<64;w++)
				damagableitems[tb][te].damagelevels[w].weight=0;
		 		if (totalweight<256)
  					AfxTrace("Shape under strength (Only %i) Shape %i(%s) UID=%04x(%s)",
   					totalweight,
 					b.lastshape,LoadResString(IDS_SHAPESSTART+b.lastshape),
					targuid,LoadResString(IDS_PLACENAMES_START+targuid));

		}
		order++;
	}}
	{for (int tb=0;testbands[tb];tb++)
		for (int te=0;te<damagecounts[tb];te++)
			if (damagableitems[tb][te].order==0)
			{
				ItemPtr i=Persons2::ConvertPtrUID(damagableitems[tb][te].instance);
				GroupItterator g(i->shape);
				int w;
				int	totalweight=0;
				for (w=0;g;w++)
				{

					damagableitems[tb][te].damagelevels[w].state=0;
					damagableitems[tb][te].damagelevels[w].repair=0;
					damagableitems[tb][te].damagelevels[w].weight=g.DamageWeight();
					totalweight+=g.DamageWeight();

					g++;
				}
				for (;w<64;w++)
					damagableitems[tb][te].damagelevels[w].weight=0;
				if (totalweight<256)
					AfxTrace("Shape under strength (Only %i) Shape %i(%s) UID=%04x(%s)",
						totalweight,
						(ShapeNum)i->shape,LoadResString(IDS_SHAPESSTART+i->shape),
						targuid,LoadResString(IDS_PLACENAMES_START+i->shape));
							
	}		}
	
	Math_Lib.ResetRndCount();
	{for (int tb=0;testbands[tb];tb++)
	{	
		int	stilldamageable[10]={0,1,2,3,4,5,6,7,8,9};
		int stilldamageablecount=damagecounts[tb];
		if (clearifreducedamage && totaldamagelevel[tb]>reqdamagelevel[tb])
		while (totaldamagelevel[tb]>reqdamagelevel[tb])
		{
			int r=Math_Lib.rnd();
			int ite=((r&0xff00)*stilldamageablecount)>>16;
			int te=stilldamageable[ite];
			int c;		r=r&15;

			for (c=0;c<64;c++)
			{
				r=(r+1)&63;
				breakif( damagableitems[tb][te].damagelevels[r].weight!=0 && damagableitems[tb][te].damagelevels[r].state!=0);
			}
			if (c!=64)
			{
				damagableitems[tb][te].damagelevels[r].state--;
				totaldamagelevel[tb]-=damagableitems[tb][te].damagelevels[r].weight;
				if (damagableitems[tb][te].order==0)
					damagableitems[tb][te].order=-1;
			}
			else
			{
				stilldamageablecount--;
				stilldamageable[ite]=stilldamageable[stilldamageablecount];
				assert (stilldamageablecount!=0,"Nothing left to UNdamage in group!!!!!");
			}
		}
		else
		while (totaldamagelevel[tb]<reqdamagelevel[tb])
		{
			int r=Math_Lib.rnd();
			int ite=((r&0xf000)*stilldamageablecount)>>16;
			int te=stilldamageable[ite];
			int c;		
			r=r&0x1ff;

			do{
				ite=r;
				for (c=0;c<64;c++)
				{
					if (damagableitems[tb][te].damagelevels[c].state!=3)
						r=r-damagableitems[tb][te].damagelevels[c].weight;
					breakif(r<0);

				}
			}while (ite!=r && r>=0);

			if (r<0)
			{
				damagableitems[tb][te].damagelevels[c].state++;
				damagableitems[tb][te].damagelevels[c].repair=1;
				totaldamagelevel[tb]+=damagableitems[tb][te].damagelevels[c].weight;
				if (damagableitems[tb][te].order==0)
					damagableitems[tb][te].order=-1;
			}
			else
			{
				stilldamageablecount--;
				stilldamageable[ite]=stilldamageable[stilldamageablecount];
				if (stilldamageablecount!=0)
				{
					INT3;
					break;
				}
			}
		}
	}}
	
	DeadBlock* newlist=NULL;
	{limitscope
		DeadBlockItterator	src(firstblock,UID_NULL);
		DeadBlockItterator	trg(newlist,UID_NULL);
		UniqueID SGT;
		while ((targuid=UniqueID(src.GetWord()))!=UID_NULL)
		{
			int tb,te;
			bool mbreak=false;
			for (tb=0;!mbreak && testbands[tb];tb++)
				for (te=0;!mbreak && te<damagecounts[tb];te++)
					if (damagableitems[tb][te].instance==targuid)
						mbreak=true;
			if (!mbreak)
			{
					UWord status=src.GetWord();
					UWord shape=src.GetWord();
					int	numelts=src.GetByte();
					trg.PutWord(targuid);
					trg.PutWord(status);
					trg.PutWord(shape);
					if (numelts==-1)
						numelts=numelts;
					trg.PutByte(numelts);

					while (numelts--)
					{
						UByte stat;
						int datalen;
						char* data;
						src.NextDeadElt(stat,datalen,data);
						trg.SetNextDeadElt(stat,datalen,data);
					}


			}
			else
			{
				tb--;
				te--;
					UWord status=src.GetWord();
					UWord shape=src.GetWord();
					int	numelts=src.GetByte();
					trg.PutWord(targuid);
					trg.PutWord(status);
					trg.PutWord(shape);
					if (numelts==-1)
						numelts=numelts;
					trg.PutByte(numelts);

					for (int eltc=0;eltc<numelts;eltc++)
					{
						UByte stat;
						int datalen;
						char* data;
						src.NextDeadElt(stat,datalen,data);
						MinAnimData& firstbyte=(MinAnimData&)stat;
						firstbyte.itemstate=damagableitems[tb][te].damagelevels[eltc].state;
						firstbyte.repair=damagableitems[tb][te].damagelevels[eltc].repair;
						trg.SetNextDeadElt(stat,datalen,data);
					}
			}
		}
		for (int tb=0;testbands[tb];tb++)
			for (int te=0;te<damagecounts[tb];te++)
				if (damagableitems[tb][te].order==-1)
				{
					ITEM_STATUS is;
					is.size=ITEMSIZE;
					targuid=damagableitems[tb][te].instance;
					UWord status=is.overview_BlueLaunch.value;

					UWord shape=damagableitems[tb][te].shape;
					GroupItterator g(damagableitems[tb][te].shape);
					int	numelts=g.NumElts();
					trg.PutWord(targuid);
					trg.PutWord(status);
					trg.PutWord(shape);
					if (numelts==-1)
						numelts=numelts;
					trg.PutByte(numelts);

					for (int eltc=0;eltc<numelts;eltc++)
					{
						UByte stat;

						MinAnimData firstbyte;
						firstbyte.nolaunchers=0;
						firstbyte.itemstate=damagableitems[tb][te].damagelevels[eltc].state;
						firstbyte.repair=damagableitems[tb][te].damagelevels[eltc].repair;
						stat=(UByte&)firstbyte;
						trg.SetNextDeadElt(stat,0,NULL);
					}
				}
		trg.PutWord(0);
	}
	{limitscope
		DeadBlockItterator	src(firstblock,UID_NULL);
		UniqueID sgtlist=src.NextSGT();
		if (sgtlist)
			src.MoveOwnerOfRestOfListToEndOf(newlist);
	}
	ClrWorldDead();
	firstblock=newlist;

}

void	NodeData::CheckDamage(DeadStream& ds)
{

	if (ds.firstblock)
	{

		struct	DamagedSGT
		{
			FIRSTFIELD(ULong,	UniqueID,uniqueid,13)
				BITFIELD(			ULong,pointsleft,14,18)
				LASTFIELD(			ULong,eltsleft,19,31);
		};
		enum	{MAX_DAMAGELIST=400};
		int	usedentries=0;
		DamagedSGT	damagelist[MAX_DAMAGELIST];
		{
			DeadStream::DeadBlockItterator	src(ds.firstblock,UID_NULL);
			int targuid;
			UniqueID SGT;
			while ((targuid=src.GetWord())!=UID_NULL)
			{
				ItemPtr p=*Persons2::ConvertPtrUID(UniqueID(targuid));
				if (p && p->SGT)
					SGT=p->SGT;
				else
					SGT=(UniqueID)targuid;

				int entry; for (entry=0;entry<usedentries;entry++)
					breakif (damagelist[entry].uniqueid==SGT);
				if (entry==usedentries)
				{
					usedentries++;
					damagelist[entry].uniqueid=SGT;
					damagelist[entry].eltsleft=0;
				}

				UWord status=src.GetWord();
				UWord shape=src.GetWord();
				int	numelts=src.GetByte();
				while (numelts--)
				{	char v=src.GetByte();
					MinAnimData firstbyte=(MinAnimData&)v;
					if (firstbyte.itemstate)
						damagelist[entry].eltsleft=damagelist[entry].eltsleft+1;
					if (firstbyte.IsInvisible)
						src.SkipCountedInfo();
				}
				
			}
		}
		bool	oldspeak = Node_Data.intel.stoppedspeaking;

		Node_Data.intel.stoppedspeaking = false;

		int entry; for (entry=0;entry<usedentries;entry++)
			CheckDamage(ds,(damagelist[entry].uniqueid));

		Node_Data.intel.stoppedspeaking = oldspeak;
	}
}

int	NodeData::GetCheckDamage(DeadStream& ds,UniqueID SGT)
{
	int maindamage=0;
	if (ds.firstblock)
	{
		DeadStream::DeadBlockItterator	src(ds.firstblock,UID_NULL);
		if (src.SkipToItem(SGT))
		{
			GroupItterator g=(ShapeNum(src.lastshape));
			int	numelts=src.lastnumelts;
			if (numelts==-1)
				numelts=numelts;
			while (numelts--)
			{
				UByte stat;
				int datalen;
				char* data;
				src.NextDeadElt(stat,datalen,data);
				MinAnimData& firstbyte=(MinAnimData&)stat;
				int	points=g.percentdamage*firstbyte.itemstate;
				maindamage+=points;
				g++;
			}
		}

	}
	if (maindamage>int(30*7.5) && Node_Data[SGT].IsA(Target::TSS_TargetFactory))
	{
		TargetFactory* tf=Node_Data[SGT];
		if (tf->maxdispersedperweek>0)
		{
			tf->maxdispersedperweek=-tf->maxdispersedperweek;
			int	datefromstart=(MMC.currdate-MMC.startdate)/SECSPERDAY;
			if (datefromstart>30)
				tf->perweekwhenout+=(datefromstart-30)/5;
		}
		else
		{
			if (tf->perweekwhenout<-tf->maxdispersedperweek)
			tf->perweekwhenout++;
		}


	}
	return maindamage/7.5;
}
int	NodeData::GetCheckDamage(DeadStream& ds,UniqueID SGT,int&a,int&b,int&c,int&d)
{
	int maindamage=0;
	if (ds.firstblock)
	{
		maindamage=GetCheckDamage(ds,SGT);
		TargetGroup* trg=Node_Data[SGT];
		if (trg)
			if (trg->IsA(Target::TSS_TargetAirfield))
			{
				int damagebits[5]={0,0,0,maindamage*7.5,0};
				const UniqueIDBand damagebands[3]={AfStoresBAND,AfFieldBAND,AfStaffBAND};
				DeadStream::DeadBlockItterator	src(ds.firstblock,UID_NULL);
				UniqueID targuid;
				while ((targuid=UniqueID(src.GetWord()))!=UID_NULL)
				{
					ItemPtr p=*Persons2::ConvertPtrUID(UniqueID(targuid));
					int slot=-1;
					if (p && p->SGT==SGT)
					{
						UniqueIDBand tb=Persons2::GetBandFromUID(targuid);
						if (tb==damagebands[0])
							slot=0;
						elseif (tb==damagebands[1])
							slot=1;
						elseif (tb==damagebands[2])
							slot=2;
					}
					if (slot!=-1)
					{
						UWord status=src.GetWord();
						UWord shape=src.GetWord();
						GroupItterator g=(ShapeNum(shape));
						int	numelts=src.GetByte();
						if (numelts==-1)
							numelts=numelts;
						int subdamage=0;
						while (numelts--)
						{
							UByte stat;
							int datalen;
							char* data;
							src.NextDeadElt(stat,datalen,data);
							MinAnimData& firstbyte=(MinAnimData&)stat;
							int	points=g.percentdamage*firstbyte.itemstate;
							subdamage+=points;
							g++;
						}
						damagebits[slot]=subdamage;
					}
					else
					{
						UWord status=src.GetWord();
						UWord shape=src.GetWord();
						int	numelts=src.GetByte();
						while (numelts--)
						{
							UByte stat;
							int datalen;
							char* data;
							src.NextDeadElt(stat,datalen,data);
						}
					}
				}
				a=damagebits[3]/7.5;
				b=damagebits[0]/7.5;
				c=damagebits[1]/7.5;
				d=damagebits[3]/7.5;
				maindamage=(damagebits[0]+damagebits[1]+damagebits[2]+damagebits[3])/30;
			}
			else
				a=b=c=d=0;
	}
	return maindamage;
}

int	NodeData::CheckDamage(DeadStream& ds,UniqueID SGT)
{
	int maindamage=0;
	if (ds.firstblock)
	{
		TargetGroup* trg=Node_Data[SGT];
		if (trg)
			if (trg->IsA(Target::TSS_TargetAirfield))
			{
				int a,b,c,d;
				maindamage=GetCheckDamage(ds,SGT,a,b,c,d);
				TargetFighterFieldPtr(*trg)->ApplyDamage(maindamage,a,b,c,d,IllegalSepID);

			}
			else
			{
				maindamage=GetCheckDamage(ds,SGT);
				trg->ApplyDamage(maindamage,IllegalSepID);
			}
	}
	
	return maindamage;
}
int	DeadStream::DecodeDamage(UniqueID SGT,DamageDef* damagetable)
{
	int	numreturned=0;
	{
		DeadBlockItterator	b(firstblock,UID_NULL);
		if (b.SkipToItem(SGT))
		{
			damagetable->memberid=SGT;
			damagetable->loadedid=SGT;
			(UWord&)damagetable->status=b.lastStatus;
			damagetable->shape=ShapeNum(b.lastshape);
			damagetable++;
			numreturned++;
		}
	}
	{
		UniqueID s;
		for (DeadBlockItterator	b(firstblock,UID_NULL);(s=b.SkipItem())!=UID_NULL;)
			if (ItemPtr(*Persons2::ConvertPtrUID(s))->SGT==SGT)
			{
				Persons2::ConvertPtrUID(s)->Status.deaded=TRUE;
				damagetable->memberid=s;
				damagetable->loadedid=s;
				(UWord&)damagetable->status=b.lastStatus;
				damagetable->shape=ShapeNum(b.lastshape);
				damagetable++;
				numreturned++;
			}
	}

	{
		UniqueID targuid;
		for (DeadBlockItterator	c(firstblock,SGT);(targuid=c.SkipItem())!=UID_NULL;)
		{
			damagetable->memberid=targuid;

			int targband=Persons2::getbandfromUID(targuid);
			ItemPtr p=NULL;
			int u=targband; for (int skip=targuid-targband,max=Persons2::getbandMAXfromUID(targuid);skip>=0;u++)
			{
				if (u==max)
				{
					u=0;
					p=NULL;
					break;
				}
				p=*Persons2::ConvertPtrUID(UniqueID(u));
				if (p && p->SGT==SGT)
					skip--;
			}
			if (u && p && p->SGT==SGT)
			{
				damagetable->loadedid=UniqueID(u-1);
				p->Status.deaded=TRUE;
			}
			else
				damagetable->loadedid=UID_NULL;
			(UWord&)damagetable->status=c.lastStatus;
			damagetable->shape=ShapeNum(c.lastshape);

			{
				damagetable->animbytesskip=0;
				damagetable->animbyteslen=0;
				damagetable->remaininganimbytes=NULL;
			}
			damagetable++;
			numreturned++;
		}
	}
	return numreturned;
}
 
DeadStream::DeadBlockItterator*	
	GroupItterator::DeadIttCopy(DeadStream::DeadBlockItterator* I)
{
	return new DeadStream::DeadBlockItterator(I); 
}
void	GroupItterator::DeadIttDelete(DeadStream::DeadBlockItterator* I)
{
	delete I;
}
void	GroupItterator::NextDeadIttElt(DeadStream::DeadBlockItterator* I,UByte&di1b,int&diplc,char*&dipld)
{
	I->NextDeadElt(di1b,diplc,dipld);
}

static	DistanceFactors	
Distance[]=
{
	{
		10000,			1000,			100000,
		IDS_CM_NAME,	IDS_M_NAME,		IDS_KM_NAME,
		IDS_CM_SH,		IDS_M_SH,		IDS_KM_SH
	},
	{
		25440,				305,		185300,
		IDS_IN_NAME,	IDS_FT_NAME,	IDS_NM_NAME,
		IDS_IN_ABBR,	IDS_FT_ABBR,	IDS_NM_ABBR
	}
};
static	AltitudeFactors
Altitude[]=
{
	{
		10000,			1000,			100000,
		IDS_CM_NAME,	IDS_M_NAME,		IDS_KM_NAME,
		IDS_CM_SH,		IDS_M_SH,		IDS_KM_SH,
		500,2,16
	},
	{
		25440,			305,			30480,
		IDS_IN_NAME,	IDS_FT_NAME,	IDS_THFT_NAME,
		IDS_IN_ABBR,	IDS_FT_ABBR,	IDS_THFT_ABBR,
		1000,2,25
	}
};
static	SpeedFactors
Speed[]=
{
	{
		0.1,				6.0,		0.36,
		IDS_MPERSEC,	IDS_MPERMIN,	IDS_KMPERHR,
		IDS_MPSEC,		IDS_MPMIN,		IDS_KMPHR
	},
	{
		0.25440,		0.5088,			0.19426,
		IDS_INPERSEC,	IDS_FTPERMIN,	IDS_KNOTTS,
		IDS_INPS,		IDS_FTPM,		IDS_KTS
	}
};
static	MoneyFactors
Money[]=
{
	{
		100,
		100,
		'.',
		IDS_PENCE,	IDS_POUNDS,
		IDS_PEE,	IDS_PNDS
	}
};
static	MassFactors
Mass[]=
{
	{
		1000,
		IDS_KG,
		IDS_KG
	},
	{
		454,
		IDS_LBS,
		IDS_LBS
	}
};
void	SetFiltersFromSaveGame();
#if BOB_LINUX
const DistanceFactors& bob_units_dist(int u)	{ return Distance[u ? SaveData::IMPERIAL : SaveData::METRIC]; }
const AltitudeFactors& bob_units_alt(int u)		{ return Altitude[u ? SaveData::IMPERIAL : SaveData::METRIC]; }
const SpeedFactors& bob_units_speed(int u)		{ return Speed[u ? SaveData::IMPERIAL : SaveData::METRIC]; }
#endif
void SaveData::SetUnits()
{
	if (Save_Data.gamedifficulty [GD_UNITS])
	{
		dist=Distance[METRIC];
		alt=Altitude[METRIC];
		mass = Mass[METRIC];
		speed=Speed[METRIC];
	}else
	{
		dist=Distance[IMPERIAL];
	   	alt=Altitude[IMPERIAL];
		mass = Mass[IMPERIAL];
	   	speed=Speed[IMPERIAL];
	}

}
void SaveData::InitPreferences(intptr_t wh)
{
	HWND hWnd=(HWND)wh;

	flightdifficulty=0;
	flightdifficulty |= FD_SPINS;
	flightdifficulty |= FD_WINDEFFECTS;

	gamedifficulty |= GD_VULNERABLE;
	gamedifficulty |= GD_AUTOPADLOCKTOG;
	gamedifficulty |= GD_PERFECTRADARASSISTEDGUNSIGHT;
	gamedifficulty |= GD_PERIPHERALVISION;
	gamedifficulty |= GD_HUDINSTACTIVE;
	gamedifficulty |= GD_AUTOVECTORING;
#if BOB_LINUX
	detail_3d |= DETAIL3D_PADLOCKCLOUD;
#endif
	gamedifficulty %= GD_VISIBLEMIGSCHEAT;
	gamedifficulty |=  GD_DISPLAYMESSAGES;
	toolbars=-1;
	toolbars%=TB_FILTERS;
	toolbars%=TB_COMMS;
	toolbars%=TB_STATUS;

	keysensitivity=3;
	if (LoadResString(IDS_SHORT_DIST_ABBR)[0]==LoadResString(IDS_CM_SH)[0])
	{
		dist=Distance[METRIC];
		gamedifficulty |= GD_UNITS;
	}else
	{
	   	dist=Distance[IMPERIAL];
		gamedifficulty %= GD_UNITS;
	}

	if (LoadResString(IDS_SHORT_ALT_ABBR)[0]==LoadResString(IDS_CM_SH)[0])
		alt=Altitude[METRIC];
	else
	   	alt=Altitude[IMPERIAL];
	if  (LoadResString(IDS_MASS_ABBR)[0]==LoadResString(IDS_KG)[0])
		mass = Mass[METRIC];
	else
		mass = Mass[IMPERIAL];
	if (LoadResString(IDS_SHORTPS)[0]==LoadResString(IDS_MPSEC)[0])
		speed=Speed[METRIC];
	else
	   	speed=Speed[IMPERIAL];

	infoLineCount=1;

	curr=Money[ENGLISH];
	mapfilters= 0;
	mapfilters|=FILT_OPERATIONALITEMS;
	mapfilters|=FILT_DAMAGEDITEMS;
	mapfilters|=FILT_DESTROYEDITEMS;
	mapfilters|=FILT_CH;
	mapfilters|=FILT_CHL;
	mapfilters|=FILT_CONVOYS;
	mapfilters|=FILT_LARGEICONS;
	mapfilters|=FILT_LWARROWS;
	mapfilters|=FILT_RAFSAG;
	mapfilters|=FILT_LWSAG;
	mapfilters|=FILT_AF_FIGHTER;
	mapfilters|=FILT_AF_BOMBER;
	mapfilters|=FILT_AF_COASTAL;
	mapfilters|=FILT_FACTORYFIGHTER;
	mapfilters|=FILT_FACTORYBOMBER;
	mapfilters|=FILT_FACTORYOTHER;


	lwplots = 	PL_REALISTIC;

	_Analogue.tune	[AU_AILERON]	.deadzones = DZ_SMALL;
	_Analogue.tune	[AU_ELEVATOR]	.deadzones = DZ_SMALL;
	_Analogue.tune	[AU_RUDDER]		.deadzones = DZ_SMALL;
									         
	_Analogue.tune	[AU_THROTTLE]	.deadzones = DZ_SMALL;
	_Analogue.tune	[AU_THROTTLE2]	.deadzones = DZ_SMALL;
	_Analogue.tune	[AU_PROPPITCH]	.deadzones = DZ_SMALL;
	_Analogue.tune	[AU_PROPPITCH2]	.deadzones = DZ_SMALL;
									         
 	_Analogue.tune	[AU_VIEWP]		.deadzones = DZ_SMALL;
	_Analogue.tune	[AU_VIEWZ]		.deadzones = DZ_SMALL;
	_Analogue.tune	[AU_COCKPIT]	.deadzones = DZ_SMALL;
	_Analogue.tune	[AU_GUNP]		.deadzones = DZ_SMALL;
									         
	_Analogue.tune	[AU_AILERON]	.mode	 = AM_ARCADE;
	_Analogue.tune	[AU_ELEVATOR]	.mode	 = AM_ARCADE;
	_Analogue.tune	[AU_RUDDER]		.mode	 = AM_ARCADE;
									         
	_Analogue.tune	[AU_THROTTLE]	.mode	 = AM_ARCADE;
	_Analogue.tune	[AU_THROTTLE2]	.mode	 = AM_ARCADE;
	_Analogue.tune	[AU_PROPPITCH]	.mode	 = AM_ARCADE;
	_Analogue.tune	[AU_PROPPITCH2]	.mode	 = AM_ARCADE;
									         
 	_Analogue.tune	[AU_VIEWP]		.mode	 = AM_LOW;
	_Analogue.tune	[AU_VIEWH]		.mode	 = AM_LOW;
	_Analogue.tune	[AU_VIEWZ]		.mode	 = AM_LOW;
	_Analogue.tune	[AU_UI_X]	.mode		 = AM_HIGH;
	_Analogue.tune	[AU_UI_Y]	.mode		 = AM_HIGH;
	_Analogue.tune	[AU_GUNP]		.mode	 = AM_LOW;
	_Analogue.tune	[AU_GUNH]		.mode	 = AM_LOW;

	_Analogue.tune[AU_VIEWP]	.aliased	%=AA_TT_REVERSE;
	_Analogue.tune[AU_UI_Y]		.aliased	%=AA_TT_REVERSE;
	_Analogue.tune[AU_GUNP]		.aliased	|=AA_TT_REVERSE;

	_Analogue.tune[AU_VIEWH]	.aliased	%=AA_TT_REVERSE;
	_Analogue.tune[AU_UI_X]		.aliased	%=AA_TT_REVERSE;
	_Analogue.tune[AU_GUNH]		.aliased	%=AA_TT_REVERSE;

	targetsize = TS_MEDIUM;
	autopilotskillLW  = 2;
	autopilotskillRAF = 2;
	vol.sfx = 125;
	vol.uisfx = 125;
	vol.uiambient = 64;
	vol.music = 64;
	vol.rchat = 90;
	vol.engine = 64;

	defaultzoom = 2;
	secondzoom = 10;

	if (!InitMusicDevice())
		MusicDevice=GUID_NULL;

	SFXDevice=GUID_NULL;

	detail_3d %= DETAIL3D_PADLOCKCHEAT;

	lastsavegame = "Bob";
	lastpackname = "Bob.prf";
	lastreplayname = "Bob.cam";

	strcpy(CommsPlayerName,"Bob");

	nextdialposmem=0;

	ui_horizontalres[UIR_SMACKER]=	640;
	ui_horizontalres[UIR_SCRAMBLE]=	1024;
	if (ui_horizontalres[UIR_FIRSTH]<1024)
	{
		ui_horizontalres[UIR_MAP]=		1024;
		ui_horizontalres[UIR_FRAG]=		1024;
	}
	else
	{
		ui_horizontalres[UIR_MAP]=		UIRC_DESK;
		ui_horizontalres[UIR_FRAG]=		UIRC_DESK;
	}
	ui_colourdepth=0;
	ui_winx=0,	
	ui_winy=0,	
	ui_winw=-1,
	ui_winh=-1;

	Save_Data.gammacorrection=2;
	Save_Data.contourDetail=3;
	Save_Data.textureQuality=3;
	Save_Data.detail_3d%=DETAIL3D_AUTODETAIL;
	Save_Data.desiredfps=8;
	Save_Data.detail_3d|=DETAIL3D_GROUNDSHADING;
	Save_Data.itemShading = 2;
	Save_Data.detail_3d|=DETAIL3D_TRANSSMOKE;
	Save_Data.detail_3d|=DETAIL3D_INCONSEQUENTIALS;
	Save_Data.detail_3d|=DETAIL3D_ROUTES;
	Save_Data.detail_3d|=DETAIL3D_AIRCRAFTSHADOWS;
	Save_Data.detail_3d|=DETAIL3D_ITEMSHADOWS;
	Save_Data.detail_3d|=DETAIL3D_HORIZONDIST;
	Save_Data.detail_3d%=DETAIL3D_HORIZONFADE;
	Save_Data.detail_3d|=DETAIL3D_CONTOURDETAIL;
	Save_Data.cockpit3Ddetail%=COCK3D_SKYIMAGES;
	Save_Data.gamedifficulty|=GD_WEATHEREFFECTS;
	Save_Data.filtering=2;

	Save_Data.hardwareconfig |= HW_INJURYEFFECTS;
	Save_Data.gamedifficulty |= GD_GROUNDCOLLISIONS;

	int	backupres[UIR_MAX];
	{for (int i=UIR_FIRST;i<UIR_MAX;i++)
		backupres[i]=ui_horizontalres[i];
	}
	int backupminsbetweensavegame=minsbetweensavegame;
	FileNum	sgfile=File_Man.fakefile(FIL_SAVEGAMEDIR,"settings.cfg");
#if BOB_LINUX
	if (getenv("BOB_TRACE_PREFS"))
		fprintf(stderr, "[prefs] settings.cfg exists=%d path=%s\n",
			(int)File_Man.ExistNumberedFile(sgfile), File_Man.NameNumberedFile(sgfile));
#endif
	if (File_Man.ExistNumberedFile(sgfile))
	{
		BIStream bis(File_Man.NameNumberedFile(sgfile));
		bis>>*this;
#if BOB_LINUX
		if (getenv("BOB_TRACE_PREFS"))
			fprintf(stderr, "[prefs] parsed successfulLoad=%d hudinst=%d  (0 => factory defaults are what the config screens show)\n",
				(int)successfulLoad, (int)(gamedifficulty[GD_HUDINSTACTIVE] ? 1 : 0));
		if (getenv("BOB_TRACE_PREFS"))
			fprintf(stderr, "[prefs] after load: padlock box / Aircraft names (DETAIL3D_PADLOCKCHEAT) = %d\n",
				Save_Data.detail_3d[DETAIL3D_PADLOCKCHEAT] ? 1 : 0);
#endif
		if (!successfulLoad)
		{
			MessageBox(hWnd,LoadResString(IDS_CONFIGIGNORED),LoadResString(IDS_CHOOSEPREFS),MB_OK);
		}
#if BOB_LINUX
		if (getenv("BOB_TEST_PREFS_HUDOFF"))
			gamedifficulty %= GD_HUDINSTACTIVE;
		if (!getenv("BOB_NO_HUD_DEFAULT")) {
			extern char g_bob_hud_marker[];
			snprintf(g_bob_hud_marker, 1024, "%s", File_Man.NameNumberedFile(sgfile));
			char* sl = strrchr(g_bob_hud_marker, '/');
			snprintf(sl ? sl + 1 : g_bob_hud_marker, 64, "hud_default_v1");
			FILE* mk = fopen(g_bob_hud_marker, "r");
			if (mk) { fclose(mk); g_bob_hud_marker[0] = 0; }
			else if (!gamedifficulty[GD_HUDINSTACTIVE]) {
				gamedifficulty |= GD_HUDINSTACTIVE;
				fprintf(stderr, "[prefs] threat indicator + ADI were off in settings.cfg -- set to the default (on), "
				                "once for this install\n");
			}
		}
		if (getenv("BOB_TEST_PREFS_BLANKTEX")) { textureQuality = 0; filtering = 0; vol.sfx = 0; }
		if (!getenv("BOB_NO_TEX_DEFAULT")) {
			extern char g_bob_tex_marker[];
			snprintf(g_bob_tex_marker, 1024, "%s", File_Man.NameNumberedFile(sgfile));
			char* sl = strrchr(g_bob_tex_marker, '/');
			snprintf(sl ? sl + 1 : g_bob_tex_marker, 64, "tex_default_v1");
			FILE* mk = fopen(g_bob_tex_marker, "r");
			if (mk) { fclose(mk); g_bob_tex_marker[0] = 0; }
			else if (textureQuality == 0 && filtering == 0 && vol.sfx == 0) {
				textureQuality = 3; filtering = 2;
				fprintf(stderr, "[prefs] settings.cfg had texture quality 0, filtering 0 and sound 0 -- textures set to the defaults (3, 2), once for this install\n");
			}
		}
#endif
	}

#if BOB_LINUX
	{
		extern char g_bob_pad_marker[];
		if (getenv("BOB_TEST_PREFS_PADOFF")) detail_3d %= DETAIL3D_PADLOCKCLOUD;
		snprintf(g_bob_pad_marker, 1024, "%s", File_Man.NameNumberedFile(sgfile));
		char* sl = strrchr(g_bob_pad_marker, '/');
		snprintf(sl ? sl + 1 : g_bob_pad_marker, 64, "padlock_cloud_v1");
		FILE* mk = fopen(g_bob_pad_marker, "r");
		if (mk) { fclose(mk); g_bob_pad_marker[0] = 0; }
		else if (getenv("BOB_NO_PADCLOUD_DEFAULT")) g_bob_pad_marker[0] = 0;
		else if (File_Man.ExistNumberedFile(sgfile) && !detail_3d[DETAIL3D_PADLOCKCLOUD]) {
			detail_3d |= DETAIL3D_PADLOCKCLOUD;
			fprintf(stderr, "[prefs] 'Padlock lost in cloud' was off in settings.cfg -- set on, once for this install\n");
		}
	}
	{ extern bool g_bob_prefs_ready; g_bob_prefs_ready = true; }
#endif
	if (backupminsbetweensavegame)
		minsbetweensavegame=backupminsbetweensavegame;
	if (savegamesecscounter>minsbetweensavegame*3)
		savegamesecscounter=minsbetweensavegame*3;
	if (!LoadedMusicDeviceOK())
	{
		if (!InitMusicDevice())
		{
			MusicDevice=GUID_NULL;
		}
	}

	if (!LoadedSFXDeviceOK())
	{
		SFXDevice=GUID_NULL;
	}
	else
	{
		if (!InitSoundDevice(wh))
			SFXDevice=GUID_NULL;
	}

	{for (int i=UIR_FIRST;i<UIR_MAX;i++)
		ui_horizontalres[i]=backupres[i];
	}

	if (gameSettings.m_bBorder)
	{
		ui_horizontalres[UIR_SMACKER]=	UIRC_DESK;
		ui_horizontalres[UIR_SCRAMBLE]=	UIRC_DESK;
		ui_horizontalres[UIR_MAP]=		UIRC_DESK;
		ui_horizontalres[UIR_FRAG]=		UIRC_DESK;
		nextdialposmem=0;
		ui_colourdepth=0;
		ui_winx=0,	
		ui_winy=0,	
		ui_winw=-1,
		ui_winh=-1;
	}

#ifndef	BOB_DEMO_VER
	SetFiltersFromSaveGame();
#endif

}	

#if BOB_LINUX
bool g_bob_prefs_ready = false;
char g_bob_tex_marker[1024] = "";
char g_bob_hud_marker[1024] = "";
char g_bob_pad_marker[1024] = "";
#endif
void	SaveData::SavePreferences()
{
#if BOB_LINUX
	if (!g_bob_prefs_ready) { fprintf(stderr, "[prefs] not saved: preferences were never loaded in this run\n"); return; }
#endif
	FileNum	sgfile=File_Man.fakefile(FIL_SAVEGAMEDIR,"settings.cfg");
	{
	BOStream bos(File_Man.NameNumberedFile(sgfile));
	bos<<Save_Data;
	}
#if BOB_LINUX
	if (g_bob_tex_marker[0]) {
		FILE* mk = fopen(g_bob_tex_marker, "w");
		if (mk) { fputs("texture defaults applied once (BOB-COCKPIT-RES-1, 2026-11-08)\n", mk); fclose(mk); }
		g_bob_tex_marker[0] = 0;
	}
	if (g_bob_hud_marker[0]) {
		FILE* mk = fopen(g_bob_hud_marker, "w");
		if (mk) { fputs("threat indicator + ADI default applied once (PO 2026-10-15)\n", mk); fclose(mk); }
		g_bob_hud_marker[0] = 0;
	}
	if (g_bob_pad_marker[0]) {
		FILE* mk = fopen(g_bob_pad_marker, "w");
		if (mk) { fputs("padlock-lost-in-cloud default applied once (BOB-PADLOCK-CLOUD-1, PO 2026-11-26)\n", mk); fclose(mk); }
		g_bob_pad_marker[0] = 0;
	}
#endif
}
static	BOStream& operator	<<	(BOStream& bos,Attacks& a)	
{	return bos.write((char*)&a,sizeof(Attacks));return bos;	}
static	BIStream& operator	>>	(BIStream& bis,Attacks& a)	
{	return bis.read((char*)&a,sizeof(Attacks));return bis;	}

extern	char* compiledate; 

void	NodeData::SetPlayerInfoLevel()
{
	if (Todays_Packages.localplayer==NAT_RAF || Save_Data.gamedifficulty[GD_LWINTELL])
	{
		Target::playerpriority=	&Target::truepriority;
		Target::playertype=		&Target::truetargtype;
		Target::playerstatus=	&Target::truestatus;
	}
	else
	{
		Target::playerpriority=	&TargetGroup::falsepriority;
		Target::playertype=		&TargetGroup::falsetargtype;
		Target::playerstatus=	&TargetGroup::knownstatus;
	}
}
void	NodeData::LoadCleanNodeTree()
{
	char buffer[fileman::pathnamesize];
	SetPlayerInfoLevel();

	bool filegood=false;
	{
		BIStream bis(File_Man.namenumberedfile(File_Man.fakefile(FIL_SAVEGAMEDIR,"blank_nt.dat"),buffer));
 		filegood=(bis.is_open()==TRUE);
			if (filegood)
			{
				char buffer[50];
				int len=strlen(compiledate);
				bis.read(buffer,len+4);
				buffer[len]=0;
				if (strcmp(buffer,compiledate))
					filegood=false;
			}
			if (filegood)
			{
				Load(bis);
			}
	}
	if (!filegood)
	{
		BOStream bos(buffer);
		bos.write(compiledate,strlen(compiledate));
		bos.write("\n\032\0\0",4);
		Save(bos);
	}
		for (int i=0;i<IllegalBAND;i++)
		{
			TargetGroup* g=operator[](UniqueID(i));
			if (g)
				g->FixInitialStatusLW();
		}
}
#define PORT_LAYOUT_CAMPAIGN
#include "../H/PORT_LAYOUT.H"
