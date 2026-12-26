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
#include	"NODE.H"
#include	"MAKEBF.H"
#include	"PERSONS2.H"
#include	"VIEWSEL.H"
#include	"TRANSITE.H"
#include	"MILES.H"
enum	{MAX_PACK_TARG=25};
ULong	
		GR_WPP_Rendevous=0,
		GR_WPP_Ingress=0,
		GR_WPP_Target=0,
		GR_WPP_Regroup=0,
		GR_WPP_Egress=0,
		GR_WPP_Disperse=0,
		GR_WPC_Rendevous=0,
		GR_WPC_Ingress=0,
		GR_WPC_Target=0,
		GR_WPC_Regroup=0,
		GR_WPC_Egress=0,
		GR_WPC_Disperse=0,

		GR_Pack_Target[10]={0},
		GR_Pack_Targ[MAX_PACK_TARG][2]={0},
		GR_Pack_Sq_Used[PT_GER_NONFLY+1]={0},
		GR_Pack_Home[8]={0},
		GR_Scram_Alt[8]={0},
		GR_Scram_AC[8]={0},
		GR_Scram_Skill[8]={0},
		GR_Scram_Squad[8]={0},
		GR_Pack_TakeTime[8][3]={0};

#define refto8(pre,pre2,post)	\
	pre##0##post=pre2 [0],\
	pre##1##post=pre2 [1], \
	pre##2##post=pre2 [2],	\
	pre##3##post=pre2 [3],	 \
	pre##4##post=pre2 [4],	  \
	pre##5##post=pre2 [5],	   \
	pre##6##post=pre2 [6],		\
	pre##7##post=pre2 [7]


#define refto5(pre,pre2,post)	\
	pre##0##post=pre2 [0],\
	pre##1##post=pre2 [1], \
	pre##2##post=pre2 [2],	\
	pre##3##post=pre2 [3],	 \
	pre##4##post=pre2 [4],	  \
	pre##5##post=pre2 [5]

#define	reftoG(pre,pre2)	\
	pre##0=pre2[0],		\
	pre##1=pre2[1],		\
	pre##2=pre2[2]		\

#define	reftoW(pre,mid,pre2)		\
	reftoG(pre##0##mid,pre2[0]),	\
	reftoG(pre##1##mid,pre2[1]),	\
	reftoG(pre##2##mid,pre2[2]),	\
	reftoG(pre##3##mid,pre2[3]),	\
	reftoG(pre##4##mid,pre2[4]),	\
	reftoG(pre##5##mid,pre2[5]),	\
	reftoG(pre##6##mid,pre2[6]),	\
	reftoG(pre##7##mid,pre2[7])

#define	pair(pre,pre2)	\
	pre##0=pre2[0],		\
	pre##1=pre2[1]

#define	pair04(pre,mid,pre2)	\
	pair(pre##0##mid,pre2 0]),	\
	pair(pre##1##mid,pre2 1]),	\
	pair(pre##2##mid,pre2 2]),	\
	pair(pre##3##mid,pre2 3]),	\
	pair(pre##4##mid,pre2 4])

#define	pair59(pre,mid,pre2)	\
	pair(pre##5##mid,pre2 5]),	\
	pair(pre##6##mid,pre2 6]),	\
	pair(pre##7##mid,pre2 7]),	\
	pair(pre##8##mid,pre2 8]),	\
	pair(pre##9##mid,pre2 9])

#define	pair04P(pre,mid,pre2)	\
	pair(pre##0##mid,pre2##0]),	\
	pair(pre##1##mid,pre2##1]),	\
	pair(pre##2##mid,pre2##2]),	\
	pair(pre##3##mid,pre2##3]),	\
	pair(pre##4##mid,pre2##4])

#define	pair59P(pre,mid,pre2)	\
	pair(pre##5##mid,pre2##5]),	\
	pair(pre##6##mid,pre2##6]),	\
	pair(pre##7##mid,pre2##7]),	\
	pair(pre##8##mid,pre2##8]),	\
	pair(pre##9##mid,pre2##9])


typedef	ULong&	ULongRef;

static	ULongRef
			GR_Pack_Target0=GR_Pack_Target[0],
			GR_Pack_Target1=GR_Pack_Target[1],
			GR_Pack_Target2=GR_Pack_Target[2],
			GR_Pack_Target3=GR_Pack_Target[3],
			GR_Pack_Target4=GR_Pack_Target[4],
			GR_Pack_Target5=GR_Pack_Target[5],
			GR_Pack_Target6=GR_Pack_Target[6],
			GR_Pack_Target7=GR_Pack_Target[7],
			GR_Pack_Target8=GR_Pack_Target[8],
			GR_Pack_Target9=GR_Pack_Target[9],
			refto8(GR_Scram_G,GR_Scram_Alt,_Alt),
			refto8(GR_Scram_G,GR_Scram_AC,_AC),
			refto8(GR_Scram_G,GR_Scram_Skill,_Skill),
			refto8(GR_Scram_G,GR_Scram_Squad,_Squad),
			refto5(GR_Pack_Sq,GR_Pack_Sq_Used,_Used),
			pair04(GR_Pack_Targ_F,_E,GR_Pack_Targ[),
			pair59(GR_Pack_Targ_F,_E,GR_Pack_Targ[),
			pair04P(GR_Pack_Targ_F1,_E,GR_Pack_Targ[1),
			pair59P(GR_Pack_Targ_F1,_E,GR_Pack_Targ[1),
			pair04P(GR_Pack_Targ_F2,_E,GR_Pack_Targ[2)
			;

#undef pair
#undef pair04
#undef pair59
#undef pair04P
#undef pair59P
#undef reftoW
#undef reftoG
#undef refto8
#undef refto5

#define pass 1
#include	"GLOBREFS.H"
#undef pass
#define pass 2
#include	"GLOBREFS.H"
#undef pass

void	Persons2::WipeGlobrefPackVars()
{
	int i; for (i=SGR_WPP_TakeOff;i<=SGR_WPP_Msg9;i++)
		Persons2::SetLoc(i,0);

}

void	Persons2::ClearGlobrefPackVars()
{
	int i; for (i=SGR_WPP_TakeOff;i<=SGR_WPP_Msg9;i++)
		if (Persons2::GetLoc(i)==-i)
			Persons2::SetLoc(i,0);

}
void	Persons2::ResetGlobrefPackVars()
{
	int i; for (i=SGR_WPP_TakeOff;i<=SGR_WPP_Msg9;i++)
		if (Persons2::GetLoc(i)==0)
			Persons2::SetLoc(i,-i);
}
void	Persons2::ClearGlobrefStaticVars()
{
	int i; for (i=SGR_WPP_TakeOff;i<=SGR_WPP_Msg9;i++)
		Persons2::SetLoc(i,0);
	for (i=E_first_Static;i<E_static_END;i++)
		names[i]=0;

}
void	Persons2::ClearGlobrefGlobalVars()
{
	int i; for (i=0;i<8;i++)
	{
		GR_Scram_Alt[i]=0,
		GR_Scram_AC[i]=0,
		GR_Scram_Skill[i]=0,
		GR_Scram_Squad[i]=0;
	}
	for (i=0;i<MAX_PACK_TARG;i++)
		GR_Pack_Target[i]=0;
	for (i=0;i<=PT_GER_NONFLY;i++)
		GR_Pack_Sq_Used[i]=0;
	for (i=E_first_Global;i<E_global_END;i++)
		names[i]=0;
} 

#if defined(BOB_LINUX)
extern	ULong GR_Pack_TakeTime[8][3];
#endif
#include	"BFREFS.G"

void	Persons2::SetLoc(int	locnum,int value)
{
	ULong imask=(((1L<<BFieldGlobalTable[locnum].fieldsize)>>1)-1);
	ULong omask=imask<<BFieldGlobalTable[locnum].fieldshift;
	ULong nmask=~omask;
	ULong i=*(ULong*)BFieldGlobalTable[locnum].reference;
	i&=nmask;
	value&=imask;
	value<<=BFieldGlobalTable[locnum].fieldshift;
	i|=value;
	*(ULong*)BFieldGlobalTable[locnum].reference=i;
}
#if defined(BOB_ONEDEF)
extern int BAD_RV;
#else
int BAD_RV=0x80000000;
#endif
int&	Persons2::GetLoc(int	locnum)
{
	static int i;
	ULong* p=(ULong*)BFieldGlobalTable[locnum].reference;
	if ((!p))
		return BAD_RV;
	i=*p;
	i>>=BFieldGlobalTable[locnum].fieldshift;
	ULong imask=(((1L<<BFieldGlobalTable[locnum].fieldsize)>>1)-1);
	i&=imask;
	return(i);
}
