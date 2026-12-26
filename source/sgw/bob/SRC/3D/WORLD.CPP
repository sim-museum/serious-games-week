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
	#include	"MYANGLES.H"
	#include	"WORLDINC.H"
	#include	"WORLD.H"
	#include	"MYERROR.H"
	#include	"TRANSITE.H"
	#include	"3DCOM.H"
	#include	"VIEWSEL.H"
	#include	"RANGES.H"
	#include	"MISSMAN2.H"
	#include	"BFNUMBER.H"
	#include	"PERSONS2.H"

WorldStuff::WorldStuff()
{
	routelist=NULL;
	int	counter;

	for(counter = 0;counter<SECTOR_MAXNUM;counter++)
		sectorlist[counter]=(itemptr )NULL;
}

WorldStuff::~WorldStuff()
{

}

void WorldStuff::AddToWorld(itemptr item)
{
	UWord 	sector_number;

	sector_number = GetSector(item);

#ifndef NDEBUG
#define CHECKNOTINLIST
#ifdef  CHECKNOTINLIST
	for(itemptr listitem = sectorlist[sector_number]; listitem; listitem = listitem->Next)
		if(listitem == item)
			INT3;
#endif
#endif

	if(sectorlist[sector_number]==(itemptr )NULL)
		{
		sectorlist[sector_number] = item;
		item->Next = (itemptr )NULL;
		}
	else
		{
		item->Next = sectorlist[sector_number];
		sectorlist[sector_number] = item;
		}
}

void WorldStuff::RemoveFromWorld(itemptr item)
{

	RemoveFromSector(item,GetSector(item));
}

void	WorldStuff::RemoveFromSector(itemptr	item,UWord	sector_number)
{
	itemptr	next_item,
			curr_item;

	if(sectorlist[sector_number ] == (itemptr )NULL)
		_Error.EmitSysErr(__FILE__":Item not found in sector\n");

	if(sectorlist[sector_number]==item)
		{

		sectorlist[sector_number] = sectorlist[sector_number]->Next;

		}
	else
		{
		curr_item = sectorlist[sector_number];

		next_item = curr_item->Next;

		while(next_item!=item)
		{
			curr_item = next_item;

			if((next_item = curr_item->Next)==(itemptr )NULL)
			{
#ifdef	_TOFILE_
				FILE*	fp = fopen("worldbug.txt","wt");
				if (fp)
				{
					int	movecode = -1;
					int	theSag = -1;
					if (item->Status.size >= MOBILESIZE)
					{
						movecode = MobileItemPtr(item)->movecode;
						if (item->Status.size == AIRSTRUCSIZE)
						{
							if (AirStrucPtr(item)->fly.expandedsag)
								theSag = AirStrucPtr(item)->fly.expandedsag->uniqueID.count;
						}
					}

					fprintf(fp,"UID: %x\tSGT: %x\tMOVE: %d\tSAGUID: %x\n",int(item->uniqueID.count),int(item->SGT),movecode,theSag);

					fclose(fp);
				}
#endif
				_Error.EmitSysErr(__FILE__":Item not found in sector\n");
			}
		}

		curr_item->Next = next_item->Next;

		}
}

void WorldStuff::getsectornos(itemptr item,UWord &sector_x, UWord &sector_y)
{
	ULong	temp;

	temp = (item->World.X - TDXBASE)>>WORLD_2_SECTOR_SHIFT;
	sector_x = temp & SECTOR_NUMBER_MASK;

	temp = (item->World.Z - TDZBASE)>>WORLD_2_SECTOR_SHIFT;
	sector_y = temp & SECTOR_NUMBER_MASK;
}

UWord WorldStuff::makeindex(UWord sector_x, UWord sector_y)
{
	return(((sector_y&SECTOR_NUMBER_MASK)<<5)+(sector_x&SECTOR_NUMBER_MASK));
}

itemptr WorldStuff::getfirstitem(UWord sector_index)
{
	return(sectorlist[sector_index]);
}

Bool WorldStuff::SameSector(itemptr itemA, itemptr itemB)
{
	if ((ULong)(itemA->World.X - itemB->World.X +REAL_SECTOR_STEP)
				>(ULong)(REAL_SECTOR_STEP+REAL_SECTOR_STEP))
		return (FALSE);

	if ((ULong)(itemA->World.Z - itemB->World.Z +REAL_SECTOR_STEP)
				>(ULong)(REAL_SECTOR_STEP+REAL_SECTOR_STEP))
		return (FALSE);

	return (TRUE);
}

UWord WorldStuff::GetSector(itemptr item)
{
	UWord	sector_x,
			sector_y;

	getsectornos(item,sector_x,sector_y);

	return(makeindex(sector_x,sector_y));
}

Bool WorldStuff::SectorEmpty(COORDS3D& pos)
{
	SWord sx=((pos.X-TDXBASE)>>WORLD_2_SECTOR_SHIFT)&SECTOR_NUMBER_MASK;
	SWord sy=((pos.Z-TDZBASE)>>WORLD_2_SECTOR_SHIFT)&SECTOR_NUMBER_MASK;
	sy=(((sy&SECTOR_NUMBER_MASK)<<5)+(sx&SECTOR_NUMBER_MASK));
	return Bool(sectorlist[sy]==NULL);
}

void	WorldStuff::SetLaunchers()
{
	for (int sn=SECTOR_MAXNUM-1;sn>=0;sn--)
	{
		ItemPtr	next=sectorlist[sn];

		while (next)
		{
			if (next->Anim == NULL)
				SHAPE.SetAnimData(next,0);

			next=next->Next;
		}
	}
}

ItemBasePtr		WorldStuff::ConvertPtrUID(UniqueID tmpUID)
{
	return(pItem[tmpUID]);
}

void	ItemBase::operator delete(void* area)
{
	if (!area)	return;
#if defined(BOB_LINUX)
	::operator delete(area);
	return;
#else
	ItemBasePtr	it=(ItemBasePtr)area;
	if (it->Status.size==ItemBaseSize)
		::delete(ItemBasePtr)it;
	else
	if (int(ItemPtr(it)->Next)==-1)
			switch (it->Status.size)
			{
			case	ItemSize:		::delete(info_itemS*) it;		return;
			case	WayPointSize:	::delete(info_waypoint*) it;	return;
			case	MobileSize:		::delete(info_grndgrp*)it;	return;
			case	AirStrucSize:	::delete(info_airgrp*)it;	return;
			default:
				_Error.EmitSysErr("Unexpected item type deleted!");
			}
	else
			switch (it->Status.size)
			{
			case	ItemSize:		::delete(ItemPtr) it;		return;
			case	HdgSize:		::delete(HdgItemPtr) it;	return;
			case	WayPointSize:	::delete(WayPointPtr) it;	return;
			case	HPSize:			::delete(HpItemPtr) it;	return;
			case	RotatedSize:	::delete(RotItemPtr)it;		return;
			case	MovingSize:		::delete(MovingItemPtr)it;	return;
			case	MobileSize:		::delete(MobileItemPtr)it;	return;
			case	TransientSize:	::delete(TransientItemPtr)it;	return;
			case	FormationSize:	::delete(FormationItemPtr)it;	return;
			case	AirStrucSize:	::delete(AirStrucPtr)it;	return;
			case	ShipSize:		::delete(ShipItemPtr)it;	return;
			}
#endif

}

void	WorldStuff::MakeSunPos(ViewPoint*	View_Point)
{
	SWord	sinang,cosang;
	ANGLES	sunang;

	if (View_Point)
	{
		int	currtime = View_Point->TimeOfDay() / 100;

		sunang=(Angles)(((currtime-MissManDawnTime())<<15)/(MissManDuskTime()-MissManDawnTime()));
	}
	else sunang = ANGLES_45Deg;
#if BOB_LINUX
	{	static int s_n = 0; if (getenv("BOB_TRACE_SUN") && !(s_n++ % 500))
			fprintf(stderr, "[sun] timeofday=%d dawn=%d dusk=%d sunang=%d\n", View_Point ? int(View_Point->TimeOfDay()) : -1,
			        MissManDawnTime(), MissManDuskTime(), int(UWord(sunang)) * 360 / 65536); }
#endif								

	sunrot=sunang;
	Math_Lib.high_sin_cos(sunang,sinang,cosang);
	sunpos.Y=MULSHSIN(sinang,SUNELEVDIST,ANGLES_SHIFT);
	sunpos.X=MULSHSIN(cosang,SUNELEVDIST,ANGLES_SHIFT);
	Math_Lib.high_sin_cos(ANGLES_50Deg,sinang,cosang);
	sunpos.Z=-MULSHSIN(sinang,SUNELEVDIST,ANGLES_SHIFT);
	SLong	range;
	Math_Lib.Intercept(sunpos.X,sunpos.Y,sunpos.Z,range,sunhdg,sunpitch);
}

void	WorldStuff::SetViewpoint(ViewPoint* v) {vp=v;}

bool	WorldStuff::NextItem(SLong& sector_no, ItemPtr&	theItem)
{
	bool	valid = true;
	if (sector_no == -1)
		theItem = NULL;

	if (theItem)
		theItem = theItem->Next;

	while (!theItem)
	{
		if (sector_no < (SECTOR_MAXNUM-1))
		{
			sector_no++;
			theItem = sectorlist[sector_no];
		}
		else
		{
			valid = false;
			break;
		}
	}

	return valid;
}
