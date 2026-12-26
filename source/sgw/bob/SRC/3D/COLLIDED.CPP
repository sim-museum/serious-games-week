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
#define F_SOUNDS
#define F_BATTLE
#include	"COLLIDED.H"
#include	"SHAPES.H"
#include	"3DCOM.H"
#include	"LANDSCAP.H"
#include	"SAVEGAME.H"
#include	"FLYMODEL.H"
#include	"MATRIX.H"
#include	"RANGES.H"
#include	"LSTREAM.H"
#include	"MIGLAND.H"
#include	"3DCODE.H"
const	ANGLES ACROLLANGLE = ANGLES_10Deg;
const	ANGLES ACPITCHANGLE= ANGLES_15Deg;
const	UWord ACUPSIDEDOWNMIN= UWord(ANGLES_180Deg) - UWord(ANGLES_80Deg);
const	UWord ACUPSIDEDOWNMAX= UWord(ANGLES_180Deg) + UWord(ANGLES_80Deg);


#include	"WINMOVE.H"
#include	"MODINST.H"
#include	"MODEL.H"

Collide	_Collide;

typedef	struct
{
	double	a,b,c,d;
}
Coeffs,*CoeffsP;

extern	SLong	GroundHeight(SLong& x, SLong& z, Coeffs& coeff);
#ifdef __WATCOMC__
#pragma	aux		GroundHeight =			\
"		fld		qword ptr ds:[ebx]		"\
"		fild	dword ptr ds:[eax]		"\
"		fmulp	st(1),st				"\
"		fld		qword ptr ds:[ebx+16]	"\
"		fild	dword ptr ds:[edx]		"\
"		fmulp	st(1),st				"\
"		faddp	st(1),st				"\
"		fld		qword ptr ds:[ebx+8]	"\
"		fdivp	st(1),st				"\
"		sub		esp,4					"\
"		fchs							"\
"		fistp	dword ptr ss:[esp]		"\
"		pop		eax						"\
parm	[eax] [edx] [ebx]				\
value	[eax]
#endif
#ifdef __MSVC__
SLong GroundHeight(SLong& x, SLong& z, Coeffs& coeff)
{
	SLong	retval;
#if defined(BOB_LINUX)
	retval = (SLong)lrint(-(coeff.a*(double)x + coeff.c*(double)z) / coeff.b);
#else
	_asm
	{
		push	eax
		push	ebx
		push	edx

		mov		eax,x
		mov		edx,z
		mov		ebx,coeff
		fld		qword ptr ds:[ebx]
		fild	dword ptr ds:[eax]
		fmulp	st(1),st
		fld		qword ptr ds:[ebx+16]
		fild	dword ptr ds:[edx]
		fmulp	st(1),st
		faddp	st(1),st
		fld		qword ptr ds:[ebx+8]
		fdivp	st(1),st
		sub		esp,4
		fchs
		fistp	dword ptr ss:[esp]
		pop		eax
		mov		retval,eax

		pop		edx
		pop		ebx
		pop		eax
	}
#endif
	return retval;
}

#endif

void Collide::SetWorld(WorldStuff *wptr)
{
 	worldptr = wptr;
}

Bool Collide::RayHitTriangle(	const vector& S,
								const vector& D,
								const vector& TO,
								const vector& TA,
								const vector& TB,
								vector& P)
{
	SLong	alpha;

	SDLong	AdotA, BdotB, AdotB,
			QdotA, QdotB;

	SDLong	u, v;

	vector	A, B, C, N, SminusC, Q;

	A = TA - TO;

	B = TB - TO;

	C = TO;

	N = A % B;

	N.normalise();

	SminusC = S-C;

	alpha = -(SminusC*N / (D*N));

	Q = SminusC + (D * alpha);

	AdotA = (A * A)>>12;

	BdotB = (B * B)>>12;

	AdotB = (A * B)>>12;

	QdotB = (Q * B)>>12;

	QdotA = (Q * A)>>12;

	u =	BdotB * QdotA;
		
	u -= AdotB * QdotB;
 
	u *= (SLong )0x0100;
	
 	u /= (AdotA*BdotB - AdotB*AdotB);

	if (u<0 || u>0x0100)
		return FALSE;

	v = QdotB * (SLong )0x0100;
	
	v -= u * AdotB;
	
	v /= BdotB;

	if (v<0 || v>0x0100)
		return FALSE;

	if (u+v > 0x0100)
		return FALSE;

	P = C + Q;

	return TRUE;
}

Bool Collide::RayHitParallelogram(	const vector& S,
									const vector& D,
									const vector& C,
									const vector& A,
									const vector& B,
									vector& P)
{
	SLong	alpha;

	SDLong	AdotA, BdotB, AdotB,
			QdotA, QdotB;

	SDLong	u, v;

	vector	N, SminusC, Q;

	N = A % B;

	N.normalise();

	SminusC = S-C;

	SLong	DdotN = D*N;

	if (!DdotN)
		return	FALSE;

	alpha = -(SminusC*N / DdotN);

	Q = SminusC + (D * alpha);

	AdotA = (A * A);

	BdotB = (B * B);

	AdotB = (A * B);

	QdotB = (Q * B);

	QdotA = (Q * A);

	u =	BdotB * QdotA;
		
	u -= AdotB * QdotB;
 
	u *= (SLong )0x0100;
		
 	u /= (AdotA*BdotB - AdotB*AdotB);

	if (u<0 || u>0x0100)
	{
		return FALSE;
	}

	v = QdotB * (SLong )0x0100;
	
	v -= u * AdotB;
	
	v /= BdotB;

	if (v<0 || v>0x0100)
	{
		return FALSE;
	}

	P = C + Q;

	return TRUE;
}

Bool Collide::TouchedGround(	AirStrucPtr ac,
								ANGLES newpitch,ANGLES newroll,
								Collide::Pos& pos,
								SLong	groundlevel,
								Bool	isCrashed	)
{
	ac->fly.pModel->GroundHeight = groundlevel;

	Bool		retval = FALSE;
	SWord 		pitchdelta,
				rolldelta;
	COORDS3D	coords;
	COORDS3D	offset;
	COORDS3D	PushedOffset;
	UWord		absroll = ac->roll;
	AircraftAnimData*	adptr = (AircraftAnimData*) ac->Anim;
	LnchrType	CTtocheck;

	pitchdelta = ac->pitch - newpitch;
	rolldelta  = ac->roll  - newroll;

	if((absroll > ACUPSIDEDOWNMIN) && (absroll < ACUPSIDEDOWNMAX))
	{
		SLong biggestang = pitchdelta;
		CTtocheck = CT_BACK;
		if(-pitchdelta > biggestang)			
		{
			biggestang = -pitchdelta;	
			CTtocheck = CT_FRONT;	
		}
		if(SWord(rolldelta - ANGLES_180Deg) > biggestang)
		{
			biggestang = SWord(rolldelta - ANGLES_180Deg);	
			CTtocheck = CT_LEFT;	
		}
		if(SWord(ANGLES_180Deg - rolldelta) > biggestang)
		{
			biggestang = SWord(ANGLES_180Deg - rolldelta);	
			CTtocheck = CT_RIGHT;
		}

		SHAPE.GetContactPoint(ItemPtr(ac), CTtocheck, coords, offset, PushedOffset);
		if(coords.Y < groundlevel)
		{
			if(CTtocheck == CT_BACK)			pos = Collide::TAIL_TOUCH;
			else if(CTtocheck == CT_FRONT)		pos = Collide::NOSE_TOUCH;
			else if(CTtocheck == CT_LEFT)		pos = Collide::LEFT_WING_TOUCH;
			else								pos = Collide::RIGHT_WING_TOUCH;
			retval = TRUE;
		}
	}
	else
	{
		if((pitchdelta > ANGLES_5Deg) && (pitchdelta < ANGLES_15Deg) && (AbsAngle(rolldelta) > ANGLES_5Deg))
		{
			CTtocheck = CT_LEFT;
			if(rolldelta > 0)
				CTtocheck = CT_RIGHT;
			SHAPE.GetContactPoint(ItemPtr(ac), CTtocheck, coords, offset, PushedOffset);
			if(coords.Y < groundlevel)
			{
				if(CTtocheck == CT_LEFT)
					if(ac->fly.pModel->GearTouched)	pos = Collide::WHEEL_AND_WING_TOUCH;
					else							pos = Collide::LEFT_WING_TOUCH;
				else
					if(ac->fly.pModel->GearTouched)	pos = Collide::WHEEL_AND_WING_TOUCH;
					else							pos = Collide::RIGHT_WING_TOUCH;
				retval = TRUE;
			}
		}
		else
		{
			CTtocheck = CT_WHLFRONT;
			if((adptr->acrpm <= 0) || (adptr->FRONT >= 254))
				if(pitchdelta < -ANGLES_15Deg)	CTtocheck = CT_FRONT;
				else							CTtocheck = CT_BELLY;
			
			SWord maxroll = ANGLES_5Deg;
			if(CTtocheck == CT_WHLFRONT)
				maxroll += ANGLES_10Deg - pitchdelta;
			
			if(AbsAngle(rolldelta) > maxroll) 
				if(rolldelta > 0)	CTtocheck = CT_RIGHT;
				else				CTtocheck = CT_LEFT;

			SHAPE.GetContactPoint(ItemPtr(ac), CTtocheck, coords, offset, PushedOffset);
			if(coords.Y < groundlevel)
			{
	 			if(CTtocheck == CT_WHLFRONT)		pos = Collide::PROP_TOUCH;
				else if(CTtocheck == CT_FRONT)		pos = Collide::NOSE_TOUCH;
				else if(CTtocheck == CT_BELLY)		pos = Collide::LANDED_BELLY;
				else if(CTtocheck == CT_LEFT)		pos = Collide::LEFT_WING_TOUCH;
				else								pos = Collide::RIGHT_WING_TOUCH;
				retval = TRUE;
			}
		}
	}

#ifdef  PRINT_GROUND_COLLISION
switch(CTtocheck)
{
	case CT_WHLFRONT:	PrintString(40, 2, "PROP      ");	break;
	case CT_FRONT:		PrintString(40, 2, "NOSE      ");	break;
	case CT_BACK:		PrintString(40, 2, "FIN       ");	break;
	case CT_LEFT:		PrintString(40, 2, "LEFT_WING ");	break;
	case CT_RIGHT:		PrintString(40, 2, "RIGHT_WING");	break;
	case CT_BELLY:		PrintString(40, 2, "BELLY     ");	break;
}
switch(pos)
{
	case Collide::WHEEL_AND_WING_TOUCH:	PrintString(40, 3, "WHEEL_&_WING");	break;
	case Collide::LANDED_BELLY:			PrintString(40, 3, "LANDED_BELLY");	break;
	case Collide::PROP_TOUCH:			PrintString(40, 3, "PROP_TOUCH  ");	break;
	case Collide::NOSE_TOUCH:			PrintString(40, 3, "NOSE_TOUCH  ");	break;
	case Collide::LEFT_WING_TOUCH:		PrintString(40, 3, "LEFT_WING   ");	break;
	case Collide::RIGHT_WING_TOUCH:		PrintString(40, 3, "RIGHT_WING  ");	break;
	case Collide::TAIL_TOUCH:			PrintString(40, 3, "TAIL_TOUCH  ");	break;
}
#endif

	SLong	glevel;

	if(isCrashed)
	{
		if(ac->World.Y <= ac->fly.pModel->GroundHeight)
			retval = TRUE;
	}
	else
	{
		glevel = Land_Scape.GetGroundLevel(coords);
		if(coords.Y <= glevel)
			retval = TRUE;
	}

	if (!retval)
		pos = Collide::NOTTOUCHED;

	return(retval);
}

SLong Collide::LowestSafeAlt(	AirStrucPtr ac,
								ANGLES newpitch,ANGLES newroll)
{
	SWord 		pitchdelta,
				rolldelta;
	COORDS3D	coords;
	COORDS3D	offset;
	COORDS3D	PushedOffset;

	if (ac->World.Y>HIGHESTGROUND) return 0;

	coords=ac->World;

	SLong groundlevel = Land_Scape.GetGroundLevel(coords);

	if (ac->World.Y>groundlevel+FT_500) return groundlevel;

	pitchdelta = newpitch - ac->pitch;
	rolldelta = newroll - ac->roll;
	if ( (pitchdelta<0?-pitchdelta:pitchdelta) < (rolldelta<0?-rolldelta:rolldelta) )
	{

		if ((Angles)rolldelta<-ACROLLANGLE)
		{
			SHAPE.GetContactPoint((itemptr )ac,CT_LEFT,coords,offset,PushedOffset);
		}
		else
		{
			if ((ANGLES)(Angles)rolldelta>ACROLLANGLE)
			{
				SHAPE.GetContactPoint((itemptr )ac,CT_RIGHT,coords,offset,PushedOffset);
			}
			else
			{
				SHAPE.GetContactPoint((itemptr )ac,LT_CONTACT,coords,offset,PushedOffset);
			}
		}
	}
	else
	{

		if ((Angles)pitchdelta<-ACPITCHANGLE)
		{
			SHAPE.GetContactPoint((itemptr )ac,CT_FRONT,coords,offset,PushedOffset);
		}
		else
		{
			if ((ANGLES)(Angles)pitchdelta>ACPITCHANGLE)
			{
				SHAPE.GetContactPoint((itemptr )ac,CT_BACK,coords,offset,PushedOffset);
			}
			else
			{
				SHAPE.GetContactPoint((itemptr )ac,LT_CONTACT,coords,offset,PushedOffset);
			}
		}
	}

	groundlevel += (ac->World.Y - coords.Y);

	return (groundlevel);
}

void Collide::FindRelPitchAndRoll(	AirStrucPtr ac,
									ANGLES& heading,
									ANGLES& pitch,
									ANGLES& roll
									)
{
	ANGLES newhdg,newpitch,newroll;
	Coords3D	thecoord = ac->World;

 	Three_Dee.pMigLand->GetShadowAngles(thecoord,ac->hdg,newpitch,newroll);
	heading=ac->hdg;
	pitch=(ANGLES)newpitch;
	roll=(ANGLES)newroll;
}

Collide::Pos Collide::HaveWeLanded(AirStruc* ac,ANGLES& pitch,ANGLES& roll,Bool isCrashed)
{
	Collide::Pos retval=NOTTOUCHED;

	if(ac->World.Y < HIGHESTGROUND)
	{
	
		SLong glevel=Land_Scape.GetGroundLevel(ac);
		ac->fly.pModel->GroundHeight = glevel;
		if (ac->World.Y<=glevel+METRES10)
		{
			ANGLES	newhdg,newpitch,newroll;
	
			FindRelPitchAndRoll(ac,newhdg,newpitch,newroll);

			pitch=newpitch;
			roll=newroll;
	
			if(TouchedGround(ac,newpitch,newroll,retval,glevel,isCrashed))
				if((retval != Collide::LANDED_OK) && (!Save_Data.gamedifficulty[GD_GROUNDCOLLISIONS]))
				{
					ac->pitch = newpitch;
					ac->roll = newroll;
					ac->fly.pModel->ResetAngles(ac, -ac->hdg, newpitch, newroll);
					ac->fly.pModel->Vel.y = 0;
					NullVec(ac->fly.pModel->RotVel);
				}
		}
	}
	return (retval);
}

SLong Collide::GroundAltitude(COORDS3D& coords,UByte* pAreaType,bool fReallyGetData)
{
	SLong newalt=Three_Dee.pMigLand->GetAltitude(coords,pAreaType,fReallyGetData);
	return newalt;
}

SLong Collide::RoughGroundAltitude(SLong x,SLong y,SLong z)
{
	SLong newalt=Three_Dee.pMigLand->GetRoughAltitude(x,y,z);
	if (newalt==0) return HIGHESTGROUND;
	return newalt;
}	

SLong Collide::AccurateGroundAltitude(COORDS3D& coords)
{
	return Three_Dee.pMigLand->GetAltitude(coords);
}

void Collide::StillLanded(AirStruc* ac,ANGLES& pitch,ANGLES& roll)
{
	ANGLES newhdg,newpitch,newroll;

	FindRelPitchAndRoll(ac,newhdg,newpitch,newroll);
	SLong miny=LowestSafeAlt(ac,newpitch,newroll);
	ac->World.Y=miny;
	ac->fly.pModel->Pos.y=miny;

	if (ac==Persons2::PlayerSeenAC)
		Persons2::PlayerGhostAC->World.Y=miny;

	pitch=newpitch;
	roll=newroll;
}

void Collide::FindShadAngles(AirStrucPtr,ANGLES&, ANGLES&,ANGLES&)
{
	assert(false&&"No longer used!");
}

