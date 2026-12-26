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
#include "MODVEC.H"
#include "MYMATH.H"

void NullVec (FCRD& Vec)
{
	Vec.x = 0;
	Vec.y = 0;
	Vec.z = 0;
}

void NullVec (FCRDlong& Vec)
{
	Vec.x = 0;
	Vec.y = 0;
	Vec.z = 0;
}

void NullOri (FORI& Ori)
{
	Ori.x.x = 0;
	Ori.x.y = 0;
	Ori.x.z = 0;
	Ori.y.x = 0;
	Ori.y.y = 0;
	Ori.y.z = 0;
	Ori.z.x = 0;
	Ori.z.y = 0;
	Ori.z.z = 0;
}

void CopyVec (FCRD& srce, FCRD& dest)
{
	dest.x = srce.x;
	dest.y = srce.y;
	dest.z = srce.z;
}

void CopyOri (FORI& srce, FORI& dest)
{
	dest.x.x = srce.x.x;
	dest.x.y = srce.x.y;
	dest.x.z = srce.x.z;
	dest.y.x = srce.y.x;
	dest.y.y = srce.y.y;
	dest.y.z = srce.y.z;
	dest.z.x = srce.z.x;
	dest.z.y = srce.z.y;
	dest.z.z = srce.z.z;
}

SWord Rads2Rowan (FP angle)
{
	SLong res = (SLong)(angle * 10430.37835047);
	return (SWord)(res & 0xffff);
}

FP Rads2Degs (FP angle)
{
	return (angle * 57.29577951);
}

SWord Degs2Rowan (FP angle)
{
	SLong res = (SLong)(angle * 182.04444444);
	return (SWord)(res & 0xffff);
}

FP Degs2Rads (FP angle)
{
	return (angle / 57.29577951);
}

FP Rowan2Rads (UWord angle)
{
	return ((FP)angle /  10430.37835047);
}

FP Rowan2Degs (UWord angle)
{
	return ((FP)angle /  182.04444444);
}

FP Rpm2RadsPerCSec (FP rpm)
{
	return rpm * 0.001047197;
}

SWord	RadPerCSec2RowanPerMin(FP	angle)
{
	SLong	rowpmin;

	rowpmin = angle * 62586880;

	return (SWord)(rowpmin & 0xffff);
}
SWord	RadPerCSec2DegsPerMin(FP	angle)
{
	SLong	rowpmin;

	rowpmin = angle * 343800;

	return (SWord)(rowpmin & 0xffff);
}

FP CalcAngle (FP x, FP y)
{

	FP a;

	if (y >= 0)
	{
		if (x >= 0)
		{
			if (y > x)
			{
				a=FPATan (x,y);
				return F1PIE2 - a;
			}
			else
			{
				a=FPATan (y,x);
				return a;
			}
		}
		else
		{
			x = -x;

			if (y > x)
			{
				a=FPATan (x,y);
				return F1PIE2 + a;
			}
			else
			{
				a=FPATan (y,x);
				return FPIE - a;
			}

		}
	}
	else
	{
		y = -y;

		if (x >= 0)
		{
			if (y > x)
			{
				a=FPATan (x,y);
				return F3PIE2 + a;
			}
			else
			{
				a=FPATan (y,x);
				return F2PIE - a;
			}
		}
		else
		{
			x = -x;

			if (y > x)
			{
				a=FPATan (x,y);
				return F3PIE2 - a;
			}
			else
			{
				a=FPATan (y,x);
				return FPIE + a;
			}
		}
	}

}

FP VecLen2D (FP x, FP y)
{
	return FSqrt ((x*x) + (y*y));
}

FP VecLen (FCRD& v)
{
	return FSqrt ((v.x * v.x) + (v.y * v.y) + (v.z * v.z));
}

Bool NrmVec2D (FP& x, FP& y)
{
	FP len = VecLen2D (x,y);

	if (len == 0)
		return FALSE;

	x /= len;
	y /= len;

	return TRUE;
}

Bool NrmVec (FCRD& srce, FCRD& dest)
{
	FP len = VecLen (srce);

	if(len == 1.0) {dest.x = srce.x; dest.y = srce.y; dest.z = srce.z; return TRUE;}
	if (len == 0)
	{
		dest.x = srce.x;
		dest.y = srce.y;
		dest.z = srce.z;
		return FALSE;
	}

	dest.x = srce.x / len;
	dest.y = srce.y / len;
	dest.z = srce.z / len;

	return TRUE;
}

void RotateVec2D (FP& x, FP& y, FP angle)
{

	FP cos = FCos(angle);
	FP sin = FSin(angle);

	FP temp = (x * cos) - (y * sin);
	y = (x * sin) + (y * cos);
	x = temp;

}

void RotVecXSC (FCRD& srce, FCRD& dest, FP sin, FP cos)
{
	FCRD v;

	v.x = srce.x;
	v.y = (srce.y * cos) - (srce.z * sin);
	v.z = (srce.z * cos) + (srce.y * sin);

	dest.x = v.x;
	dest.y = v.y;
	dest.z = v.z;
}

void RotVecYSC (FCRD& srce, FCRD& dest, FP sin, FP cos)
{
	FCRD v;

	v.x = (srce.x * cos) + (srce.z * sin);
	v.y = srce.y;
	v.z = (srce.z * cos) - (srce.x * sin);

	dest.x = v.x;
	dest.y = v.y;
	dest.z = v.z;
}

void RotVecZSC (FCRD& srce, FCRD& dest, FP sin, FP cos)
{
	FCRD v;

	v.x = (srce.x * cos) - (srce.y * sin);
	v.y = (srce.y * cos) + (srce.x * sin);
	v.z = srce.z;

	dest.x = v.x;
	dest.y = v.y;
	dest.z = v.z;
}

void TnsAxs (FCRD& srce, FCRD& dest, FORI& ori)
{
	FCRD r;

	r.x = ((srce.x * ori.x.x) + (srce.y * ori.x.y) + (srce.z * ori.x.z));
	r.y = ((srce.x * ori.y.x) + (srce.y * ori.y.y) + (srce.z * ori.y.z));
	r.z = ((srce.x * ori.z.x) + (srce.y * ori.z.y) + (srce.z * ori.z.z));

	dest.x = r.x;
	dest.y = r.y;
	dest.z = r.z;
}

void TnsPnt (FCRD& srce, FCRD& dest, FORI& ori)
{
	FCRD r;

	r.x = ((srce.x * ori.x.x) + (srce.y * ori.y.x) + (srce.z * ori.z.x));
	r.y = ((srce.x * ori.x.y) + (srce.y * ori.y.y) + (srce.z * ori.z.y));
	r.z = ((srce.x * ori.x.z) + (srce.y * ori.y.z) + (srce.z * ori.z.z));

	dest.x = r.x;
	dest.y = r.y;
	dest.z = r.z;
}

void AddVec (FCRD& v1, FCRD& v2, FCRD& v3)
{
	v1.x = v2.x + v3.x;
	v1.y = v2.y + v3.y;
	v1.z = v2.z + v3.z;
}

void SubVec (FCRD& v1, FCRD& v2, FCRD& v3)
{
	v1.x = v2.x - v3.x;
	v1.y = v2.y - v3.y;
	v1.z = v2.z - v3.z;
}

void AddVec (FCRDlong& v1, FCRDlong& v2, FCRDlong& v3)
{
	v1.x = v2.x + v3.x;
	v1.y = v2.y + v3.y;
	v1.z = v2.z + v3.z;
}

void SubVec (FCRDlong& v1, FCRDlong& v2, FCRDlong& v3)
{
	v1.x = v2.x - v3.x;
	v1.y = v2.y - v3.y;
	v1.z = v2.z - v3.z;
}

void CPrdX (FORI& ori)
{
	ori.x.x = ((ori.y.y * ori.z.z) - (ori.y.z * ori.z.y));
	ori.x.y = ((ori.y.z * ori.z.x) - (ori.y.x * ori.z.z));
	ori.x.z = ((ori.y.x * ori.z.y) - (ori.y.y * ori.z.x));
}

void CPrdY (FORI& ori)
{
	ori.y.x = ((ori.z.y * ori.x.z) - (ori.z.z * ori.x.y));
	ori.y.y = ((ori.z.z * ori.x.x) - (ori.z.x * ori.x.z));
	ori.y.z = ((ori.z.x * ori.x.y) - (ori.z.y * ori.x.x));
}

void CPrdZ(FORI& ori)
{
	ori.z.x = ((ori.x.y * ori.y.z) - (ori.x.z * ori.y.y));
	ori.z.y = ((ori.x.z * ori.y.x) - (ori.x.x * ori.y.z));
	ori.z.z = ((ori.x.x * ori.y.y) - (ori.x.y * ori.y.x));
}

void CPrd (FCRD& v1, FCRD& v2, FCRD& v3)
{
	FCRD r;

	r.x = ((v2.y * v3.z) - (v2.z * v3.y));
	r.y = ((v2.z * v3.x) - (v2.x * v3.z));
	r.z = ((v2.x * v3.y) - (v2.y * v3.x));

	v1.x = r.x;
	v1.y = r.y;
	v1.z = r.z;
}

FP DotPrd (FCRD& v1, FCRD& v2)
{
	FCRD nv1,nv2;

	NrmVec (v1,nv1);
	NrmVec (v2,nv2);

	return ((nv1.x * nv2.x) + (nv1.y * nv2.y) + (nv1.z * nv2.z));
}

void RotOriXVec (FORI& ori, FP ang)
{

	if (ang == 0)
		return;

	FCRD tvec;

	FP cosa = FCos (ang);
	FP sina = FSin (ang);

	tvec.x = (ori.z.x * cosa) + (ori.y.x * sina);
	tvec.y = (ori.z.y * cosa) + (ori.y.y * sina);
	tvec.z = (ori.z.z * cosa) + (ori.y.z * sina);

	ori.y.x = (ori.y.x * cosa) - (ori.z.x * sina);
	ori.y.y = (ori.y.y * cosa) - (ori.z.y * sina);
	ori.y.z = (ori.y.z * cosa) - (ori.z.z * sina);

	ori.z.x = tvec.x;
	ori.z.y = tvec.y;
	ori.z.z = tvec.z;

}

void RotOriYVec (FORI& ori, FP ang)
{

	if (ang == 0)
		return;

	FCRD tvec;

	FP cosa = FCos (ang);
	FP sina = FSin (ang);

	tvec.x = (ori.x.x * cosa) + (ori.z.x * sina);
	tvec.y = (ori.x.y * cosa) + (ori.z.y * sina);
	tvec.z = (ori.x.z * cosa) + (ori.z.z * sina);

	ori.z.x = (ori.z.x * cosa) - (ori.x.x * sina);
	ori.z.y = (ori.z.y * cosa) - (ori.x.y * sina);
	ori.z.z = (ori.z.z * cosa) - (ori.x.z * sina);

	ori.x.x = tvec.x;
	ori.x.y = tvec.y;
	ori.x.z = tvec.z;

}

void RotOriZVec (FORI& ori, FP ang)
{

	if (ang == 0)
		return;

	FCRD tvec;

	FP cosa = FCos (ang);
	FP sina = FSin (ang);

	tvec.x = (ori.y.x * cosa) + (ori.x.x * sina);
	tvec.y = (ori.y.y * cosa) + (ori.x.y * sina);
	tvec.z = (ori.y.z * cosa) + (ori.x.z * sina);

	ori.x.x = (ori.x.x * cosa) - (ori.y.x * sina);
	ori.x.y = (ori.x.y * cosa) - (ori.y.y * sina);
	ori.x.z = (ori.x.z * cosa) - (ori.y.z * sina);

	ori.y.x = tvec.x;
	ori.y.y = tvec.y;
	ori.y.z = tvec.z;

}

void SetOri (FORI& ori, FP x, FP y, FP z)
{

	FP sinx = FSin(x);
	FP cosx = FCos(x);
	FP siny = FSin(y);
	FP cosy = FCos(y);

	ori.x.x = cosy;
	ori.x.y = 0;
	ori.x.z = siny;

	ori.y.x = siny * sinx;
	ori.y.y = cosx;
	ori.y.z = -cosy * sinx;

	ori.z.x = -siny * cosx;
	ori.z.y = sinx;
	ori.z.z = cosy * cosx;

	RotOriZVec (ori, z);

}

