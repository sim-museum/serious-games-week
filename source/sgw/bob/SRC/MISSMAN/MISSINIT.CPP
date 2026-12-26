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
#define F_SOUNDS
#define F_COMMON
#include	"FILES.G"
#include	"UNIQUEID.H"
#include	"PACKAGE.H"
#include	"MISSMAN2.H"
#undef	MISSMAN2_Included
#include	"MISSMAN2.H"
#include	"MYTIME.H"
#include	"MYMATH.H"
#include	"RANGES.H"
#include	"NODE.H"
#include	"ENUMBITS.M"
#include "SAVEGAME.H"
#include "PERSONS2.H"
#include	"SQDDIARY.H"
#include "NODEBOB.H"

Bool	beentomap;
MATHABLE	(SquadSelect);
ATMOSPHERE&	MissManCampSky()	{return Miss_Man.camp.Sky;}
int	MissManDawnTime()			{return Miss_Man.camp.dawntime;}
int	MissManDuskTime()			{return Miss_Man.camp.dusktime;}
int	MissManSunSouth()			{return Miss_Man.camp.sunsouth;}
#ifdef BOB_LINUX
extern "C" long bob_campaign_date(void)	{return (long)Miss_Man.camp.currdate;}
extern "C" long bob_campaign_time(void)	{return (long)Miss_Man.camp.currtime;}
extern "C" int  bob_campaign_blitz(void)	{return (long)Miss_Man.camp.currdate + (long)Miss_Man.camp.currtime >= (long)SEP7th1940 + (long)HR17;}
#endif

enum					{MAX_FLIGHT_NUM = 4,MAX_AC_IN_FLIGHT_NUM = 4};
typedef	Profile	AM;
typedef	Profile		BR;
typedef Profile	SM;
typedef	Directives::LW::Targ	Flags;
startinst(CampaignPackages, CampaignConvoy_Def)
			sizeof(CampaignPackages),
			FIL_VID_PHASE1BEGINS,
		FIL_NULL,
	
		UID_AF_Abbeville,
		UID_AF_Abbeville,
		true,
		JUL10th1940,
		JUL10th1940,
		JUL10th1940,
									AUG11th1940,

			MORNINGPERIODSTART,
		MORNINGPERIODSTART,
			HR06,
			HR20,
			SUNELEVDIST,
			1,
			SECLIEUTENANT,
			SKILL_REGULAR1,
			0,
		12,
		0,
					"Name",
			"Silver Eagle",
					{UID_NULL},
		Directives::LW::LWHISTORICALPHASE1A,
		Directives::RAF::HISTORICALSCENARIO_PHASE1,
		 FIL_NULL,
		 FIL_NULL,
	{
		{
			{
				{
							{0,4,32,32},
						BR::BR_WIDESTPOSSIBLE,
								{FTS_ASTERN, FTS_ASTERN, FTS_ASTERN, FTS_ASTERN},
						AM::AM_DECOYPATROL,
					12,12,12,0,
						1,
						   FT_10000
				},
				{
							{0,4,32,32},
						BR::BR_WIDESTPOSSIBLE,
								{FTS_ASTERN, FTS_ASTERN, FTS_ASTERN, FTS_ASTERN},
						AM::AM_RECON,
					1,0,0,0,
							1,
						   FT_15000

				},
				{
							{0,4,32,32},
						BR::BR_WIDESTPOSSIBLE,
								{FTS_ASTERN, FTS_ASTERN, FTS_ASTERN, FTS_ASTERN},
						AM::AM_LEVELBOMB,
					12,12,12,0,
						1,
						   FT_15000

				}
			},
			{
				{
					{	0.0},
					
				},
				{0}
			},
			{
				{
						{
				{	0.0, 1.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{1.0, 1.0, 1.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 1.0, 1.0, 1.0}},
						},
									{0,0,false,false,PT_ME110},
							0.3,
								0.4,
							 {0},
							15,
									Directives::LW::JU_ANY,
									0.50
				},

				{
						{
				{	0.0, 1.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.2, 0.2, 0.2, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.8, 0.8, 0.8, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 1.0, 1.0, 1.0}},
						},
									{0,0,false,false,PT_ME110},
							0.3,
								0.4,
							 {0},
							15,
									Directives::LW::JU_ANY,
									0.50
				},
				{
						{
				{	0.0, 1.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.5, 0.0, 0.0, 0.0, 0.0, 1.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.5, 0.0, 0.5, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.5, 0.5, 1.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.5, 0.0, 0.0}},
						},
									{0,0,false,false,PT_ME110},
							0.3,
								0.4,
							 {0},
							15,
									Directives::LW::JU_ANY,
									0.50
				},
				{
						{
				{	0.0, 1.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::FIGHTERSSTRAFFE,0,	30,			{1.0, 0.0, 0.6, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.5, 0.0, 0.5, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::FIGHTERSSTRAFFE,0,	30,			{0.0, 0.5, 0.4, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
						},
									{0,0,false,false,PT_ME110},
							0.3,
								0.4,
							 {0},
							15,
									Directives::LW::JU_ANY,
									0.50
				},
				{
						{
				{	1.0, 0.0,	  Flags::NONE,0,	1,		{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,		{0.3, 0.5, 0.5, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,		{0.2, 0.0, 0.0, 0.0, 0.0, 0.2}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,		{0.3, 0.0, 0.5, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,		{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,		{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,		{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,		{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,		{0.4, 0.5, 0.0, 1.0, 1.0, 0.8}},
						},
									{0,0,false,false,PT_ME110},
							0.4,
								0.3,
							 {0},
							2,
									Directives::LW::JU_ANY,
									0.50
				},

				{
						{
				{	1.0, 0.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.5, 0.5,	  Flags::NONE,0,	30,		{0.8, 0.5, 0.0, 1.0, 1.0, 0.5}},
				{	0.5, 0.5,	  Flags::NONE,0,	30,		{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,		{0.2, 0.5, 1.0, 0.0, 0.0, 0.0}},
				{	0.5, 0.5,	  Flags::NONE,0,	30,		{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.5, 0.5,	  Flags::NONE,0,	30,		{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.5, 0.5,	  Flags::NONE,0,	30,		{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.5, 0.5,	  Flags::NONE,0,	30,		{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.5, 0.5,	  Flags::NONE,0,	30,		{0.0, 0.0, 0.0, 0.0, 0.0, 0.5}},
						},
									{0,0,false,false,PT_ME110},
							0.3,
								0.4,
							 {0},
							8,
									Directives::LW::JU_ANY,
									0.50
				},

				{
						{
				{	0.0, 1.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::FIGHTERSSTRAFFE,0,	30,			{0.5, 0.5, 0.0, 1.0, 1.0, 1.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.5, 0.5, 1.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::FIGHTERSSTRAFFE,0,	30,			{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
						},
									{0,0,false,false,PT_ME110},
							0.4,
								0.4,
							 {0},
							2,
									Directives::LW::JU_AM,
									0.50
				},
				{
						{
				{	0.0, 1.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::FIGHTERSSTRAFFE,0,	30,			{0.5, 0.5, 0.0, 1.0, 1.0, 1.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.5, 0.5, 1.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::FIGHTERSSTRAFFE,0,	30,			{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
						},
									{0,0,false,false,PT_ME110},
							0.4,
								0.4,
							 {0},
							2,
									Directives::LW::JU_AM,
									0.50
				},
				{
						{
				{	1.0, 0.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,1,	30,					{0.9, 1.0, 0.0, 1.0, 0.7, 1.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.1, 0.0, 0.0, 0.0, 0.2, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 1.0, 0.0, 0.0, 0.0}},
						},
									{0,0,false,false,PT_ME110},
							0.2,
								0.4,
							 {0},
							8,
									Directives::LW::JU_NONE,
									0.50
				},
				{
						{
				{	1.0, 0.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,1,	30,					{1.0, 0.5, 0.0, 1.0, 1.0, 1.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.5, 1.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
						},
									{0,0,false,false,PT_ME110},
							0.2,
								0.4,
							 {0},
							2,
									Directives::LW::JU_AM,
									0.50
				},
				{
						{
				{	1.0, 0.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	40,					{0.0, 1.0, 0.0, 0.0, 0.0, 0.5}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	40,					{1.0, 0.0, 0.0, 1.0, 1.0, 0.5}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0  , 0  , 0  , 0  , 0  , 0  }},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 1.0, 0.0, 0.0, 0.0}},
						},
									{0,0,false,false,PT_ME110},
							0.4,
								0.4,
							 {0},
							2,
									Directives::LW::JU_NONE,
									0.50
				},
				{
						{
				{	0.0, 1.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::FIGHTERSSTRAFFE,0,	30,			{1.0, 1.0, 1.0, 1.0, 1.0, 1.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::FIGHTERSSTRAFFE,0,	30,			{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
						},
									{0,0,false,false,PT_ME110},
							0.4,
								0.4,
							 {0},
							2,
									Directives::LW::JU_AM,
									0.50
				},
				{
						{
				{	1.0, 0.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,3,	30,					{1.0, 1.0, 0.0, 1.0, 1.0, 1.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 1.0, 0.0, 0.0, 0.0}},
						},
									{0,0,false,false,PT_ME110},
							0.2,
								0.4,
							 {0},
							8,
									Directives::LW::JU_NONE,
									0.50
				},
				{
						{
				{	1.0, 0.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,5,	30,					{1.0, 1.0, 0.0, 1.0, 1.0, 1.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	1.0, 0.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 1.0, 0.0, 0.0, 0.0}},
						},
									{0,0,false,false,PT_ME110},
							0.1,
								0.4,
							 {0},
							2,
									Directives::LW::JU_NONE,
									0.50
				},
				{
						{
				{	0.0, 1.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::FIGHTERSSTRAFFE,0,	30,			{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::FIGHTERSSTRAFFE,0,	30,			{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{1.0, 1.0, 0.0, 1.0, 1.0, 1.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 1.0, 0.0, 0.0, 0.0}},
						},
									{0,0,false,false,PT_ME110},
							0.4,
								0.4,
							 {0},
							2,
									Directives::LW::JU_NONE,
									0.50
				},
				{
						{
				{	0.0, 1.0,	  Flags::NONE,0,	1,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::FIGHTERSSTRAFFE,0,	30,			{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::FIGHTERSSTRAFFE,0,	30,			{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{1.0, 1.0, 0.0, 1.0, 1.0, 1.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 0.0, 0.0, 0.0, 0.0}},
				{	0.0, 1.0,	  Flags::NONE,0,	30,					{0.0, 0.0, 1.0, 0.0, 0.0, 0.0}},
						},
									{0,0,false,false,PT_ME110},
							0.4,
								0.4,
							 {0},
							2,
									Directives::LW::JU_NONE,
									0.50
				},
				},
		},
 		{
			{
				{
						 BR::BR_B_ANYRAF,
								 AM::AM_PATROL,
									 FT_15000,
					{
									0,
									SM::SM_NOTFIGHTERS,
								FTW_RAFVIC
					},
					{
									6,
									SM::SM_NOTBOMBERS,
								FTW_RAFVIC
					},
				},
				{
						 BR::BR_B_ANYRAF,
								 AM::AM_INTERCEPT,
									 FT_15000,
					{
									0,
									SM::SM_NOTFIGHTERS,
								FTW_RAFVIC
					},
					{
									12,
									SM::SM_NOTBOMBERS,
								FTW_RAFVIC
					},
				},
				{
						 BR::BR_B_ANYRAF,
								 AM::AM_INTERCEPT,
									 FT_15000,
					{
									3,
									SM::SM_NOTFIGHTERS,
								FTW_RAFVIC
					},
					{
									0,
									SM::SM_NOTBOMBERS,
								FTW_RAFVIC
					},
				},
				{
						 BR::BR_B_ANYRAF,
								 AM::AM_INTERCEPT,
									 FT_15000,
					{
									12,
									SM::SM_NOTFIGHTERS,
								FTW_RAFVIC
					},
					{
									0,
									SM::SM_NOTBOMBERS,
								FTW_RAFVIC
					},
				},
				{
						 BR::BR_B_ANYRAF,
								 AM::AM_INTERCEPT,
									 FT_15000,
					{
									12,
									SM::SM_NOTFIGHTERS,
								FTW_RAFVIC
					},
					{
									0,
									SM::SM_NOTBOMBERS,
								FTW_RAFVIC
					},
			},
				{
						 BR::BR_B_ANYRAF,
								 AM::AM_INTERCEPT,
									 FT_15000,
					{
									12,
									SM::SM_NOTFIGHTERS,
								FTW_RAFVIC
					},
					{
									0,
									SM::SM_NOTBOMBERS,
								FTW_RAFVIC
					},
				},
			},	
			{
																Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																AM::AM_INTERCEPT,
											2,6,
						0.3,0.1,0.0,
							0.3,0.0,0.0,
																1.0,
													true,
																Directives::RAF::Dir::ONESQ,
			},
			{
				{
																	Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																	AM::AM_INTERCEPT,
												2,6,
							0.0,0.3,0.0,
								0.0,0.0,0.0,
																	1.0,
														true,
																	Directives::RAF::Dir::ONESQ,
				},
				{
																	Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																	AM::AM_INTERCEPT,
												2,6,
							0.1,0.0,0.0,
								0.0,0.0,0.0,
																	1.0,
														true,
																	Directives::RAF::Dir::ONESQ,
				},
				{
																	Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																	AM::AM_INTERCEPT,
												2,3,
							0.0,0.0,0.0,
								0.0,0.0,0.0,
																	0.0,
														true,
																	Directives::RAF::Dir::ONESQ,
				},
				{
																	Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																	AM::AM_INTERCEPT,
												2,3,
							0.0,0.0,0.0,
								0.0,0.0,0.0,
																	0.0,
														true,
																	Directives::RAF::Dir::BIGW,
				},
				{
																	Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																	AM::AM_INTERCEPT,
												2,6,
							0.3,0.1,0.0,
								0.3,0.0,0.0,
																	1.0,
														true,
																	Directives::RAF::Dir::ONESQ,
				},
				{
																	Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																	AM::AM_INTERCEPT,
												2,6,
							0.3,0.1,0.0,
								0.3,0.0,0.0,
																	1.0,
														true,
																	Directives::RAF::Dir::ONESQ,
				},
				{
																	Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																	AM::AM_INTERCEPT,
												2,6,
							0.3,0.1,0.0,
								0.3,0.0,0.0,
																	1.0,
														true,
																	Directives::RAF::Dir::ONESQ,
				},
				{
																	Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																	AM::AM_INTERCEPT,
												2,6,
							0.3,0.1,0.0,
								0.3,0.0,0.0,
																	1.0,
														true,
																	Directives::RAF::Dir::ONESQ,
				},
				{
																	Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																	AM::AM_INTERCEPT,
												2,6,
							0.3,0.1,0.0,
								0.3,0.0,0.0,
																	1.0,
														true,
																	Directives::RAF::Dir::ONESQ,
				},
				{
																	Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																	AM::AM_INTERCEPT,
												2,6,
							0.3,0.1,0.0,
								0.3,0.0,0.0,
																	1.0,
														true,
																	Directives::RAF::Dir::ONESQ,
				},
				{
																	Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																	AM::AM_INTERCEPT,
												2,6,
							0.3,0.1,0.0,
								0.3,0.0,0.0,
																	1.0,
														true,
																	Directives::RAF::Dir::ONESQ,
				},
				{
																	Directives::RAF::MTB_ANTIALL-Directives::RAF::MTB_ANTISWEEP,
																	AM::AM_INTERCEPT,
												2,6,
							0.3,0.1,0.0,
								0.3,0.0,0.0,
																	1.0,
														true,
																	Directives::RAF::Dir::ONESQ,
				},
			}
 		}
	},
endinst(CampaignPackages, CampaignConvoy_Def);
startinst(CampaignStatic, CampaignRadar_Def)
			sizeof(CampaignStatic),
			FIL_VID_PHASE2BEGINS,
		FIL_NULL,
	
		UID_AF_Caffiers,
		UID_AF_Caffiers,
		true,
		JUL10th1940,
		AUG12th1940,
		AUG12th1940,
			AUG23rd1940,
			MORNINGPERIODSTART,
		MORNINGPERIODSTART,
			HR06,
			HR18,
			SUNELEVDIST,
			1,
			SECLIEUTENANT,
			SKILL_REGULAR1,
			0,
		12,
		0,
					"Name",
			"Silver Eagle",
				{UID_NULL},
		Directives::LW::LWHISTORICALPHASE2A,
		Directives::RAF::HISTORICALSCENARIO_PHASE2,
		 FIL_NULL,
		 FIL_NULL,

endinst(CampaignStatic, CampaignRadar_Def);
startinst(CampaignStatic, CampaignAirfields_Def)
			sizeof(CampaignStatic),
			FIL_VID_PHASE3BEGINS,
		FIL_NULL,
	
		UID_AF_Caffiers,
		UID_AF_Caffiers,
		true,
		JUL10th1940,
		AUG24th1940,
		AUG24th1940,
			SEP6th1940,
			MORNINGPERIODSTART,
		MORNINGPERIODSTART,
			HR06,
			HR18,
			SUNELEVDIST,
			1,
			SECLIEUTENANT,
			SKILL_REGULAR1,
			0,
		12,
		0,
					"Name",
			"Silver Eagle",
					{UID_NULL},
		Directives::LW::LWHISTORICALPHASE3A,
		Directives::RAF::HISTORICALSCENARIO_PHASE3,
		 FIL_NULL,
		 FIL_NULL,


endinst(CampaignStatic, CampaignAirfields_Def);
startinst(CampaignStatic, CampaignBlitz_Def)
			sizeof(CampaignStatic),
			FIL_VID_PHASE4BEGINS,
		FIL_NULL,
	
		UID_AF_Caffiers,
		UID_AF_Caffiers,
		true,
		JUL10th1940,
		SEP7th1940,
		SEP7th1940,
			SEP15th1940,
			MORNINGPERIODSTART,
		MORNINGPERIODSTART,
			HR06,
			HR18,
			SUNELEVDIST,
			1,
			SECLIEUTENANT,
			SKILL_REGULAR1,
			0,
		12,
		0,
					"Name",
			"Silver Eagle",
					{UID_NULL},
		Directives::LW::LWHISTORICALPHASE4A,
		Directives::RAF::HISTORICALSCENARIO_PHASE4,
		 FIL_NULL,
		 FIL_NULL,

endinst(CampaignStatic, CampaignBlitz_Def);

startinst(CampaignStatic, CampaignScramble_Def)
			sizeof(CampaignStatic),
			FIL_VID_PHASE4BEGINS,
		FIL_NULL,
	
		UID_AF_Caffiers,
		UID_AF_Caffiers,
		true,
		JUL10th1940,
		SEP7th1940,
		SEP7th1940,
			SEP15th1940,
			MORNINGPERIODSTART,
		MORNINGPERIODSTART,
			HR06,
			HR18,
			SUNELEVDIST,
			1,
			SECLIEUTENANT,
			SKILL_REGULAR1,
			0,
		12,
		0,
					"Name",
			"Silver Eagle",

					{UID_NULL},
		Directives::LW::LWHISTORICALPHASE1A,
		Directives::RAF::HISTORICALSCENARIO_PHASE1,
		 FIL_NULL,
		 FIL_NULL,

endinst(CampaignStatic, CampaignScramble_Def);

#define FIL(f1,f2)		FIL_##f1,FIL_##f2
#define FIL2(f1)		FIL_##f1,FIL_##f1
#define FILTO(f1)		FIL_##f1,FIL_##f1##_TO

#define BAN(f1,f2)		BANDIT##f1,BANDIT##f2

MissMan::CampaignName	MissMan::currcampaignnum	= MissMan::INTROCAMPAIGN;
CampaignBase			*MissMan::campaigntable[MAXCAMPAIGNNUM]
						={
							&CampaignConvoy_Def,
							&CampaignRadar_Def,
							&CampaignAirfields_Def,
							&CampaignBlitz_Def,
							&CampaignScramble_Def
						 };


Campaign&	Campaign::operator=(CampaignBase*	b)
{
	char	*s=(char*)b,
			*t=(char*)this;

	int i; for (i=b->garbage;i--;)
		*t++=*s++;
	s=(char*)&CampaignConvoy_Def + b->garbage;
	for (i=CampaignConvoy_Def.garbage-b->garbage;i--;)
		*t++=*s++;
	for (i=sizeof(Campaign)-CampaignConvoy_Def.garbage;i--;)
		*t++=0;
	garbage=sizeof(Campaign);
	CampaignInit();
	return *this;
}
Campaign&	Campaign::operator+=(CampaignBase*	b)
{
	char	*s=(char*)b,
			*t=(char*)this;

	for (int i=b->garbage;i--;)
		*t++=*s++;
	return *this;
}
Campaign&	Campaign::operator=(CampaignZero&	b)
	{
		return operator=(&b);
	}

Campaign&	Campaign::operator+=(CampaignZero&	b)
	{
		return operator+=(&b);
	}


void	Campaign::CampaignInit()
{
	Squad_Diary.EmptyDiary();
	strcpy(MMC.PlayerName,Save_Data.CommsPlayerName);

	InitIcons();
	curracceltype=ACCEL_RAIDSPD;
	accelrates[ACCEL_PAUSED]=0;
	accelrates[ACCEL_NORMAL]=1;
	accelrates[ACCEL_RAIDSPD]=20;
	accelrates[ACCEL_RECONNSPD]=40;
	accelrates[ACCEL_NONRAIDSPD]=300;
	accelrates[ACCEL_DIALOGSPEED]=1;
	{for (int i=SQ_BR_START+1;i<SQ_BR_END;i++)
			thisweekreview.Note(Node_Data[SquadNum(i)].AcType(),PeriodReview::AVAILSTART,Node_Data[SquadNum(i)].acavail);
	}
	{for (int i=SQ_LW_START+1;i<SQ_MAX;i++)
		if (GruppenPtr(Node_Data[SquadNum(i)])->periodsuntilready!=Gruppen::BUSY_IN_EUROPE)
			thisweekreview.Note(Node_Data[SquadNum(i)].AcType(),PeriodReview::AVAILSTART,Node_Data[SquadNum(i)].acavail);
	}
	fav.decelon=0;
	fav.flyon = 0;
	fav.flyon |= AS_SMALL_ENGAGEMENT;
	fav.flyon |= AS_LARGE_ENGAGEMENT;
	fav.flyon |= AS_LOSSES;
	fav.flyon |= AS_TARG;
	fav.flyonfav = 0;
	fav.geschwadertype = 4;
	Dead_Stream.ClrWorldDead();	

	Todays_Packages.WipeAll();

	LWDirectivesResults::SetUpLWDirectives(lwdir);
	RAFDirectivesResults::SetUpRAFDirectives(rafdir);

	if (Todays_Packages.localplayer==NAT_RAF)
	{
		Save_Data.mapfilters|=FILT_RAFINTERCEPTS;
		Save_Data.mapfilters|=FILT_RAFPATROLS;
		Save_Data.mapfilters|=FILT_LWARROWS;
		Save_Data.mapfilters%=	FILT_RECONN;
		Save_Data.mapfilters%=FILT_BOMBERS;


	}
	else
	{
		Save_Data.mapfilters%=FILT_RAFINTERCEPTS;
		Save_Data.mapfilters%=FILT_RAFPATROLS;
		Save_Data.mapfilters%=FILT_LWARROWS;
		Save_Data.mapfilters|=FILT_RECONN;
		Save_Data.mapfilters|=FILT_BOMBERS;
	}

	Save_Data.mapfilters|=FILT_LWTARGETLINES;
	
	Save_Data.mapfilters|=FILT_RAFSAG;
	Save_Data.mapfilters|=FILT_LWSAG;

	Sky.SetMissionConditions ();

	playeracnum = 0;
		playersquadron=0;
}

bool	Campaign::ChkEndCampaign()
{
	bool retval = false;
	wincamp = false;

	return(retval);
}
void Atmosphere::SetMissionTemp (SWord month)
{
	int maxt[12] =	{3,5,8,12,20,25,25,25,23,15,10,5};
	int mint[12] =	{-10,-10,-5,0,2,8,10,10,8,6,0,-6};
	int maxtemp, mintemp;
	FP		delta;
	FP		hr12 = SECSPERDAY/2;

	

	maxtemp = maxt[month];
	mintemp = mint[month];

	delta = MMC.currtime - hr12;
	if (delta < 0 )
		delta = - delta;
	delta = hr12 - delta;
	Temp0 = (maxtemp - mintemp) * delta / hr12;
	FP var = Math_Lib.rnd (7);
	var = var - 3;
	TempVar = TempVar + var;
	if (TempVar > 10)
		TempVar = 10;
	if (TempVar < -10)
		TempVar = -10;
	Temp0 = 273 + Temp0 + TempVar + mintemp;

}
void Atmosphere::SetMissionPress (SWord month)
{



	FP delta;
	delta = month - 6;
	if (delta < 0)
		delta = - delta;
	if (delta < 3)
	{
		Press0 = 1001 + TempVar;
	}else
	{
		Press0 = 999 - TempVar;
	}

	ContrailBandCentre = FEET2CM(32000);
	ContrailBandWidth = FEET2CM(4000);

	FP ChanceBad = 0.5 + 0.5 * FCos(month * 6.2831853 / 12.0);
	ChanceBad = 819.2 + 8192.0 * ChanceBad;
	if(Math_Lib.rnd() > ChanceBad)
	{
		Conditions = 0;
		Visibility = 4000000;

	}
	else
	{
		Visibility = 4000000;
		if (Temp0 < 273)
			Conditions = 2;
		else
			Conditions = 1;
	}

	if (		(Press0 < 980)
			&&	(MMC.currtime <  HR09)
		)
		MistInValley = true;
	else
		MistInValley = false;

	CloudLayer = 457200;
}
#if BOB_LINUX
static void bob_wx_campaign_sky(Atmosphere& a)
{
	{ const char* e = getenv("BOB_WEATHER_LOOK"); if (e && *e == '0') return; }
	if (Miss_Man.currcampaignnum == MissMan::SCRAMBLECAMPAIGN) return;
	const int daynum = int((MMC.currdate - JUL10th1940) / SECSPERDAY);
	const int period = MMC.currtime < MIDDAYPERIODSTART ? 0 : (MMC.currtime < AFTERNOONPERIODSTART ? 1 : 2);
	unsigned int h = unsigned(daynum * 3 + period + 1) * 0x9E3779B1u;
	h ^= h >> 16; h *= 0x85EBCA6Bu; h ^= h >> 13; h *= 0xC2B2AE35u; h ^= h >> 16;
	enum { CLEAR, HAZY, FAIR, BROKEN, OVERCAST, RAIN } kind;
	if (daynum >= 0 && daynum < 68)
	{
		const HistoricInfo::Day& d = NodeData::historicinfo.day[daynum];
		const HistoricInfo::WeatherType w = period == 0 ? d.morning : (period == 1 ? d.midday : d.afternoon);
		switch (w)
		{
		case HistoricInfo::CLEAR:		kind = (h % (period == 0 ? 3u : 4u)) == 0 ? HAZY : CLEAR; break;
		case HistoricInfo::CLOUD30:		kind = FAIR; break;
		case HistoricInfo::CLOUD60:		kind = BROKEN; break;
		case HistoricInfo::OVERCAST:	kind = OVERCAST; break;
		default:						kind = RAIN; break;
		}
	}
	else
	{
		const unsigned r = h % 100u;
		kind = r < 25 ? CLEAR : r < 35 ? HAZY : r < 60 ? FAIR : r < 72 ? BROKEN : r < 87 ? OVERCAST : RAIN;
	}
	static const char* nm[6] = { "clear", "hazy", "fair", "broken", "overcast", "rain" };
	static const int vis_m[6] = { 40000, 9000, 28000, 22000, 14000, 4000 };
	switch (kind)
	{
	case CLEAR:		a.SetMissionClouds(0,0,0, 0,0,0, 0,0,0, FT_8000,FT_16000,32); break;
	case HAZY:		a.SetMissionClouds(0,0,0, 0,0,0, 0,0,0, FT_8000,FT_16000,32); break;
	case FAIR:		a.SetMissionClouds(0,0,0, 0,0,0, 0,0,0, FT_8000,FT_16000,140); break;
	case BROKEN:	a.SetMissionClouds(FEET2CM(5500),FEET2CM(6500),160, 0,0,0, 0,0,0, FT_8000,FT_16000,230); break;
	case OVERCAST:	a.SetMissionClouds(FEET2CM(3500),FT_5000,230, 0,0,0, 0,0,0, FT_8000,FT_16000,51); break;
	default:		a.SetMissionClouds(FEET2CM(1500),FT_3000,255, FT_6000,FT_8000,240, 0,0,0, 0,0,0); break;
	}
	a.Visibility = FP(vis_m[kind]) * 100;
	a.Conditions = (kind == RAIN) ? ((a.Temp0 < 273) ? 2 : 1) : 0;
	if (getenv("BOB_TRACE_WEATHER"))
		fprintf(stderr, "[weather] campaign day %d period %d: %s, visibility %d m\n", daynum, period, nm[kind], vis_m[kind]);
}
#endif
void Atmosphere::SetMissionConditions ()
{
	FCRD wind_at_zero, wind_at_alt;

  	SWord	month = 0;
	SWord	day = 0,year = 0;
	Math_Lib.DateFromSecs (MMC.currdate, day,month,year);

	SetMissionTemp (month);
	SetMissionPress (month);
	SetMissionDensity();
	SetMissionClouds();

	SetMissionWind(month);
 
	SWord Latitude = 51;
	SetMissionDawnDusk(Latitude, MMC.currdate, MMC.dawntime, MMC.dusktime);
#if BOB_LINUX
	bob_wx_campaign_sky(*this);
#endif
}

void	Campaign::NextMission()
{

	Sky.SetMissionConditions ();
	
}
void	Campaign::ModifySkill(int groupnum, int daysonduty)
{
}
void	Campaign::RotateFlightsCheck()
{
}
void	Campaign::ReplenishAcStock()
{
}
void	Campaign::RotateMiGSquadron(int squad)
{
}
void	Campaign::ChkRotateMiGSquadrons()
{

}
void	Campaign::ModifyMiGAggressionLevel(int squad)
{
}
void	Campaign::NextDay()
{
	currdate += SECSPERDAY;

}

float& LastWeekReview::DecayingLossRate(PlaneTypeSelect	actype)
{
	switch(actype)
	{
	case	PT_SPIT_A:
	case	PT_SPIT_B:	return rafloss[0];
	case	PT_HURR_A:
	case	PT_HURR_B:	return rafloss[1];
	case	PT_ME109:	return lwloss[0];	
	case	PT_ME110:	return lwloss[1];	
	case	PT_JU87:	return lwloss[2];	
	case	PT_DO17:	
	case	PT_JU88:	
	case	PT_HE111:;
	}
	return lwloss[3];
}

void LastWeekReview::SetNote(enum PlaneTypeSelect pt,enum PeriodReview::ReviewType rv,int newvalue)
{
	TypeStats* record;
	switch(pt)
	{
	default_neverreferenced;
	case	PT_SPIT_A:
	case	PT_SPIT_B:	record=raf+0;	break;
	case	PT_HURR_A:
	case	PT_HURR_B:	record=raf+1;	break;
	case	PT_ME109:	record=lw+0;	break;
	case	PT_ME110:	record=lw+1;	break;
	case	PT_JU87:	record=lw+2;	break;
	case	PT_DO17:	record=lw+3;	break;
	case	PT_JU88:	record=lw+4;	break;
	case	PT_HE111:	record=lw+5;	break;
	}
	record->totalkills[rv]=newvalue;
}

int LastWeekReview::Note(enum PlaneTypeSelect pt,enum PeriodReview::ReviewType rv,int delta)
{
	if (delta==0)
		return 0;
	TypeStats* record;int offset;
	switch(pt)
	{
	default_neverreferenced;
	case	PT_SPIT_A:
	case	PT_SPIT_B:	record=raf;offset=+0;		break;
	case	PT_HURR_A:
	case	PT_HURR_B:	record=raf;offset=+1;		break;
	case	PT_ME109:	record=lw;offset=+0;		break;
	case	PT_ME110:	record=lw;offset=+1;		break;
	case	PT_JU87:	record=lw;offset=+2;		break;
	case	PT_DO17:	record=lw;offset=+3;		break;
	case	PT_JU88:	record=lw;offset=+4;		break;
	case	PT_HE111:	record=lw;offset=+5;		break;
	}
	switch(rv)
	{
	case DESTROY:
		if (pt>=PT_GER_FLYABLE)
		{
			lwtodaylosses+=delta;
			if (offset>2)
				lwloss[2]+=delta;
			else
				lwloss[offset]+=delta;

			lw[offset].totallosses += delta;
		}
		else
		{
			raftodaylosses+=delta;
			if (pt>=PT_HURR_A)
				acproductiondelta[1]-=delta;
			else
				acproductiondelta[0]-=delta;
			rafloss[offset]+=delta;

			raf[offset].totallosses += delta;
		}
	break;
	case CREATE:
		if (pt<PT_GER_FLYABLE)
			if (pt>=PT_HURR_A)
				acproductiondelta[1]+=delta;
			else
				acproductiondelta[0]+=delta;
	break;
	}
	return (record[offset].totalkills[rv]+=delta);
}

int LastWeekReview::Note(enum PlaneTypeSelect claimer,enum PlaneTypeSelect claim,int delta)
{
	if (delta==0)
		return 0;
	LastWeekReview::ReviewType rv=KILL2;
	switch(claim)
	{
	case	PT_ME109:
	case	PT_SPIT_A:
	case	PT_SPIT_B:	rv=KILL0;	break;
	case	PT_ME110:
	case	PT_HURR_A:
	case	PT_HURR_B:	rv=KILL1;	break;
	default:;
	}
	return Note(claimer,rv,delta);	
}

void	LastWeekReview::ClearToday()
{
	if (lwtodaylosses>=lwrecordlosses)
		lwrecordlosses=lwtodaylosses+5;
	if (raftodaylosses>=rafrecordlosses)
		rafrecordlosses=raftodaylosses+5;
	lwtodaylosses=0;
	raftodaylosses=0;
	if (acproductiondelta[0]<0)
		dayssincedeltapos[0]++;
	if (acproductiondelta[1]<0)
		dayssincedeltapos[1]++;
	acproductiondelta[0]=acproductiondelta[1]=0;
	rafloss[0]*=0.90;
	rafloss[1]*=0.90;
	lwloss[0]*=0.90;
	lwloss[1]*=0.90;
	lwloss[2]*=0.90;
}
