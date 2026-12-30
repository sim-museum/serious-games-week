#ifndef __MFC_INCLUDED
#define	__MFC_INCLUDED
#include	"ENUMBITS.M"
#include	"FLYINIT.H"
#pragma optimize( "g", off )
#define	THIS_FILE_DEFINED
#ifdef _DEBUG
#undef THIS_FILE
#define THIS_FILE __FILE__
#endif

MATHABLE(SquadSelect)
#ifndef _DEBUG
#pragma message(__HERE__ "Non-debug version: global optimisation enabled when safe!")
#pragma optimize( "g", on )
#endif
#define	REALISTIC_SPOTTING_COUNTS
#include "RANGES.H"
#include "PACKAGE.H"
#include "MISSMAN2.H"
#include "NODEBOB.H"
#endif



