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

#define F_GRAFIX
#define F_BATTLE

#include	"DOSDEFS.H"
#include "MYERROR.H"
#include	"COLLIDED.H"
#include	"WORLDINC.H"
#include	"SHAPES.H"
#include	"MATRIX.H"
#include	"3DCOM.H"
#include	"BOXCOL.H"
#include	"SAVEGAME.H"
#include	"RANGES.H"
#include	"WINMOVE.H"
#include	"FLYMODEL.H"
#include	"MILES.H"
#include	"TRANSITE.H"
#include	"SHPINSTR.H"
#include	"PERSONS2.H"
#include	"AI.H"
#include	"REPLAY.H"
#include	"ANMRADIO.H"
#include	"SPEED.H"
#include	"LANDSCAP.H"
#include	"MODEL.H"
#include	"SQDDIARY.H"
#include	"IMPACT.H"
#include	"FASTMATH.H"
#include	"FILES.G"

#ifndef	NDEBUG
#endif

const	SLong	IMPACT_CM_RADIUS_2000LB = 2000;
const	SLong	SHOCKWAVE_CM_RADIUS_100LB = 1;
const	SLong	SHOCKWAVE_CM_RADIUS_2000LB = 20000;




#ifdef	_FXDEBUG_

static	bool	weHaveFX = false;

const char*	FXString[]=
{
	"FX_SFX",
	"FX_VISUAL",
	"FX_INCREMENT",
	"FX_EJECT",
	"FX_RADIO",
	"FX_STOMP",
	"FX_IMPACTFUZZY"
};

const char*	AnimString[]=
{
"DEFAULT",
"BIGEXPLOSION",
"SMALLEXPLOSION",
"GROUNDDEBRIS",
"SMALLDEBRIS",
"SMALLSPARK",
"GROUNDRICOCHET",
"SMALLFIRE",
"BIGFIRE",
"BURSTBALLOON",
"CHATEAUDEATH",
"SMALLCOLLAPSE",
"BIGCOLLAPSE",
"AMMOBOXES",
"FUELBARRELS",
"ATEAM",
"CHICKENS",
"TANKDEATH",
"BRIDGEDEATH",
"TRAINDEATH",
"FUELDAMAGE",
"WEAPONDAMAGE",
"TURBULANCE",
"TOTALDESTRUCTION",
"DROPGEAR",
"BLOKESNAPALM",
"BLOKESEXPLODE",
"BLOKES",
"NAPALM",
"TOSS",
"SMALLIMPACTEXPLODE",
"BIGIMPACTEXPLODE",
"SMALLCOLLAPSEEXPLODE",
"BIGCOLLAPSEEXPLODE",
"DEBRISDIRT",
"DEBRISMECH",
"DEBRISWOOD",
"DEBRISBRICK",
"TUMBLE",
"SINK",
"SMALLIMPACTNODIRT",
"BIGIMPACTNODIRT",
"TIMEBOMB",
"DUSTCLOUD",
"WOODRICOCHET",
"THROWBOXES",
"SMALLFLASH",
"FUELEXPLOSION",
"SAGTRANSIENT",
"SPAZGEAR",
"ACRICOCHET",
"ENGINESMOKE",
"SCAREDBIRDS",
"BLOKESHOT",
"BLOKEDEAD",
"COMEDYBALLOON"
};


#endif

const	int		MIN_RUNWAYDAMAGE = 8;

	static int n=0;

	Coords3D*	BoxCol::TPos1;
	Coords3D*	BoxCol::TPos2;
	Coords3D*	BoxCol::LastTSize;
	int			BoxCol::TTrgSize;
	int			BoxCol::TSizeMul;
	EffectLine	BoxCol::EffectQueue[MaxEffects];
	int			BoxCol::EffectCnt;

	Coords3D	BoxCol::colpos_hitgrp;
	Coords3D	BoxCol::colpos_hititem;
	Coords3D	BoxCol::colpos_impact;

	int			BoxCol::HitterStrength;
	ItemPtr		BoxCol::Col_Hitter;
	UByte		BoxCol::HitterDamageType;
	int			BoxCol::Col_GroupElement;
	UByteP		BoxCol::Col_GroupSdptr;
	animptr		BoxCol::Col_AnimPtr;
	animptr		BoxCol::Col_AnimPrevPtr;
	animptr		BoxCol::Col_AnimNextPtr;
	UByteP		BoxCol::Col_GroupPrev;
	UByteP		BoxCol::Col_GroupNext;
	SLong		BoxCol::StaticHitterSize;
	ShapeDescPtr BoxCol::StaticTrgSdptr;
	Bool		BoxCol::Col_ExplodeIt;
	animptr		BoxCol::Col_TokenDepAnim;
	ItemPtr		BoxCol::Col_Shooter;
	static int bob_col_kind = 0;
	SLong		BoxCol::noGuns;
	UWord		BoxCol::Col_HitShape = 0;
	MATRIX		BoxCol::frame1inverse_matrix;
	Bool		BoxCol::matrixset;
	SLong		BoxCol::StaticHitterSizeSingle;
	SLong		BoxCol::pointindex;
	Coords3D	BoxCol::colpos_list[MaxEffects];
	SLong		BoxCol::ShoveX;
	SLong		BoxCol::ShoveY;
	SLong		BoxCol::ShoveZ;
	bool		BoxCol::hitwire;
	bool		BoxCol::aggressoriswire;
	UByteP		BoxCol::Col_GroupPtr;
	bool		BoxCol::withinColTest=false;
	bool		BoxCol::notAirborne=false;

ItemPtr BoxCol::NineSectorCol(MobileItemPtr hitter,Coords3D& hitpos,int& eltnum)
{
#ifdef	_FXDEBUG_
	weHaveFX = false;
#endif
	SLong	hitTime = 0;

	withinColTest = true;
	notAirborne = false;

	if (hitter->Status.size == TRANSIENTSIZE)
	{
		TransientItemPtr	tmpitm = (TransientItemPtr) hitter;
		hitTime = tmpitm->LaunchTime;
		if (!tmpitm->CollTestEnabled)
		{
			withinColTest = false;
			return(NULL);
		}

		Col_Shooter = tmpitm->Launcher, bob_col_kind = 1;
	}
	else
		Col_Shooter = hitter, bob_col_kind = 2;

	n++;
	UWord	sector_x,
			sector_y;
	TransientItem*	lastbullet = NULL;

	aggressoriswire = false;

	if (StaticWeapon(hitter,hitTime,lastbullet))
	{
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(hitter->shape);

		StaticHitterSize = StaticHitterSizeSingle = (sdptr->sx+sdptr->sy)>>1;
		HitterStrength = SHAPESTUFF.GetShapeDamageStrength(hitter->shape);
		noGuns = 1;
	}

	if (HitterStrength)
	{
		Bool	isPlayer = FALSE;

		if (	(Col_Shooter == Persons2::PlayerSeenAC)
			||	(Col_Shooter == Persons2::PlayerGhostAC)	)
			isPlayer = TRUE;

		hitter->currworld->getsectornos(hitter,sector_x,sector_y);
		int	currentsector = hitter->currworld->GetSector(hitter);
		ItemPtr trg;
		sector_x--;
		sector_y--;

		Col_Hitter = hitter;
		Col_GroupElement = -1;
		if (HitterDamageType == DMT_EXPLOSION)
			Col_ExplodeIt = TRUE;
		else
			Col_ExplodeIt = FALSE;

		for (int i=11;i>0;i--,sector_x++,sector_y-=3)
			for (;i&3;i--,sector_y++)
		{
			Bool hittersector;
			int	thissector=hitter->currworld->makeindex(sector_x,sector_y);
			hittersector=(thissector==currentsector)?TRUE:FALSE;
			trg=hitter->currworld->getfirstitem(thissector);
			trg=SectorCol(hitter,trg,hitpos,eltnum,hittersector,lastbullet,isPlayer);
			if (trg)
			{

				ProcessEffectQueue(trg);

				withinColTest = false;
				return(trg);
			}
		}
	}

	withinColTest = false;
	return(NULL);
}
bool	BoxCol::TargetAllowed(ItemPtr hitter,ItemPtr trg,SLong strength)
{
#if BOB_LINUX
	{
		static int on = -1;
		if (on < 0) { extern int rowan_bdg_int(const char*, int); on = rowan_bdg_int("NO_FRIENDLY_COLLISIONS", 0);
			{ const char* fc = getenv("BOB_FRIENDLY_COLLISIONS"); if (fc && fc[0] == 48) on = 1; } }
		if (	on && hitter->Status.size == AirStrucSize && trg->Status.size == AirStrucSize
			&&	((AirStrucPtr)hitter)->nationality == ((AirStrucPtr)trg)->nationality	)
		{
			if (getenv("BOB_TRACE_FRIENDCOLL")) { static int n = 0; if (n++ < 5)
				fprintf(stderr, "[friendcoll] uid=0x%x vs friendly uid=0x%x: no collision test\n",
				        (unsigned)hitter->uniqueID.count, (unsigned)trg->uniqueID.count); }
			return false;
		}
	}
#endif
	int trgid=trg->uniqueID.count;
	if ((hitter->Status.size!=TRANSIENTSIZE) || (strength < MIN_RUNWAYDAMAGE))
	{
		if (trgid < TaxiBAND)	return true;
		if (trgid < SectorOpsBAND)	return false;
		if (trgid < AfFieldBAND)	return true;
		if (trgid < AfNoScoreBAND)	return false;
		if (trgid < RunwaySBAND)	return true;
		if (trgid < RunwayEBANDEND)	return false;

		return true;
	}
	else
	{
		return true;
	}
}

ItemPtr BoxCol::SectorCol(	MobileItemPtr hitter,
							ItemPtr trg,
							Coords3D& hitpos,
							int& eltnum,
							Bool hittersector,
							TransientItem* lastbullet,
							Bool			isPlayer	)
{
	ItemBasePtr launcher=NULL;
	if (hitter->Status.size==TRANSIENTSIZE)
		launcher=((TransientItemPtr)*hitter)->Launcher;
	while (trg)
	{
		if (	(trg != Manual_Pilot.ControlledAC2)
			|| Save_Data.gamedifficulty[GD_VULNERABLE])
		{
			if ((trg->World.Y >= HIGHESTGROUND) || (hitter->World.Y < HIGHESTGROUND))
			{
				StaticTrgSdptr=SHAPESTUFF.GetShapePtr(trg->shape);
 				if (hittersector || SHAPESTUFF.GetShapeScale(StaticTrgSdptr)==SHP_GRP)
					if (trg->Status.size != AirStrucSize || ((AirStrucPtr)trg)->movecode != AUTO_RESURRECT )
						if (trg!=hitter && trg != launcher && trg->Status.size!=TRANSIENTSIZE)
							if (TargetAllowed(hitter,trg,HitterStrength))
								if (GroupCol(hitter,trg,hitpos,eltnum,lastbullet,isPlayer)) 
									return(trg);
			}
		}
		trg=trg->Next;
	}
	return(NULL);
}

Bool BoxCol::GroupCol(MobileItemPtr hitter,ItemPtr trg,Coords3D& hitpos,int& eltnum, TransientItem* lastbullet, Bool isPlayer)
{

	Col_GroupPtr = NULL;
	Col_GroupElement = -1;
	if (trg->World.Y==0)
		trg->World.Y=_Collide.AccurateGroundAltitude(trg->World);

	hitwire = false;
	colpos_hititem = hitter->World;
	eltnum=-1;

	if (trg->Anim == NULL)
		SHAPE.SetAnimData(trg);

	if (SHAPESTUFF.GetShapeScale(StaticTrgSdptr)==SHP_GRP)
	{
		UByte *iptr = (UByte *)StaticTrgSdptr + StaticTrgSdptr->liveshpref;
		int	hitsize = StaticTrgSdptr->Size * 20+METRES50;

		if (	trg->World.X-hitter->World.X>hitsize
			||	trg->World.X-hitter->World.X<-hitsize
			)
			return(FALSE);
		if (	trg->World.Z-hitter->World.Z>hitsize
			||	trg->World.Z-hitter->World.Z<-hitsize
			)
			return(FALSE);

		if (	isPlayer
			&& StaticTrgSdptr->Type.hasWire	)
			return TestWireGroup(hitter,trg,hitpos,eltnum);

		if (	!isPlayer
			&&	(trg->Status.size == AIRSTRUCSIZE)
			&&	AirStrucPtr(trg)->fly.numinsag
			&&	(HitterDamageType == DMT_BULLET) )
		{
			if (	(Math_Lib.rnd(64) < AirStrucPtr(trg)->fly.numinsag)
				&&	Fake_Damage.HitGroup(trg,Col_Shooter,16,DMT_BULLET)	)
				return TRUE;
		}
		else
		{
			Col_AnimPtr = trg->Anim;
			Col_AnimNextPtr = trg->Anim;
			Col_AnimPrevPtr = trg->Anim;
			Col_TokenDepAnim = trg->Anim;
			Col_TokenDepAnim = (UByteP)NULL;

			int	groupindex = -1;
			MinAnimData*	mad = (MinAnimData*) trg->Anim;
			Coords3D		centrepoint=trg->World;
			ShapeNum		newshape;
			SLong			ex,ey,ez;
			UByteP			PrevIptr;
			MobileItemPtr	TmpItmPtr = new mobileitem;
			SLong			yDelta;
			animptr			tmpanim;
			Coords3D		testpos;
			ULong			tokenoffset;
			UByteP			anmstart = (UByteP)mad;
			animptr			Tmp_AnimNextPtr = trg->Anim;
			bool			doTest;
			SWord			minHdg , deltaHdg;

			TmpItmPtr->World = trg->World;
			TmpItmPtr->Anim = trg->Anim;
			TmpItmPtr->shape = trg->shape;

			if (trg->Status.size >= MOBILESIZE)
			{
				MobileItemPtr	mob = MobileItemPtr(trg);

				TmpItmPtr->vel_ = mob->vel_;
				TmpItmPtr->vel_x = mob->vel_x;
				TmpItmPtr->vel_y = mob->vel_y;
				TmpItmPtr->vel_z = mob->vel_z;
				TmpItmPtr->roll = mob->roll;
				TmpItmPtr->pitch = mob->pitch;
				minHdg = mob->hdg;
			}
			else
			{
				TmpItmPtr->vel_ = TmpItmPtr->vel_x = TmpItmPtr->vel_y = TmpItmPtr->vel_z = 0;
				TmpItmPtr->roll = ANGLES_0Deg;
				TmpItmPtr->pitch = ANGLES_0Deg;
				minHdg = ANGLES_0Deg;
			}

			Col_GroupPtr = iptr;
			Col_GroupPrev = NULL;
			Col_AnimPrevPtr = (UByteP)NULL;
			Col_AnimNextPtr = (UByteP)NULL;
			Col_GroupSdptr = (UByteP) StaticTrgSdptr;

			while(SHAPE.GetGroupElementToken(iptr,newshape,ex,ey,ez,0,&PrevIptr,&deltaHdg,tokenoffset,Col_GroupNext))
			{
				groupindex++;											

				mad = (MinAnimData*) Tmp_AnimNextPtr;
				Col_AnimPtr = &Tmp_AnimNextPtr;
				Tmp_AnimNextPtr += SHAPE.GetElementAnimOffset(newshape);
				Col_AnimNextPtr = &Tmp_AnimNextPtr;
				if ((mad->itemstate != DEAD) && ((mad->IsBullied+mad->IsInvisible)==0))
				{
					doTest = true;

					if (tokenoffset)
					{
						Col_TokenDepAnim = (UByteP)anmstart+tokenoffset-1;
						if (((MinAnimData*)Col_TokenDepAnim)->itemstate == BS_ALIVE)
						{
							Col_TokenDepAnim = (UByteP)NULL;
							doTest = false;
						}
					}
					else
						Col_TokenDepAnim = (UByteP)NULL;

					Col_GroupElement = groupindex;
					if (doTest)
					{
						StaticTrgSdptr = SHAPESTUFF.GetShapePtr(newshape);

						testpos.X = ex+centrepoint.X;
						testpos.Y = ey+centrepoint.Y;
						testpos.Z = ez+centrepoint.Z;

						tmpanim = Col_AnimPtr;
										
						yDelta = SHAPE.GetElementYDelta(newshape,tmpanim,testpos,centrepoint.Y);
						yDelta <<= 4;

						TmpItmPtr->World = testpos;
						TmpItmPtr->World.Y += yDelta;
						TmpItmPtr->shape=newshape;
						TmpItmPtr->hdg = Angles(minHdg + deltaHdg);

						Bool hit=TestCol(hitter,TmpItmPtr,trg,hitpos,lastbullet,isPlayer);
						if (hit)
						{
							Col_HitShape = newshape;

							TmpItmPtr->Anim = ANIM_NULL;
							delete TmpItmPtr;
							eltnum=groupindex;
							return(TRUE);
						}
					}
				}
				Col_AnimPrevPtr = (UByteP) mad;
				Col_GroupPrev = PrevIptr;
				Col_GroupPtr = iptr;
			}
			TmpItmPtr->Anim = ANIM_NULL;
			delete TmpItmPtr;
		}
		return(FALSE);
	}
	else
	{
#ifdef	_REPLAYCOL_
		if (trg->Status.size == AIRSTRUCSIZE)
		{
			::AfxTrace("TEST!\n");
		}
#endif
		Col_AnimPtr = trg->Anim;
		Col_AnimNextPtr = ANIM_NULL;
		Col_AnimPrevPtr = ANIM_NULL;

		MinAnimData*	mad = (MinAnimData*) Col_AnimPtr;
		if (	(mad->itemstate != DEAD)
			&&	((mad->IsBullied + mad->IsInvisible)==0)	)
		{
			if (TestCol(hitter,trg,trg,hitpos,lastbullet,isPlayer))
			{
				Col_HitShape = trg->shape;
				return(TRUE);
			}
			else
			{
				if (	aggressoriswire
					&&	(trg->World.Y < hitter->World.Y)
					&&	((hitter->World.Y-trg->World.Y)<15000)	)
				{
					if(TestWire(hitter,trg,trg,hitpos))
					{
						Col_HitShape = trg->shape;					
						return(TRUE);
					}
				}
				return(FALSE);
			}
		}
		else
			return(FALSE);
	}
}

enum	{ONEFRSHIFT=11,
		BIGFRSHIFT=10};
Bool	BoxCol::TestCol(MobileItemPtr 	hitter,
						ItemPtr 		trgTest,
						ItemPtr 		trgReal,
						Coords3D& 		hitpos,
						TransientItem*	lastbullet,
						Bool			isPlayer	)
{
	Bool	isMobile = FALSE;
	Bool	isRotated;
	Coords3D hit2;
	int i;
	int	sizemul = 16;
	if (hitter->Status.size!=TRANSIENTSIZE)
	{
		i=hitter->vel_x;
		i-=i>>3;
		i>>=ONEFRSHIFT;
		hit2.X=(hitpos.X=hitter->World.X-trgTest->World.X)+i;
		i=hitter->vel_y;
		i-=i>>3;
		i>>=ONEFRSHIFT;
		hit2.Y=(hitpos.Y=hitter->World.Y-trgTest->World.Y)+i;
		i=hitter->vel_z;
		i-=i>>3;
		i>>=ONEFRSHIFT;
		hit2.Z=(hitpos.Z=hitter->World.Z-trgTest->World.Z)+i;

		if (trgTest->Status.size>=MOBILESIZE)
		{
			MobileItemPtr trg2=*trgTest;
			i=trg2->vel_x;
			i-=i>>3;
		i>>=ONEFRSHIFT;
			hit2.X-=i;
			i=trg2->vel_y;
			i-=i>>3;
		i>>=ONEFRSHIFT;
			hit2.Y-=i;
			i=trg2->vel_z;
			i-=i>>3;
		i>>=ONEFRSHIFT;
			hit2.Z-=i;

			isMobile = TRUE;
		}
	}
	else
	{
		i=hitter->vel_x;
		i-=i>>2;
		i>>=BIGFRSHIFT;
		hit2.X=(hitpos.X=hitter->World.X-trgTest->World.X)+i;
		i=hitter->vel_y;
		i-=i>>2;
		i>>=BIGFRSHIFT;
		hit2.Y=(hitpos.Y=hitter->World.Y-trgTest->World.Y)+i;
		i=hitter->vel_z;
		i-=i>>2;
		i>>=BIGFRSHIFT;
		hit2.Z=(hitpos.Z=hitter->World.Z-trgTest->World.Z)+i;

		if (trgTest->Status.size>=MOBILESIZE)
		{
			MobileItemPtr trg2=*trgTest;
			i=trg2->vel_x;
			i-=i>>2;
			i>>=BIGFRSHIFT;
			hit2.X-=i;
			i=trg2->vel_y;
			i-=i>>2;
			i>>=BIGFRSHIFT;
			hit2.Y-=i;
			i=trg2->vel_z;
			i-=i>>2;
			i>>=BIGFRSHIFT;
			hit2.Z-=i;

			isMobile = TRUE;
			
			if (	(trgTest->Status.size == AIRSTRUCSIZE)
				&&	notAirborne	)
				HitterDamageType = DMT_SHOCKWAVE;
		}
		else
			StaticHitterSize = StaticHitterSizeSingle;

#ifdef _EASYKILLS_
#pragma warnmsg("********** ALL TARGETS - 48 **********")
		if (isPlayer)
			sizemul = 48;
#else
		if (	isMobile
#if defined(BOB_LINUX)
			&&	(trgReal->Status.size >= MOBILESIZE)
#endif
			&&	(hitter->nationality == MobileItemPtr(trgReal)->nationality)
			&&	!_DPlay.Implemented	)
#pragma warnmsg("********** FRIENDLY TARGETS - 10 **********")
 			sizemul = 10;
		else
		{
			if (	(trgReal->Status.size == AIRSTRUCSIZE)
				&&	isPlayer								)
			{
				switch (Save_Data.targetsize)				
				{
					case TS_LARGE:
#pragma warnmsg("********** LARGEW   TARGETS - 32 **********")
						sizemul = 32;
						break;
					case TS_MEDIUM:
#pragma warnmsg("********** MEDIUM   TARGETS - 24 **********")
						sizemul = 24;
						break;
				}
			}
		}
#endif
	}




	Coords3D tsize;
{

	SLong	side=(StaticHitterSize+StaticTrgSdptr->Size)*sizemul;


	tsize.X=(StaticTrgSdptr->sx+StaticHitterSize)*sizemul;
	tsize.Y=(StaticTrgSdptr->sy+StaticHitterSize)*sizemul;
	tsize.Z=(StaticTrgSdptr->sz+StaticHitterSize)*sizemul;

	TTrgSize = StaticHitterSize;
	TSizeMul = sizemul;

#ifdef	_REPLAYCOL_
	if (trgReal->Status.size == AIRSTRUCSIZE)
	{
		::AfxTrace("1st PASS!\n");
	}
#endif
	if (!TestCube(&hitpos,&hit2,side))
		return(FALSE);
}

#ifdef	_REPLAYCOL_
	if (trgReal->Status.size == AIRSTRUCSIZE)
	{
		::AfxTrace("2nd PASS!\n");
	}
#endif

	MATRIX	viewer_matrix;

	isRotated = FALSE;
	if (trgTest->Status.size>=ROTATEDSIZE)
	{
		RotItemPtr trg2=*trgTest;
		if (trg2->hdg || trg2->pitch || trg2->roll)
		{
			ANGLES		hdgflip,pitchflip,rollflip;
			hdgflip = ANGLES_0Deg-trg2->hdg;
			pitchflip = ANGLES_0Deg-trg2->pitch;
			rollflip = ANGLES_0Deg-trg2->roll;

			_matrix.generate(	hdgflip,
						 		pitchflip,
								rollflip,
								&viewer_matrix);
			int scalefactor;
			scalefactor =16+ _matrix.transform(&viewer_matrix,hitpos.X,hitpos.Y,hitpos.Z);
			hitpos.X>>=scalefactor;
			hitpos.Y>>=scalefactor;
			hitpos.Z>>=scalefactor;
			scalefactor =16+ _matrix.transform(&viewer_matrix,hit2.X,hit2.Y,hit2.Z);
			hit2.X>>=scalefactor;
			hit2.Y>>=scalefactor;
			hit2.Z>>=scalefactor;
			isRotated = TRUE;
		}
	}

	Bool retval = FALSE;

	if (!isMobile)
	{
		if (lastbullet)
		{
			MissileAnimData*	adptr = (MissileAnimData*)hitter->Anim;
			adptr->lastmissile = 0;
			adptr->pad = 9;

			lastbullet->isOwned = 0;
			lastbullet = NULL;
		}
	}
	else
	{
		SLong	randval = Math_Lib.rnd();	
		ShoveX = (randval & 31) - 16;
		randval >>= 5;
		ShoveY = (randval & 31) - 16;
		randval >>= 5;
		ShoveZ = (randval & 31) - 16;
	}

	colpos_hitgrp = trgTest->World;

	matrixset = FALSE;
	pointindex = -1;
	if (lastbullet && (noGuns > 1))
	{
		SLong		bdeltx,bdelty,bdeltz;
		SLong		h2deltx,h2delty,h2deltz;
		Coords3D	backpos = hitpos;
		Coords3D	h2backpos = hit2;
		Coords3D	hitlastpos;
		i=hitter->vel_x;
		i-=i>>2;													
		i>>=BIGFRSHIFT;
		hit2.X=(hitlastpos.X=lastbullet->World.X-trgTest->World.X)+i;		
		i=hitter->vel_y;
		i-=i>>2;													
		i>>=BIGFRSHIFT;
		hit2.Y=(hitlastpos.Y=lastbullet->World.Y-trgTest->World.Y)+i;		
		i=hitter->vel_z;
		i-=i>>2;
		i>>=BIGFRSHIFT;
		hit2.Z=(hitlastpos.Z=lastbullet->World.Z-trgTest->World.Z)+i;		

		if (isMobile)	
		{
			MobileItemPtr trg2=*trgTest;
			i=trg2->vel_x;
			i-=i>>2;											
			i>>=BIGFRSHIFT;
			hit2.X-=i;
			i=trg2->vel_y;
			i-=i>>2;											
			i>>=BIGFRSHIFT;
			hit2.Y-=i;
			i=trg2->vel_z;
			i-=i>>2;											
			i>>=BIGFRSHIFT;
			hit2.Z-=i;
		}

		if (isRotated)
		{
			SLong scalefactor =16+ _matrix.transform(&viewer_matrix,hitlastpos.X,hitlastpos.Y,hitlastpos.Z);
			hitlastpos.X>>=scalefactor;
			hitlastpos.Y>>=scalefactor;
			hitlastpos.Z>>=scalefactor;
			scalefactor =16+ _matrix.transform(&viewer_matrix,hit2.X,hit2.Y,hit2.Z);
			hit2.X>>=scalefactor;
			hit2.Y>>=scalefactor;
			hit2.Z>>=scalefactor;
		}

		bdeltx = (hitlastpos.X - hitpos.X)/noGuns;
		bdelty = (hitlastpos.Y - hitpos.Y)/noGuns;
		bdeltz = (hitlastpos.Z - hitpos.Z)/noGuns;

		h2deltx = (hit2.X - h2backpos.X)/noGuns;
		h2delty = (hit2.Y - h2backpos.Y)/noGuns;
		h2deltz = (hit2.Z - h2backpos.Z)/noGuns;

#ifdef	_FXDEBUG_
	if (weHaveFX)
		INT3;
#endif
		EffectCnt = 0;
		Bool		tmpretval;
		for (int gunno=0; gunno < noGuns; gunno++)
		{
#ifdef	_REPLAYCOL_
			::AfxTrace("H!\n");
#endif
			hitpos = backpos;
			hit2 = h2backpos;

			tmpretval = DoCollision(hitpos,hit2,tsize,trgTest,trgReal,hitter,sizemul);
			if (tmpretval)
				retval = TRUE;

			backpos.X += bdeltx;
			backpos.Y += bdelty;
			backpos.Z += bdeltz;

			h2backpos.X += h2deltx;
			h2backpos.Y += h2delty;
			h2backpos.Z += h2deltz;
		}

		lastbullet->isOwned = 0;
		lastbullet = NULL;
		MissileAnimData*	adptr = (MissileAnimData*)hitter->Anim;
		adptr->lastmissile = 0;
		adptr->pad = 10;
	}
	else
	{
#ifdef	_FXDEBUG_
	if (weHaveFX)
		INT3;
#endif
#ifdef	_REPLAYCOL_
		::AfxTrace("H!\n");
#endif
		EffectCnt = 0;
		retval = DoCollision(hitpos,hit2,tsize,trgTest,trgReal,hitter,sizemul);
	}

	return (retval);

}

Bool	BoxCol::TestCube(Coords3D* hit1,Coords3D* hit2,SLong sidelen)
{
	int sl2=-sidelen;
	if (	(hit1->Y<sl2 && hit2->Y<sl2)
		||	(hit1->X<sl2 && hit2->X<sl2)
		||	(hit1->Y>sidelen && hit2->Y>sidelen)
		||	(hit1->Z<sl2 && hit2->Z<sl2)
		||	(hit1->X>sidelen && hit2->X>sidelen)
		||	(hit1->Z>sidelen && hit2->Z>sidelen)
		)
		return(FALSE);
	else
		return(TRUE);
}

inline Bool 	BoxCol::TestFace(Coords3D* hitter1,Coords3D* hitter2,SLong hit1axis,SLong hit2axis,SLong sizeaxis)
{
	if (hit1axis<-sizeaxis)
		if (hit2axis<-sizeaxis)
			return(FALSE);
		else
		{
			SLong sfact=((ULong)(hit2axis+sizeaxis)<<13)/(ULong)(hit2axis-hit1axis);
			hitter1->X=(((hitter1->X-hitter2->X)*sfact)>>13)+hitter2->X;
			hitter1->Y=(((hitter1->Y-hitter2->Y)*sfact)>>13)+hitter2->Y;
			hitter1->Z=(((hitter1->Z-hitter2->Z)*sfact)>>13)+hitter2->Z;
		}
	elseif (hit1axis>sizeaxis)
		if (hit2axis>sizeaxis)
			return(FALSE);
		else
		{
			SLong sfact=((ULong)(sizeaxis-hit2axis)<<13)/(ULong)(hit1axis-hit2axis);
			hitter1->X=(((hitter1->X-hitter2->X)*sfact)>>13)+hitter2->X;
			hitter1->Y=(((hitter1->Y-hitter2->Y)*sfact)>>13)+hitter2->Y;
			hitter1->Z=(((hitter1->Z-hitter2->Z)*sfact)>>13)+hitter2->Z;
		}
	return(TRUE);
}
Bool	BoxCol::TestCol(Coords3D* hit1,Coords3D* hit2,Coords3D* trgsize)
{
	if (!TestFace(hit1,hit2,hit1->Y,hit2->Y,trgsize->Y))
		return(FALSE);
	if (!TestFace(hit1,hit2,hit1->X,hit2->X,trgsize->X))
		return(FALSE);
	if (!TestFace(hit1,hit2,hit1->Z,hit2->Z,trgsize->Z))
		return(FALSE);

	if (hit1->Y<-trgsize->Y || hit1->Y>trgsize->Y)
		return(FALSE);
	if (hit1->X<-trgsize->X || hit1->X>trgsize->X)
		return(FALSE);
	return(TRUE);
}

inline Bool 	BoxCol::TestFace2(	Coords3D* hitter1,
									Coords3D* hitter2,
									SLong 	hit1axis,
									SLong 	hit2axis,
									SLong	offset,
									SLong 	sizeaxis)
{
	SLong	minside, maxside;

	sizeaxis += TTrgSize;
	sizeaxis *= TSizeMul;

	minside = offset-sizeaxis;
	maxside = offset+sizeaxis;

	if (hit1axis<minside)
		if (hit2axis<minside)
			return(FALSE);
		else
		{
			SLong sfact=((ULong)(hit2axis-minside)<<13)/(ULong)(hit2axis-hit1axis);
			hitter1->X=(((hitter1->X-hitter2->X)*sfact)>>13)+hitter2->X;
			hitter1->Y=(((hitter1->Y-hitter2->Y)*sfact)>>13)+hitter2->Y;
			hitter1->Z=(((hitter1->Z-hitter2->Z)*sfact)>>13)+hitter2->Z;
		}
	elseif (hit1axis>maxside)
		if (hit2axis>maxside)
			return(FALSE);
		else
		{
			SLong sfact=((ULong)(maxside-hit2axis)<<13)/(ULong)(hit1axis-hit2axis);
			hitter1->X=(((hitter1->X-hitter2->X)*sfact)>>13)+hitter2->X;
			hitter1->Y=(((hitter1->Y-hitter2->Y)*sfact)>>13)+hitter2->Y;
			hitter1->Z=(((hitter1->Z-hitter2->Z)*sfact)>>13)+hitter2->Z;
		}
	return(TRUE);
}

Bool	BoxCol::SmallSideTest(SLong	side, SLong	offset, SLong	sizeaxis)
{
	sizeaxis += TTrgSize;
	sizeaxis *= TSizeMul;

	if (	(side < (offset-sizeaxis))
		||	(side > (offset+sizeaxis))	)
		return(TRUE);

	return(FALSE);
}

Bool	BoxCol::TestCol2(SWord	xoff, SWord	yoff, SWord	zoff,
						 UWord	sx, UWord sy, UWord sz	)
{

	Coords3D	tmppos1, tmppos2;

	tmppos1 = *TPos1;
	tmppos2 = *TPos2;

	if (!TestFace2(&tmppos1,&tmppos2,tmppos1.Y,tmppos2.Y,yoff,sy))
		return(FALSE);

	if (!TestFace2(&tmppos1,&tmppos2,tmppos1.X,tmppos2.X,xoff,sx))
		return(FALSE);

	if (!TestFace2(&tmppos1,&tmppos2,tmppos1.Z,tmppos2.Z,zoff,sz))
		return(FALSE);
					  
	if (SmallSideTest(tmppos1.Y,yoff,sy))
		return(FALSE);

	if (SmallSideTest(tmppos1.X,xoff,sx))
		return(FALSE);

		*TPos1 = tmppos1;

	return(TRUE);
}

void	BoxCol::AddEffect(UByte	type, UByte	level, UWord	effno, UWord	randval, UByteP	weapon, SByte grpindex, UWord hitshape)
{
	if (EffectCnt < MaxEffects)
	{
#ifdef _FXDEBUG_
	UWord cw=GETFPCW();
	if (type == FX_VISUAL)
		::AfxTrace("Log Anim: %d\t%s\t%s\n",EffectCnt,FXString[type],AnimString[effno]);
	else
		::AfxTrace("Log Anim: %d\t%s\n",EffectCnt,FXString[type]);
	SETFPCW(cw);

	weHaveFX = true;
#endif
		EffectQueue[EffectCnt].pointindex = pointindex;
		EffectQueue[EffectCnt].hitshape = hitshape;
		EffectQueue[EffectCnt].grpindex = grpindex;
		EffectQueue[EffectCnt].level = level;
		EffectQueue[EffectCnt].type = type;
		EffectQueue[EffectCnt].effectno = effno;
		EffectQueue[EffectCnt].randval = randval;
		EffectQueue[EffectCnt++].weapptr = weapon;
	}
}

#if BOB_LINUX
extern "C" { int bob_acmi_active(void); void bob_acmi_event(unsigned long id, const char* type, const char* text); }
extern "C" void bob_sortie_hit(AirStrucPtr, ItemPtr, int, int);
static void bob_acmi_hit(ItemPtr trg, ItemPtr shooter, int kind, int dmt)
{
	if (trg && trg->Status.size == AirStrucSize) bob_sortie_hit((AirStrucPtr)trg, shooter, kind, dmt);
	if (!bob_acmi_active() || !trg || trg->Status.size != AirStrucSize) return;
	unsigned long at = (unsigned long)((AirStrucPtr)trg)->uniqueID.count, by = 0;
	if (shooter && shooter->Status.size == AirStrucSize) by = (unsigned long)((AirStrucPtr)shooter)->uniqueID.count;
	if (!at) return;
	char txt[48]; snprintf(txt, sizeof txt, "hit by %lx", by);
	bob_acmi_event(at, "Message", txt);
}
#endif
bool bob_fm_fbench_immune(void*);
void	BoxCol::ProcessEffectQueue(ItemPtr	itm)
{
#if BOB_LINUX
	if (EffectCnt && bob_fm_fbench_immune((void*)itm)) EffectCnt = 0;
	if (EffectCnt) bob_acmi_hit(itm, Col_Shooter, bob_col_kind, (int)HitterDamageType);
#endif
	if (EffectCnt)
	{
		UByte		damlevel;
		EffectType	type;
		UWord		val;
		UWord		randomval;
		UByteP		weapptr;
		SByte		grpindex;
		UWord		hitshape;
		WorldStuff*	worldptr = mobileitem::currworld;
		SLong		ecnt = 0;
		HitEffectRecord	hitstruc;

		do
		{
			damlevel = EffectQueue[ecnt].level;
			type = (EffectType) EffectQueue[ecnt].type;
			val = EffectQueue[ecnt].effectno;
			randomval = EffectQueue[ecnt].randval;
			weapptr = EffectQueue[ecnt].weapptr;
			grpindex = EffectQueue[ecnt].grpindex;
			hitshape = EffectQueue[ecnt].hitshape;

			hitstruc.val = EffectQueue[ecnt].effectno;
			hitstruc.randval = EffectQueue[ecnt].randval;
			hitstruc.weapptr = EffectQueue[ecnt].weapptr;
			hitstruc.groupindex = EffectQueue[ecnt].grpindex;

#ifdef _FXDEBUG_
	UWord cw=GETFPCW();
	::AfxTrace("Do Anim: %d\t%s\n",ecnt,FXString[type]);
	SETFPCW(cw);
#endif
			switch (type)
			{
				case FX_STOMP:
				{
					Land_Scape.StompImageMap(val,randomval);
					break;
				}

				case FX_SFX:
				{
					val += Math_Lib.rnd(randomval);
					_Miles.PlayOnce((FileNum) val,itm);
					break;
				}

				case FX_VISUAL:
				{
					SLong	pindex = EffectQueue[ecnt].pointindex;
					if (pindex > -1)
						colpos_impact = colpos_list[pindex];

					Trans_Obj.ExecuteAnimation(itm,Col_Shooter,hitshape,colpos_impact,*worldptr,val,randomval,weapptr,colpos_hititem,colpos_hitgrp,HitterStrength,grpindex);
					break;
				}

				case FX_RADIO:
					_DamageChat.ExecuteRadio(itm,Col_Shooter,hitstruc);
					break;
			}

			ecnt++;
		}while (ecnt < EffectCnt);

		EffectCnt = 0;
	}
}

void	BoxCol::ResetCollisionStuff()
{
	if (!withinColTest)
	{
		Col_GroupElement = -1;
		Col_GroupSdptr = NULL;
		Col_AnimPtr = ANIM_NULL;
		Col_AnimPrevPtr = ANIM_NULL;
		Col_AnimNextPtr = ANIM_NULL;
		Col_GroupPrev = NULL;
		Col_GroupNext = NULL;
		Col_Hitter = NULL;
		Col_Shooter = NULL;
		Col_ExplodeIt = FALSE;

		pointindex = -1;
	}
	
	HitterStrength = 0;
	HitterDamageType = DMT_SHOCKWAVE;
}

void	BoxCol::BashHitter(	MobileItemPtr 	trg,
							ItemPtr  		hitter,
							Coords3D& 		hitpos,
							int 			eltnum,
							Coords3D&		grppos,
							UWord			hitShape	)
{
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(hitShape);
	if (sdptr->RealDamageStrength)
	{
		COORDS3D	coords;
		COORDS3D	offset;
		COORDS3D	PushedOffset;			
		SLong		dx, dy, dz;
		SLong		range;
		SLong		useLauncher;
		SLong		hitterSize;
		SLong		mainDist;

		if (!hitwire)
		{
			float	h_vx, h_vy, h_vz;
			float	d_vx, d_vy, d_vz;
			bool	hitMobile;

			if (hitter->Status.size >= MOBILESIZE)
			{
				MobileItemPtr	theHitter = MobileItemPtr(hitter);
				h_vx = theHitter->vel_x;
				h_vy = theHitter->vel_y;
				h_vz = theHitter->vel_z;

				hitMobile = true;
			}
			else
			{
				h_vx = h_vy = h_vz = 0.f;
				hitMobile = false;
			}

			d_vx = float(trg->vel_x) - h_vx;
			d_vy = float(trg->vel_y) - h_vy;
			d_vz = float(trg->vel_z) - h_vz;

			const float bouncevel = 150000.f;
			float	impact = d_vx*d_vx + d_vy*d_vy + d_vz*d_vz;
			if (impact >= (bouncevel*bouncevel))
			{
				if ((trg == Persons2::PlayerSeenAC) && !_Replay.Playback)
				{
					_DPlay.CheckSeen();
					_DPlay.AddDeltas(Persons2::PlayerSeenAC,FALSE,0);
				}

				WorldStuff	*worldP = mobileitem::currworld;

				Squad_Diary.UpdatePlayerLog(EFS_ACLOST);

				Trans_Obj.KillLauncher(trg,hitter,*worldP,-1,&hitpos,TRUE);
				Trans_Obj.KillLauncher(hitter,trg,*worldP,eltnum,&hitpos,TRUE);

				if (sdptr->Type.StopDead)					
				{
					trg->vel_ = trg->vel_x = trg->vel_y = trg->vel_z = 0;
					trg->movecode = AUTO_NOPPILOT;
				}

				Trans_Obj.LaunchExplodePuff(trg,500,DRTSML,450,*worldP);

				if ((trg == Persons2::PlayerSeenAC) && !_Replay.Playback)
				{
					_DPlay.AddDeltas(Persons2::PlayerSeenAC,TRUE,0);
					_DPlay.BackupSeen();
				}
			}
			else
			{
				ULong	damage = fastMath.DoubleToULong(double((impact * float(BS_DEAD))/(bouncevel*bouncevel)));

				DoImpactDamage(trg,hitter,damage,hitpos);

				if (hitMobile)
				{
					if ((trg == Persons2::PlayerSeenAC) && !_Replay.Playback)
					{
						_DPlay.CheckSeen();
						_DPlay.AddDeltas(Persons2::PlayerSeenAC,FALSE,0);
					}

					AirStrucPtr	trgac = AirStrucPtr(trg);
					MobileItem* hitac = (MobileItem*)hitter;

 					_Miles.PlaySample(FIL_SFX_DEBRIS_THUD1, trgac);

					trgac->vel_x = 2 * hitac->vel_x - trg->vel_x;
					trgac->vel_y = 2 * hitac->vel_y - trg->vel_y;
					trgac->vel_z = 2 * hitac->vel_z - trg->vel_z;

					trgac->fly.pModel->Vel.x = 0.0001 * trgac->vel_x;
					trgac->fly.pModel->Vel.y = 0.0001 * trgac->vel_y;
					trgac->fly.pModel->Vel.z = 0.0001 * trgac->vel_z;

					float hvel = fastMath.FastInvSqrt(float(trgac->vel_x)*float(trgac->vel_x) + float(trgac->vel_y)*float(trgac->vel_y) + float(trgac->vel_z)*float(trgac->vel_z));
					trgac->fly.pModel->Ori.z.x = float(trgac->vel_x) * hvel;
					trgac->fly.pModel->Ori.z.y = float(trgac->vel_y) * hvel;
					trgac->fly.pModel->Ori.z.z = float(trgac->vel_z) * hvel;

					if ((trg == Persons2::PlayerSeenAC) && !_Replay.Playback)
					{
						_DPlay.AddDeltas(Persons2::PlayerSeenAC,TRUE,0);
						_DPlay.BackupSeen();
					}
				}
				else
				{
					if (impact > (30000.f*30000.f))
						Trans_Obj.LaunchExplodePuff(trg,500,DRTSML,450,*mobileitem::currworld);

 					_Miles.PlaySample(FIL_SFX_DEBRIS_THUD1, trg);

					if ((trg == Persons2::PlayerSeenAC) && !_Replay.Playback)
					{
						_DPlay.CheckSeen();
						_DPlay.AddDeltas(Persons2::PlayerSeenAC,FALSE,0);
					}

					AirStrucPtr	you_ac = AirStrucPtr(trg);

					you_ac->fly.pModel->Speed *= -0.5;
					you_ac->fly.pModel->Vel.x *= -0.5;
					you_ac->fly.pModel->Vel.y *= -0.5;
					you_ac->fly.pModel->Vel.z *= -0.5;

					you_ac->vel_  /= 2;
					you_ac->vel_x /= -2;
					you_ac->vel_y /= -2;
					you_ac->vel_z /= -2;

					if ((trg == Persons2::PlayerSeenAC) && !_Replay.Playback)
					{
						_DPlay.AddDeltas(Persons2::PlayerSeenAC,TRUE,0);
						_DPlay.BackupSeen();
					}
				}
			}
		}
		else
			DoHitWire(trg,hitter,hitpos);

	}
}

ItemPtr BoxCol::SpecificCollision(MobileItemPtr hitter,ItemPtr trg)
{
	withinColTest = true;
	if (trg)
	{
		if (hitter->Status.size == TRANSIENTSIZE)
		{
			TransientItemPtr	tmpitm = (TransientItemPtr) hitter;
			if (!tmpitm->CollTestEnabled)
			{
				withinColTest = false;
				return(NULL);
			}

			Col_Shooter = tmpitm->Launcher, bob_col_kind = 1;
		}
		else
			Col_Shooter = hitter, bob_col_kind = 2;

		Coords3D	hitpos;
		int			eltnum;

		n++;
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(hitter->shape);
		if (sdptr->AnimDataSize == MISSILEANIM)
		{
			MissileAnimData*	adptr = (MissileAnimData*) hitter->Anim;
			if (adptr->hitstrength)
			{

				SLong	blastsize = (16000 * adptr->hitstrength)>>6;
				if (blastsize)
				{
					SLong	newstrength = adptr->hitstrength;

					if (adptr->frameno > 2)
					{
						newstrength *= 3;
						newstrength >>= 2;

						SLong	falloffsize = blastsize / 2;
						SLong	blasttime = adptr->frameno;

						newstrength -= (blasttime * adptr->hitstrength)/50;

						falloffsize *= blasttime;
						falloffsize /= 50;

						blastsize += falloffsize;
					}

					if (newstrength > 31)	newstrength = 31;
					else
						if (newstrength < 0)	newstrength = 0;

					HitterStrength = newstrength;
					StaticHitterSize = blastsize >> 4;
				}
				else
					HitterStrength = 0;
			}
			else
			{
				StaticHitterSize = (sdptr->sx+sdptr->sy)>>1;			
				HitterStrength = SHAPESTUFF.GetShapeDamageStrength(hitter->shape);
			}
		}															
		else														
		{															
			StaticHitterSize = (sdptr->sx+sdptr->sy)>>1;			
			HitterStrength = SHAPESTUFF.GetShapeDamageStrength(hitter->shape);
		}												

		if (HitterStrength)
		{
			HitterDamageType = SHAPESTUFF.GetShapeDamageType(hitter->shape);
			Col_Hitter = hitter;
			Col_GroupElement = -1;			
			if (HitterDamageType == DMT_EXPLOSION)
				Col_ExplodeIt = TRUE;
			else
				Col_ExplodeIt = FALSE;

			if (	(trg != Manual_Pilot.ControlledAC2)
				|| Save_Data.gamedifficulty[GD_VULNERABLE])
			{
				StaticTrgSdptr=SHAPESTUFF.GetShapePtr(trg->shape);

				if (trg->Status.size != AirStrucSize || ((AirStrucPtr)trg)->movecode != AUTO_RESURRECT )
					if (trg!=hitter && trg->Status.size!=TRANSIENTSIZE)
						if (GroupColSpecific(hitter,trg,hitpos,eltnum))
						{
							ProcessEffectQueue(trg);

							withinColTest = false;
							return(trg);
						}
			}
		}
	}

	withinColTest = false;
	return(NULL);
}

Bool	BoxCol::DetailedTest()
{

	return(TestCol(TPos1,TPos2,LastTSize));
}

Bool BoxCol::GroupColSpecific(MobileItemPtr hitter,ItemPtr trg,Coords3D& hitpos,int& eltnum)
{
	Col_GroupPtr = NULL;
	Col_GroupElement = -1;
	colpos_hititem = hitter->World;								
	eltnum=-1;													
	if (SHAPESTUFF.GetShapeScale(StaticTrgSdptr)==SHP_GRP)		
	{
		UByte 			*iptr = (UByte *)StaticTrgSdptr + StaticTrgSdptr->liveshpref;
		int				groupindex = -1;
		MinAnimData*	mad = (MinAnimData*) trg->Anim;
		Coords3D		centrepoint=trg->World;
		ShapeNum		newshape;
		SLong			ex,ey,ez;
		UByteP			PrevIptr;
		RotItemPtr		TmpItmPtr = new rotitem;
		SLong			yDelta;									
		animptr			tmpanim;								
		Coords3D		testpos;								
		animptr			Tmp_AnimNextPtr = trg->Anim;

		TmpItmPtr->World = trg->World;
		TmpItmPtr->Anim = trg->Anim;
		TmpItmPtr->shape = trg->shape;

		TmpItmPtr->roll = ANGLES_0Deg;
		TmpItmPtr->pitch = ANGLES_0Deg;

		Col_AnimPtr = trg->Anim;
		Col_AnimPrevPtr = trg->Anim;
		Col_AnimNextPtr = trg->Anim;
		Col_TokenDepAnim = trg->Anim;
		Col_TokenDepAnim = (UByteP)NULL;

		Col_GroupPtr = iptr;
		Col_GroupNext = NULL;
		Col_GroupPrev = NULL;
		Col_AnimPrevPtr = (UByteP)NULL;
		Col_AnimNextPtr = (UByteP)NULL;
		Col_GroupSdptr = (UByteP) StaticTrgSdptr;				

		while(SHAPE.GetGroupElement(iptr,newshape,ex,ey,ez,0,&PrevIptr,(SWordP)&TmpItmPtr->hdg,&Col_GroupNext))
		{
			groupindex++;											
			mad = (MinAnimData*) Tmp_AnimNextPtr;
			Col_AnimPtr = &Tmp_AnimNextPtr;
			Tmp_AnimNextPtr += SHAPE.GetElementAnimOffset(newshape);
			Col_AnimNextPtr = &Tmp_AnimNextPtr;
			if ((mad->itemstate != DEAD) && (mad->IsInvisible == 0))
			{
				StaticTrgSdptr = SHAPESTUFF.GetShapePtr(newshape);

				testpos.X = ex+centrepoint.X;					
				testpos.Y = ey+centrepoint.Y;					
				testpos.Z = ez+centrepoint.Z;					

				tmpanim = Col_AnimPtr;

				yDelta = SHAPE.GetElementYDelta(newshape,tmpanim,testpos,centrepoint.Y);
				yDelta <<= 4;

				TmpItmPtr->World = testpos;						
				TmpItmPtr->World.Y += yDelta;					
				TmpItmPtr->shape=newshape;

				Col_GroupElement = groupindex;					
				Bool hit=TestCol(hitter,TmpItmPtr,trg,hitpos,NULL,FALSE);
				if (hit)
				{
					Col_HitShape = newshape;

					TmpItmPtr->Anim = ANIM_NULL;
					delete TmpItmPtr;
					eltnum=groupindex;
					return(TRUE);
				}
			}
			Col_AnimPrevPtr = (UByteP) mad;							
			Col_GroupPrev = PrevIptr;
			Col_GroupPtr = iptr;
		}
		TmpItmPtr->Anim = ANIM_NULL;
		delete TmpItmPtr;
		return(FALSE);
	}
	else
	{
		Col_AnimPtr = trg->Anim;				 
		MinAnimData*	mad = (MinAnimData*) Col_AnimPtr;
		if ((mad->itemstate != DEAD) && (mad->IsInvisible==0))
		{
			if (TestCol(hitter,trg,trg,hitpos,NULL,FALSE))
				return(TRUE);
			else
				return(FALSE);
		}
		else
			return(FALSE);
	}
}

Bool	BoxCol::DoCollision(Coords3D& hitpos, Coords3D& hit2, Coords3D& tsize, ItemPtr trgTest, ItemPtr trgReal, MobileItem* hitter, SLong	sizemul)
{
	Bool retval;

	SHAPE.SetGroupDamage(Col_GroupElement,Col_GroupPrev,Col_GroupNext,Col_AnimPrevPtr,Col_AnimNextPtr,Col_TokenDepAnim);

	if (!_Replay.Playback && !_Replay.Record)
	{
		pointindex++;
		if (pointindex == MaxEffects)
			pointindex = 0;
	}
	else
		pointindex = -1;
								
	if (StaticTrgSdptr->CollisionOffset)
	{
		TPos1 = &hitpos;
		TPos2 = &hit2;
		LastTSize = &tsize;

		retval=SHAPE.TestHitBoxes(trgReal,trgTest->shape,Col_AnimPtr,(UByteP)StaticTrgSdptr);
	}
	else
		retval=TestCol(&hitpos,&hit2,&tsize);

	if (retval)
	{

		SHAPE.FixUpColLog();
		if (trgTest->Status.size>=ROTATEDSIZE)
		{
#ifdef	_BOMBTRACE_
			if (trgTest->Status.size == AIRSTRUCSIZE)
			{
				UWord	cw=GETFPCW();
				::AfxTrace("Hit:  T: %d  S: %d   R: %d\n",HitterDamageType,HitterStrength,StaticHitterSize*16);
				SETFPCW(cw);
			}
#endif
			RotItemPtr	trg2=*trgTest;		  
			if (trg2->hdg || trg2->pitch || trg2->roll)
			{
				if (!matrixset)
				{
					ANGLES		hdgflip,pitchflip,rollflip;
					hdgflip = ANGLES_0Deg-trg2->hdg;
					pitchflip = ANGLES_0Deg-trg2->pitch;
					rollflip = ANGLES_0Deg-trg2->roll;
					_matrix.inverse(hdgflip,
									pitchflip,
									rollflip,
									&frame1inverse_matrix);
					matrixset = TRUE;
				}									
				int scalefactor;
				scalefactor =16+ _matrix.transform(&frame1inverse_matrix,hitpos.X,hitpos.Y,hitpos.Z);

				hitpos.X>>=scalefactor;
				hitpos.Y>>=scalefactor;
				hitpos.Z>>=scalefactor;
			}

			if (sizemul > 16)
			{
				SLong	divvy = sizemul;

				sizemul -= 16;
				sizemul <<= 8;
				sizemul /= divvy;

				hitpos.X *= sizemul;
				hitpos.Y *= sizemul;
				hitpos.Z *= sizemul;

				hitpos.X >>= 8;
				hitpos.Y >>= 8;
				hitpos.Z >>= 8;
			}
		}
		hitpos.X+=trgTest->World.X;
		hitpos.Y+=trgTest->World.Y;
		hitpos.Z+=trgTest->World.Z;

		colpos_impact = hitpos;
		if (pointindex > -1)
			colpos_list[pointindex] = colpos_impact;
		ShoveX = 0;
		ShoveY = 0;
		ShoveZ = 0;
	}
	else
	{
		if (	!_Replay.Playback
			&&	!_Replay.Record
			&&	(pointindex > -1)	)
			pointindex--;

		if (	(trgReal->Status.size == AirStrucSize)
			&&	(hitter->Status.size == TransientSize)
			&&	(HitterDamageType != DMT_SHOCKWAVE)		)
		{
			if (_Replay.Record || _DPlay.Implemented)
			{

				if (trgReal!=Persons2::PlayerSeenAC
				&&	!trgReal->uniqueID.commsmove)
				{

					if ((AirStrucPtr)(((TransientItemPtr)hitter)->Launcher)==Persons2::PlayerSeenAC)
					{

						if (AirStrucPtr(trgReal)->ai.unfriendly==Persons2::PlayerSeenAC)
							INT3;

						if (AirStrucPtr(trgReal)->ai.unfriendly!=Persons2::PlayerGhostAC)
						{
							_DPlay.NewNearMiss(AirStrucPtr(trgReal),(AirStrucPtr)((TransientItemPtr)hitter)->Launcher);
						}
#if defined(BOB_LINUX)
						else
						{
							extern bool bdg_gdef_route();
							if (!_DPlay.Implemented && bdg_gdef_route())
								_DPlay.NewNearMiss(AirStrucPtr(trgReal),(AirStrucPtr)((TransientItemPtr)hitter)->Launcher);
						}
#endif
					}
					else
					{
						
						if (((TransientItemPtr)hitter)->CollTestEnabled)
						{
							Art_Int.PersonalThreat(AirStrucPtr(trgReal),(AirStrucPtr)((TransientItemPtr)hitter)->Launcher);
						}
					}
				}
			}
			else
			{
				if (!_Replay.Playback)
				{

					Art_Int.PersonalThreat(AirStrucPtr(trgReal),(AirStrucPtr)((TransientItemPtr)hitter)->Launcher);
				}
				else if ((AirStrucPtr)(((TransientItemPtr)hitter)->Launcher)!=Persons2::PlayerSeenAC)
				{

					Art_Int.PersonalThreat(AirStrucPtr(trgReal),(AirStrucPtr)((TransientItemPtr)hitter)->Launcher);
				}
			}
		}
	}

	return(retval);
}

void	WorldStuff::ClearWorld()
{
	_Replay.RemoveAllTransients(TRUE);
	Trans_Obj.DeleteAll();

	for (int sn=SECTOR_MAXNUM-1;sn>=0;sn--)
	{
		ItemPtr	  next=sectorlist[sn];
#ifndef NDEBUG
		int	counter=512;
		while (next && counter--)
			next=next->Next;
		next=sectorlist[sn];
#endif
		sectorlist[sn]=NULL; 


		while (next)
		{
			ItemBasePtr curr=next;
			next=next->Next;
			delete curr;
		}
	}
	for (int pi=0;pi<PITEMTABLESIZE;pi++)
		pItem[pi]=0;
}

ItemPtr BoxCol::NineSectorColPiloted(MobileItemPtr hitter)
{
#ifdef	_FXDEBUG_
	weHaveFX = false;
#endif
	notAirborne = false;

	withinColTest = true;
	if (Save_Data.gamedifficulty[GD_VULNERABLE])
	{
		if (hitter->Status.size == TRANSIENTSIZE)	
		{
			TransientItemPtr	tmpitm = (TransientItemPtr) hitter;

			if (!tmpitm->CollTestEnabled)
			{
				withinColTest = false;
				return(NULL);
			}

			Col_Shooter = tmpitm->Launcher, bob_col_kind = 1;
		}
		else
			Col_Shooter = hitter, bob_col_kind = 2;

		if (Col_Shooter != Persons2::PlayerSeenAC)
		{
			n++;

			ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(hitter->shape);

			if (sdptr->Type.hasWire)
				aggressoriswire = true;
			else
				aggressoriswire = false;

			StaticHitterSize = (sdptr->sx+sdptr->sy)>>1;
			HitterStrength = SHAPESTUFF.GetShapeDamageStrength(hitter->shape);
			noGuns = 1;									

			if (HitterStrength)
			{
				ItemPtr trg;

				HitterDamageType = SHAPESTUFF.GetShapeDamageType(hitter->shape);
				Col_Hitter = hitter;			
				Col_GroupElement = -1;			
				if (HitterDamageType == DMT_EXPLOSION)
					Col_ExplodeIt = TRUE;
				else
					Col_ExplodeIt = FALSE;

				trg=SectorColPiloted(hitter,Persons2::PlayerSeenAC,TRUE);
				if (trg)
				{
					ProcessEffectQueue(trg);

					withinColTest = false;
					return(trg);
				}
			}
		}
	}

	withinColTest = false;
	return(NULL);
}

ItemPtr BoxCol::SectorColPiloted(	MobileItemPtr hitter,
									ItemPtr trg,
									Bool hittersector	)
{

			int			eltnum = -1;
			Coords3D	hitpos;
			StaticTrgSdptr=SHAPESTUFF.GetShapePtr(trg->shape);
	 		if (((AirStrucPtr)trg)->movecode != AUTO_RESURRECT)
				if (GroupCol(hitter,trg,hitpos,eltnum,NULL,FALSE))
				{
					if (hitwire)
						BashHitter((mobileitem*)trg,hitter,hitpos,eltnum,colpos_hitgrp,Col_HitShape);
					return(trg);
				}
	return(NULL);
}

ItemPtr BoxCol::NineSectorColThisPiloted(MobileItemPtr hitter)
{
#ifdef	_FXDEBUG_
	weHaveFX = false;
#endif

	withinColTest = true;
	notAirborne = false;

	Col_Shooter = hitter, bob_col_kind = 2;

	n++;
	UWord	sector_x,
			sector_y;

	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(hitter->shape);
	
	StaticHitterSize = (sdptr->sx+sdptr->sy)>>1;
	HitterStrength = SHAPESTUFF.GetShapeDamageStrength(hitter->shape);
	noGuns = 1;								

	aggressoriswire = false;

	if (HitterStrength)
	{
		int			eltnum;
		Coords3D	hitpos;

		hitter->currworld->getsectornos(hitter,sector_x,sector_y);
		int	currentsector = hitter->currworld->GetSector(hitter);
		ItemPtr trg;
		sector_x--;
		sector_y--;

		HitterDamageType = SHAPESTUFF.GetShapeDamageType(hitter->shape);
		Col_Hitter = hitter;
		Col_GroupElement = -1;
		if (HitterDamageType == DMT_EXPLOSION)
			Col_ExplodeIt = TRUE;
		else
			Col_ExplodeIt = FALSE;

		for (int i=11;i>0;i--,sector_x++,sector_y-=3)
			for (;i&3;i--,sector_y++)
		{
			Bool hittersector;
			int	thissector=hitter->currworld->makeindex(sector_x,sector_y);
			hittersector=(thissector==currentsector)?TRUE:FALSE;
			trg=hitter->currworld->getfirstitem(thissector);
			trg=SectorCol(hitter,trg,hitpos,eltnum,hittersector,NULL,TRUE);
			if (trg)
			{
#if BOB_LINUX
				if (getenv("BOB_TRACE_FRIENDCOLL"))
					fprintf(stderr, "[friendcoll] uid=0x%x COLLIDED with uid=0x%x (size %d)\n", (unsigned)hitter->uniqueID.count,
					        (unsigned)trg->uniqueID.count, (int)trg->Status.size);
#endif
				ProcessEffectQueue(trg);
				BashHitter(hitter,trg,hitpos,eltnum,colpos_hitgrp,Col_HitShape);

				withinColTest = false;
				return(trg);
			}
		}
	}

	withinColTest = false;
	return(NULL);
}

void	BoxCol::BounceOrExplode(	MobileItemPtr 	trg,
									ItemPtr  		hitter,
									int				eltnum,
									Coords3D& 		hitpos,
									UByteP			tmpsdptr	)
{
	ShapeDescPtr	sdptr = (ShapeDescPtr)tmpsdptr;
	Bool			noExplode = TRUE;
	AirStrucPtr		you_ac = (AirStrucPtr) trg;

	if ((you_ac == Persons2::PlayerSeenAC) && !_Replay.Playback)
	{
		_DPlay.CheckSeen();
		_DPlay.AddDeltas(Persons2::PlayerSeenAC,FALSE,0);
	}

	if (trg->vel_ > MPH15)
	{
		WorldStuff	*worldP = mobileitem::currworld;

		Squad_Diary.UpdatePlayerLog(EFS_ACLOST);

		Trans_Obj.KillLauncher(trg,hitter,*worldP,-1,&hitpos,TRUE);
		Trans_Obj.KillLauncher(hitter,trg,*worldP,eltnum,&hitpos,TRUE);
		noExplode = FALSE;
	}

	if (sdptr->Type.StopDead)					
	{											
		if (!noExplode)
		{
			you_ac->vel_ = 0;
			you_ac->vel_y= 0;
			you_ac->vel_x= 0;
			you_ac->vel_z= 0;
			you_ac->movecode = AUTO_NOPPILOT;
		}
		else
		{
			you_ac->fly.pModel->Speed *= -0.5;
			you_ac->fly.pModel->Vel.x *= -0.5;
			you_ac->fly.pModel->Vel.y *= -0.5;
			you_ac->fly.pModel->Vel.z *= -0.5;

			you_ac->vel_  /= -2;
			you_ac->vel_x /= -2;
			you_ac->vel_y /= -2;
			you_ac->vel_z /= -2;
		}
	}
	else
	{
		you_ac->fly.pModel->Speed *= 0.5;
		you_ac->fly.pModel->Vel.x *= 0.5;
		you_ac->fly.pModel->Vel.y *= 0.5;
		you_ac->fly.pModel->Vel.z *= 0.5;

		you_ac->vel_  /= 2;
		you_ac->vel_x /= 2;
		you_ac->vel_y /= 2;
		you_ac->vel_z /= 2;

		if (noExplode)
		{
			if (hitter->Status.size >= MOBILESIZE)
			{






			}
		}
	}

	if ((you_ac == Persons2::PlayerSeenAC) && !_Replay.Playback)
	{
		_DPlay.AddDeltas(Persons2::PlayerSeenAC,TRUE,0);
		_DPlay.BackupSeen();
	}

}

void*	BoxCol::HitAdptr()
{
	return (void*)Col_AnimPtr;
}

Bool	BoxCol::TestWireGroup(MobileItemPtr hitter,ItemPtr trg,Coords3D& hitpos,int& eltnum)
{
	int				groupindex = -1;
	MinAnimData*	mad = (MinAnimData*) trg->Anim;
	Coords3D		centrepoint=trg->World;
	ShapeNum		newshape;
	SLong			ex,ey,ez;
	UByteP			PrevIptr;
	RotItemPtr		TmpItmPtr = new rotitem;
	SLong			yDelta;	
	animptr			tmpanim;
	Coords3D		testpos;
	ULong			tokenoffset;
	animptr			Tmp_AnimNextPtr = trg->Anim;

	Col_AnimPtr = trg->Anim;
	Col_AnimNextPtr = trg->Anim;
	Col_AnimPrevPtr = trg->Anim;
	Col_TokenDepAnim = trg->Anim;
	Col_TokenDepAnim = (UByteP)NULL;

	TmpItmPtr->World = trg->World;
	TmpItmPtr->Anim = trg->Anim;
	TmpItmPtr->shape = trg->shape;

	TmpItmPtr->roll = ANGLES_0Deg;
	TmpItmPtr->pitch = ANGLES_0Deg;

	Col_GroupPrev = NULL;
	Col_AnimPrevPtr = (UByteP)NULL;				
	Col_AnimNextPtr = (UByteP)NULL;				
	Col_GroupSdptr = (UByteP) StaticTrgSdptr;	

	UByte *iptr = (UByte *)StaticTrgSdptr + StaticTrgSdptr->liveshpref;

	while(SHAPE.GetGroupElementToken(iptr,newshape,ex,ey,ez,0,&PrevIptr,(SWordP)&TmpItmPtr->hdg,tokenoffset,Col_GroupNext))
	{
		groupindex++;											

		mad = (MinAnimData*) Tmp_AnimNextPtr;
		Col_AnimPtr = &Tmp_AnimNextPtr;
		Tmp_AnimNextPtr += SHAPE.GetElementAnimOffset(newshape);
		Col_AnimNextPtr = &Tmp_AnimNextPtr;
		if (	(mad->itemstate != DEAD)
			&&	((mad->IsBullied + mad->IsInvisible)==0)	)
		{
			Col_GroupElement = groupindex;			
			StaticTrgSdptr = SHAPESTUFF.GetShapePtr(newshape);

			testpos.X = ex+centrepoint.X;
			testpos.Y = ey+centrepoint.Y;
			testpos.Z = ez+centrepoint.Z;

			tmpanim = Col_AnimPtr;
							
			yDelta = SHAPE.GetElementYDelta(newshape,tmpanim,testpos,centrepoint.Y);
			yDelta <<= 4;

			TmpItmPtr->World = testpos;
			TmpItmPtr->World.Y += yDelta;
			TmpItmPtr->shape=newshape;

			Bool hit=TestCol(hitter,TmpItmPtr,trg,hitpos,NULL,TRUE);
			if (hit)
			{
				Col_HitShape = newshape;					

				TmpItmPtr->Anim = ANIM_NULL;				
				delete TmpItmPtr;
				eltnum=groupindex;
				return(TRUE);
			}
			else
			{
				if (hitter->World.Y < testpos.Y)
				{
					hit = TestWire(hitter,TmpItmPtr,trg,hitpos);
					if (hit)
					{
						Col_HitShape = newshape;					

						TmpItmPtr->Anim = ANIM_NULL;				
						delete TmpItmPtr;
						eltnum=groupindex;
						return(TRUE);
					}
				}
			}
		}
		Col_AnimPrevPtr = (UByteP) mad;							
		Col_GroupPrev = PrevIptr;
	}
	TmpItmPtr->Anim = ANIM_NULL;
	delete TmpItmPtr;
	return(FALSE);
}

Bool	BoxCol::TestWire(MobileItemPtr 	hitter,
						ItemPtr 		trgTest,
						ItemPtr 		trgReal,
						Coords3D& 		hitpos	)
{
	Coords3D hit2;
	int i;
	int	sizemul = 16;											

	i=hitter->vel_x;
	i-=i>>3;													
	i>>=ONEFRSHIFT;
	hit2.X=(hitpos.X=hitter->World.X-trgTest->World.X)+i;		
	i=hitter->vel_y;
	i-=i>>3;													
	i>>=ONEFRSHIFT;
	hit2.Y=(hitpos.Y=hitter->World.Y-trgTest->World.Y)+i;		
	i=hitter->vel_z;
	i-=i>>3;
	i>>=ONEFRSHIFT;
	hit2.Z=(hitpos.Z=hitter->World.Z-trgTest->World.Z)+i;

	if (aggressoriswire)
	{
		MobileItemPtr trg2=*trgTest;
		i=trg2->vel_x;
		i-=i>>3;
		i>>=ONEFRSHIFT;
		hit2.X-=i;
		i=trg2->vel_y;
		i-=i>>3;
		i>>=ONEFRSHIFT;
		hit2.Y-=i;
		i=trg2->vel_z;
		i-=i>>3;
		i>>=ONEFRSHIFT;
		hit2.Z-=i;
	}

	Coords3D tsize;
{
	SLong	side=StaticHitterSize*sizemul;

	int sl2=-side;
	if (	(hitpos.X<sl2 && hit2.X<sl2)
		||	(hitpos.Z<sl2 && hit2.Z<sl2)
		||	(hitpos.X>side && hit2.X>side)
		||	(hitpos.Z>side && hit2.Z>side)	)
		return(FALSE);
}

	colpos_hitgrp = trgTest->World;

	hitpos.X+=trgTest->World.X;
	hitpos.Y+=trgTest->World.Y;
	hitpos.Z+=trgTest->World.Z;

	matrixset = FALSE;
	pointindex = -1;

	EffectCnt = 0;
#ifdef	_FXDEBUG_
	if (weHaveFX)
		INT3;
#endif

	hitwire = true;

	return (TRUE);
}

ItemPtr BoxCol::NineSectorColAircraft(MobileItemPtr hitter)
{
#ifdef	_FXDEBUG_
	weHaveFX = false;
#endif

	SLong	hitTime=0;

	notAirborne = false;
	withinColTest = true;
	if (hitter->Status.size == TRANSIENTSIZE)
	{
		TransientItemPtr	tmpitm = (TransientItemPtr) hitter;
		hitTime = tmpitm->LaunchTime;
		if (!tmpitm->CollTestEnabled)
		{
			withinColTest = false;
			return(NULL);
		}

		Col_Shooter = tmpitm->Launcher, bob_col_kind = 1;
	}
	else
		Col_Shooter = hitter, bob_col_kind = 2;

	n++;
	UWord	sector_x,
			sector_y;
	TransientItem*	lastbullet = NULL;
 	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(hitter->shape);

	if (sdptr->Type.hasWire)
		aggressoriswire = true;							
	else
		aggressoriswire = false;

	if (StaticWeapon(hitter,hitTime,lastbullet))
	{
		StaticHitterSize = StaticHitterSizeSingle = (sdptr->sx+sdptr->sy)>>1;
		HitterStrength = SHAPESTUFF.GetShapeDamageStrength(hitter->shape);
		noGuns = 1;								
	}										

	if (HitterStrength)				
	{
		Coords3D hitpos;
		int		 eltnum;

		Bool	isPlayer = FALSE;

		if (	(Col_Shooter == Persons2::PlayerSeenAC)	
			||	(Col_Shooter == Persons2::PlayerGhostAC)	)
			isPlayer = TRUE;

		hitter->currworld->getsectornos(hitter,sector_x,sector_y);
		int	currentsector = hitter->currworld->GetSector(hitter);
		ItemPtr trg;
		sector_x--;
		sector_y--;

		Col_Hitter = hitter;					
		Col_GroupElement = -1;					
		if (HitterDamageType == DMT_EXPLOSION)
			Col_ExplodeIt = TRUE;
		else
			Col_ExplodeIt = FALSE;

		for (int i=11;i>0;i--,sector_x++,sector_y-=3)
			for (;i&3;i--,sector_y++)
		{
			Bool hittersector;
			int	thissector=hitter->currworld->makeindex(sector_x,sector_y);
			hittersector=(thissector==currentsector)?TRUE:FALSE;
			trg=hitter->currworld->getfirstitem(thissector);
			trg=SectorColAircraft(hitter,trg,hitpos,eltnum,hittersector,lastbullet,isPlayer);
			if (trg)
			{
				ProcessEffectQueue(trg);
				if (hitwire)
					BashHitter((mobileitem*)trg,hitter,hitpos,eltnum,colpos_hitgrp,Col_HitShape);

				withinColTest = false;
				return(trg);
			}
		}
	}

	withinColTest = false;
	return(NULL);
}

ItemPtr BoxCol::SectorColAircraft(	MobileItemPtr hitter,
									ItemPtr trg,
									Coords3D& hitpos,
									int& eltnum,
									Bool hittersector,
									TransientItem* lastbullet,
									Bool			isPlayer	)
{
	while (trg)
	{
		if (trg->Status.size == AirStrucSize)
		{
			if ((trg != Manual_Pilot.ControlledAC2) || Save_Data.gamedifficulty[GD_VULNERABLE])
			{
				StaticTrgSdptr=SHAPESTUFF.GetShapePtr(trg->shape);
 				if (hittersector || SHAPESTUFF.GetShapeScale(StaticTrgSdptr)==SHP_GRP)
					if (((AirStrucPtr)trg)->movecode != AUTO_RESURRECT)
						if (trg!=hitter && trg != Col_Shooter)
							if (GroupCol(hitter,trg,hitpos,eltnum,lastbullet,isPlayer)) 
								return(trg);
			}
		}
		trg=trg->Next;
	}
	return(NULL);
}

bool	BoxCol::StaticWeapon(const ItemPtr	hitter, SLong& hitTime, TransientItemPtr&	lastBullet)
{
	HitterDamageType = SHAPESTUFF.GetShapeDamageType(hitter->shape);

	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(hitter->shape);
	if (sdptr->AnimDataSize == MISSILEANIM)
	{
		MissileAnimData*	adptr = (MissileAnimData*) hitter->Anim;
		if (adptr->hitstrength)
		{

			SLong	impactStrength = adptr->hitstrength;

			SLong	impactZone = (impactStrength * IMPACT_CM_RADIUS_2000LB)/64;
			SLong	blastSize = SHOCKWAVE_CM_RADIUS_100LB;

			if (impactStrength > 3)
				blastSize += ((impactStrength-3)*(SHOCKWAVE_CM_RADIUS_2000LB-SHOCKWAVE_CM_RADIUS_100LB))/(64-3);

			blastSize -= impactZone;
			if (blastSize > 0)
			{
#ifdef	_BOMBTRACE_
	UWord	cw=GETFPCW();
	::AfxTrace("Blast Size: %d\tImpact Strength: %d\n",blastSize,impactStrength);
	SETFPCW(cw);
#endif

				SLong	newstrength;
				SLong	theRadius = 0;

				hitTime += adptr->frameno;

				theRadius = ((blastSize*adptr->frameno)/hitTime)+impactZone;
				
				Float	intensity = Float(impactStrength*impactZone*impactZone)/(Float(theRadius)*Float(theRadius));

				HitterStrength = fastMath.DoubleToULong(intensity);
				if (HitterStrength <= (impactStrength>>1))
				{
					notAirborne = true;
					if (HitterStrength <= (impactStrength>>3))
						HitterDamageType = DMT_SHOCKWAVE;
				}

#ifdef	_BOMBTRACE_
	cw=GETFPCW();
	::AfxTrace("Time: %d\t\tRadius: %d\tStrength: %d\n",adptr->frameno,theRadius,HitterStrength);
	SETFPCW(cw);
#endif

				StaticHitterSize = theRadius >> 4;
			}
			else
				HitterStrength = 0;
			
			StaticHitterSizeSingle = StaticHitterSize;
			noGuns = 1;
		}
		else
		{
			StaticHitterSizeSingle = (sdptr->sx+sdptr->sy)>>1;
			lastBullet = PORT_H2P(TransientItemPtr, adptr->lastmissile);
															 
			noGuns = adptr->novirtualguns;					 
			if (noGuns > 1)
				StaticHitterSize = (sdptr->sx+sdptr->sy) >> 1;
			else
				StaticHitterSize = StaticHitterSizeSingle;

#ifdef	_EASYKILLS_
			if (Col_Shooter==Persons2::PlayerSeenAC)
				HitterStrength = 8;
			else
				HitterStrength = SHAPESTUFF.GetShapeDamageStrength(hitter->shape);
#else
			HitterStrength = SHAPESTUFF.GetShapeDamageStrength(hitter->shape);
#endif
		}

		return false;
	}

	return true;
}

void	BoxCol::DoHitWire(MobileItemPtr 	trg, ItemPtr	hitter,	const Coords3D& hitpos)
{
	SLong	useLauncher;
	UByteP	wingLeft = NULL;
	UByteP	wingRight = NULL;

	Squad_Diary.UpdatePlayerLog(EFS_ACLOST);

	FindNearestContactPoint(trg,hitpos,useLauncher);
	
	if (SHAPESTUFF.GetShapePtr(trg->shape)->AnimDataSize == AIRCRAFTANIM)
	{
		AircraftAnimData*	adptr = (AircraftAnimData*) trg->Anim;

		wingLeft = &adptr->LEFTWINGOUT;
		wingRight = &adptr->RIGHTWINGOUT;
	}
	else
	{
		if (SHAPESTUFF.GetShapePtr(trg->shape)->AnimDataSize == SIMPLEAIRCRAFTANIM)
		{
			SimpleAircraftAnimData*	adptr = (SimpleAircraftAnimData*) trg->Anim;

			wingLeft = &adptr->LEFTWINGOUT;
			wingRight = &adptr->RIGHTWINGOUT;
		}
	}

	if (wingLeft)
	{
		switch (useLauncher)
		{
		case CT_BACK:
		case CT_WHLFRONT:
		case CT_WHLLEFT:
		case CT_LEFT:
			SHAPE.ForceDamage(trg,hitter,wingLeft,BS_DEAD);
			break;
		case CT_BELLY:
		case CT_FRONT:
		case CT_WHLRIGHT:
		case CT_RIGHT:
			SHAPE.ForceDamage(trg,hitter,wingRight,BS_DEAD);
			break;
		default:
			SHAPE.ForceDamage(trg,hitter,wingLeft,BS_DEAD);
			break;
		}
	}
}

void	BoxCol::FindNearestContactPoint(MobileItemPtr	trg, const Coords3D& hitpos, SLong& useLauncher)
{
	Coords3D	coords;
	Coords3D	offset;
	Coords3D	pushedOffset;
	SLong		thisLauncher = LT_CONTACT;
	float		dx, dy, dz, rangeSquared;
	float		minRangeSquared = 100000.f * 100000.f;

	while (thisLauncher < CT_DUMMY)
	{
		SHAPE.GetContactPoint(trg,LnchrType(thisLauncher),coords,offset,pushedOffset);

		dx = coords.X - hitpos.X;
		dy = coords.Y - hitpos.Y;
		dz = coords.Z - hitpos.Z;

		rangeSquared = dx*dx + dy*dy + dz*dz;
		if (rangeSquared < minRangeSquared)
		{
			minRangeSquared = rangeSquared;
			useLauncher = thisLauncher;
		}

		thisLauncher++;
	}
}

void	BoxCol::DoImpactDamage(const MobileItemPtr	trg, const ItemPtr hitter, ULong damage, const Coords3D& hitpos)
{
	SLong	useLauncher;
	UByteP	wingLeft = NULL;
	UByteP	wingRight;
	UByteP	fuselage;
	UByteP	rear;
	UByteP	prop;
	UByteP	damagebyte;

	FindNearestContactPoint(trg,hitpos,useLauncher);
	
	if (SHAPESTUFF.GetShapePtr(trg->shape)->AnimDataSize == AIRCRAFTANIM)
	{
		AircraftAnimData*	adptr = (AircraftAnimData*) trg->Anim;

		wingLeft = &adptr->LEFTWINGOUT;
		wingRight = &adptr->RIGHTWINGOUT;
		fuselage = &adptr->OTHER;
		prop = &adptr->FRONT;
		rear = &adptr->TAIL;
	}
	else
	{
		if (SHAPESTUFF.GetShapePtr(trg->shape)->AnimDataSize == SIMPLEAIRCRAFTANIM)
		{
			SimpleAircraftAnimData*	adptr = (SimpleAircraftAnimData*) trg->Anim;

			wingLeft = &adptr->LEFTWINGOUT;
			wingRight = &adptr->RIGHTWINGOUT;
			fuselage = &adptr->OTHER;
			prop = rear = fuselage;
		}
	}

	if (wingLeft)
	{
		switch (useLauncher)
		{
		case CT_BACK:
			damagebyte = rear;
			break;
		case CT_WHLFRONT:
		case CT_FRONT:
		case CT_BELLY:
			damagebyte = prop;
			break;
		case CT_WHLLEFT:
		case CT_LEFT:
			damagebyte = wingLeft;
			break;
		case CT_WHLRIGHT:
		case CT_RIGHT:
			damagebyte = wingRight;
			break;
		default:
			damagebyte = fuselage;
			break;
		}

		damage += *damagebyte;
		if (damage > BS_DEAD)
			damage = BS_DEAD;

		SHAPE.ForceDamage(trg,hitter,damagebyte,BitStates(damage));
	}
}
