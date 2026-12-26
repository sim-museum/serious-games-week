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
#include	"RANGES.H"
#include	"MYTIME.H"
#include	"UNIQUEID.H"
#include	"WORLDINC.H"
#include	"BITFIELD.H"
#include	"MISSSUB.H"
#include	"MYMATH.H"

static FormationType 
Form_RAFVIC =
{
	3,
	{
		{	FT_63,ANGLES_120Deg,METRES00},
		{	FT_63,ANGLES_240Deg,METRES00},
	}
},

Form_LWVIC =
{
	35,
	{
		{	FT_150,ANGLES_120Deg,FT_10},
		{	FT_150,ANGLES_240Deg,FT_10},
		{	FT_300,ANGLES_120Deg,FT_20},
		{	FT_300,ANGLES_240Deg,FT_20},
	}
},
Form_FLAT5 =
{
	35,
	{
		{	FT_100,ANGLES_120Deg,METRES00},
		{	FT_100,ANGLES_240Deg,METRES00},
		{	FT_200,ANGLES_120Deg,METRES00},
		{	FT_200,ANGLES_240Deg,METRES00},
	}
},
Form_SCWARM =
{
	204,
	{
		{	FT_750,ANGLES_240Deg,METRES00},
		{	FT_750,ANGLES_110Deg,FT_200},
		{	FT_1000,ANGLES_120Deg,FT_200},
		{	FT_750,ANGLES_110Deg,METRES00},	
	}
},
Form_BSCRWARM =
{
	204,
	{
		{	FT_750,ANGLES_120Deg,METRES00},
		{	FT_750,ANGLES_240Deg,FT_200},
		{	FT_1000,ANGLES_240Deg,FT_200},
		{	FT_750,ANGLES_240Deg,METRES00},
	}
},
Form_FINGER =
{
	204,
	{
		{	FT_200,ANGLES_240Deg,FT_10},
		{	FT_200,ANGLES_110Deg,FT_10},
		{	FT_400,ANGLES_120Deg,FT_20},
		{	FT_300,ANGLES_240Deg,0},
	}
},
Form_RAFTAIL =
{
	3,
	{
		{	FT_300,ANGLES_120Deg,METRES00},
		{	FT_300,ANGLES_240Deg,METRES00},
	}
},
Form_MAL	 =
{
	3,
	{
		{	FT_300,ANGLES_120Deg,METRES00},
		{	FT_300,ANGLES_240Deg,METRES00},
	}
},

VForm_RAFVIC_VIC =
{
	4,
	{
		{	FT_200,ANGLES_250Deg,FT_10},
		{	FT_200,ANGLES_110Deg,FT_10},
		{	FT_400,ANGLES_110Deg,FT_20},
	}
},
VForm_RAFVIC_ECHL =
{
	4,
	{
		{	FT_200,ANGLES_240Deg,METRES00},
		{	FT_400,ANGLES_240Deg,METRES00},
		{	FT_600,ANGLES_240Deg,METRES00},
	}
},
VForm_RAFVIC_ECHR =
{
	4,
	{
		{	FT_200,ANGLES_120Deg,METRES00},
		{	FT_400,ANGLES_120Deg,METRES00},
		{	FT_600,ANGLES_120Deg,METRES00},
	}
},
VForm_RAFVIC_ABREST =
{
	4,
	{
		{	FT_200,ANGLES_90Deg,METRES00},
		{	FT_200,ANGLES_270Deg,METRES00},
		{	FT_400,ANGLES_90Deg,METRES00},
	}
},
VForm_RAFVIC_ASTERN =
{
	4,
	{
		{	FT_200,ANGLES_180Deg,METRES00},
		{	FT_400,ANGLES_180Deg,METRES00},
		{	FT_600,ANGLES_180Deg,METRES00},
	}
},
VForm_RAFVIC_DIAMOND =
{
	4,
	{
		{	FT_200,ANGLES_240Deg,METRES00},
		{	FT_200,ANGLES_120Deg,METRES00},
		{	FT_400,ANGLES_120Deg,METRES00},
	}
},
VForm_RAFVIC_BOX =
{
	4,
	{
		{	FT_200,ANGLES_240Deg,METRES00},
		{	FT_200,ANGLES_120Deg,METRES00},
		{	FT_400,ANGLES_120Deg,METRES00},
	}
},
VForm_RAFVIC_WEAVE =
{
	4,
	{
		{	FT_200,ANGLES_240Deg,METRES00},
		{	FT_200,ANGLES_120Deg,METRES00},
		{	FT_400,ANGLES_120Deg,METRES00},
	}
},
VForm_LWVIC_VIC=
{
	5,
	{
		{	FT_450,ANGLES_120Deg,FT_50},
		{	FT_450,ANGLES_240Deg,FT_50},
		{	FT_900,ANGLES_120Deg,FT_100},
		{	FT_900,ANGLES_240Deg,FT_100},
	}
},
VForm_LWVIC_ECHL=
{
	4,
	{
		{	FT_300,ANGLES_240Deg,FT_50},
		{	FT_600,ANGLES_240Deg,FT_100},
		{	FT_900,ANGLES_240Deg,FT_150},
	}
},
VForm_LWVIC_ECHR=
{
	4,
	{
		{	FT_300,ANGLES_120Deg,FT_50},
		{	FT_600,ANGLES_120Deg,FT_100},
		{	FT_900,ANGLES_120Deg,FT_150},
	}
},
VForm_LWVIC_ABREST=
{
	4,
	{
		{	FT_400,ANGLES_90Deg,FT_25},
		{	FT_400,ANGLES_270Deg,FT_25},
		{	FT_800,ANGLES_90Deg,FT_50},
	}
},
VForm_LWVIC_ASTERN=
{
	4,
	{
		{	FT_300,ANGLES_180Deg,FT_50},
		{	FT_600,ANGLES_180Deg,FT_100},
		{	FT_900,ANGLES_180Deg,FT_150},
	}
},
VForm_LWVIC_DIAMOND=
{
	4,
	{
		{	FT_300,ANGLES_135Deg,FT_50},
		{	FT_300,ANGLES_225Deg,FT_50},
		{	FT_500,ANGLES_180Deg,FT_100},
	}
},
VForm_LWVIC_BOX=
{
	4,
	{
		{	FT_400,ANGLES_90Deg,METRES00},
		{	FT_700,ANGLES_135Deg,METRES00},
		{	FT_500,ANGLES_180Deg,METRES00},
	}
},
VForm_LWVIC_WEAVE=
{
	4,
	{
		{	FT_300,ANGLES_120Deg,FT_50},
		{	FT_300,ANGLES_240Deg,FT_50},
		{	FT_600,ANGLES_240Deg,FT_50},
	}
},

VForm_FLAT5_VIC=
{
	4,
	{
		{	FT_300,ANGLES_120Deg,0},
		{	FT_300,ANGLES_240Deg,0},
		{	FT_600,ANGLES_240Deg,0},
	}
},
VForm_FLAT5_ECHL=
{
	4,
	{
		{	FT_300,ANGLES_240Deg,METRES00},
		{	FT_600,ANGLES_240Deg,METRES00},
		{	FT_900,ANGLES_240Deg,METRES00},
	}
},
VForm_FLAT5_ECHR=
{
	4,
	{
		{	FT_300,ANGLES_120Deg,METRES00},
		{	FT_600,ANGLES_120Deg,METRES00},
		{	FT_900,ANGLES_120Deg,METRES00},
	}
},
VForm_FLAT5_ABREST=
{
	4,
	{
		{	FT_300,ANGLES_90Deg,METRES00},
		{	FT_300,ANGLES_270Deg,METRES00},
		{	FT_600,ANGLES_90Deg,METRES00},
	}
},
VForm_FLAT5_ASTERN=
{
	4,
	{
		{	FT_300,ANGLES_180Deg,FT_100},
		{	FT_600,ANGLES_180Deg,FT_200},
		{	FT_900,ANGLES_180Deg,FT_300},
	}
},
VForm_FLAT5_DIAMOND=
{
	4,
	{
		{	FT_300,ANGLES_120Deg,FT_50},
		{	FT_300,ANGLES_240Deg,FT_50},
		{	FT_600,ANGLES_240Deg,FT_50},
	}
},
VForm_FLAT5_BOX=
{
	4,
	{
		{	FT_500,ANGLES_90Deg,METRES00},
		{	FT_700,ANGLES_135Deg,METRES00},
		{	FT_500,ANGLES_180Deg,METRES00},
	}
},
VForm_FLAT5_WEAVE=
{
	4,
	{
		{	FT_300,ANGLES_120Deg,FT_50},
		{	FT_300,ANGLES_240Deg,FT_50},
		{	FT_600,ANGLES_240Deg,FT_50},
	}
},
VForm_SCWARM_VIC=
{
	4,
	{
		{	FT_600,ANGLES_120Deg,METRES00},
		{	FT_600,ANGLES_240Deg,METRES00},
		{	FT_1200,ANGLES_240Deg,METRES00},
	}
},
VForm_SCWARM_ECHL=
{
	4,
	{
		{	FT_600,ANGLES_240Deg,METRES00},
		{	FT_1200,ANGLES_240Deg,METRES00},
		{	FT_1800,ANGLES_240Deg,METRES00},
	}
},
VForm_SCWARM_ECHR=
{
	4,
	{
		{	FT_600,ANGLES_120Deg,METRES00},
		{	FT_1200,ANGLES_120Deg,METRES00},
		{	FT_1800,ANGLES_120Deg,METRES00},
	}
},
VForm_SCWARM_ABREST=
{
	4,
	{
		{	FT_600,ANGLES_90Deg,METRES00},
		{	FT_600,ANGLES_270Deg,METRES00},
		{	FT_1200,ANGLES_270Deg,METRES00},
	}
},
VForm_SCWARM_ASTERN=
{
	4,
	{
		{	FT_600,ANGLES_180Deg,METRES00},
		{	FT_1200,ANGLES_180Deg,METRES00},
		{	FT_1800,ANGLES_180Deg,METRES00},
	}
},
VForm_SCWARM_DIAMOND=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_SCWARM_BOX=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_SCWARM_WEAVE=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_BSCRWARM_VIC=
{
	4,
	{
		{	FT_600,ANGLES_120Deg,METRES00},
		{	FT_600,ANGLES_240Deg,METRES00},
		{	FT_1200,ANGLES_240Deg,METRES00},
	}
},
VForm_BSCRWARM_ECHL=
{
	4,
	{
		{	FT_600,ANGLES_240Deg,METRES00},
		{	FT_1200,ANGLES_240Deg,METRES00},
		{	FT_1800,ANGLES_240Deg,METRES00},
	}
},
VForm_BSCRWARM_ECHR=
{
	4,
	{
		{	FT_600,ANGLES_120Deg,METRES00},
		{	FT_1200,ANGLES_120Deg,METRES00},
		{	FT_1800,ANGLES_120Deg,METRES00},
	}
},
VForm_BSCRWARM_ABREST=
{
	4,
	{
		{	FT_600,ANGLES_90Deg,METRES00},
		{	FT_600,ANGLES_270Deg,METRES00},
		{	FT_1200,ANGLES_270Deg,METRES00},
	}
},
VForm_BSCRWARM_ASTERN=
{
	4,
	{
		{	FT_600,ANGLES_180Deg,METRES00},
		{	FT_1200,ANGLES_180Deg,METRES00},
		{	FT_1800,ANGLES_180Deg,METRES00},
	}
},
VForm_BSCRWARM_DIAMOND=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_BSCRWARM_BOX=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_BSCRWARM_WEAVE=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_FINGER_VIC=
{
	4,
	{
		{	FT_500,ANGLES_120Deg,FT_100},
		{	FT_500,ANGLES_240Deg,FT_100},
		{	FT_1000,ANGLES_240Deg,FT_200},
	}
},
VForm_FINGER_ECHL=
{
	4,
	{
		{	FT_250,ANGLES_240Deg,METRES00},
		{	FT_500,ANGLES_240Deg,METRES00},
		{	FT_750,ANGLES_240Deg,METRES00},
	}
},
VForm_FINGER_ECHR=
{
	4,
	{
		{	FT_250,ANGLES_120Deg,METRES00},
		{	FT_500,ANGLES_120Deg,METRES00},
		{	FT_750,ANGLES_120Deg,METRES00},
	}
},
VForm_FINGER_ABREST=
{
	4,
	{
		{	FT_250,ANGLES_90Deg,METRES00},
		{	FT_250,ANGLES_270Deg,METRES00},
		{	FT_500,ANGLES_90Deg,METRES00},
	}
},
VForm_FINGER_ASTERN=
{
	4,
	{
		{	FT_250,ANGLES_180Deg,FT_100},
		{	FT_500,ANGLES_180Deg,FT_200},
		{	FT_750,ANGLES_180Deg,FT_300},
	}
},
VForm_FINGER_DIAMOND=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_FINGER_BOX=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_FINGER_WEAVE=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_RAFTAIL_VIC=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_RAFTAIL_ECHL=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_RAFTAIL_ECHR=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_RAFTAIL_ABREST=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_RAFTAIL_ASTERN=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_RAFTAIL_DIAMOND=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_RAFTAIL_BOX=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_RAFTAIL_WEAVE=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_MAL_VIC=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_MAL_ECHL=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_MAL_ECHR=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_MAL_ABREST=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_MAL_ASTERN=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_MAL_DIAMOND=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_MAL_BOX=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
VForm_MAL_WEAVE=
{
	4,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_DEFVIC	=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,FT_200},
		{	FT_1000,ANGLES_240Deg,FT_200},
	}
},
EForm_DEFECHL	=
{
	3,
	{
		{	FT_1000,ANGLES_240Deg,METRES00},
		{	FT_2000,ANGLES_240Deg,METRES00},
	}
},
EForm_DEFECHR=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_2000,ANGLES_120Deg,METRES00},
	}
},
EForm_DEFABREST=
{
	3,
	{
		{	FT_1000,ANGLES_270Deg,METRES00},
		{	FT_1000,ANGLES_90Deg,METRES00},
	}
},
EForm_DEFASTERN=
{
	3,
	{
		{	FT_1000,ANGLES_180Deg,METRES50},
		{	FT_2000,ANGLES_180Deg,METRES100},
	}
},
EForm_DEFDIAMOND=
{
	3,
	{
		{	FT_1000,ANGLES_135Deg,METRES200},
		{	FT_1000,ANGLES_325Deg,METRES200},
	}
},
EForm_DEFBOX=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_DEFWEAVE	=	
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ASTERNVIC=
{
	3,
	{
		{	FT_1000,ANGLES_180Deg,FT_100},
		{	FT_2000,ANGLES_180Deg,FT_200},
	}
},
EForm_ASTERNECHL=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ASTERNECHR=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ASTERNABREST=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ASTERNASTERN=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_LWV_A_A=
{
	3,
	{
		{	FT_1000,ANGLES_180Deg,METRES00},
		{	FT_2000,ANGLES_180Deg,METRES00},
	}
},

EForm_ASTERNDIAMOND=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ASTERNBOX=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ASTERNWEAVE	=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ABRESTVIC=
{
	3,
	{
		{	FT_1000,ANGLES_90Deg,0},
		{	FT_1000,ANGLES_270Deg,0},
	}
},
EForm_ABRESTECHL=
{
	3,
	{
		{	FT_1000,ANGLES_240Deg,FT_400},
		{	FT_1000,ANGLES_240Deg,FT_400},
	}
},
EForm_ABRESTECHR=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,FT_400},
		{	FT_1000,ANGLES_240Deg,FT_400},
	}
},
EForm_ABRESTABREST=
{
	3,
	{
		{	FT_1000,ANGLES_270Deg,FT_400},
		{	FT_1000,ANGLES_90Deg,FT_400},
	}
},
EForm_ABRESTASTERN=
{
	3,
	{
		{	FT_1000,ANGLES_270Deg,FT_200},
		{	FT_1000,ANGLES_90Deg,FT_200},
	}
},
EForm_ABRESTDIAMOND=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ABRESTBOX=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ABRESTWEAVE	=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ABOVEVIC=
{
	3,
	{
		{	FT_750,ANGLES_180Deg,FT_500},
		{	FT_1500,ANGLES_180Deg,FT_1000},
	}
},
EForm_ABOVEECHL=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ABOVEECHR=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ABOVEABREST=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ABOVEASTERN=
{
	3,
	{
		{	FT_0,ANGLES_0Deg,FT_1000},
		{	FT_1000,ANGLES_180Deg,FT_1000},
	}
},
EForm_ABOVEDIAMOND=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ABOVEBOX=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_ABOVEWEAVE=
{
	3,
	{
		{	FT_1000,ANGLES_120Deg,METRES00},
		{	FT_1000,ANGLES_240Deg,METRES00},
	}
},
EForm_MT_LEFTRIGHT=
{
	3,
	{
		{	METRES500,ANGLES_270Deg,FT_50},
		{	METRES500,ANGLES_90Deg,FT_50},
	}
},
EForm_MT_BACKFRONT=
{
	3,
	{
		{	METRES500,ANGLES_180Deg,FT_50},
		{	METRES500,ANGLES_0Deg,FT_50},
	}
},
EForm_MT_ABOVEBELOW=
{
	3,
	{
		{	METRES100,ANGLES_180Deg,FT_1000},
		{	METRES100,ANGLES_0Deg,-FT_1000},
	}
},
EForm_MT_LR_CLOSE=
{
	3,
	{
		{	METRES200,ANGLES_270Deg,FT_50},
		{	METRES200,ANGLES_90Deg,FT_50},
	}
},
EForm_MT_BF_CLOSE=
{
	3,
	{
		{	METRES200,ANGLES_180Deg,FT_50},
		{	METRES200,ANGLES_0Deg,FT_50},
	}
},
EForm_MT_AB_CLOSE=
{
	3,
	{
		{	METRES200,ANGLES_180Deg,FT_1000},
		{	METRES200,ANGLES_0Deg,-FT_1000},
	}
},
EForm_MT_LR_FAR=
{
	3,
	{
		{	METRES900,ANGLES_270Deg,FT_50},
		{	METRES900,ANGLES_90Deg,FT_50},
	}
},
EForm_MT_BF_FAR=
{
	3,
	{
		{	METRES800,ANGLES_180Deg,FT_50},
		{	METRES800,ANGLES_0Deg,FT_50},
	}
},
EForm_MT_AB_FAR=
{
	3,
	{
		{	METRES800,ANGLES_180Deg,FT_1000},
		{	METRES800,ANGLES_0Deg,-FT_1000},
	}
},
EForm_BRITVIC	=	
{
	3,
	{
		{	FT_750,ANGLES_110Deg,FT_200},
		{	FT_750,ANGLES_250Deg,FT_200},
	}
},
EForm_BRITVIC2	=	
{
	3,
	{
		{	FT_1500,ANGLES_110Deg,FT_400},
		{	FT_1500,ANGLES_250Deg,FT_400},
	}
},
EForm_BRITVIC3	=	
{
	3,
	{
		{	FT_500,ANGLES_180Deg,FT_400},
		{	FT_1000,ANGLES_180Deg,FT_400},
	}
},
EForm_BRITVIC4	=	
{
	3,
	{
		{	FT_1500,ANGLES_145Deg,FT_500},
		{	FT_1500,ANGLES_235Deg,FT_500},
	}
},

ENDLIST={0};

ExtFormationType	 
TakeOff_FormationWing=
{
	20435,
	{
		{	FT_188,ANGLES_95Deg,0},
		{	FT_188,ANGLES_265Deg,0},
		{	FT_375,ANGLES_95Deg,0},
		{	FT_375,ANGLES_265Deg,0},
		{	FT_375,ANGLES_270Deg,0},
		{	FT_750,ANGLES_270Deg,0},
	}

},
TakeOff_FormationSquad=
{
	4,
	{
		{	FT_145,ANGLES_220Deg,0},
		{	FT_235,ANGLES_190Deg,0},
		{	FT_350,ANGLES_170Deg,0},
	}
},
TakeOff_RefuelSpots=
{
	4,
	{
		{	FT_345,ANGLES_155Deg},
		{	FT_310,ANGLES_205Deg},
		{	FT_205,ANGLES_245Deg},
		{	FT_105,ANGLES_120Deg}
	}
}

;
static ExtFormationType
Truck_VFormation=
{
	15,
	{
		{	FT_10,ANGLES_100Deg,0},
		{	FT_10,ANGLES_260Deg,0},
		{	FT_20,ANGLES_100Deg,0},
		{	FT_20,ANGLES_260Deg,0},
		{	FT_30,ANGLES_100Deg,0},
		{	FT_30,ANGLES_260Deg,0},
		{	FT_40,ANGLES_100Deg,0},
		{	FT_40,ANGLES_260Deg,0},
		{	FT_50,ANGLES_100Deg,0},
		{	FT_50,ANGLES_260Deg,0},
		{	FT_60,ANGLES_100Deg,0},
		{	FT_60,ANGLES_260Deg,0},
		{	FT_70,ANGLES_100Deg,0},
		{	FT_70,ANGLES_260Deg,0}
	}
	
	
},
Truck_LineFormation=
{
	15,
	{
		{	FT_50,ANGLES_180Deg,0},
		{	FT_100,ANGLES_180Deg,0},
		{	FT_150,ANGLES_180Deg,0},
		{	FT_200,ANGLES_180Deg,0},
		{	FT_250,ANGLES_180Deg,0},
		{	FT_300,ANGLES_180Deg,0},
		{	FT_350,ANGLES_180Deg,0},
		{	FT_400,ANGLES_180Deg,0},
		{	FT_450,ANGLES_180Deg,0},
		{	FT_500,ANGLES_180Deg,0},
		{	FT_550,ANGLES_180Deg,0},
		{	FT_600,ANGLES_180Deg,0},
		{	FT_650,ANGLES_180Deg,0},
		{	FT_700,ANGLES_180Deg,0},
	}
},
Ship_Formation1=
{
	15,
	{
		{	METRES500,ANGLES_140Deg,0},
		{	METRES550,ANGLES_220Deg,0},
		{	METRES800,ANGLES_175Deg,0},
		{	METRES1250,ANGLES_165Deg,0},
		{	METRES1250,ANGLES_195Deg,0},
		{	METRES1600,ANGLES_180Deg,0},
		{	METRES2000,ANGLES_170Deg,0},
		{	METRES2050,ANGLES_190Deg,0},
		{	METRES2400,ANGLES_179Deg,0},
		{	METRES2800,ANGLES_170Deg,0},
		{	METRES2800,ANGLES_185Deg,0},
		{	METRES3200,ANGLES_179Deg,0},
		{	METRES3600,ANGLES_180Deg,0},
		{	METRES4000,ANGLES_180Deg,0}
	}
}

;
SingleFormation	Ground_Formations [] =
{
	&Truck_VFormation.formationtype,	
	&Truck_LineFormation.formationtype,	
	&Ship_Formation1.formationtype,
	&Truck_LineFormation.formationtype	
};

SingleFormation	Aircraft_Formations [] =

	{	&Form_RAFVIC,
		&Form_LWVIC,
		&Form_FLAT5,
		&Form_SCWARM,
		&Form_BSCRWARM,
		&Form_FINGER,
		&Form_RAFTAIL,
		&Form_MAL
	};

SingleFormation	Squadron_Formations [] =
{
&VForm_RAFVIC_VIC,		&VForm_LWVIC_VIC,			&VForm_FLAT5_VIC,		&VForm_SCWARM_VIC,
	&VForm_BSCRWARM_VIC,		&VForm_FINGER_VIC,		&VForm_RAFTAIL_VIC,		&VForm_MAL_VIC,	
&VForm_RAFVIC_ECHL,		&VForm_LWVIC_ECHL,			&VForm_FLAT5_ECHL,		&VForm_SCWARM_ECHL,
	&VForm_BSCRWARM_ECHL,		&VForm_FINGER_ECHL,		&VForm_RAFTAIL_ECHL,	&VForm_MAL_ECHL,
&VForm_RAFVIC_ECHR,		&VForm_LWVIC_ECHR,			&VForm_FLAT5_ECHR,		&VForm_SCWARM_ECHR,
	&VForm_BSCRWARM_ECHR,		&VForm_FINGER_ECHR,		&VForm_RAFTAIL_ECHR,	&VForm_MAL_ECHR,
&VForm_RAFVIC_ABREST,	&VForm_LWVIC_ABREST,		&VForm_FLAT5_ABREST,	&VForm_SCWARM_ABREST,
	&VForm_BSCRWARM_ABREST,		&VForm_FINGER_ABREST,	&VForm_RAFTAIL_ABREST,	&VForm_MAL_ABREST,
&VForm_RAFVIC_ASTERN,	&VForm_LWVIC_ASTERN,		&VForm_FLAT5_ASTERN,	&VForm_SCWARM_ASTERN,
	&VForm_BSCRWARM_ASTERN,		&VForm_FINGER_ASTERN,	&VForm_RAFTAIL_ASTERN,	&VForm_MAL_ASTERN,
&VForm_RAFVIC_DIAMOND,	&VForm_LWVIC_DIAMOND,		&VForm_FLAT5_DIAMOND,	&VForm_SCWARM_DIAMOND,
	&VForm_BSCRWARM_DIAMOND,	&VForm_FINGER_DIAMOND,	&VForm_RAFTAIL_DIAMOND,	&VForm_MAL_DIAMOND,
&VForm_RAFVIC_BOX,		&VForm_LWVIC_BOX,			&VForm_FLAT5_BOX,		&VForm_SCWARM_BOX,
	&VForm_BSCRWARM_BOX,		&VForm_FINGER_BOX,		&VForm_RAFTAIL_BOX,		&VForm_MAL_BOX,	
&VForm_RAFVIC_WEAVE,	&VForm_LWVIC_WEAVE,			&VForm_FLAT5_WEAVE,		&VForm_SCWARM_WEAVE,
	&VForm_BSCRWARM_WEAVE,		&VForm_FINGER_WEAVE,	&VForm_RAFTAIL_WEAVE,	&VForm_MAL_WEAVE	
};

SingleFormation	Escort_Formations[]	=
{
		&EForm_BRITVIC,			&EForm_DEFVIC, 			&EForm_DEFVIC,			&EForm_DEFVIC,			&EForm_DEFVIC,			&EForm_DEFVIC,			&EForm_DEFVIC,			&EForm_DEFVIC,
	&EForm_BRITVIC,			&EForm_DEFVIC,			&EForm_DEFVIC,			&EForm_DEFECHL,			&EForm_DEFECHL,			&EForm_DEFECHL,			&EForm_DEFECHL,			&EForm_DEFECHL,
	&EForm_BRITVIC,			&EForm_DEFVIC,			&EForm_DEFVIC,			&EForm_DEFECHR,			&EForm_DEFECHR,			&EForm_DEFECHR,			&EForm_DEFECHR,			&EForm_DEFECHR,
	&EForm_BRITVIC,			&EForm_DEFVIC,			&EForm_DEFVIC,			&EForm_DEFABREST,		&EForm_DEFABREST,		&EForm_MT_LEFTRIGHT,	&EForm_DEFABREST,		&EForm_DEFABREST,
	&EForm_BRITVIC,			&EForm_DEFVIC,			&EForm_DEFVIC,			&EForm_DEFASTERN,		&EForm_DEFASTERN,		&EForm_MT_BACKFRONT,	&EForm_DEFASTERN,		&EForm_DEFASTERN,
	&EForm_BRITVIC,			&EForm_DEFVIC,			&EForm_DEFVIC,			&EForm_DEFDIAMOND,		&EForm_DEFDIAMOND,		&EForm_DEFDIAMOND,		&EForm_DEFDIAMOND,		&EForm_DEFDIAMOND,
		&EForm_BRITVIC,			&EForm_DEFVIC,			&EForm_DEFVIC,			&EForm_DEFBOX,			&EForm_DEFBOX,			&EForm_DEFBOX,			&EForm_DEFBOX,			&EForm_DEFBOX,
	&EForm_BRITVIC,			&EForm_DEFVIC,			&EForm_DEFVIC,			&EForm_DEFWEAVE,		&EForm_DEFWEAVE,		&EForm_DEFWEAVE,		&EForm_DEFWEAVE,		&EForm_DEFWEAVE,

		&EForm_BRITVIC2,		&EForm_ASTERNVIC,		&EForm_ASTERNVIC,		&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_ASTERNVIC,		&EForm_ASTERNVIC,
	&EForm_BRITVIC2,		&EForm_ASTERNVIC,		&EForm_ASTERNVIC,		&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_ASTERNECHL,		&EForm_ASTERNECHL,
	&EForm_BRITVIC2,		&EForm_ASTERNVIC,		&EForm_ASTERNVIC,		&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_ASTERNECHR,		&EForm_ASTERNECHR,
	&EForm_BRITVIC2,		&EForm_ASTERNVIC,		&EForm_ASTERNVIC,		&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_ASTERNABREST,	&EForm_ASTERNABREST,
	&EForm_BRITVIC2,		&EForm_ASTERNVIC,		&EForm_ASTERNVIC,		&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_ASTERNASTERN,	&EForm_ASTERNASTERN,
	&EForm_BRITVIC2,		&EForm_ASTERNVIC,		&EForm_ASTERNVIC,		&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_ASTERNDIAMOND,	&EForm_ASTERNDIAMOND,
		&EForm_BRITVIC2,		&EForm_ASTERNVIC,		&EForm_ASTERNVIC,		&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_ASTERNBOX,		&EForm_ASTERNBOX,
	&EForm_BRITVIC2,		&EForm_ASTERNVIC,		&EForm_ASTERNVIC,		&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_MT_BACKFRONT,	&EForm_ASTERNWEAVE,		&EForm_ASTERNWEAVE,

		&EForm_BRITVIC3,		&EForm_ABRESTVIC,		&EForm_ABRESTVIC,		&EForm_MT_LR_FAR,		&EForm_MT_LR_FAR,		&EForm_MT_LR_FAR,		&EForm_ABRESTVIC,		&EForm_ABRESTVIC,
	&EForm_BRITVIC3,		&EForm_ABRESTVIC,		&EForm_ABRESTVIC,		&EForm_MT_LR_FAR,   	&EForm_MT_LR_FAR,		&EForm_MT_LEFTRIGHT,	&EForm_ABRESTECHL,		&EForm_ABRESTECHL,
	&EForm_BRITVIC3,		&EForm_ABRESTVIC,		&EForm_ABRESTVIC,		&EForm_MT_LR_FAR,		&EForm_MT_LR_FAR,		&EForm_MT_LEFTRIGHT,	&EForm_ABRESTECHR,		&EForm_ABRESTECHR,
	&EForm_BRITVIC3,		&EForm_ABRESTVIC,		&EForm_ABRESTVIC,		&EForm_MT_LR_FAR,		&EForm_MT_LR_FAR,		&EForm_MT_LEFTRIGHT,	&EForm_ABRESTABREST,	&EForm_ABRESTABREST,
	&EForm_BRITVIC3,		&EForm_ABRESTVIC,		&EForm_ABRESTVIC,		&EForm_MT_LEFTRIGHT,	&EForm_MT_LEFTRIGHT,	&EForm_MT_LEFTRIGHT,	&EForm_ABRESTASTERN,	&EForm_ABRESTASTERN,
	&EForm_BRITVIC3,		&EForm_ABRESTVIC,		&EForm_ABRESTVIC,		&EForm_MT_LR_FAR,		&EForm_MT_LR_FAR,		&EForm_MT_LEFTRIGHT,	&EForm_ABRESTDIAMOND,	&EForm_ABRESTDIAMOND,
		&EForm_BRITVIC3,		&EForm_ABRESTVIC,		&EForm_ABRESTVIC,		&EForm_MT_LR_FAR,		&EForm_MT_LR_FAR,		&EForm_MT_LEFTRIGHT,	&EForm_ABRESTBOX,		&EForm_ABRESTBOX,
	&EForm_BRITVIC3,		&EForm_ABRESTVIC,		&EForm_ABRESTVIC,		&EForm_MT_LR_FAR,		&EForm_MT_LR_FAR,		&EForm_MT_LEFTRIGHT,	&EForm_ABRESTWEAVE,		&EForm_ABRESTWEAVE,

		&EForm_BRITVIC4,		&EForm_ABOVEVIC,		&EForm_ABOVEVIC,		&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_ABOVEVIC,		&EForm_ABOVEVIC,
	&EForm_BRITVIC4,		&EForm_ABOVEVIC,		&EForm_ABOVEVIC,		&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_ABOVEECHL,		&EForm_ABOVEECHL,
	&EForm_BRITVIC4,		&EForm_ABOVEVIC,		&EForm_ABOVEVIC,		&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_ABOVEECHR,		&EForm_ABOVEECHR,
	&EForm_BRITVIC4,		&EForm_ABOVEVIC,		&EForm_ABOVEVIC,		&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_ABOVEABREST,		&EForm_ABOVEABREST,
	&EForm_BRITVIC4,		&EForm_ABOVEVIC,		&EForm_ABOVEVIC,		&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_ABOVEASTERN,		&EForm_ABOVEASTERN,
	&EForm_BRITVIC4,		&EForm_ABOVEVIC,		&EForm_ABOVEVIC,		&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_ABOVEDIAMOND,	&EForm_ABOVEDIAMOND,
		&EForm_BRITVIC4,		&EForm_ABOVEVIC,		&EForm_ABOVEVIC,		&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_ABOVEBOX,		&EForm_ABOVEBOX,
	&EForm_BRITVIC4,		&EForm_ABOVEVIC,		&EForm_ABOVEVIC,		&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_MT_ABOVEBELOW,	&EForm_ABOVEWEAVE,		&EForm_ABOVEWEAVE,

};
FormationType*	GetEscortTable(FormationTypeIndex formationtype)
{
	int thisformationtype= (((formationtype&FORMTYPE_INTER)>>(FORMTYPE_INTER_SH-FORMTYPE_INTERCHILD_SH))+(formationtype&FORMTYPE_WINGSQUAD))>> FORMTYPE_WING_SH;
		FormationType* formtype=Escort_Formations [thisformationtype];
	return formtype;
}

static	
struct WayPointOffsetBigTable
{
	WayPointOffset	list;
#pragma warning( disable: 4200)
	WaypointOffsetSub	rest[];
#pragma warning( default: 4200)
}
WPO_ESCFLIGHT=
{{	{
	{0,0,						0},
	{0,0,						0+FT_500 },
	{0,0,						0+FT_1000},                   
	{0,METRES2000,				0},
	{0,METRES2000,				0+FT_500 },
	{0,METRES2000,				0+FT_1000},                   
	{0,-METRES2000,				0},	
	{0,-METRES2000,				0+FT_500 },
	{0,-METRES2000,				0+FT_1000}, 
	
	{-5*SECS100,0,				FT_500},
	{-5*SECS100,0,				FT_500+FT_500 },
	{-5*SECS100,0,				FT_500+FT_1000},              
	{-5*SECS100,METRES2000,				FT_500},
	{-5*SECS100,METRES2000,				FT_500+FT_500 },
	{-5*SECS100,METRES2000,				FT_500+FT_1000},      
	{-5*SECS100,-METRES2000,				FT_500},
}},
{
	{-5*SECS100,-METRES2000,				FT_500+FT_500 },
	{-5*SECS100,-METRES2000,				FT_500+FT_1000},  

	{-10*SECS100,0,				FT_1000},
	{-10*SECS100,0,				FT_1000+FT_500 },
	{-10*SECS100,0,				FT_1000+FT_1000},             
	{-10*SECS100,METRES2000,				FT_1000},
	{-10*SECS100,METRES2000,				FT_1000+FT_500 },
	{-10*SECS100,METRES2000,				FT_1000+FT_1000}, 
	{-10*SECS100,-METRES2000,				FT_1000},
	{-10*SECS100,-METRES2000,				FT_1000+FT_500 },
	{-10*SECS100,-METRES2000,				FT_1000+FT_1000}, 

	{-15*SECS100,0,				FT_1500},
	{-15*SECS100,0,				FT_1500+FT_500 },
	{-15*SECS100,0,				FT_1500+FT_1000},             
	{-15*SECS100,METRES2000,				FT_1500},
	{-15*SECS100,METRES2000,				FT_1500+FT_500 },
	{-15*SECS100,METRES2000,				FT_1500+FT_1000}, 
	{-15*SECS100,-METRES2000,				FT_1500},
	{-15*SECS100,-METRES2000,				FT_1500+FT_500 },
	{-15*SECS100,-METRES2000,				FT_1500+FT_1000}, 
													                                                                                                             
	{-20*SECS100,0,				FT_2000},
	{-20*SECS100,0,				FT_2000+FT_500 },
	{-20*SECS100,0,				FT_2000+FT_1000},             
	{-20*SECS100,METRES2000,				FT_2000},
	{-20*SECS100,METRES2000,				FT_2000+FT_500 },
	{-20*SECS100,METRES2000,				FT_2000+FT_1000}, 
	{-20*SECS100,-METRES2000,				FT_2000},
	{-20*SECS100,-METRES2000,				FT_2000+FT_500 },
	{-20*SECS100,-METRES2000,				FT_2000+FT_1000}, 

	{-25*SECS100,0,				FT_2500},
	{-25*SECS100,0,				FT_2500+FT_500 },
	{-25*SECS100,0,				FT_2500+FT_1000},             
	{-25*SECS100,METRES2000,				FT_2500},
	{-25*SECS100,METRES2000,				FT_2500+FT_500 },
	{-25*SECS100,METRES2000,				FT_2500+FT_1000},             
	{-25*SECS100,-METRES2000,				FT_2500},
	{-25*SECS100,-METRES2000,				FT_2500+FT_500 },
	{-25*SECS100,-METRES2000,				FT_2500+FT_1000},          
	{0,0,				FT_2500},
}};

static	WayPointOffset
WPO_MAINFL=
{{

	{0,				0,						0},
	{-15*SECS100,	0,						FT_500},
	{-30*SECS100,	0,						FT_1000},

	{-50*SECS100,	0,						FT_1000},
	{-65*SECS100,	0,						FT_1500},
	{-80*SECS100,	0,						FT_2000},

	{-100*SECS100,	0,						FT_2000},
	{-115*SECS100,	0,						FT_2500},
	{-130*SECS100,	0,						FT_3000},

	{-150*SECS100,	0,						FT_3000},
	{-165*SECS100,	0,						FT_3500},
	{-180*SECS100,	0,						FT_4000},

	{-200*SECS100,	0,						FT_4000},
	{-215*SECS100,	0,						FT_4500},
	{-230*SECS100,	0,						FT_5000},

	{-250*SECS100,	0,						FT_5000},

}},
WPO_RAF=
{{
	{0,0,0},
	{+10*SECS100,0,-METRES50},
	{-10*SECS100,0,METRES50},
	{-20*SECS100,METRES300,METRES100},
	{-20*SECS100,-METRES300,METRES100},
	{-30*SECS100,METRES500,-METRES80},
	{-30*SECS100,METRES100,-METRES80},
	{-30*SECS100,-METRES400,-METRES80},
	{-30*SECS100,METRES900,-METRES80},
	{-30*SECS100,-METRES900,-METRES80},
	{-20*SECS100,METRES600,METRES100},
	{-20*SECS100,-METRES600,METRES100},
	{+10*SECS100,METRES1000,-METRES50},
	{+10*SECS100,-METRES1000,-METRES50},
	{-10*SECS100,METRES1000,METRES50},
	{-10*SECS100,-METRES1000,METRES50},
}},
WPO_CEILING=
{{
	{0,0,						METRES5000},
	{+10*SECS100,0,				METRES5000},
	{-10*SECS100,0,				METRES5000},
	{-20*SECS100,METRES300,	METRES5000},
	{-20*SECS100,-METRES300,	METRES5000},
	{-30*SECS100,METRES500,	METRES5000},
	{-30*SECS100,METRES100,	METRES5000},
	{-30*SECS100,-METRES400,	METRES5000},
	{-30*SECS100,METRES900,	METRES5000},
	{-30*SECS100,-METRES900,	METRES5000},
	{-20*SECS100,METRES600,	METRES5000},
	{-20*SECS100,-METRES600,	METRES5000},
	{+10*SECS100,METRES1000,	METRES5000},
	{+10*SECS100,-METRES1000,	METRES5000},
	{-10*SECS100,METRES1000,	METRES5000},
	{-10*SECS100,-METRES1000,	METRES5000},
}},
WPO_HIGH=
{{
	{0,0,						FT_10000},
	{-5*SECS100,0,				FT_10000},
	{-10*SECS100,0,				FT_10000},
	{-20*SECS100,METRES300,	METRES1100},
	{-20*SECS100,-METRES300,	METRES1100},
	{-30*SECS100,METRES500,	METRES1000},
	{-30*SECS100,METRES100,	METRES1000},
	{-30*SECS100,-METRES400,	METRES1000},
	{-30*SECS100,METRES900,	METRES1200},
	{-30*SECS100,-METRES900,	METRES1200},
	{-20*SECS100,METRES600,	METRES1100},
	{-20*SECS100,-METRES600,	METRES1100},
	{+10*SECS100,METRES1000,	METRES1000},
	{+10*SECS100,-METRES1000,	METRES1000},
	{-10*SECS100,METRES1000,	METRES1000},
	{-10*SECS100,-METRES1000,	METRES1000},

}},
WPO_FWDHIGH=
{{
	{200*SECS100,0,						METRES900},
	{210*SECS100,0,				METRES900},
	{200*SECS100,0,				METRES1000},
	{190*SECS100,METRES300,	METRES1100},
	{190*SECS100,-METRES300,	METRES1100},
	{180*SECS100,METRES500,	METRES1000},
	{180*SECS100,METRES100,	METRES1000},
	{180*SECS100,-METRES400,	METRES1000},
	{180*SECS100,METRES900,	METRES1200},
	{180*SECS100,-METRES900,	METRES1200},
	{190*SECS100,METRES600,	METRES1100},
	{190*SECS100,-METRES600,	METRES1100},
	{200*SECS100,METRES1000,	METRES1000},
	{200*SECS100,-METRES1000,	METRES1000},
	{210*SECS100,METRES1000,	METRES1000},
	{210*SECS100,-METRES1000,	METRES1000},
}},
WPO_FWDLVL=
{{
	{300*SECS100,0,						0},
	{310*SECS100,0,				-METRES50},
	{290*SECS100,0,				METRES50},
	{280*SECS100,METRES300,	METRES100},
	{280*SECS100,-METRES300,	METRES100},
	{270*SECS100,METRES500,	-METRES80},
	{270*SECS100,METRES100,	-METRES80},
	{270*SECS100,-METRES400,	-METRES80},
	{270*SECS100,METRES900,	-METRES80},
	{270*SECS100,-METRES900,	-METRES80},
	{280*SECS100,METRES600,	METRES100},
	{280*SECS100,-METRES600,	METRES100},
	{310*SECS100,METRES1000,	-METRES50},
	{310*SECS100,-METRES1000,	-METRES50},
	{290*SECS100,METRES1000,	METRES50},
	{290*SECS100,-METRES1000,	METRES50},
}},
WPO_FWDLOW=
{{
	{400*SECS100,0,						0-METRES300},
	{410*SECS100,0,				-METRES50-METRES300},
	{390*SECS100,0,				METRES50-METRES300},
	{380*SECS100,METRES300,	METRES100-METRES300},
	{380*SECS100,-METRES300,	METRES100-METRES300},
	{370*SECS100,METRES500,	-METRES80-METRES300},
	{370*SECS100,METRES100,	-METRES80-METRES300},
	{370*SECS100,-METRES400,	-METRES80-METRES300},
	{370*SECS100,METRES900,	-METRES80-METRES300},
	{370*SECS100,-METRES900,	-METRES80-METRES300},
	{380*SECS100,METRES600,	METRES100-METRES300},
	{380*SECS100,-METRES600,	METRES100-METRES300},
	{410*SECS100,METRES1000,	-METRES50-METRES300},
	{410*SECS100,-METRES1000,	-METRES50-METRES300},
	{390*SECS100,METRES1000,	METRES50-METRES300},
	{390*SECS100,-METRES1000,	METRES50-METRES300},
}},
WPO_LATE=
{{
	{-100*SECS100,0,						0},
	{-90*SECS100,0,				-METRES50},
	{-110*SECS100,0,				METRES50},
	{-120*SECS100,METRES300,	METRES100},
	{-120*SECS100,-METRES300,	METRES100},
	{-130*SECS100,METRES500,	-METRES80},
	{-130*SECS100,METRES100,	-METRES80},
	{-130*SECS100,-METRES400,	-METRES80},
	{-130*SECS100,METRES900,	-METRES80},
	{-130*SECS100,-METRES900,	-METRES80},
	{-120*SECS100,METRES600,	METRES100},
	{-120*SECS100,-METRES600,	METRES100},
	{-90*SECS100,METRES1000,	-METRES50},
	{-90*SECS100,-METRES1000,	-METRES50},
	{-110*SECS100,METRES1000,	METRES50},
	{-110*SECS100,-METRES1000,	METRES50},
}};
WayPointOffset		
WayPointOffsets_Escort=
{{
	{0,+METRES10,0},
	{0,0,0},
	{+10*SECS100,0,METRES10},
	{-10*SECS100,0,-METRES10},
	{0,-METRES200,0},
	{0,+METRES200,0},
	{0,0,+METRES50},
	{0,0,-METRES50},
}},

*WayPointOffsets_CourseSel[]=
{
	&WPO_MAINFL,
	&WPO_RAF	,
	&WPO_CEILING,
	&WPO_HIGH,
	&WPO_FWDHIGH,
	&WPO_FWDLVL,
	&WPO_FWDLOW,
	&WPO_LATE
};

void	formationitem::GetFollower_xyz (FormationTypeIndex	formationtype, FormationItemPtr leader)
{
	int formationpos = (formpos&InWingMAX) - 1;
	int thisformationtype= (formationtype&FORMTYPE_WINGSQUAD)>> FORMTYPE_WING_SH;
	FormationType* formtype=Ground_Formations [thisformationtype];

	if(leader == NULL)
	{
		leader=*this->leader;
	}
	Formation_xyz(leader->hdg,formtype,formationpos);
	despos += leader->World;
}

void	AirStruc::GetFollower_xyz (FormationTypeIndex	formationtype, AirStrucPtr leader)
{
	int formationpos = (formpos&InWingMAX) - 1;
	int thisformationtype= (formationtype&FORMTYPE_WING)>> FORMTYPE_WING_SH;
	FormationType* formtype=Aircraft_Formations [thisformationtype];

	if(leader == NULL)
	{
		leader=Leader();
		if (!leader)
			leader=this->fly.leadelt();
	}
	if (!Leader() && leader->follower==this && formationpos>1)
	{
		formationpos=formationpos/2+(formtype->numentries%10)-2;
	}
	Formation_xyz(leader->hdg,formtype,formationpos);
	despos += leader->World;
}

COORDS3D*	Item::Formation_xyz(ANGLES hdg,FormationType* formtype,int formindex)
{
	FormationPos	fp = formtype->wingpos [formindex];
#if defined(BOB_LINUX)
	if (fp.range==0 && fp.bearing.a==0 && fp.delta_alt==0 && formindex>0)
	{
		int k = formindex;
		fp.range     = (SLong)(FT_200 * (k + 1));
		fp.bearing   = (k & 1) ? ANGLES_110Deg : ANGLES_250Deg;
		fp.delta_alt = (SLong)(FT_50 * ((k + 1) / 2) * ((k & 1) ? 1 : -1));
	}
#endif
	ANGLES	brg=hdg+fp.bearing;

	Float	sinbearing,cosbearing;
	Math_Lib.high_sin_cos(brg,sinbearing,cosbearing);
	SLong	range;
	range = fp.range;
	{
		despos.X = sinbearing*range;
		despos.Z = cosbearing*range;
		despos.Y = fp.delta_alt;
	}

	return &despos;
}

void AirStruc::GetFlightLeader_xyz (FormationTypeIndex	formationtype, FormationItemPtr leader)

{
	int formationpos = (formpos&InFormMAX) - 1;
	int thisformationtype= (formationtype&(FORMTYPE_WING+FORMTYPE_SQUAD))>> FORMTYPE_WING_SH;
	FormationType* formtype=Squadron_Formations [thisformationtype];

	if(leader == NULL)
	{
		leader=fly.leadflight;
	}
	Formation_xyz(leader->hdg,formtype,formationpos);
	despos += leader->World;
}

void AirStruc::GetEscort_xyz (FormationTypeIndex	formationtype, FormationItemPtr leader)

{
	int formationpos = (formationtype&(FORMTYPE_INTERCHILD))>> FORMTYPE_INTERCHILD_SH;
	FormationType* formtype=GetEscortTable(formationtype);

	if(leader == NULL)
	{
		leader=fly.leadflight;
	}
	Formation_xyz(leader->hdg,formtype,formationpos);
	despos += leader->World;
}

void	AirStruc::GenWaypointOffsetSub(FormationTypeIndex formation,WaypointOffsetSub& wos,bool isescort)
{
	if (isescort)
	{
		int courseselindex=((formation&FORMTYPE_COURSEPAIR)>>FORMTYPE_COURSESEL_SH);
		if (courseselindex>=48)
		{
			INT3;
			courseselindex&=31;
		}
		WaypointOffsetSub*	coursesel=WPO_ESCFLIGHT.list.members+courseselindex;
		WaypointOffsetSub*	escortsel=
			WayPointOffsets_Escort.members+((formation&FORMTYPE_INTERPAIR)>>FORMTYPE_INTERPAIR_SH);
		wos.deltahori=coursesel->deltahori+escortsel->deltahori;
		wos.deltatime=coursesel->deltatime+escortsel->deltatime;
		wos.deltavert=coursesel->deltavert+escortsel->deltavert;
	}
	else
	{
		WayPointOffset*		table=WayPointOffsets_CourseSel[(formation&FORMTYPE_COURSESEL)>>FORMTYPE_COURSESEL_SH];
		WaypointOffsetSub*	coursesel=table->members+((formation&FORMTYPE_COURSEPOS)>>FORMTYPE_COURSEPOS_SH);
		wos=*coursesel;
	}
}

