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

#include	<stdlib.h>
#include	"DOSDEFS.H"
#include	"MYERROR.H"
#include	"WORLDINC.H"
#include	"MISSMAN2.H"
#include	"SHAPES.H"
#include "IMAGEMAP.H"
#include "FILEMAN.H"
#include	"WORLD.H"
#include	"BFNUMBER.H"
#include	"PERSONS2.H"
#include	"AAA.H"
#include	"AI.H"
#include	"SAVEGAME.H"
#include	"WINMOVE.H"
#include	"PLANETYP.H"
#include	"FLYMODEL.H"
#include 	"MYMATH.H"
#include 	"c:/Program Files/Borland/CBuilder/INCLUDE/Math.h"
#include 	"MYTIME.H"

FileNum	Persons2::FindNextBf( Persons2::BattlefieldType	& )	{} ;
Error	_Error ;
	Error::Error(){} ;
	Error::~Error(){} ;
Error	&	Error::ExitMode()	{} ;
Error	&	Error::Say( char	*, ... )	{} ;
RndVal	MathLib::rnd()	{return RndVal(0);} ;
shapestuff	SHAPESTUFF ;
	shapestuff::shapestuff(){};
	shapestuff::~shapestuff(){};
void	SendInitPacket()	{}
void	shapestuff::UnLoadRequiredShapes()	{} ;
MathLib	Math_Lib ;
struct	CDOpenFile
{int i;};
void 	fileman::setcdsavedata()	{};
void	fileman::SetupAreaFiles(FileNum*) {};
void	fileman::CloseAreaFiles() {};
void*	fileman::loadCDfile(FileNum,long,long,Bool) {};
void	fileman::pingCD()	{};

ImageMap	Image_Map ;
CON	ImageMap::ImageMap() {};
CON	ImageMap::~ImageMap() {};
void	ImageMap::UnLoadImageMapPtrs()	{} ;

WorldStuff::WorldStuff() {};
WorldStuff::~WorldStuff() {};

void	ItemBase::operator delete(void* v)
{

}

Bool	BITSET(void* v,ULong i)
{
	char* c=(char*)v;
	c+=i>>3;
	i=1<<(i&7);
	Bool rv=(*c&i)?FALSE:TRUE;
	*c|=i;
	return rv;
}

long	MULDIVSIN(long l1,long l2,long l3)
{
	__int64 v=l1;
	v*=l2;
	v/=l3;
	return(long)v;
}
ULong	SHDIVSIN(long l1,UByte l2,ULong l3)
{
	__int64 v=l1;
	v<<=l2;
	v/=l3;
	return(long)v;
}

long	MULSHSIN(long l1,long l2,UByte s)
{
	__int64 v=l1;
	v*=l2;
    v>>=s;
	return(long)v;
}


ULong   MathLib::a2iend(string& source)
{
	ULong   retval=0;
    while ((*source>='0') && (*source<='9'))
        retval=retval*10+(*(source++)&0x0f);
	return(retval);
}

ULong   MathLib::a2iend
			(   string& source,
                ULong& lengthdec)
{
	ULong   retval=0;
    while ((*source>='0') && (*source<='9'))
	{
		retval=retval*10+(*(source++)&0x0f);
		lengthdec--;
	}
	return(retval);
}
void	MathLib::Intercept( long x, long y, long z, long	&r, short	&h, short	&p )	
{
	double aa=atan2(x,z);
    h=aa*32768.0/M_PI;
    if (AbsSign(x)>AbsSign(z))
		r=x/sin(aa);
    else
    	r=z/cos(aa);
    aa=atan2(y,r);
    if (AbsSign(y)>AbsSign(r))
    	r=y/sin(aa);
    else
    	r=r/cos(aa);
    p=aa*32768.0/M_PI;        
} ;
void	MathLib::HighIntercept( long x, long y, long z, long	&r, short	&h, short	&p )	
{
	Intercept(x,y,z,r,h,p);
}
void	MathLib::sin_cos( ANGLES a, short	&s, short	&c )	
{
	double aa=(double)a*M_PI/32768.0;
    double ss=sin(aa);
    double cc=cos(aa);
	c=cc*32767.0;
    s=ss*32767.0;
}
void	MathLib::high_sin_cos( ANGLES a, short	&s, short	&c )
{
	double aa=(double)a*M_PI/32768.0;
    double ss=sin(aa);
    double cc=cos(aa);
	c=cc*32767.0;
    s=ss*32767.0;
}


SLong	mathlib_l_getsign(SLong v)	{if (v<0) return -1; else return 0;}
SLong	mathlib_l_applysign (SLong v,SLong s)	{if (s) return -v;else return v;}

void MathLib::DateFromSecs (SLong secs,SWord &day, SWord &month, SWord &year)
{

	SWord	daysinfullyears;
	SWord	daysinyear,leapyear;
	SWord	daysinfullmonths;

	day = (SWord)(1 + (secs / (int)SECSPERDAY));
	year = YearFromDays (day,daysinfullyears,leapyear);
	daysinyear = day - daysinfullyears;
	month =  MonthFromDays (daysinyear,daysinfullmonths,leapyear);
	day = daysinyear -  daysinfullmonths;
}

SWord MathLib::YearFromDays (SWord day, SWord &daysinfullyears, SWord &leapyear)
{
	SWord	year4,years;

	year4 = 4 * (day / (int)DAYSPER4YEAR);
	years = day % (int)DAYSPER4YEAR;
	years = years / (int)DAYSPERYEAR;

	if (years == 3)
	{
		leapyear =TRUE;
	}else
	{
		leapyear = FALSE;
	}

	daysinfullyears =  year4 *  (int)DAYSPER4YEAR / 4;
	daysinfullyears +=  (int)DAYSPERYEAR * years;

	years = years + year4;
	return (years);

}

SWord MathLib::MonthFromDays (SWord daysinyear, SWord &daysinfullmonth, SWord leapyear)
{
	SWord Days_in_Month[] =
	{
		31,28,31,30,31,30,31,31,30,31,30,31
	};

	SWord	truedays;
	SWord	i = 0;
	daysinfullmonth = 0;
	truedays = Days_in_Month[i];
	while (daysinyear >truedays)
	{
		daysinfullmonth += truedays;
		daysinyear -= truedays;
		i++;
		truedays = Days_in_Month[i];
		if ((i == 1) && leapyear == TRUE)
		{
			truedays += 1;
		}

	}
	return (i);

}
