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

#ifndef	NDEBUG

#ifdef	_FXTEST_
const	int	AOFF_LEFTIN = 142;
const	int	AOFF_RIGHTIN = 144;
const	int	AOFF_ENGLEFT = 145;
const	int	AOFF_ENGRIGHT = 146;
static bool	logDamage = false;
#endif

#define	DBGMEMTEST
#endif

	#include	"DOSDEFS.H"
#define F_GRAFIX
#define F_BATTLE
	#include	"FILES.G"
	#include 	"MYERROR.H"
	#include	"FILEMAN.H"
	#include 	"PALETTE.H"
	#include	"MYANGLES.H"
	#include	"WORLDINC.H"
	#include	"ANIMDATA.H"

	#include	"3DDEFS.H"
 	#include	"WORLD.H"
	#include	"SHAPES.H"
	#include	"3DCOM.H"
#define MATRIX_CODE_REQ
	#include	"MATRIX.H"
	#include	"POLYGON.H"
	#include	"3DCODE.H"
	#include	"SHPBLD.H"
	#include	"LANDSCAP.H"

	#include	"MYTIME.H"

	#include	"KEYTEST.H"

	#include	"FLYMODEL.H"
	#include	"TRANSITE.H"
	#include	"MYMATH.H"
	#include	"SAVEGAME.H"
	#include	"MISSMAN2.H"
	#include	"VIEWSEL.H"
	#include	"LNCHRDAT.H"
	#include	"SPEED.H"
	#include	"MILES.H"
	#include	"BOXCOL.H"
	#include	"SHPWEAP.H"
	#include	"DEATHNUM.G"
	#include "MONOTXT.H"
	#include <stdio.h>

	#include	"SHPINSTR.H"
	#include	"MODINST.H"
	#include	"WEAPPAK.H"
	#include	"MODEL.H"
	#include	"SMKTRL.G"
#include	"WINMOVE.H"
#include	"PERSONS2.H"
#include	<string.h>
#include	"REPLAY.H"
	#include	"SHAPENAM.H"
#include "FASTMATH.H"
#include	"SQDDIARY.H"

FastMath fastMath;
ULong FastMath::fastSqrtTable[0x10000];
SWord FastMath::tableCode1[65536];
SWord FastMath::tableCode2[257];
#include	"ANIMMOVE.H"
#include	"INTCOCK.H"
#include	"SMKTRLS.H"
#include	"BOBHISTG.H"

#ifdef	_DRAW_COLBOX_
#include	"OVERLAY.H"
#endif

const	Float	REV_PER_MIN = 65.536/6.;
const	ULong	MAX_TIME_OFF_SCREEN_SMOKE	= 4500;
const	ULong	MAX_TIME_OFF_SCREEN_VAPOUR	= 3000;

const float	MIN_SAMP_DIST = (512.f * float(Timer_Code.FRAMETIME));
const float	MIN_SAMP_DIST_SQUARED = MIN_SAMP_DIST*MIN_SAMP_DIST;

static	int	poopy = 0;

static	void*	poopitem;

#ifdef	__WATCOMC__
	extern	"C" SLong ASM_GetFadeColour(SLong, SLong );
#else
#ifdef	__MSVC__
extern	"C" void XASM_GetFadeColour(void);
#pragma warning (disable:4035)
inline	SLong ASM_GetFadeColour(SLong a, SLong b)
{
#if defined(BOB_LINUX) && (defined(__i386__) || defined(__x86_64__))
	SLong r; __asm__ volatile ("call XASM_GetFadeColour" : "=a"(r) : "a"(a), "d"(b) : "ecx","cc","memory");
	return r;
#elif defined(BOB_LINUX)
	(void)b; return a;
#else
	_asm {
		mov		eax,a
		mov		edx,b
		call	XASM_GetFadeColour
	}
#endif
}
#pragma warning (default:4035)
#endif
#endif

	class shape	SHAPE;

	shape::InterpProc*	*shape::InterpTable;
	UByteP				shape::animflags;
	SLong				shape::fade_start,
						shape::fade_end,
						shape::object_dist;

	FPMATRIX_PTR 		shape::fpobject_matrix;
	Obj3DPtr	  		shape::object_obj3d;
	FPMATRIX_PTR 		shape::fprealobject_matrix;

	CLib3D*				shape::g_lpLib3d;
	Colour				shape::colour;
	HMATERIAL			shape::hMaterial;

	ColourRange			shape::range;
	ImageMapNumber		shape::image;

	SWord 				shape::shapescale,
						shape::AnimWeaponPack;

	shape::GlobalAnimTime	shape::globalanimtime;
	TrailRecord		shape::traillist[REAL_MAX_VAPOURS];
	DoPointStruc		*shape::newco;
	 UByte		shape::lastdamage[8];
	 UByte		shape::laststationdamage[8];
	 UByteP		shape::lastdamptr;
	 UWord		shape::HitThisOffset;
	 Bool			shape::CommsDamage;
	 Bool			shape::CollisionOn;

	 DoPointStruc		shape::CylPnt1;
	 DoPointStruc		shape::CylPnt2;
	 Bool				shape::VapourCyl;

	 UByte	shape::VapourAnim;
	 Bool		shape::IsSubShape;
	LightVec	shape::TransLightVector;
	LightVec	shape::TransViewVector;
	LightVec	shape::ViewLightVector;
	FPMATRIX	shape::light_matrix;
	Bool		shape::ClearMorph;
			static	SWord	vsin_ang;
	SWord		shape::v_sin_ang;
	SWord		shape::v_cos_ang;

	UByte	shape::RandTable[256];
	ViewPoint*	shape::View_Point;

	SByte	shape::VapDeadList[REAL_MAX_VAPOURS];
	int		shape::VapDeadCnt;
	UWord 	shape::andedFlags;
	UWord 	shape::oredFlags;
	SWord 	shape::polyVertCount;
	DoPointStruc* shape::polyVertIndex[64];
	bool	shape::specularEnabled;
	bool	shape::doingHW3D;
	AirStrucPtr	shape::globinitairitem;
	SWord	shape::oldAlphaSwitch;
	Bool	shape::DamageNow;
	SLong	shape::CollisionCnt;
	Bool	shape::FixUpCollision;
	SphTreeTypeP	shape::SphereTree;
	SphTreeTypeP	shape::SphereTreeTable;
	UByte	shape::SphereList[256];
	SLong	shape::GlobSphereCnt;
	Bool	shape::DrawnClouds;
	ItemPtr	shape::damage_ItemPtr;
	animptr	shape::damage_AnimPtr;
	SLong	shape::damage_Scale;
   ShapeNum shape::damage_Shape;
    SLong	shape::damage_GrpElmt;
	animptr	shape::damage_GrpAnimPrev;
	animptr	shape::damage_GrpAnimNext;
	UByteP	shape::damage_GrpPrev;
	UByteP	shape::damage_GrpNext;
	UByteP	shape::damage_Sdptr;
	SWord shape::dotNLineFadeValue;
	ItemPtr	shape::pTrailItm;
	Float	shape::DistScale;

	ULong	shape::shadedRGBlo;
	ULong	shape::shadedRGBhi;
	ULong	shape::shadedRGBamb;
	ULong	shape::staticRGBlo;
	ULong	shape::staticRGBhi;
	ULong	shape::staticRGBamb;

	bool	shape::fSpecialShade;
	bool	shape::fPolyPitShade;
	animptr	shape::damage_GrpTokenDep;
	animptr	shape::GlobalAdptr;
	UByte	shape::damage_ItemState;
	UByte	shape::current_level;
	UByte	shape::IsAircraft;

	bool	shape::oldMipMapState;

	FPMATRIX		shape::subMatrix;
	FPMATRIX_PTR	shape::subMatrixP;

	SLong	shape::gunsightX;
	SLong	shape::gunsightY;
	SLong	shape::gunsightZ;
	ULong	shape::gunsightmvel;

	SLong	shape::animlag;

	SLong	shape::anim_posesize;
	SLong	shape::anim_framesize;
	FPMATRIX_PTR	shape::fpanim_matrix;
	FPMATRIX_PTR	shape::fplight_matrix;
	FPMATRIX		shape::anim_matrix;
	FPMATRIX		shape::animlight_matrix;
	Coords3D		shape::anim_translation;

	void*	shape::theBlokeAnimPtr;
	bool	shape::interactivefound;
	void*	shape::globalSdptr;
	SWord	shape::lastMX;
	SWord	shape::lastMY;
	bool	shape::lastMPressed;

	SLong	shape::vd_width;
	SLong	shape::vd_height;
	Float	shape::vd_hoD;
	SLong	shape::vd_originx;
	SLong	shape::vd_originy;

	bool	shape::reargunner_active;
	SWord	shape::reargunner_index;
	SWord	shape::reargunner_launcher;
	AirStrucPtr	shape::reargunner_item;
	SWord	shape::gunner_minHdg;
	SWord	shape::gunner_arcHdg;
	SWord	shape::gunner_minPitch;
	SWord	shape::gunner_arcPitch;
	SLong	shape::reargunner_pivotx;
	SLong	shape::reargunner_pivoty;
	SLong	shape::reargunner_pivotz;
	SWord	shape::reargunner_launchtime;

	MyGroundVectorPtr	shape::damage_GrpOffset;

	SWordP	shape::intAnimMatrixPtr;
	SWord	shape::intSubAnimMatrix[9];
	SWord	shape::reargunner_cockpitindex;

	ULong	shape::bakRGBlo;
	ULong	shape::bakRGBhi;
	ULong	shape::bakRGBamb;

	float	shape::movegunmatrix[9];

	Coords3D	shape::reargunner_eyeoffset;

	float	shape::anim_interpolatefrac;
	bool	shape::anim_firstframe;
	UByteP	shape::anim_nextframe;

	int		shape::anim_interpolatemul;
	int 	shape::anim_morphframe;
	void*	shape::theNextBlokeAnimPtr;

	UByte	shape::alphaRestore[32];
	SWord	shape::alphaRestoreCnt;

	int		shape::collisionDepth;

	ColBoxInfo	shape::lastColBox;

#ifndef	NDEBUG

#define AFX_CDECL __cdecl
typedef char CHAR;
#define CONST               const
typedef CONST CHAR *LPCSTR, *PCSTR;
typedef LPCSTR LPCTSTR;
void AFX_CDECL AfxTrace(LPCTSTR lpszFormat, ...);

#endif


class	Bollox
{
public:
	Bollox(const char*	theName)
	{
	}

	~Bollox()
	{
	}
};

shape::shape()
{
	InterpTable = new InterpProc*[dosetglassrangeno+1];

	if (InterpTable)
	{
		InterpTable[dopointno] 				= &dopoint;
		InterpTable[dopolygonno] 			= &dopolygon;
		InterpTable[dosetlcno] 				= &dosetlc;
		InterpTable[dosetcolourno] 			= &dosetcolour;
		
		InterpTable[dolineno] 				= &doline;
		InterpTable[doretno] 				= &doret;
		InterpTable[doifcrossno] 			= &doifcross;
		InterpTable[dogosubno] 				= &dogosub;

		InterpTable[doifeqno] 				= &doifeq;
		InterpTable[doifneno] 				= &doifne;		
		InterpTable[donopno] 				= &donop;
		InterpTable[dogroupno] 				= &dogroup;

		InterpTable[dogotono] 				= &dogoto;
		InterpTable[doendno] 				= &doend;
		InterpTable[dowindowdialno] 		= &dowindowdial;
		InterpTable[doattitudeno] 			= &doattitude;

		InterpTable[dodotno] 				= &dodot;
		InterpTable[doscalesizeno] 			= &doscalesize;
		InterpTable[dogunsightno] 			= &dogunsight;
		InterpTable[dowheelsprayno] 		= &dowheelspray;

		InterpTable[doifbrightno] 			= &doifbright;
		InterpTable[doquikpolyno] 			= &doquikpoly;
		InterpTable[dofadeenvelopeno] 		= &dofadeenvelope;
		InterpTable[dowhiteoutno] 			= &dowhiteout;

		InterpTable[donpointsno] 			= &donpoints;
		InterpTable[don4cmpntsno] 			= &don4cmpnts;
		InterpTable[do4cmpntno] 			= &do4cmpnt;
		InterpTable[dondupvecno] 			= &dondupvec;

		InterpTable[dondeltapointsno]		= &dondeltapoints;
		InterpTable[dodrawsunno] 			= &dodrawsun;
		InterpTable[dosetcolour256no] 		= &dosetcolour256;
		InterpTable[doswitchno] 			= &doswitch;

		InterpTable[dosetcolourallno] 		= &dosetcolourall;
		InterpTable[dopoint2xno] 			= &dopoint2x;
		InterpTable[do4cmpt2xno] 			= &do4cmpt2x;
		InterpTable[doifcaseno] 			= &doifcase;

		InterpTable[donincpntsno] 			= &donincpnts;
		InterpTable[dotransparentonno] 		= &dotransparenton;
		InterpTable[dotransparentoffno] 	= &dotransparentoff;
		InterpTable[dosphereno] 			= &dosphere;

		InterpTable[dosmokedonno] 			= &dosmokedon;
		InterpTable[dosmokedoffno] 			= &dosmokedoff;
		InterpTable[donormalno] 			= &donormal;
		InterpTable[dosmoothpolyno] 		= &dosmoothpoly;

		InterpTable[dovectorno] 			= &dovector;
		InterpTable[dotransformlightno] 	= &dotransformlight;
		InterpTable[dolshadeonno] 			= &dolshadeon;
		InterpTable[dorelpolyno] 			= &dorelpoly;

		InterpTable[donspheresno]	 		= &donspheres;
		InterpTable[donspheresimapdno]	 	= &donspheresimapd;
		InterpTable[doweaponoffno] 			= &doweaponoff;
		InterpTable[dodrawreflectpolyno] 	= &dodrawreflectpoly;

		InterpTable[doresetanimno] 			= &doresetanim;
		InterpTable[dospinno] 				= &dospin;
		InterpTable[dosetcolourhno] 		= &dosetcolourh;
		InterpTable[doquiksmoothpolyno]		= &doquiksmoothpoly;

		InterpTable[doreposno] 				= &dorepos;
		InterpTable[dodepthcolourno] 		= &dodepthcolour;
		InterpTable[dodepthpolyno] 			= &dodepthpoly;
		InterpTable[doimagemapno] 			= &doimagemap;

		InterpTable[docreateipolyno] 		= &docreateipoly;
		InterpTable[docreateivertno] 		= &docreateivert;
		InterpTable[dodrawipolyno] 			= &dodrawipoly;
		InterpTable[docopyivertno] 			= &docopyivert;

		InterpTable[dosmthrelpolyno] 		= &dosmthrelpoly;
		InterpTable[doquikrelpolyno] 		= &doquikrelpoly;
		InterpTable[donsubsno] 				= &donsubs;
		InterpTable[dobitsofffxno] 			= &dobitsofffx;

		InterpTable[doondamagedno] 			= &doondamaged;
		InterpTable[dosetmipmapno] 			= &dosetmipmap;
		InterpTable[donvecno] 				= &donvec;
		InterpTable[donextvecno] 			= &donextvec;

		InterpTable[donpoint2xno] 			= &donpoint2x;
		InterpTable[docallshapeno] 			= &docallshape;
		InterpTable[dosmokepntno] 			= &dosmokepnt;
		InterpTable[dobitsoffno] 			= &dobitsoff;

		InterpTable[doplumepntno] 			= &doplumepnt;
		InterpTable[doisphereno] 			= &doisphere;
		InterpTable[docreaterpolyno] 		= &docreaterpoly;
		InterpTable[dodrawipolysno] 		= &dodrawipolys;

		InterpTable[domappolyno] 			= &domappoly;
		InterpTable[dosetmapmapno] 			= &dosetmapmap;
		InterpTable[do3dbreakno] 			= &do3dbreak;
		InterpTable[docylinderno] 			= &docylinder;

		InterpTable[dontpointsno] 			= &dontpoints;
		InterpTable[dosetmapoffno] 			= &dosetmapoff;
		InterpTable[dosetmappingplanerno]	= &dosetmappingplaner;
		InterpTable[dosetmappingtanno] 		= &dosetmappingtan;

		InterpTable[dosmktrailno] 			= &dosmktrail;
		InterpTable[dooffsetpntno] 			= &dooffsetpnt;
		InterpTable[doicylinderno] 			= &doicylinder;
		InterpTable[dodrawbetweenno] 		= &drawbetween;

		InterpTable[docreatebumppolyno] 	= &docreatebpoly;
		InterpTable[docopybvertno] 			= &docopybvert;
		InterpTable[dodrawbpolyno] 			= &dodrawbpoly;
		InterpTable[dodrawrpolyno] 			= &dodrawrpoly;

		InterpTable[dodrawopolyno] 			= &dodrawopoly;
		InterpTable[dorealisphereno] 		= &dorealisphere;
		InterpTable[dolauncherno] 			= &dolauncher;
		InterpTable[dodialno] 				= &dodial;

		InterpTable[docompassno] 			= &docompass;
		InterpTable[doiswitchno] 			= &doiswitch;
		InterpTable[doinclnno] 				= &doincln;
		InterpTable[doanimationno] 			= &doanimation;

		InterpTable[docollisionno] 			= &docollision;
		InterpTable[dodamageno] 			= &dodamage;
		InterpTable[doeffectno] 			= &doeffect;
		InterpTable[dodrawstationno]		= &dodrawstation;
		InterpTable[docaserangeno]			= &docaserange;
		InterpTable[doifpilotedno]			= &doifpiloted;
		InterpTable[donivertsno]			= &doniverts;

		InterpTable[dotrifanno]				= &dotrifan;
		InterpTable[dotrizagno]				= &dotrizag;
		InterpTable[dotrifanflatno]			= &dotrifanflat;
		InterpTable[dotrizagflatno]			= &dotrizagflat;

		InterpTable[dostretchpointno]		= &dostretchpoint;
		InterpTable[dostretchmapno]			= &dostretchmap;

		InterpTable[doflipvectorno]			= &doflipvector;
		InterpTable[doflipnvecno]			= &doflipnvec;

		InterpTable[domorphpointno]			= &domorphpoint;
		InterpTable[domorphnpointsno]		= &domorphnpoints;
		InterpTable[douserealtimeno]		= &douserealtime;
		InterpTable[dotimerphaseno]			= &dotimerphase;
		InterpTable[dobloblineno]			= &doblobline;
		InterpTable[dowheeldamageno]		= &dowheeldamage;
		InterpTable[dolightno]				= &dolight;
		InterpTable[dolighttimerno]			= &dolighttimer;
		InterpTable[dodigitdialno]			= &dodigitdial;
		InterpTable[donianimvertsno]		= &donianimverts;
		InterpTable[dosetluminosityno]		= &dosetluminosity;
		InterpTable[dobitsoffcockno]		= &dobitsoffcock;
		InterpTable[domorphsphereno]		= &domorphsphere;
		InterpTable[domorphcylinderimapdno]	= &domorphsphereimapd;
		InterpTable[doheathazeno]			= &doheathaze;

		InterpTable[doifhard3dno]			= &doifhard3d;
		InterpTable[domorphnsphrsno]		= &domorphnsphrs;
		InterpTable[domorphnsphrsimapdno]	= &domorphnsphrsimapd;

		InterpTable[dosetposeno]			= &dosetpose;
		InterpTable[doenvanimno]			= &doenvanim;
		InterpTable[dontrianglesno]			= &dontriangles;
		InterpTable[donmaxpointsno]			= &donmaxpoints;
		InterpTable[doanimmatrixno]			= &doanimmatrix;
		InterpTable[dobitsoffblokeno]		= &dobitsoffbloke;
															
		InterpTable[dosetmaterialtypeno]	= &dosetmaterialtype;
		InterpTable[doanimtransformno]		= &doanimtransform;
		InterpTable[docreatemirrorno]		= &docreatemirror;
		InterpTable[dointeractivehitboxno]	= &dointeractivehitbox;
		InterpTable[dotmorphnpointsno]		= &dotmorphnpoints;

		InterpTable[doabsolutetimerphaseno] = &doabsolutetimerphase;
		InterpTable[doanimtransformhpno]	= &doanimtransformhp;
		InterpTable[doontimerno]			= &doontimer;
		InterpTable[dofingerno]				= &dofinger;
		InterpTable[donanimvecno]			= &donanimvec;

		InterpTable[doambientonno]			= &doambienton;
		InterpTable[doambientoffno]			= &doambientoff;
		InterpTable[domovegunno]			= &domovegun;

		InterpTable[dosetglassrangeno] 		= &dosetglassrange;
		InterpTable[dobitsoffcockunsetno]	= &dobitsoffcockunset;
		InterpTable[doneedleno]				= &doneedle;
		InterpTable[dosetblendtypeno]		= &dosetblendtype;
		InterpTable[dousefadeenvelopeno]	= &dousefadeenvelope;

		InterpTable[dorestorealphano]		= &dorestorealpha;
		InterpTable[docollisiongotono]		= &docollisiongoto;
		InterpTable[dosetzbiasno]			= &dosetzbias;
		
		InterpTable[0] 						= &donop;
	}
	else
		_Error.EmitSysErr(__FILE__":Could not create interptable!");

	int		i;

	shape_ptr = NULL;
	draw_data = NULL;

	globalanimtime.centisec =
		globalanimtime.tnthssec =
		globalanimtime.secs = 0;

	animflags = new UByte [MAXANIMFLAG];

	for (i=0; i < REAL_MAX_VAPOURS; i++)
	{
		traillist[i].thelist = NULL;
		traillist[i].lifetime = 0;
		traillist[i].nopoints = 0;
		traillist[i].bitshift = 0;
		traillist[i].nextlist = 0;
		traillist[i].beendrawn = 0;
		traillist[i].LaunchCountdown = -1;
		traillist[i].SampleTime = 0;
		traillist[i].FakePointPtr = NULL;
		traillist[i].SmkDescPtr = NULL;
		traillist[i].cloudlaunched = FALSE;
		traillist[i].transient = 0;
		traillist[i].currTime = 0;

#ifdef	_SMOKETRAILDEBUG_
		traillist[i].theItemPtr=NULL;
#endif

	}

	for (i=0; i < 8; i++)
	{
		lastdamage[i] = 0;
		laststationdamage[i] = 0;
	}

	lastdamptr = 0;
	HitThisOffset = 0;
	CommsDamage = FALSE;
	CollisionOn = FALSE;

	VapourAnim = 0;

	for (i = 0; i < 256; i++)
		RandTable[i] = (Math_Lib.rnd() >> 8);

	newco = shpco;
#ifndef	_NO_VERTEX_SHARING_HDR
	for ( i = 1; i <= MAX_DOPOINTS; i++ )
	{
		newco->info.setDoPointNum( i );
		newco++;
	}
#endif
	newco = shpco;

	object_obj3d = NULL;
	DoWhiteFade = 0;
	VapDeadCnt = 0;

	ClosestGap = 1000000;
	RequiredRange = 40000;
	WingSpan = 35 * 16 * 2;
	ValidGunSight = FALSE;
	globinitairitem = NULL;
	FixUpCollision = FALSE;
	CollisionCnt = 0;

	AnimDeltaList = new ReplayAnimOffsets[sizeof(PolyPitAnimData)];
	SphereTree= NULL;
	SphereTreeTable = new SphTreeType[256];
	GlobSphereCnt = 0;
	OldWhiteFade = 0;
	DrawnClouds = FALSE;
	MaxMuzzles = 0;
	damage_ItemPtr = NULL;
	damage_AnimPtr = ANIM_NULL;
	damage_Scale = 0;
	pTrailItm = NULL;
	damage_Shape = (ShapeNum) 0;
	damage_Sdptr = NULL;

	animptr	poo;
	SetGroupDamage(-1,NULL,NULL,poo,poo,poo);

	ClosestGap2 = 1000000;

	poopitem = NULL;

	damage_GrpTokenDep = ANIM_NULL;
	newprobecnt = 0;

	radarTimer = -1;
	fSpecialShade=false;
	fPolyPitShade=false;
	globinititem = NULL;

	damage_ItemState = 0;

	subMatrixP = &subMatrix;

	fpanim_matrix = NULL;
	fplight_matrix = &animlight_matrix;

	lastMX = 0;
	lastMY = 0;

	damage_GrpOffset = NULL;

	reargunner_active = false;
	reargunner_cockpitindex = 0;

	collisionDepth = 0;

	lastMActive = false;
}

shape::~shape()
{
	delete InterpTable;
	delete []AnimDeltaList;
	delete animflags;
	delete []SphereTreeTable;
	pTrailItm = NULL;
}

inline double ARCCOS(double x,double pi)
{
	double temp=(1.-x*x)/(x*x);
	bool xneg=x<0?true:false;
#if defined(BOB_LINUX)
	temp = atan2(sqrt(temp), 1.0);
#else
	_asm{
		fld temp;
		fsqrt;
		fld1;
		fpatan;
		fstp temp;
	}
#endif
	if (xneg) temp=pi-temp;
	return temp;
}

void calcSpecular(Float& specDot,Float& lightDot,SLong& specular,SLong& specFlip)
{
	double pi;
#if defined(BOB_LINUX)
	pi = 3.14159265358979323846;
#else
	_asm
	{
		fldpi;
		fstp pi;
	}
#endif

	double spa=ARCCOS(specDot,pi);
	double lia=ARCCOS(lightDot,pi);

	if (spa<pi/2. && lia<pi/2.)
	{
		double delta=spa-lia; delta=delta<0?-delta:delta;

		if (delta<pi/4.)
		{
			delta=double(specMax)*(1.-delta/(pi/4.));
			specFlip=SLong(delta);
			if (specFlip<0)	specFlip=0;
			else if (specFlip>specMax) specFlip=specMax;
		}
		else specFlip=0;
	}
	else specFlip=0;

	spa+=pi; if (spa>pi) spa=2*pi-spa;
	lia+=pi; if (lia>pi) lia=2*pi-lia;

	if (spa<pi/2. && lia<pi/2.)
	{
		double delta=spa-lia; delta=delta<0?-delta:delta;

		if (delta<pi/4.)
		{
			delta=double(specMax)*(1.-delta/(pi/4.));
			specular=SLong(delta);
			if (specular<0)	specular=0;
			else if (specular>specMax) specular=specMax;
		}
		else specular=0;
	}
	else specular=0;
}

void shape::UpdateGlobalFlags(int ft)
{
	SLong	temp;

	temp = globalanimtime.centisec + ft;

	if(temp<globalanimtime.centisec)
	{
		temp = globalanimtime.centisec - 0x07FFFFFFF;
		temp = temp + ft;
	}

	globalanimtime.centisec = temp;
	globalanimtime.tnthssec = temp/10;
	globalanimtime.secs = temp/100;

}

Bool	bOldZState;

Bool	bPlayerTextures;

void shape::SetLineAndDotShade(itemptr ip,ViewPoint* vp)
{
#ifdef	_PROCDEBUG_
	Bollox("0");
#endif
	const SLong FADE_DIST=FT_50;
	const SLong HALF_FADE_DIST=FADE_DIST>>1;
	if (ip && vp && ((ip->shape==BULLT2) || (ip->shape==BULLET) || (IsAircraft && current_level>=2)))
	{
		Float fintensity=-TransLightVector.nj.f*TransViewVector.nj.f;
		fintensity*=Float(32385);
		SLong top_intens=fintensity;
		top_intens+=32385;
		top_intens/=232;
		top_intens=280-top_intens;
		if (top_intens>256)	top_intens=256;
		else if (top_intens<0) top_intens=0;
		dotNLineFadeValue=top_intens;
	}
	else dotNLineFadeValue=-1;
}

void shape::process_shape(	CLib3D			*lib3d,
							ViewPoint*		vp,
							Obj3DPtr 	this_obj3d,
							FPMATRIX_PTR 	this_matrix,
							Bool			subshape,
							FPMATRIX_PTR 	this_objmatrix)
{
	g_lpLib3d=lib3d;
	
	Smoke_Trails.SetGraphLib(lib3d);
	Smoke_Trails.SetDoPoints(newco);

	if (fSpecialShade)
	{
		staticRGBlo=	Land_Scape.currentLighting.landAmbientCollo.col();
		staticRGBhi=	Land_Scape.currentLighting.landAmbientColhi.col();
		staticRGBamb=	Land_Scape.currentLighting.landAmbientColamb.col();
		shadedRGBlo=	staticRGBlo;
		shadedRGBhi=	staticRGBhi;
		shadedRGBamb=	staticRGBamb;
	}
	else
	{
		staticRGBlo=	Land_Scape.currentLighting.staticAmbientCollo.col();
		staticRGBhi=	Land_Scape.currentLighting.staticAmbientColhi.col();
		staticRGBamb=	Land_Scape.currentLighting.staticAmbientColamb.col();
		shadedRGBlo=	Land_Scape.currentLighting.shadedAmbientCollo.col();
		shadedRGBhi=	Land_Scape.currentLighting.shadedAmbientColhi.col();
		shadedRGBamb=	Land_Scape.currentLighting.shadedAmbientColamb.col();
	}

	LIGHTINGDESC lightDesc;
	lightDesc.lowRGB=staticRGBlo;
	lightDesc.highRGB=staticRGBhi;
	lightDesc.ambientRGB=staticRGBamb;
	lightDesc.lowDot=0.f;
	lightDesc.highDot=1.f;
	lightDesc.specularRGB = 	Land_Scape.currentLighting.specularHighlight.col();
	g_lpLib3d->SetAmbientLighting(lightDesc);

	specularEnabled=false;
	if (!subshape) current_level=0;
	IsAircraft=(this_obj3d->ItemPtr && this_obj3d->ItemPtr->Status.size==AirStrucSize)?1:0;
	fpobject_matrix = this_matrix;
	fprealobject_matrix = this_objmatrix;
	object_obj3d  = this_obj3d;

 	SetLineAndDotShade(object_obj3d->ItemPtr,vp);

	VapourCyl = FALSE;
	IsSubShape = subshape;

	View_Point->isLightShaded = (Save_Data.itemShading!=0);

	LIGHTFLAG lf=LF_AMBIENT;
	g_lpLib3d->SetObjectLighting(lf);
	oldAlphaSwitch = -1;
	GlobalAdptr = this_obj3d->AnimPtr;

	oldMipMapState = true;

	alphaRestoreCnt = 0;

	draw_shape(this_obj3d);
	g_lpLib3d->SetObjectLighting(lf);
	{
	}
}

void shape::animate_shape(Obj3DPtr thisobj3d, Coords3D& itempos)
{
	if (thisobj3d->objtype <= MOBILE_OBJECT)
	{

		smokeFirstIsSpecial = true;
		if ( thisobj3d->ItemPtr!=Persons2::PlayerGhostAC)
		{
			ShapeDescPtr	sdptr;

			animptr	adptr;

 			object_obj3d  = thisobj3d;

			adptr = thisobj3d->AnimPtr;

			sdptr = SHAPESTUFF.GetShapePtr((ShapeNum)thisobj3d->Shape);

			UByte	vaptype = sdptr->Type.VapourType;

			if (sdptr->AnimDataSize > -1)
			{
				switch (sdptr->AnimDataSize)
				{
					case POLYPITANIM:
						vaptype = TRAIL_OFF;
						PolyPitItemAnim((PolyPitAnimData *)adptr);
						break;

					case BLOKESANIM:
						BlokesItemAnim((BlokesAnimData* )adptr);
						break;

					case AIRCRAFTANIM:
						AircraftAnim((AircraftAnimData* )adptr);
						break;

					case SUNANIM:
						SunItemAnim((SunAnimData* )adptr);
						break;

					case WINDSOCANIM:
						WindsockItemAnim((WindsocAnimData*) adptr);
						break;

					case BARAGEANIM:
						BarageItemAnim((BarageAnimData*) adptr);
						break;

					case MOVEGUNANIM:
						if (!sdptr->Type.VapourType)
							MoveGunItemAnim((MoveGunAnimData*) adptr);
						break;
					case TANKANIM:
						TankItemAnim((MoveGunAnimData*) adptr);
						break;
					case TRUCKANIM:
						TruckItemAnim((MoveGunAnimData*) adptr,(UByteP)sdptr);
						break;
 					case TRAINANIM:
 						TrainItemAnim((TrainAnimData*) adptr);
 						break;
					case TROOPANIM:
						TroopItemAnim((TroopAnimData*) adptr,thisobj3d->ItemPtr);
						break;
					case SMOKETRAILANIM:
						vaptype = TRAIL_OFF;
						ProbeStaticTrail((UByteP)sdptr,thisobj3d->ItemPtr,adptr);
						break;
					case BIRDLAUNCHERANIM:
						BirdLauncherItemAnim((BirdLauncherAnimData*)adptr,itempos);
						break;
				}
			}

#ifndef	_NOSMOKETRAILS_
			switch (vaptype)
			{
				case TRAIL_NORMAL:
				case TRAIL_STATIC:
					UpdateVapourCoords(thisobj3d->ItemPtr,adptr);
					break;
				case TRAIL_GROUND:
					UpdateSmokeDriftCoords(thisobj3d->ItemPtr,adptr);
					break;
			}
#else
		#pragma message (__HERE__ "Smoke-trails disabled!")
#endif
		}
	}
}

void shape::sfx_shape(ItemPtr	itm, D3DVECTOR&	pos, float& theRange)
{
	if (itm->Status.size == FORMATIONSIZE)
	{
		if (	(((FormationItemPtr)itm)->leader != NULL)
			&&	(((FormationItemPtr)itm)->follower != NULL)	)
			return;
	}

	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
	switch (sdptr->AnimDataSize)
	{
		case TANKANIM:
		case TRUCKANIM:
		case TRAINANIM:
		case BIRDLAUNCHERANIM:
			break;
		default:
			return;
	}

	if (theRange < 150000.)
	{
		MinAnimData		*mad = (MinAnimData*) itm->Anim;
		if (mad->itemstate == ALIVE)
		{
			switch (sdptr->AnimDataSize)
			{
				case TANKANIM:
					_Miles.PlayDelayed(FIL_SFX_TANK_LOOP1,itm,128,TRUE);
					break;
				case TRUCKANIM:
					_Miles.PlayDelayed(FIL_SFX_TRUCK_NORM_LOOP,itm,128,TRUE);
					break;
				case TRAINANIM:
					_Miles.PlayDelayed(FIL_SFX_TRAIN_LOOP, itm,128,TRUE);
					break;
				case BIRDLAUNCHERANIM:
				{
					FileNum	theSoundFile = FIL_NULL;
					BirdLauncherAnimData*	adptr = (BirdLauncherAnimData*)itm->Anim;
					Bool	looped = TRUE;

					switch (adptr->theShape)
					{
					case RAVEN:
					case PIGEON:
						theSoundFile = FIL_SFX_AMB_TOWEROFLONDON;
					break;
					case GULL:
						theSoundFile = FIL_SFX_AMB_BIRDLOOP_SEA;
					break;
					case BIRD:
					{
						SLong	time24hr = View_Point->TimeOfDay();
						SLong	theHours = time24hr / (100*60*60);
						if ((theHours < 5) || (theHours > 23))
						{
							UWord	rand = Math_Lib.rnd();
							if (rand > 60000)
							{
								rand = ((rand-60000)*2)/5535;

								theSoundFile = FileNum(FIL_SFX_AMB_BIRD_OWL1 + rand);

								looped = FALSE;
							}
						}
						else
							theSoundFile = FIL_SFX_AMB_BIRDLOOP_NICE;
					}
					break;
					}

					_Miles.PlayDelayed(theSoundFile, itm,128,looped);
					break;
				}
			}
		}
		else
		{
			if (sdptr->AnimDataSize == TRAINANIM)
				_Miles.PlayDelayed(FIL_SFX_SMALL_FIRE_LOOP,itm,128,TRUE);
		}
	}
}

void shape::draw_shape(Obj3DPtr this_obj3d)
{
#ifdef	_BIGPROCDEBUG_
	Bollox("1");
#endif
	UWord 	instruction;
	int		cnt;
	MinAnimData*	mad = (MinAnimData*) GlobalAdptr;

	ShapeDescPtr	header_ptr;

	UByte 	*instr_ptr;

	object_obj3d = this_obj3d;

	fade_start	=200000;
	fade_end  	=400000;

	theBlokeAnimPtr = NULL;

	SHAPESTUFF.shape_image_mem = 0;
	SHAPESTUFF.shape_alpha_mem = 0;
	
	animlag = 0;
	header_ptr = SHAPESTUFF.GetShapePtr((ShapeNum)this_obj3d->Shape);
	if (header_ptr->AnimDataSize == AIRCRAFTANIM)
	{
		AircraftAnimData*	adptr = (AircraftAnimData*)GlobalAdptr;
		animlag = adptr->timenotvis;
	}

	globalSdptr = header_ptr;

#ifndef	NDEBUG
 	DrawHitBox(object_obj3d,NULL);
#endif
#ifndef	_NOBODY_
	instr_ptr =(UByte *)header_ptr;

	if (object_obj3d->objtype == SMOKE_OBJECT)
		instr_ptr += header_ptr->liveshpref;
	else
	{
		if (!mad->repair)
		{
			switch (mad->itemstate)
			{
			case ALIVE:
				instr_ptr += header_ptr->liveshpref;
				break;
			case DAMMAGED:
				instr_ptr += header_ptr->damagedshpref;
				break;
			case DYING:
				instr_ptr += header_ptr->dyingshpref;
				break;
			case DEAD:
				instr_ptr += header_ptr->deadshpref;
				break;
			}
		}
		else
		{

			switch (mad->itemstate)
			{
			case ALIVE:
			case DAMMAGED:
				instr_ptr += header_ptr->damagedshpref;
				break;
			case DYING:
				instr_ptr += header_ptr->repairshpref;
				break;
			case DEAD:
				instr_ptr += header_ptr->liveshpref;
				break;
			}
		}
	}

	if (header_ptr->AnimDataSize == AIRCRAFTANIM)
	{
		AircraftAnimData*	adptr = (AircraftAnimData*)GlobalAdptr;
		adptr->timenotvis = 0;
	}

#ifdef	_IMAP_TEXTURE_MEM_
 	if (header_ptr->AnimDataSize == AIRCRAFTANIM)
	{
		if (object_obj3d->ItemPtr == Persons2::PlayerSeenAC)
	 		Image_Map.DoingPilotedAC = true;
		else
 			Image_Map.DoingAC = TRUE;
	}
 
 	if (header_ptr->AnimDataSize == POLYPITANIM)
 		Image_Map.DoingCock = TRUE;
#endif

	InterpLoop(instr_ptr);

#ifdef	_IMAP_TEXTURE_MEM_
 	Image_Map.DoingPilotedAC = false;
 	Image_Map.DoingAC = FALSE;
 	Image_Map.DoingCock = FALSE;
#endif
#endif
}

void shape::dopoint(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("2");
#endif
	DOPOINT_PTR ptr = (DOPOINT_PTR )instr_ptr;
	DoPointStruc* dp=newco+UWord(ptr->vertex);
	
#ifndef	_NOPOINTS_
	dp->setPosition(ptr->xcoord + object_obj3d->Body.X.f,
					ptr->ycoord + object_obj3d->Body.Y.f,
					ptr->zcoord + object_obj3d->Body.Z.f	);
#endif
	instr_ptr+=sizeof(DOPOINT);
}

#ifdef BOB_LINUX
int g_bob_flash_guard_hot = 0;
void bob_animoff_seen(int off, const char* site)
{
    static const char* sites[16]; static unsigned char seen[16][256]; static int nsites = 0;
    if (off < 0 || off > 255 || !site) return;
    int si = -1;
    for (int i = 0; i < nsites; i++) if (sites[i] == site) { si = i; break; }
    if (si < 0) { if (nsites >= 16) return; si = nsites++; sites[si] = site; }
    if (seen[si][off]) return;
    seen[si][off] = 1;
    fprintf(stderr, "[animoff] site=%-14s reads anim byte offset %d\n", site, off);
    fflush(stderr);
}
#endif

void shape::dopolygon(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("3");
#endif
	DOPOLYGON_PTR poly_data;
	ULong numVertices;
	UWord* vertices;
	Lib3DPoint *pRVerts;

	poly_data=(DOPOLYGON_PTR)instr_ptr;
	numVertices=poly_data->edges;
	vertices=(UWord*)(instr_ptr+sizeof(DOPOLYGON));

#ifndef	_NOPOLYS_
	pRVerts = g_lpLib3d->BeginPoly(HMATERIAL(shape::colour),numVertices);
	for (int i=0;i<numVertices;i++)
		pRVerts[i]=newco[*vertices++];
	g_lpLib3d->EndPoly();
#endif

   	instr_ptr+=sizeof(DOPOLYGON)+(UWord)poly_data->edges * sizeof(UWord);
}

 void shape::dosetlc(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("4");
#endif
	instr_ptr += sizeof(DOSETLC);
}

 void shape::dosetcolour(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("5");
#endif
	ImageMapNumber	imapno;
	SLong	flag;

	DOSETCOLOUR_PTR	dscptr = (DOSETCOLOUR_PTR )instr_ptr;

	imapno = (ImageMapNumber )(dscptr->imageno);

	ImageMapDescPtr imptr = Image_Map.GetImageMapPtr(imapno);

	if (getenv("BOB_TRACE_ANIMOFF")) bob_animoff_seen((int)dscptr->flagname, "flagname");
	flag = GlobalAdptr[dscptr->flagname];

	flag <<= 6;

	flag *= imptr->w;

	Colour base_colour = (Colour )(*(imptr->body)+flag);

	shape::colour = base_colour;

	instr_ptr += sizeof(DOSETCOLOUR);
}

 void shape::doline(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("6");
#endif
 	DOLINE_PTR ptr = (DOLINE_PTR )instr_ptr;
#ifndef	_NOLINE_

 	SWord start_vertex,end_vertex;

	SetLineAndDotShade(object_obj3d->ItemPtr,View_Point);
	
 	start_vertex=(SWord )ptr->start_vertex;
 	end_vertex=(SWord )ptr->end_vertex;

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[start_vertex],newco[end_vertex]);
#endif
	instr_ptr += sizeof(DOLINE);
}

 void shape::doret(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("7");
#endif
}

 void shape::doifcross(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("8");
#endif
	SWord	v1, v2, v3;

	DOIFCROSS_PTR ptr = (DOIFCROSS_PTR)instr_ptr;

	v1 = (SWord )ptr->vertex1;
	v2 = (SWord )ptr->vertex2;
	v3 = (SWord )ptr->vertex3;

	if(!_matrix.crossproduct(newco[v1],newco[v2],newco[v3]))
	{
		instr_ptr += ptr->offset;
	}
	else
	{
		instr_ptr += sizeof(DOIFCROSS);
	}
}

 void shape::dogosub(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("9");
#endif
	UByte 	*old_ptr;

	old_ptr = instr_ptr;

	instr_ptr += *(SWord *)instr_ptr;

	InterpLoop(instr_ptr);

	instr_ptr = old_ptr + sizeof(SWord);
}

 void shape::doifeq(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("10");
#endif
	instr_ptr += sizeof(DOIFEQ);
}

 void shape::doifne(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("11");
#endif
	instr_ptr += sizeof(DOIFNE);
}

 void shape::donop(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("12");
#endif
	_Error.EmitSysErr(__FILE__":Not a real instruction (DONOP)\n");
}

 void shape::dogroup(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("13");
#endif
	_Error.EmitSysErr(__FILE__":Not a real instruction (DOGROUP)\n");
}

 void shape::dogoto(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("14");
#endif
	instr_ptr += *(SWord *)instr_ptr;
}

 void shape::doend(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("15");
#endif
	_Error.EmitSysErr(__FILE__":Not a real instruction (DOEND), shape %d\n",object_obj3d->Shape);
}

 void shape::dowindowdial(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("16");
#endif
	DOWINDOWDIAL_PTR ptr = (DOWINDOWDIAL_PTR )instr_ptr;
	SWord			minx, miny, maxx, maxy;
	SLong			val=0;
	SWord			rwidth, rheight;
	SLong			maxshift=0;

#ifdef BOB_LINUX
	if (getenv("BOB_TRACE_ANIMOFF")) {
		static unsigned char seen[256]; static int nseen = 0, said = 0;
		if (!said) { said = 1;
			fprintf(stderr, "[animoff] AircraftAnimData: aclightclock2 at %d, so the "
			                "lighttoggle/hassmoked/MUZZLEFLASH/cannonflash byte is offset %d\n",
			        (int)offsetof(AircraftAnimData, aclightclock2),
			        (int)offsetof(AircraftAnimData, aclightclock2) + 1);
			fflush(stderr);
		}
		if (ptr->animoffset < 256 && !seen[ptr->animoffset] && nseen < 40) {
			seen[ptr->animoffset] = 1; nseen++;
			fprintf(stderr, "[animoff] shape reads anim byte offset %d (nobytes=%d)\n",
			        (int)ptr->animoffset, (int)ptr->nobytes);
			fflush(stderr);
		}
	}
#endif

	switch (ptr->nobytes)
	{
	case 1:
		val = GlobalAdptr[ptr->animoffset];
		maxshift = 8;
		break;
	case 2:
		val = *((UWordP)&GlobalAdptr[ptr->animoffset]);
		maxshift = 16;
		break;
	case 4:
		val = *((ULongP)&GlobalAdptr[ptr->animoffset]);
		maxshift = 32;
		break;
	}
	rwidth = ptr->winwidth;
	rheight = ptr->winheight;

	minx = ptr->minx;
	miny = ptr->miny;

	if (ptr->issigned)
	{
		if (ptr->shiftx)
			minx += (val * ptr->width)/510;

		if (ptr->shifty)
			miny += (val * ptr->height)/510;
	}
	else
	{
		if (ptr->shiftx)
		{
			minx += (val * ptr->width)>>maxshift;
			minx-=(rwidth/2);
		}

		if (ptr->shifty)
		{
			miny += (val * ptr->height)>>maxshift;
			miny-=(rheight/2);
		}
	}

	maxx = minx + rwidth;
	maxy = miny + rheight;

#ifndef	_NOPOINTS_
	newco[0].setIMapCoords(minx,miny);
	newco[1].setIMapCoords(maxx,miny);
	newco[2].setIMapCoords(maxx,maxy);
	newco[3].setIMapCoords(minx,maxy);
#endif
	Lib3DPoint *pRVert;
	ImageMapDesc *pmap=Image_Map.GetImageMapPtr((ImageMapNumber)ptr->imagemap);

#ifndef	_NOPOLYS_

	pRVert = g_lpLib3d->BeginPoly(HMATERIAL(pmap),4);
	pRVert[0]=newco[0];
	pRVert[1]=newco[1];
	pRVert[2]=newco[2];
	pRVert[3]=newco[3];
	g_lpLib3d->EndPoly();
#endif
	instr_ptr += sizeof(DOWINDOWDIAL);
}

 void shape::doattitude(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("17");
#endif
	DOATTITUDE_PTR	ptr = (DOATTITUDE_PTR) instr_ptr;
	ImageMapDescPtr imptr;
	SLong			cx,cy,cz;
	SWord			ystep;
	SWord			pitch = object_obj3d->AngC;
	SWord			windy, windy2;
	SWord			minx,miny, maxx,maxy;
	SWord			sin_ang, cos_ang;
	FPMATRIX		tmat;
	FPMATRIX_PTR	tmatp = &tmat;
	IFShare			wx,wy,wz;
	SWord			radius = ptr->radius;
	DoPointStruc	dp0, dp1, dp2, dp3;

	imptr = Image_Map.GetImageMapPtr((ImageMapNumber )ptr->imagemap);

 	windy = ptr->height / 4;
 	windy2 = ptr->height>>1;

	ystep = (-pitch * windy) / ANGLES_20Deg;
	ystep += windy;

	if (ystep < 0)
		ystep = 0;

	if (ystep > windy2)
		ystep = windy2;

	miny = ptr->miny + ystep;
	minx = ptr->minx;
	maxx = minx + ptr->width;
	maxy = miny + windy2;

	cx = ptr->xpos;
	cy = -ptr->ypos;
	cz = ptr->zpos;

	_matrix.Generate2(ANGLES_0Deg,ANGLES_0Deg,(ANGLES)-object_obj3d->AngR,1,tmatp);

	wx.i = -radius;
	wy.i = radius;
	wz.i = 0;
	_matrix.transformNC(tmatp,wx,wy,wz);
#ifndef	_NOPOINTS_

	dp0.setPosition(cx + wx.f,cy + wy.f,cz);
	dp0.setIMapCoords(minx,miny);

	wx.i = radius;
	wy.i = radius;
	wz.i = 0;
	_matrix.transformNC(tmatp,wx,wy,wz);

	dp1.setPosition(cx + wx.f,cy + wy.f,cz);
	dp1.setIMapCoords(maxx,miny);

	wx.i = radius;
	wy.i = -radius;
	wz.i = 0;
	_matrix.transformNC(tmatp,wx,wy,wz);

	dp2.setPosition(cx + wx.f,cy + wy.f,cz);
	dp2.setIMapCoords(maxx,maxy);

	wx.i = -radius;
	wy.i = -radius;
	wz.i = 0;
	_matrix.transformNC(tmatp,wx,wy,wz);

	dp3.setPosition(cx + wx.f,cy + wy.f,cz);
	dp3.setIMapCoords(minx,maxy);
#endif
	ImageMapDesc *pmap=Image_Map.GetImageMapPtr((ImageMapNumber )ptr->imagemap);
#ifndef	_NOPOLYS_

	Lib3DPoint *pRVert = g_lpLib3d->BeginPoly(HMATERIAL(pmap),4);
	pRVert[0]=dp0;
	pRVert[1]=dp1;
	pRVert[2]=dp2;
	pRVert[3]=dp3;
	g_lpLib3d->EndPoly();
#endif
	instr_ptr += sizeof(DOATTITUDE);
}

 void shape::dodot(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("18");
#endif
	DODOT_PTR	ddptr = (DODOT_PTR )instr_ptr;
#ifndef	_NODOT_
	SetLineAndDotShade(object_obj3d->ItemPtr,View_Point);
	{
 		UWord	vertex;
 
 		vertex = (UWord )ddptr->vertex;
 
 		Colour	clr = (Colour )(ddptr->colour);
 
 		if (object_obj3d->Shape==BULLET)
 			clr = YELLOW;

		g_lpLib3d->DrawPoint(HMATERIAL(clr),newco[vertex]);
 	}

#endif

	instr_ptr += sizeof(DODOT);
}

void shape::doscalesize(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("19");
#endif
	DOSCALESIZE_PTR	ptr = (DOSCALESIZE_PTR) instr_ptr;
	if (getenv("BOB_TRACE_ANIMOFF")) bob_animoff_seen((int)ptr->animoffsrc, "animoffsrc");
	SLong	frameno = GlobalAdptr[ptr->animoffsrc];
	UByte	animscale = ptr->animscale;

	frameno *= 255;
	if (animscale)
		frameno /= animscale;

	GlobalAdptr[ptr->animoffdest] = frameno;

	instr_ptr += sizeof(DOSCALESIZE);
}

void shape::dogunsight(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("20");
#endif
#ifndef	_ACTIVEGUNSIGHT_
#pragma warnmsg("**** MiG Alley GUN-SIGHT code removed //CSB ****")
#else
	DOGUNSIGHT_PTR	ptr = (DOGUNSIGHT_PTR) instr_ptr;
	int		count;
	int		vertno;
	int		count2;
	DoPointStruc	dp1,dp2,dp3,dp4,dpc;
	int		angstep = 65536 / 6;
	int		radius = 20;
	int		radius2 = 30;
	int		radius3 = 25;
	UWord	theangle = angstep;
	SWord	sin_ang, cos_ang;
	SLong	px, py, pz;
	DoPointStruc *dpptr;
	DoPointStruc *dpptr2;
	Float	minx, maxx;
	Float	miny, maxy;
	Float	gapx, gapy;
	int		left, right, up, down;
	UByteP	plist_ptr;
	SWord	angle1, angle2;
	SWord	adj, opp;
	Bool	doclip;
	UByteP	psave_ptr;
	UWord	realhdg, realpitch;
	SLong	px2,py2,pz2,pzclip;
	FPMATRIX_PTR	viewptr = Three_Dee.fpviewer_matrix;

	R3DVALUE		screenx,screeny,screenz;
	R3DMATRIX		omat,vomat;
	HMATRIX			matptr=HMATRIX(intptr_t(&omat));
	HMATRIX			vmatptr=HMATRIX(intptr_t(&vomat));

	Float			zscale, testPointX,testPointY;
	Float			ddx, ddy, ddxscaled, ddfrac;
	Float			TopX,TopY,BotX,BotY;
	Float			CentreX,CentreY;
	SLong			bpx,bpy;
	SLong			gs_x,gs_y,gs_z;
	SWord			minix,miniy,maxix,maxiy;

	g_lpLib3d->LoadIdentity(matptr);
	g_lpLib3d->LoadIdentity(vmatptr);

	minix = miniy = 1;
	maxix = maxiy = 2;
	
	SLong	time;
	SWord	vx,vy,vz,vhori;
	SLong	sx,sy,sz;
	SLong	usexpos, useypos, usezpos;
	SLong	xpos, ypos, zpos;
	SLong	index, wpcnt;

	gs_x = gunsightX;
	gs_y = gunsightY;
	gs_z = gunsightZ;

	Manual_Pilot.ControlledAC2->fly.pModel->CalcGunsightPos(SHAPE.RequiredRange, gunsightmvel, sx, sy, sz);

	gs_x += sx;
	gs_y += sy;
	gs_z += sz;

	instr_ptr += sizeof(DOGUNSIGHT);

	g_lpLib3d->Rotate(matptr,AXIS_ROLL,(Angles)-SHAPE.GunSightRoll);
	g_lpLib3d->Rotate(matptr,AXIS_PITCH,(Angles)-SHAPE.GunSightPitch);
	g_lpLib3d->Rotate(matptr,AXIS_HEADING,(Angles)-SHAPE.GunSightHdg);

	px = gs_x - SHAPE.GunSightPos.X;
	py = gs_y - SHAPE.GunSightPos.Y;
	pz = gs_z - SHAPE.GunSightPos.Z;

	px2 = ptr->posx;
	py2 = ptr->posy;
	pz2 = ptr->posz;
	pzclip = (ptr->posz-60);

	dp1.bodyx.f = px;
	dp1.bodyy.f = py;
	dp1.bodyz.f = pz;

	g_lpLib3d->Transform(matptr,dp1);

	px = (SLong) dp1.bodyx.f;
	py = (SLong) dp1.bodyy.f;
	pz = (SLong) dp1.bodyz.f;

#if defined(BOB_LINUX)
	if (pz == 0) pz = 1;
#endif
	px = (px*pz2)/pz;
	py = (py*pz2)/pz;
	pz = pz2;

	radius = (SHAPE.WingSpan*pz2*256)/SHAPE.RequiredRange;
	radius >>= 1;

	radius2 = radius + ((2560*ptr->posz)/930);
	radius3 = ((1280*ptr->posz)/930);

	dpc.bodyx.f = px2;
	dpc.bodyy.f = py2;
	dpc.bodyz.f = pz2;

	g_lpLib3d->BodyToScreen(dpc,screenx,screeny,screenz);

	plist_ptr = psave_ptr = instr_ptr;
	instr_ptr+= ptr->nopoints*sizeof(UByte);

	if (pz > pzclip)
	{
		SLong	xoff, yoff;

		SLong	donecnt = 0;

		CentreX = (Float)screenx;
		CentreY = (Float)-screeny;

		for (count2 = 0; count2 < 6; count2++)
		{
			Math_Lib.high_sin_cos((Angles) theangle,sin_ang,cos_ang);
			xoff = (radius * sin_ang) >> 15;
			yoff = (radius * cos_ang) >> 15;
			bpx = (px<<8) + xoff;
			bpy = (py<<8) + yoff;

			dp1.bodyx.f = bpx;
			dp1.bodyy.f = bpy;
			dp1.bodyz.f = (pz<<8);
			g_lpLib3d->Transform(MATRIX_OBJECT,dp1);
			dp1.bodyx.f *=0.00390625;
			dp1.bodyy.f *=0.00390625;
			dp1.bodyz.f *=0.00390625;
			g_lpLib3d->Transform(MATRIX_VIEWER,dp1);
			R3DVALUE screenx1,screeny1;
			g_lpLib3d->BodyToScreen(dp1,screenx1,screeny1,screenz);
			xoff = (radius2 * sin_ang) >> 15;
			yoff = (radius2 * cos_ang) >> 15;

			dp3.bodyx.f = (px<<8) + xoff;
			dp3.bodyy.f = (py<<8) + yoff;
			dp3.bodyz.f = (pz<<8);
			g_lpLib3d->Transform(MATRIX_OBJECT,dp3);
			dp3.bodyx.f *=0.00390625;
			dp3.bodyy.f *=0.00390625;
			dp3.bodyz.f *=0.00390625;
			g_lpLib3d->Transform(MATRIX_VIEWER,dp3);
			R3DVALUE screenx3,screeny3;
			g_lpLib3d->BodyToScreen(dp3,screenx3,screeny3,screenz);

			testPointX = screenx3;
			testPointY = screeny3;

			doclip = TRUE;
			if (testPointX > CentreX)
			{
				plist_ptr = psave_ptr;
				R3DVALUE screenxx,screenyy;
				g_lpLib3d->BodyToScreen(newco[*plist_ptr],screenxx,screenyy,screenz);
				for (count=0; count < (ptr->nopoints-1); count++)
				{
					dpptr = &newco[*plist_ptr];
					plist_ptr++;
					dpptr2 = &newco[*plist_ptr];
					R3DVALUE screenxx2,screenyy2;
					g_lpLib3d->BodyToScreen(*dpptr2,screenxx2,screenyy2,screenz);

					TopX = (Float)screenxx;
					BotX = (Float)screenxx2;
					TopY = (Float)-screenyy;
					BotY = (Float)-screenyy2;

					if (	(TopX > CentreX)
						||	(BotX > CentreX)	)
					{
						if (	(testPointY < TopY)
							&&	(testPointY > BotY)	)
						{
							ddy = TopY - BotY;
							ddxscaled = BotX;
							if (ddy != 0)
							{
								ddx = TopX - BotX;
								ddxscaled = (testPointY - BotY)*ddx;
								ddxscaled /= ddy;
								ddxscaled += BotX;
							}

							if (testPointX < ddxscaled)
								doclip = FALSE;
						}
					}
				}
			}
			else
			{
				plist_ptr = psave_ptr;
				R3DVALUE screenxx,screenyy;
				g_lpLib3d->BodyToScreen(newco[*plist_ptr],screenxx,screenyy,screenz);
				for (count=0; count < (ptr->nopoints-1); count++)
				{
					dpptr = &newco[*plist_ptr];
					plist_ptr++;
					dpptr2 = &newco[*plist_ptr];
					R3DVALUE screenxx2,screenyy2;
					g_lpLib3d->BodyToScreen(*dpptr2,screenxx2,screenyy2,screenz);

					TopX = (Float)screenxx;
					BotX = (Float)screenxx2;
					TopY = (Float)-screenyy;
					BotY = (Float)-screenyy2;

					if (	(TopX < CentreX)
						||	(BotX < CentreX)	)
					{
						if (	(testPointY < BotY)
							&&	(testPointY > TopY)	)
						{
							ddy = BotY - TopY;
							ddxscaled = TopX;
							if (ddy != 0)
							{
								ddx = BotX - TopX;
								ddxscaled = (testPointY - TopY)*ddx;
								ddxscaled /= ddy;
								ddxscaled = TopX - ddxscaled;
							}

							if (testPointX > ddxscaled)
								doclip = FALSE;
						}
					}
				}
			}

			if (!doclip)
			{
				Math_Lib.high_sin_cos((Angles) (theangle-ANGLES_45Deg),sin_ang,cos_ang);
				xoff = (radius3 * sin_ang) >> 15;
				yoff = (radius3 * cos_ang) >> 15;
				dp2.bodyx.f = bpx + xoff;
				dp2.bodyy.f = bpy + yoff;
				dp2.bodyz.f = (pz<<8);
				g_lpLib3d->Transform(MATRIX_OBJECT,dp2);
				dp2.bodyx.f *=0.00390625;
				dp2.bodyy.f *=0.00390625;
				dp2.bodyz.f *=0.00390625;
				g_lpLib3d->Transform(MATRIX_VIEWER,dp2);
				R3DVALUE screenx2,screeny2;
				g_lpLib3d->BodyToScreen(dp2,screenx2,screeny2,screenz);

				Math_Lib.high_sin_cos((Angles) (theangle+ANGLES_45Deg),sin_ang,cos_ang);
				xoff = (radius3 * sin_ang) >> 15;
				yoff = (radius3 * cos_ang) >> 15;

				dp4.bodyx.f = bpx + xoff;
				dp4.bodyy.f = bpy + yoff;
				dp4.bodyz.f = (pz<<8);
				g_lpLib3d->Transform(MATRIX_OBJECT,dp4);
				dp4.bodyx.f *=0.00390625;
				dp4.bodyy.f *=0.00390625;
				dp4.bodyz.f *=0.00390625;
				g_lpLib3d->Transform(MATRIX_VIEWER,dp4);
				R3DVALUE screenx4,screeny4;
				g_lpLib3d->BodyToScreen(dp4,screenx4,screeny4,screenz);

				R3DVERTEX *pRVert;
				ImageMapDesc *pmap;
				pmap=(ptr->imap)?Image_Map.GetImageMapPtr((ImageMapNumber)ptr->imap):NULL;
#ifndef	_NOPOLYS_

				if (pmap)
				{
					g_lpLib3d->BeginPoly(HMATERIAL(pmap),4,pRVert);
					pRVert[0]=dp1; pRVert[0].ix=minix;	pRVert[0].iy=miniy;
					pRVert[1]=dp2; pRVert[1].ix=maxix;	pRVert[1].iy=miniy;
					pRVert[2]=dp3; pRVert[2].ix=maxix;	pRVert[2].iy=maxiy;
					pRVert[3]=dp4; pRVert[3].ix=minix;	pRVert[3].iy=maxiy;
				}
				else
				{
					g_lpLib3d->BeginPoly(HMATERIAL(shape::colour),4,pRVert);
					pRVert[0]=dp1;
					pRVert[1]=dp2;
					pRVert[2]=dp3;
					pRVert[3]=dp4;
				}
				g_lpLib3d->EndPoly();
#endif
				donecnt++;
			}

			theangle += angstep;
		}

		if (donecnt)
		{
			if (donecnt > 4)
			{
				xoff = (ptr->posz<<8)/930;
				dp1.bodyx.f = (px<<8)-xoff;
				dp1.bodyy.f = (py<<8);
				dp1.bodyz.f = (pz<<8);
				g_lpLib3d->Transform(MATRIX_OBJECT,dp1);
				dp1.bodyx.f *=0.00390625;
				dp1.bodyy.f *=0.00390625;
				dp1.bodyz.f *=0.00390625;
				g_lpLib3d->Transform(MATRIX_VIEWER,dp1);
				R3DVALUE screenx1,screeny1;
				g_lpLib3d->BodyToScreen(dp1,screenx1,screeny1,screenz);

				dp2.bodyx.f = (px<<8);
				dp2.bodyy.f = (py<<8)-xoff;
				dp2.bodyz.f = (pz<<8);
				g_lpLib3d->Transform(MATRIX_OBJECT,dp2);
				dp2.bodyx.f *=0.00390625;
				dp2.bodyy.f *=0.00390625;
				dp2.bodyz.f *=0.00390625;
				g_lpLib3d->Transform(MATRIX_VIEWER,dp2);
				R3DVALUE screenx2,screeny2;
				g_lpLib3d->BodyToScreen(dp2,screenx2,screeny2,screenz);

				dp3.bodyx.f = (px<<8)+xoff;
				dp3.bodyy.f = (py<<8);
				dp3.bodyz.f = (pz<<8);
				g_lpLib3d->Transform(MATRIX_OBJECT,dp3);
				dp3.bodyx.f *=0.00390625;
				dp3.bodyy.f *=0.00390625;
				dp3.bodyz.f *=0.00390625;
				g_lpLib3d->Transform(MATRIX_VIEWER,dp3);
				R3DVALUE screenx3,screeny3;
				g_lpLib3d->BodyToScreen(dp3,screenx3,screeny3,screenz);

				dp4.bodyx.f = (px<<8);
				dp4.bodyy.f = (py<<8)+xoff;
				dp4.bodyz.f = (pz<<8);
				g_lpLib3d->Transform(MATRIX_OBJECT,dp4);
				dp4.bodyx.f *=0.00390625;
				dp4.bodyy.f *=0.00390625;
				dp4.bodyz.f *=0.00390625;
				g_lpLib3d->Transform(MATRIX_VIEWER,dp4);
				R3DVALUE screenx4,screeny4;
				g_lpLib3d->BodyToScreen(dp4,screenx4,screeny4,screenz);

				R3DVERTEX *pRVert;
				ImageMapDesc *pmap;
				pmap=(ptr->imap)?Image_Map.GetImageMapPtr((ImageMapNumber)ptr->imap):NULL;
#ifndef	_NOPOLYS_

				if (pmap)
				{
					g_lpLib3d->BeginPoly(HMATERIAL(pmap),4,pRVert);
					pRVert[0]=dp4;	pRVert[0].ix=minix;	pRVert[0].iy=miniy;
					pRVert[1]=dp3;	pRVert[1].ix=minix;	pRVert[1].iy=maxiy;
					pRVert[2]=dp2;	pRVert[2].ix=maxix;	pRVert[2].iy=maxiy;
					pRVert[3]=dp1;	pRVert[3].ix=maxix;	pRVert[3].iy=miniy;
				}
				else
				{
					g_lpLib3d->BeginPoly(HMATERIAL(shape::colour),4,pRVert);
					pRVert[0]=dp4;
					pRVert[1]=dp3;
					pRVert[2]=dp2;
					pRVert[3]=dp1;
				}
				g_lpLib3d->EndPoly();
#endif
			}
		}
	}
#endif
}

 void shape::dowheelspray(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("21");
#endif

	instr_ptr += sizeof(DOWHEELSPRAY);
}

 void shape::doifbright(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("22");
#endif

#pragma message(__HERE__" No IF BRIGHT!!")

	DOIFBRIGHT_PTR	ptr = (DOIFBRIGHT_PTR) instr_ptr;

	instr_ptr += sizeof(DOIFBRIGHT);
		instr_ptr += ptr->offset;
}

void shape::doquikpoly(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("23");
#endif
	DOQUIKPOLY_PTR poly_data=(DOQUIKPOLY_PTR)instr_ptr;
	ULong numVerts=poly_data->edges;
	UWord* vertices=(UWord*)(instr_ptr+sizeof(DOQUIKPOLY));
#ifndef	_NOPOLYS_

	Lib3DPoint*	pRVert = g_lpLib3d->BeginPoly(HMATERIAL(UByte(shape::newco)),numVerts);

	for (int i=0;i<numVerts;i++)
		pRVert[i]=newco[*vertices++];

	g_lpLib3d->EndPoly();
#endif
	instr_ptr+=sizeof(DOQUIKPOLY)+(UWord)poly_data->edges*sizeof(UWord);
}

 void shape::dofadeenvelope(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("24");
#endif
	DOFADEENVELOPE_PTR	ptr = (DOFADEENVELOPE_PTR) instr_ptr;
	if (getenv("BOB_TRACE_ANIMOFF")) bob_animoff_seen((int)ptr->birthtimeoffset, "birthtime");
	SLong	btime = *((SLongP)&GlobalAdptr[ptr->birthtimeoffset]);
	SLong	lastval, thisval;
	SLong	totval = ptr->attackval;
	SLong	tottime;

	lastval = ptr->attackval;
	thisval = ptr->decayval;

	btime = View_Point->TotalDrawFrameTime() - btime - ptr->starttime;
	tottime = 0;
	if (btime > ptr->attacktime)
	{
		tottime += ptr->attacktime;
		if (btime > (tottime + ptr->decaytime))
		{
			tottime += ptr->decaytime;
			if (btime > (tottime + ptr->sustaintime))
			{
				tottime += ptr->sustaintime;
				if (btime > (tottime + ptr->releasetime))
					totval = ptr->releaseval;
				else
				{
					btime -= tottime;
					lastval = ptr->sustainval;
					thisval = ptr->releaseval;

					if (ptr->releasetime)
					{
						totval = ((thisval - lastval) * btime) / ptr->releasetime;
						totval += lastval;
					}
					else
						totval = ptr->sustainval;
				}
			}
			else
				totval = ptr->sustainval;
		}
		else
		{
			btime -= tottime;
			lastval = ptr->decayval;
			thisval = ptr->sustainval;

			if (ptr->decaytime)
			{
				totval = ((thisval - lastval) * btime) / ptr->decaytime;
				totval += lastval;
			}
			else
				totval = ptr->decayval;
		}		
	}
	else
	{
		if (ptr->attacktime)
		{
			totval = ((thisval - lastval) * btime) / ptr->attacktime;
			totval += lastval;
		}
	}

	GlobalAdptr[ptr->animfadeoffset] = totval;

	instr_ptr += sizeof(DOFADEENVELOPE);
}

 void shape::dowhiteout(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("25");
#endif
	DOWHITEOUT_PTR	ptr = (DOWHITEOUT_PTR) instr_ptr;
	SLong	dist;
	SLong	x,y,z,maxdist;

	maxdist = ptr->fadedist + 1;
	x = (SLong)object_obj3d->Body.X.f;
	y = (SLong)object_obj3d->Body.Y.f;
	z = (SLong)object_obj3d->Body.Z.f;

	z = (z<0)?-z:z;
	x = (x<0)?-x:x;
	y = (y<0)?-y:y;
	
	if ((x < maxdist) && (y < maxdist) && (z < maxdist))
	{
		if(x<y)	{dist=y;y=x;x=dist;}
		if(x<z) {dist=z;z=x;x=dist;}
		if(y<z) {dist=y;y=z;z=dist;}

		dist = x;
		y >>= 2;
		dist += y;
		y >>= 2;
		dist += y;
		y >>= 1;
		dist += y;
		z >>= 2;
		dist += z;

		if (dist < ptr->fadedist)
		{
			SLong	fadeval = 32 - ((dist << 5)/ptr->fadedist);
			if (fadeval > SHAPE.DoWhiteFade)
				SHAPE.DoWhiteFade = fadeval;

			DrawnClouds = TRUE;
		}
	}

	instr_ptr += sizeof(DOWHITEOUT);
}

 void shape::donpoints(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("26");
#endif
	DONPOINTS_PTR npnt_ptr=(DONPOINTS_PTR )instr_ptr;
	COORDS_PTR ptr=(COORDS_PTR)(instr_ptr+sizeof(DONPOINTS));
	UWord vertex_count=npnt_ptr->vertex_count;
	instr_ptr+=vertex_count*sizeof(NNEXT)+sizeof(DONPOINTS);
	DoPointStruc* pdp=newco+npnt_ptr->start_vertex;
	while (vertex_count--)
	{
#ifndef	_NOPOINTS_
		pdp->setPosition(	ptr->xcoord + object_obj3d->Body.X.f,
							ptr->ycoord + object_obj3d->Body.Y.f,
							ptr->zcoord + object_obj3d->Body.Z.f	);
#endif
		ptr++;
		pdp++;
	}
}

 void shape::don4cmpnts(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("27");
#endif
	DON4CMPNTS_PTR npnt_ptr;

	npnt_ptr = (DON4CMPNTS_PTR )instr_ptr;

	instr_ptr += npnt_ptr->vertex_count * sizeof(COORDS) + sizeof(DON4CMPNTS);
}

 void shape::do4cmpnt(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("28");
#endif
	instr_ptr+=sizeof(DO4CMPNT);
}

 void shape::dondupvec(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("29");
#endif
	DONDUPVEC_PTR ptr=(DONDUPVEC_PTR)instr_ptr;
	if (View_Point->isLightShaded)								
	{
		R3DVALUE an,bn,cn,mag;
		DoPointStruc *vertex=newco+ptr->vertex;
		an=ptr->an;
		bn=ptr->bn;
		cn=ptr->cn;
		mag=an*an+bn*bn+cn*cn;
		mag=fastMath.FastInvSqrt(mag);
		an*=mag;
		bn*=mag;
		cn*=mag;
		for (int count=ptr->count;count>0;count--)
		{
#ifndef	_NOPOINTS_
			vertex->setNormal(an,bn,cn);
#endif
			vertex++;
		}
	}
	instr_ptr+=sizeof(DONDUPVEC);

}

 void shape::dondeltapoints(UByte *&instr_ptr )
{
#ifdef	_PROCDEBUG_
	Bollox("30");
#endif

	DONDELTAPOINTS_PTR	ptr = (DONDELTAPOINTS_PTR) instr_ptr;
	NNEXT_PTR			npoint;
	int					count;
	DoPointStruc		*dpPtr = &newco[ptr->vertex];
	int					vno = ptr->count;
	float				scaleup = float(ptr->scale)/256.0;				
	float				deltax,deltay,deltaz;
	float				basex,basey,basez;
	NDNEXT3_PTR			npointdelta;
	NDNEXT3_PTR			npointdelta2;

	npoint = (NNEXT_PTR) (instr_ptr + ptr->offset);

	if (anim_firstframe && anim_nextframe)
	{
		instr_ptr += sizeof(DONDELTAPOINTS) + (sizeof(NDNEXT3) * vno);
		npointdelta = (NDNEXT3_PTR)instr_ptr;

		ptr = (DONDELTAPOINTS_PTR) anim_nextframe;

		scaleup = float(ptr->scale)/256.0;

		anim_nextframe += sizeof(DONDELTAPOINTS);
		
		npointdelta2 = (NDNEXT3_PTR) anim_nextframe;
		scaleup *= anim_interpolatefrac;

		for (count = 0; count < vno; count++)
		{
#ifndef	_NOPOINTS_
			dpPtr->setPosition(	float(npoint->xcoord)+(float(npointdelta2->delta[0])*scaleup),
								float(npoint->ycoord)-(float(npointdelta2->delta[1])*scaleup),
								float(npoint->zcoord)+(float(npointdelta2->delta[2])*scaleup)	);
#endif
			npoint++;
			dpPtr++;
			npointdelta2++;
		}
	}
	else
	{
		if (anim_nextframe)
		{
			instr_ptr += sizeof(DONDELTAPOINTS);
		
			npointdelta = (NDNEXT3_PTR) instr_ptr;

			ptr = (DONDELTAPOINTS_PTR) anim_nextframe;
			float	scaleup2 = float(ptr->scale)/256.0;

			anim_nextframe += sizeof(DONDELTAPOINTS);
		
			npointdelta2 = (NDNEXT3_PTR) anim_nextframe;

			for (count = 0; count < vno; count++)
			{
				basex = float(npointdelta->delta[0])*scaleup;
				basey = float(npointdelta->delta[1])*scaleup;
				basez = float(npointdelta->delta[2])*scaleup;

				deltax = ((float(npointdelta2->delta[0])*scaleup2) - basex)*anim_interpolatefrac;
				deltay = ((float(npointdelta2->delta[1])*scaleup2) - basey)*anim_interpolatefrac;
				deltaz = ((float(npointdelta2->delta[2])*scaleup2) - basez)*anim_interpolatefrac;

#ifndef	_NOPOINTS_
				dpPtr->setPosition(	float(npoint->xcoord)+basex+deltax,
									float(npoint->ycoord)-(basey+deltay),
									float(npoint->zcoord)+basez+deltaz	);
#endif
				npoint++;
				dpPtr++;
				npointdelta++;
				npointdelta2++;
			}
		}
		else
		{
			instr_ptr += sizeof(DONDELTAPOINTS);
		
			npointdelta = (NDNEXT3_PTR) instr_ptr;

			for (count = 0; count < vno; count++)
			{
#ifndef	_NOPOINTS_
				dpPtr->setPosition(	float(npoint->xcoord)+(float(npointdelta->delta[0])*scaleup),
									float(npoint->ycoord)-(float(npointdelta->delta[1])*scaleup),
									float(npoint->zcoord)+(float(npointdelta->delta[2])*scaleup)	);
#endif
				npoint++;
				dpPtr++;
				npointdelta++;
			}
		}
	}

	instr_ptr = (UByteP)npointdelta;

}

 void shape::dodrawsun(UByte *&instr_ptr)		
{

	instr_ptr += sizeof(DODRAWSUN);
}

 void shape::dosetcolour256(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("32");
#endif
	Colour			base_colour;

	DOSETCOLOUR256_PTR	temp = (DOSETCOLOUR256_PTR)instr_ptr;

	base_colour = (Colour) ((temp->basecolour)>>1);

	shape::range = temp->spread;

	shape::colour = base_colour;

	shape::image = (ImageMapNumber) temp->imap;

	instr_ptr += sizeof(DOSETCOLOUR256);
}

 void shape::doswitch(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("33");
#endif
	DOSWITCH_PTR	ptr = (DOSWITCH_PTR) instr_ptr;
	if (getenv("BOB_TRACE_ANIMOFF")) bob_animoff_seen((int)ptr->animoff, "animoff");
	ULong			flag = GlobalAdptr[ptr->animoff];
	if (ptr->animoff == 141 && getenv("BOB_TRACE_FLASHBIT")) {
		static unsigned char pairseen[8][2]; static int npair = 0; static int nset = 0;
		int bo = (int)ptr->bitoffset, vv = (int)ptr->value;
		int dup = 0;
		for (int i = 0; i < npair; i++) if (pairseen[i][0] == bo && pairseen[i][1] == vv) { dup = 1; break; }
		if (!dup && npair < 8) { pairseen[npair][0] = (unsigned char)bo; pairseen[npair][1] = (unsigned char)vv; npair++;
			fprintf(stderr, "[flashbit] doswitch on byte 141: nobits=%d bitoffset=%d expects value=%d\n",
			        (int)ptr->nobits, bo, vv); fflush(stderr); }
		if (ptr->nobits && ((flag >> bo) & 1) && nset < 8) { nset++;
			fprintf(stderr, "[flashbit] byte141=0x%02x -> bit %d IS SET (expected %d) -> branch %s\n",
			        (unsigned)(flag & 0xff), bo, vv,
			        (((flag >> bo) & 1) == (ULong)vv) ? "TAKEN" : "skipped"); fflush(stderr); }
	}

	instr_ptr += sizeof(DOSWITCH);
	if (ptr->nobits)
	{
		flag >>= ptr->bitoffset;
		flag &= 1;
		if (flag != ptr->value)
			instr_ptr--;
	}
	else
	{
		flag /= ptr->animscale;
		switch (ptr->condition)
		{
			case GREATER_THAN:
				if (flag <= ptr->value)
					instr_ptr--;
				break;
			case LESS_THAN:
				if (flag >= ptr->value)
					instr_ptr--;
				break;
		}
	}
	if (ptr->animoff == 141 && ptr->bitoffset == 2 && ptr->nobits
	    && ((GlobalAdptr[ptr->animoff] >> 2) & 1) == (ULong)ptr->value)
		g_bob_flash_guard_hot = 1;
	if (ptr->animoff == 141 && ptr->bitoffset == 2 && getenv("BOB_TRACE_FLASHBIT")) {
		static unsigned char opseen[256]; 
		unsigned op = (unsigned)*instr_ptr;
		if (!opseen[op & 0xff]) { opseen[op & 0xff] = 1;
			fprintf(stderr, "[flashbit] after the bit-2 switch the next opcode is %u"
			                "   (dopolygonno=%u dopointno=%u doretno=%u doswitchno=%u)\n",
			        op, (unsigned)dopolygonno, (unsigned)dopointno, (unsigned)doretno,
			        (unsigned)doswitchno);
			fflush(stderr); }
	}
}

 void shape::dosetcolourall(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("34");
#endif
	_Error.EmitSysErr(__FILE__":ILLEGAL instruction - dosetcolourall");
	instr_ptr += sizeof(DOSETCOLOURALL);
}

void shape::dopoint2x(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("35");
#endif
	DOPOINT2X_PTR dp2x_ptr=(DOPOINT2X_PTR)instr_ptr;
	DoPointStruc *p0,*p1;
	R3DVALUE mag;
	p0=newco+dp2x_ptr->start_vertex;
	p1=p0+SWord(dp2x_ptr->next_vertex_offset);

#ifndef	_NOPOINTS_
	p0->setPosition(dp2x_ptr->xcoord + object_obj3d->Body.X.f,
					dp2x_ptr->ycoord + object_obj3d->Body.Y.f,
					dp2x_ptr->zcoord + object_obj3d->Body.Z.f	);

	p1->setPosition(-dp2x_ptr->xcoord + object_obj3d->Body.X.f,
					dp2x_ptr->ycoord + object_obj3d->Body.Y.f,
					dp2x_ptr->zcoord + object_obj3d->Body.Z.f	);
#endif
	instr_ptr += sizeof(DOPOINT2X);
}

 void shape::do4cmpt2x(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("36");
#endif
	instr_ptr += sizeof(DO4CMPT2X);
}

 void shape::doifcase(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("37");
#endif
	DOIFCASE_PTR dic_ptr = (DOIFCASE_PTR )instr_ptr;
	SLong	offset;
	UWord	realcnt = dic_ptr->count - 1;
	UWord	animbyte;

	instr_ptr += sizeof(DOIFCASE);

	if (dic_ptr->bidirectional)
	{
		offset = *((SByteP)&GlobalAdptr[dic_ptr->flag]);
		offset /= dic_ptr->factor;
		if (offset)
			offset += dic_ptr->shiftup;

		if (offset > realcnt)
			offset = realcnt;
	}
	else
	{
		if (getenv("BOB_TRACE_ANIMOFF")) bob_animoff_seen((int)dic_ptr->flag, "dic_flag");
		animbyte = GlobalAdptr[dic_ptr->flag];
		offset = (animbyte * realcnt)/255;

		anim_interpolatefrac = (float(realcnt*animbyte)* 0.003921568627451) - float(offset);
		if (!offset)
			anim_firstframe = true;
		else
			anim_firstframe = false;

		if (offset < realcnt)
		{
			anim_nextframe = instr_ptr + ((offset+1) * sizeof(UWord));
			anim_nextframe += *(UWord*)anim_nextframe;
			UWord	itest = *anim_nextframe;
			if (itest == dondeltapointsno)
				anim_nextframe++;
			else
				anim_nextframe = NULL;
		}
		else
			anim_nextframe = NULL;
	}

	instr_ptr += (offset * sizeof(UWord));
	instr_ptr += *(UWord *)instr_ptr;
}

 void shape::donincpnts(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("38");
#endif
	DONINCPNTS_PTR nip_ptr;

	nip_ptr = (DONINCPNTS_PTR )instr_ptr;

	instr_ptr += nip_ptr->count * (sizeof(DOINIT) + sizeof(DOINC)) + 
					sizeof(DONINCPNTS);
}

 void shape::dotransparenton(UByte *&instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("39");
#endif
	DOTRANSPARENTON_PTR	ptr = (DOTRANSPARENTON_PTR) instr_ptr;

	g_lpLib3d->SetGlobal(TOGGLE_GLOBALTRANSPARENCY,ULong(ptr->depth));

	instr_ptr += sizeof(DOTRANSPARENTON);
}

 void shape::dotransparentoff(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("40");
#endif
	 g_lpLib3d->SetGlobal(TOGGLE_GLOBALLUMINOSITY,ULong(0));
	 g_lpLib3d->SetGlobal(TOGGLE_GLOBALTRANSPARENCY,ULong(SMOKED_OFF));

	if (SHAPE.oldAlphaSwitch != -1)
	{
		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,ULong(SHAPE.oldAlphaSwitch));
		SHAPE.oldAlphaSwitch = -1;
	}
}

void shape::dosphere(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("41");
#endif
	DOSPHERE_PTR sphere_ptr;

	sphere_ptr = (DOSPHERE_PTR )instr_ptr;

	instr_ptr += sizeof(DOSPHERE);
}

void shape::domorphsphere(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("42");
#endif
	DOMORPHSPHERE_PTR sphere_ptr = (DOMORPHSPHERE_PTR )instr_ptr;
	SLong		 radius;
	UWord		timeframe;
	SLong		timefrac;
	int			lumtype;
	int			transp;
	int			growth = sphere_ptr->MrphGrowtime;
	int			delta;
	UByte		animflag;
	UByte		colour = sphere_ptr->colour;
	int			randcol;

	radius = sphere_ptr->radius;
	lumtype = sphere_ptr->lumtype;
	transp = sphere_ptr->transp;

	timeframe = *((UWordP)&GlobalAdptr[sphere_ptr->MrphAnim]);
	timefrac = (timeframe << 15)/growth;

	delta = (timefrac*(sphere_ptr->MrphRadius - radius))>>15;
	radius += delta;

	delta = (timefrac*(sphere_ptr->MrphLumtype - lumtype))>>15;
	lumtype += delta;

	delta = (timefrac*(sphere_ptr->MrphTransp - transp))>>15;
	transp += delta;

	delta = (timefrac*(sphere_ptr->MrphColour - colour))>>15;
	colour += delta;

	if (sphere_ptr->animflag && sphere_ptr->animscale && object_obj3d->ItemPtr)
	{
		animflag = GlobalAdptr[sphere_ptr->animflag];
		randcol = SHAPE.Noise(	object_obj3d->ItemPtr->World.X + animflag,
								object_obj3d->ItemPtr->World.Y + animflag,
								object_obj3d->ItemPtr->World.Z + animflag	);

		animflag++;

		randcol *= -sphere_ptr->animscale;
		randcol >>= 8;

		colour += randcol;
		GlobalAdptr[sphere_ptr->animflag] = animflag;
	}

	instr_ptr += sizeof(DOMORPHSPHERE);
}

void shape::domorphsphereimapd(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("43");
#endif
	DOMORPHCYLINDERIMAPD_PTR ptr = (DOMORPHCYLINDERIMAPD_PTR )instr_ptr;
	SWord		 radius;
	UWord		timeframe;
	int			lumtype;
	int			transp;
	int			growth = ptr->MrphGrowtime;
	int			delta;
	UWord		frameno = 0;
	ImageMapNumber	imap;
	SWord		oldalpha = -1;
	UByte		fadedepth;

	if (ptr->fadeoff)
	{
		fadedepth = GlobalAdptr[ptr->fadeoff];
		if (!fadedepth)
		{
			instr_ptr += sizeof(DOMORPHCYLINDERIMAPD);
			return;
		}

		ULong val=ULong(fadedepth);
		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,&val);
		oldalpha=val;
	}

	radius = ptr->radius;
	lumtype = ptr->lumtype;
	transp = ptr->transp;

	timeframe = *((UWordP)&GlobalAdptr[ptr->MrphAnim]);

	delta = (timeframe*(ptr->MrphRadius - radius))/growth;
	radius += delta;

	delta = (timeframe*(ptr->MrphLumtype - lumtype))/growth;
	lumtype += delta;

	if (!lumtype)
	{
		delta = (timeframe*(ptr->MrphTransp - transp))/growth;
		transp += delta;
	}

	if (ptr->animflag)
	{
		frameno = GlobalAdptr[ptr->animflag] / ptr->animscale;
		if (ptr->imap2 && (frameno >= ptr->framelimit))
		{
			frameno -= ptr->framelimit;
			imap = (ImageMapNumber) ptr->imap2;
		}
		else
			imap = (ImageMapNumber) ptr->imap1;
	}
	else
		imap = (ImageMapNumber) ptr->imap1;

	SHAPE.imapcylinder(	ptr->vertex1,
						ptr->vertex2,
						radius,
						imap,
					   	ptr->min_ix,ptr->min_iy,
					  	ptr->width,ptr->height,
						frameno,
						0);

	if (oldalpha > -1)
		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,ULong(oldalpha));

	instr_ptr += sizeof(DOMORPHCYLINDERIMAPD);
}

 void shape::dosmokedon(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("44");
#endif
	g_lpLib3d->SetGlobal(TOGGLE_GLOBALTRANSPARENCY,ULong(0));
}

 void shape::dosmokedoff(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("45");
#endif
	g_lpLib3d->SetGlobal(TOGGLE_GLOBALTRANSPARENCY,ULong(0));
}

 void shape::donormal(UByte *& instr_ptr)
{
	DONORMAL_PTR	ptr = DONORMAL_PTR(instr_ptr);
	instr_ptr += sizeof(DONORMAL);

	if (View_Point->isLightShaded)
	{
		UWordP		vertexp = UWordP(instr_ptr);
		int			v1 = vertexp[0];
		int			v2 = vertexp[1];
		int			v3 = vertexp[2];
		D3DVALUE	v1i = newco[v1].getPosX() - newco[v2].getPosX();
		D3DVALUE	v1j = newco[v1].getPosY() - newco[v2].getPosY();
		D3DVALUE	v1k = newco[v1].getPosZ() - newco[v2].getPosZ();
		D3DVALUE	v2i = newco[v3].getPosX() - newco[v2].getPosX();
		D3DVALUE	v2j = newco[v3].getPosY() - newco[v2].getPosY();
		D3DVALUE	v2k = newco[v3].getPosZ() - newco[v2].getPosZ();
		D3DVALUE	ni = v1j*v2k - v1k*v2j;
		D3DVALUE	nj = v1k*v2i - v1i*v2k;
		D3DVALUE	nk = v1i*v2j - v1j*v2i;
		D3DVALUE	rmag = fastMath.FastInvSqrt(ni*ni+nj*nj+nk*nk);

		ni *= rmag;
		nj *= rmag;
		nk *= rmag;

		int	count=ptr->nopoints;
		while (count)
		{
			newco[*vertexp++].setNormal(ni,nj,nk);

			count--;
		}

		instr_ptr = UByteP(vertexp);
	}
	else
		instr_ptr += sizeof(UWord)*ptr->nopoints;
}

 void shape::dosmoothpoly(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("47");
#endif
  	DOSMOOTHPOLY_PTR	poly_data;
 	
 	poly_data = (DOSMOOTHPOLY_PTR )instr_ptr;
 
 	instr_ptr +=  sizeof(DOSMOOTHPOLY) + poly_data->edges*sizeof(UWord);
}

void shape::dovector(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("48");
#endif
	DOVECTOR_PTR	ptr = (DOVECTOR_PTR) instr_ptr;
	
	if (View_Point->isLightShaded)
	{
		DoPointStruc *vptr=newco+ptr->vertex;
		R3DVALUE an,bn,cn,mag;
		an=ptr->an;
		bn=ptr->bn;
		cn=ptr->cn;
		mag=an*an+bn*bn+cn*cn;
		mag=fastMath.FastInvSqrt(mag);
		an*=mag;
		bn*=mag;
		cn*=mag;

#ifndef	_NOPOINTS_
		vptr->setNormal(an,bn,cn);
#endif
	}
	instr_ptr += sizeof(DOVECTOR);
}

void shape::makeViewLightVec()
{
#ifdef	_PROCDEBUG_
	Bollox("49");
#endif
}

void shape::dotransformlight(UByte *& instr_ptr)
{
	DOTRANSFORMLIGHT_PTR	ptr = DOTRANSFORMLIGHT_PTR(instr_ptr);

#ifdef	_PROCDEBUG_
	Bollox("50");
#endif
	if (!IsSubShape)
	{
		if (object_obj3d->ItemPtr && object_obj3d->ItemPtr->Status.size==AirStrucSize) specularEnabled=true;

		LIGHTINGDESC lightDesc;
#ifdef	_LIGHTEXTREME_
		lightDesc.lowRGB=0x000000;
		lightDesc.highRGB=0xFFFFFF;
#else
		lightDesc.lowRGB=shadedRGBlo;
		lightDesc.highRGB=shadedRGBhi;
#endif
		lightDesc.ambientRGB=shadedRGBamb;
		lightDesc.lowDot=0.f;
		lightDesc.highDot=1.f;
		lightDesc.specularRGB = 	Land_Scape.currentLighting.specularHighlight.col();
		g_lpLib3d->SetAmbientLighting(lightDesc);

		staticRGBlo = lightDesc.lowRGB;
		staticRGBhi = lightDesc.highRGB;
		staticRGBamb = lightDesc.ambientRGB;

		LIGHTFLAG	lf = LIGHTFLAG(GetLightingType(ptr->lightflag));
		g_lpLib3d->SetObjectLighting(lf);

	}

	View_Point->isLightShaded = TRUE;
	instr_ptr += sizeof(DOTRANSFORMLIGHT);
}

 void shape::dolshadeon(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("51");
#endif
	DOLSHADEON_PTR	ptr = (DOLSHADEON_PTR) instr_ptr;
	LIGHTFLAG		lflag = LF_AMBIENT;
	LIGHTINGDESC	lightDesc;

	lightDesc.lowDot=0.f;
	lightDesc.highDot=1.f;
	lightDesc.specularRGB = 	Land_Scape.currentLighting.specularHighlight.col();
	lightDesc.lowRGB=shadedRGBlo;
	lightDesc.highRGB=shadedRGBhi;
	lightDesc.ambientRGB=shadedRGBamb;

	switch (ptr->surfacetype)
	{
	case STEXT_DULL:
		lflag = LF_LIGHTING;
	break;
	case STEXT_SHINY:
		lflag = LF_SPECULAR;
	break;
	case STEXT_REFLECTIVE:
		lflag = LF_ALPHA;
	break;
	case STEXT_LIGHT:
		lightDesc.lowRGB=0xFFFFFF;
		lightDesc.highRGB=0xFFFFFF;
		lightDesc.ambientRGB=0xFFFFFF;
		lflag = LF_LIGHTSOURCE;
	break;
	}

	g_lpLib3d->SetAmbientLighting(lightDesc);
	g_lpLib3d->SetObjectLighting(lflag);

	instr_ptr += sizeof(DOLSHADEON);
}

void shape::dorelpoly(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("52");
#endif
	DORELPOLY_PTR drp_ptr=(DORELPOLY_PTR)instr_ptr;
	ULong numVertices=drp_ptr->edges;
	SWord* pOffset=(SWord*)(instr_ptr+sizeof(DORELPOLY));
	UWord vertex=UWord(drp_ptr->start_vertex);
#ifndef	_NOPOLYS_

	Lib3DPoint*	pRVerts = g_lpLib3d->BeginPoly(HMATERIAL(shape::colour),numVertices);
	for (int i=0;i<numVertices;i++)
	{
		pRVerts[i]=newco[vertex];
#if defined(BOB_LINUX)
		if (i < (int)numVertices-1)
#endif
		vertex=UWord(vertex+*pOffset++);
	}
	g_lpLib3d->EndPoly();
#endif
	instr_ptr+=sizeof(DORELPOLY)+(numVertices-1)*sizeof(SWord);
}

void shape::donspheres(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("53");
#endif

	instr_ptr += sizeof(DONSPHERES);
}

void shape::donspheresimapd(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("54");
#endif

	instr_ptr += sizeof(DONSPHERESIMAPD);
}

void shape::doweaponoff(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("55");
#endif
	DOWEAPONOFF_PTR ptr = (DOWEAPONOFF_PTR) instr_ptr;

	instr_ptr += sizeof(DOWEAPONOFF);
	if (GlobalAdptr[ptr->launchoffset] == ptr->launchertype)
	{
		SWord	stores = *((SWordP)&GlobalAdptr[ptr->storesoffset]);
		if (stores == 0)
			instr_ptr--;
	}
	else
		instr_ptr--;
}

 void shape::dodrawreflectpoly(UByte *& instr_ptr )				
{
#ifdef	_PROCDEBUG_
	Bollox("56");
#endif
	ULong numVertices=((DODRAWREFLECTPOLY_PTR)instr_ptr)->nopoints;
	instr_ptr+=sizeof(DODRAWREFLECTPOLY);
	UWordP	vertexp = (UWordP)instr_ptr;

	if (Save_Data.cockpit3Ddetail[COCK3D_SKYIMAGES])
	{
		LIGHTFLAG lf(LF_ALPHA);
		g_lpLib3d->SetObjectLighting(lf);
#ifndef	_NOPOLYS_

		Lib3DPoint*	pRVerts = g_lpLib3d->BeginPoly(shape::hMaterial,numVertices);
#endif
		for (int i=0;i<numVertices;i++)
		{
			instr_ptr++;
#ifndef	_NOPOLYS_

			pRVerts[i]=newco[*vertexp++];
#endif
		}
#ifndef	_NOPOLYS_

		if (getenv("BOB_TRACE_MIRRORPOLY")) {
			static int once = 0;
			if (!once++) {
				fprintf(stderr, "[mirrorpoly] dodrawreflectpoly: %lu vertices\n",
				        (unsigned long)numVertices);
				for (ULong q = 0; q < numVertices && q < 8; q++) {
					float f[4];
					memcpy(f, (const void*)&pRVerts[q], sizeof f);
					fprintf(stderr, "[mirrorpoly]   v%lu raw floats: %.3f %.3f %.3f %.3f\n",
					        (unsigned long)q, f[0], f[1], f[2], f[3]);
				}
				fflush(stderr);
			}
		}

		g_lpLib3d->EndPoly();
#endif
		g_lpLib3d->SetObjectLighting(lf);
	}
	else instr_ptr+=2*numVertices;
}

 void shape::doresetanim(UByte *& instr_ptr)			
{
#ifdef	_PROCDEBUG_
	Bollox("57");
#endif
	DORESETANIM_PTR	ptr = (DORESETANIM_PTR) instr_ptr;
	UWord			controlframe = *((UWordP)&GlobalAdptr[ptr->animofftimer]);

	if (controlframe == 0)
		GlobalAdptr[ptr->animoffframe] = ptr->resetval;

	instr_ptr += sizeof(DORESETANIM);
}

 void shape::dospin(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("58");
#endif
	DOSPIN_PTR	ptr = (DOSPIN_PTR) instr_ptr;
	if (getenv("BOB_TRACE_ANIMOFF")) bob_animoff_seen((int)ptr->animoff, "animoff_ang");
	UWordP		anglep = (UWordP)&GlobalAdptr[ptr->animoff];
	UWord		currentangle = *anglep;
	UWord		spinspeed = *((UWordP)&GlobalAdptr[ptr->speedoff]);

	if (spinspeed)
	{
		currentangle += ((spinspeed * View_Point->DrawFrameTime())/100);
		*anglep = currentangle;
	}
	else
	{
		UWord	diff = ptr->maxspeed - ptr->minspeed;
		if (diff)
		{
			spinspeed = ptr->minspeed + Math_Lib.rnd(diff);
			*((UWordP)&GlobalAdptr[ptr->speedoff]) = spinspeed;
		}
		else
			*anglep = ptr->minspeed;
	}

	instr_ptr += sizeof(DOSPIN);
}

 void shape::dosetcolourh(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("59");
#endif
	_Error.EmitSysErr(__FILE__":ILLEGAL instruction - dosetcolourh");
	instr_ptr += sizeof(DOSETCOLOURH);
}

 void shape::doquiksmoothpoly(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("60");
#endif
}

 void shape::dorepos(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("61");
#endif
	_Error.EmitSysErr(__FILE__":Not a real instruction (DOREPOS)\n");
}

 void shape::dodepthcolour(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("62");
#endif
	_Error.EmitSysErr(__FILE__":Not a real instruction (DODEPTHCOLOUR)\n");
}

 void shape::dodepthpoly(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("63");
#endif
	_Error.EmitSysErr(__FILE__":Not a real instruction (DODEPTHPOLY)\n");
}

 void shape::doimagemap(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("64");
#endif
}

void shape::docreateipoly(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("65");
#endif

#ifndef	_NOPOLYS_
	DOCREATEIPOLY_PTR ptr = (DOCREATEIPOLY_PTR)instr_ptr;
	ImageMapNumber	imapno;
	imapno = (ImageMapNumber )ptr->image_no;
	shape::hMaterial=HMATERIAL(Image_Map.GetImageMapPtr(imapno));
#endif
	instr_ptr += sizeof(DOCREATEIPOLY);
}

 void shape::docreateivert(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("66");
#endif
	instr_ptr += sizeof(DOCREATEIVERT);
}

SWord shape::plainPolyLight(DoPointStruc** pDp)
{
	Float a[3],b[3],n[3];
	D3DVALUE	v2x,v1x,v0x;
	D3DVALUE	v2y,v1y,v0y;
	D3DVALUE	v2z,v1z,v0z;

	pDp[0]->getPosition(v0x,v0y,v0z);
	pDp[1]->getPosition(v1x,v1y,v1z);
	pDp[2]->getPosition(v2x,v2y,v2z);

	a[0]=v1x-v0x;
	a[1]=v1y-v0y;
	a[2]=v1z-v0z;
	b[0]=v1x-v2x;
	b[1]=v1y-v2y;
	b[2]=v1z-v2z;
	n[0]=a[1]*b[2]-a[2]*b[1];
	n[1]=a[2]*b[0]-a[0]*b[2];
	n[2]=a[0]*b[1]-a[1]*b[0];
	double mag=n[0]*n[0]+n[1]*n[1]+n[2]*n[2];
#if defined(BOB_LINUX)
	mag=sqrt(mag);
#else
	_asm
	{
	fld mag;
	fsqrt
	fstp mag
	}
#endif
	n[0]/=-mag; n[1]/=-mag; n[2]/=-mag;
	mag=Float(32385)*(n[0]*ViewLightVector.ni.f+
		n[1]*ViewLightVector.nj.f+
		n[2]*ViewLightVector.nk.f);
	SLong intensity=SLong(mag)+32385;
	intensity/=232;
	intensity=280-intensity;
	if (intensity>256)		intensity=256;
	else if (intensity<0)	intensity=0;
	return SWord(intensity);
}

void shape::dodrawipoly(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("67");
#endif
	UWordP		vertexptr;

	ULong numVertices=((DODRAWIPOLY_PTR)instr_ptr)->nopoints;
	instr_ptr+=sizeof(DODRAWIPOLY);
	vertexptr = (UWordP)instr_ptr;
#ifndef	_NOPOLYS_

	Lib3DPoint*	pRVerts = g_lpLib3d->BeginPoly(shape::hMaterial,numVertices);
	for (int i=0;i<numVertices;i++)
		pRVerts[i]=newco[*vertexptr++];
	g_lpLib3d->EndPoly();
#else
	for (int i=0;i<numVertices;i++)
		vertexptr++;	
#endif

	instr_ptr = (UByteP) vertexptr;
}

 void shape::dodrawopoly(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("68");
#endif
	g_lpLib3d->SetGlobal(TOGGLE_GLOBALTRANSPARENCY,ULong(SMOKED_ON));
	g_lpLib3d->EndPoly();
	g_lpLib3d->SetGlobal(TOGGLE_GLOBALTRANSPARENCY,ULong(SMOKED_OFF));
}
			 
 void shape::dodrawrpoly(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("69");
#endif
	DODRAWRPOLY_PTR	ptr = (DODRAWRPOLY_PTR )instr_ptr;
	SLong	flag;
	int		novertices;									
	int		i;											
	UWordP	vertexp;
	SWord	ix,iy;

	flag = SLong(GlobalAdptr[ptr->flag])<<6;
	novertices = ptr->nopoints;									
	instr_ptr += sizeof(DODRAWRPOLY);
	vertexp = (UWordP)instr_ptr;

#ifndef	_NOPOLYS_

	Lib3DPoint*	pRVerts = g_lpLib3d->BeginPoly(shape::hMaterial,novertices);
	for (i=0;i<novertices;i++)
	{
		pRVerts[i]=newco[*vertexp++];
		pRVerts[i].getIMapCoords(ix,iy);
		pRVerts[i].setIMapCoords(ix,iy+flag);
	}
	g_lpLib3d->EndPoly();

#endif
}
			 
 void shape::docopyivert(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("70");
#endif

	DOCOPYIVERT_PTR ptr = (DOCOPYIVERT_PTR)instr_ptr;

#ifndef	_NOPOINTS_

	newco[ptr->vertex].setIMapCoords(SWord(ptr->image_x),SWord(ptr->image_y));
#endif
	instr_ptr += sizeof(DOCOPYIVERT);
}

 void shape::dosmthrelpoly(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("71");
#endif
}

 void shape::doquikrelpoly(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("72");
#endif
	DOQUIKRELPOLY_PTR drp_ptr=(DOQUIKRELPOLY_PTR )instr_ptr;
	instr_ptr+=sizeof(DOQUIKRELPOLY);
	ULong numVertices;

	numVertices=drp_ptr->edges;
#ifndef	_NOPOLYS_

	Lib3DPoint*	pRVerts = g_lpLib3d->BeginPoly(HMATERIAL(shape::colour),numVertices);
	UWord vertex=drp_ptr->start_vertex;
#endif
	for (int i=0;i<numVertices;i++)
	{
#ifndef	_NOPOLYS_
		pRVerts[i]=newco[vertex];
		vertex+=*SByteP(instr_ptr);
#endif
		instr_ptr++;
	}
#ifndef	_NOPOLYS_
	g_lpLib3d->EndPoly();
#endif
}

 void shape::donsubs(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("73");
#endif
	DONSUBS_PTR dns_ptr;
	UWord	i;
	UByteP	old_ptr;

	dns_ptr = (DONSUBS_PTR )instr_ptr;

	instr_ptr += sizeof(DONSUBS);

	for(i=0;i<dns_ptr->count;i++)
	{
		old_ptr = instr_ptr;
		instr_ptr += *(UWord *)instr_ptr;
		InterpLoop(instr_ptr);
		instr_ptr = old_ptr + sizeof(SWord);
	}
}

 void shape::dobitsofffx(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("74");
#endif

#pragma message("dobitsofffx does nowt!")

	instr_ptr += sizeof(DOBITSOFFFX);
}

 void shape::doondamaged(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("75");
#endif
	DOONDAMAGED_PTR	ptr = (DOONDAMAGED_PTR) instr_ptr;
	SLong			damval = GlobalAdptr[ptr->animoff];
	SLong			topthresh;

	instr_ptr += sizeof(DOONDAMAGED);

	if (ptr->topthresh == 0)
		topthresh = 256;
	else
		topthresh = SLong(ptr->topthresh);

	if ((damval <= ptr->thresh) || (damval >= topthresh))
		instr_ptr--;
}

 void shape::dosetmipmap(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("76");
#endif
	DOSETMIPMAP_PTR	ptr = (DOSETMIPMAP_PTR) instr_ptr;

	if (ptr->textureflag)
	{
		ULong val=oldMipMapState;
		oldMipMapState=val?true:false;
	}
	else
	{
		ULong val=ULong(FALSE);
		oldMipMapState=val?true:false;
	}

	instr_ptr += sizeof(DOSETMIPMAP);
}

void shape::donvec(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("77");
#endif
	DONVEC_PTR dnv_ptr=(DONVEC_PTR )instr_ptr;
	int			nopoints;
	NEXTVEC_PTR	vecptr;
	SLong		intensity;
	SLong		specular;
	SLong		specflip;

	nopoints = dnv_ptr->count;

	instr_ptr += sizeof(DONVEC);
	vecptr = (NEXTVEC_PTR) instr_ptr;

	instr_ptr += (sizeof(NEXTVEC)*nopoints);

	if (View_Point->isLightShaded)
	{
		DoPointStruc *vptr=newco+dnv_ptr->vertex;

		for (int j=nopoints;j>0;j--)
		{
			R3DVALUE an,bn,cn,mag;
			an=vecptr->an;
			bn=vecptr->bn;
			cn=vecptr->cn;
			mag=an*an+bn*bn+cn*cn;
			mag=fastMath.FastInvSqrt(mag);
			an*=mag;
			bn*=mag;
			cn*=mag;
#ifndef	_NOPOINTS_
			vptr->setNormal(an,bn,cn);
#endif
			vptr++;
			vecptr++;
		}
	}

}

void shape::donanimvec(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("78");
#endif
	DONANIMVEC_PTR dnv_ptr=(DONANIMVEC_PTR )instr_ptr;
	int			nopoints;
	NEXTVEC_PTR	vecptr;
	SWordP			bmat = intAnimMatrixPtr;
	SWordP			m= intSubAnimMatrix;
	SLong			x,y,z;
	SLong			nx,ny,nz;
	R3DVALUE 		an,bn,cn,mag;


	nopoints = dnv_ptr->count;

	instr_ptr += sizeof(DONVEC);

	vecptr = (NEXTVEC_PTR) instr_ptr;

	instr_ptr += (sizeof(NEXTVEC)*nopoints);

	if (View_Point->isLightShaded)
	{
		DoPointStruc *vptr=newco+dnv_ptr->vertex;

		for (int j=nopoints;j>0;j--)
		{
			x = vecptr->an;
			y = vecptr->cn;
			z = vecptr->bn;

			ny = (m[4] * y)>>15;
			ny += (m[5] * z)>>15;

			nz = (m[7] * y)>>15;
			nz += (m[8] * z)>>15;

			y = nz;
			z = ny;

			nx = (bmat[0] * x)>>14;
			nx += (bmat[3] * y)>>14;
			nx += (bmat[6] * z)>>14;

			ny = (bmat[1] * x)>>14;
			ny += (bmat[4] * y)>>14;
			ny += (bmat[7] * z)>>14;

			nz = (bmat[2] * x)>>14;
			nz += (bmat[5] * y)>>14;
			nz += (bmat[8] * z)>>14;


			an=nx;
			bn=ny;
			cn=nz;
			mag=an*an+bn*bn+cn*cn;
			mag=fastMath.FastInvSqrt(mag);
			an*=mag;
			bn*=mag;
			cn*=mag;

#ifndef	_NOPOINTS_
			vptr->setNormal(an,cn,bn);
#endif
			vptr++;
			vecptr++;
		}
	}
}

 void shape::donextvec(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("79");
#endif
	_Error.EmitSysErr(__FILE__":Not a real instruction (DONEXTVEC)\n");
}

void shape::donpoint2x(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("80");
#endif
	UWord	vertex1,
			vertex2;

	UWord	counter;

	DONPOINT2X_PTR npnt_ptr = (DONPOINT2X_PTR )instr_ptr;

	NNEXT2X_PTR ptr = (NNEXT2X_PTR)(instr_ptr+sizeof(DONPOINT2X));

	vertex1 = (UWord )npnt_ptr->start_vertex;
#ifndef	_NOPOINTS_

	for(counter=0;counter<npnt_ptr->count;counter++)
	{
		vertex2=(UWord )(vertex1+ptr->vertex);
		{
			DoPointStruc& dp=newco[vertex1];

			dp.setPosition(	ptr->xcoord + object_obj3d->Body.X.f,
							ptr->ycoord + object_obj3d->Body.Y.f,
							ptr->zcoord + object_obj3d->Body.Z.f	);
		}
		{
			DoPointStruc& dp=newco[vertex2];

			dp.setPosition(	-ptr->xcoord + object_obj3d->Body.X.f,
							ptr->ycoord + object_obj3d->Body.Y.f,
							ptr->zcoord + object_obj3d->Body.Z.f	);
		}
		vertex1++;
		ptr++;
	}
#endif
	instr_ptr += npnt_ptr->count * sizeof(NNEXT2X) + sizeof(DONPOINT2X);
}

 void shape::docallshape(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("81");
#endif
	UByteP			instr_bak = instr_ptr;

	DrawSubShape(instr_ptr);

	instr_ptr = instr_bak;
	instr_ptr += sizeof(DOCALLSHAPE);
}

 void shape::dosmokepnt(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("82");
#endif

	instr_ptr += sizeof(DOSMOKEPNT);
}

 void shape::dobitsoff(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("83");
#endif
	DOBITSOFF_PTR	dbo_ptr = (DOBITSOFF_PTR )instr_ptr;
	UByte	damageflag = GlobalAdptr[dbo_ptr->animoff];
	SWord	deadoff = dbo_ptr->deadoffset;

	instr_ptr += sizeof(DOBITSOFF);

	if (damageflag >= BS_DAMLV1)
	{
		if (damageflag < BS_DAMLV2)
			instr_ptr += dbo_ptr->dam1offset;
		else
		{
			if (damageflag < BS_DEAD)
				instr_ptr += dbo_ptr->dam2offset;
			else
			{
				if ((object_obj3d->copySize == TransientSize) && (deadoff==0))
					deadoff = -1;

				instr_ptr += deadoff;
			}
		}
	}
}

static	ULong	biggestcyl = 0;

 void shape::doplumepnt(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("84");
#endif

	instr_ptr += sizeof(DOPLUMEPNT);
}

 void shape::doisphere(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("85");
#endif
	DOISPHERE_PTR 	isphere_ptr = (DOISPHERE_PTR )instr_ptr;
	UWord			frameno = 0;
	SWord			stepx,stepy;
	SWord			nofx;
	SWord			minx, maxx;
	SWord			miny, maxy;
	SWord			width, height;
	SWord			imap = isphere_ptr->image;
	SWord			imap2 = isphere_ptr->image2;
	ImageMapDescPtr imptr;
	SWord			oldGlobalAlpha = -1;
	UWord			angle;
	ImageMapNumber	realmap = (ImageMapNumber) imap;
	UByte			fadedepth;

	if (isphere_ptr->fadeoff)
	{
		fadedepth = GlobalAdptr[isphere_ptr->fadeoff];
		if (!fadedepth)
		{
			instr_ptr += sizeof(DOISPHERE);
			return;
		}

		ULong val=ULong(fadedepth);
		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,&val);
		oldGlobalAlpha=SWord(val);
	}

	minx = isphere_ptr->minx;
	miny = isphere_ptr->miny;
	width = isphere_ptr->width;
	height = isphere_ptr->height;

	if (isphere_ptr->flagoffset)
	{
		frameno = GlobalAdptr[isphere_ptr->flagoffset] / isphere_ptr->animscale;
		if (imap2 && (frameno >= isphere_ptr->framelimit))
		{
			frameno -= isphere_ptr->framelimit;
			realmap = (ImageMapNumber) imap2;
			minx = miny = 0;
		}

		imptr = Image_Map.GetImageMapPtr(realmap);
		nofx = imptr->w / width;
		if (nofx)
		{
	 		stepy = frameno / nofx;
			stepx = frameno - (stepy*nofx);
			minx += stepx * width;
			miny += stepy * height;
			if (miny >= imptr->h)
				minx = miny = 0;
		}

		if (isphere_ptr->depthoffset && GlobalAdptr[isphere_ptr->depthoffset])
		{
			SLong	depth = GlobalAdptr[isphere_ptr->depthoffset];

			if (isphere_ptr->quadsphere)
			{
				if (oldGlobalAlpha != -1)
					g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,ULong(oldGlobalAlpha));

				ULong val=ULong(depth);
				g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,&val);
				oldGlobalAlpha=val;
			}
		}
	}

	maxx = minx + width - 1;
	maxy = miny + height;

	if (!isphere_ptr->quadsphere)
	{
		SHAPE.imapspherespin(isphere_ptr->vertex,isphere_ptr->radius,realmap,
				minx,miny,maxx,maxy,View_Point->roll);
	}
	else
	{
		g_lpLib3d->DrawQuadSphere(	HMATERIAL(Image_Map.GetImageMapPtr(realmap)),
									newco[isphere_ptr->vertex],
									isphere_ptr->radius,
									ANGLES_0Deg,
									minx,miny,
									maxx,maxy	);
	}

	if (oldGlobalAlpha != -1)
		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,ULong(oldGlobalAlpha));

	instr_ptr += sizeof(DOISPHERE);
}

void	shape::dorealisphere(UByteP	&instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("86");
#endif

	instr_ptr += sizeof(DOREALISPHERE);
}

 void shape::docreaterpoly(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("87");
#endif
	DOCREATERPOLY_PTR	ptr = (DOCREATERPOLY_PTR)instr_ptr;
	SWord				relimage = ptr->imagemap;
	SWord				offset = GlobalAdptr[ptr->animoff];
	SWord				scaleoffset = offset / ptr->animscale;

	relimage += scaleoffset;

	if (IsAircraft && (current_level>=2))
	{
		ImageMapDescPtr imap=Image_Map.GetImageMapPtr((ImageMapNumber)relimage);
		ULong			ydelta = offset - (scaleoffset * ptr->animscale);
		UByteP			body = imap->body;
		
		if (ydelta)
		{
			ydelta *= (imap->h / ptr->animscale);
			body += (imap->w * ydelta);
		}

		shape::colour=Colour(*body);
		shape::hMaterial=HMATERIAL(shape::colour);
	}
	else 
		shape::hMaterial=HMATERIAL(Image_Map.GetImageMapPtr((ImageMapNumber) relimage));

	instr_ptr += sizeof(DOCREATERPOLY);
}

 void shape::dodrawipolys(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("88");
#endif
	g_lpLib3d->EndPoly();
}

 void shape::domappoly(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("89");
#endif
	_Error.EmitSysErr(__FILE__":Not a real instruction (DOMAPPOLY)\n");
}

 void shape::dosetmapmap(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("90");
#endif
	_Error.EmitSysErr(__FILE__":Not a real instruction (DOMAPPOLY)\n");
}

 void shape::do3dbreak(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("91");
#endif
	_Error.EmitSysErr(__FILE__":Not a real instruction (DOMAPPOLY)\n");
}

 void shape::docylinder(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("92");
#endif

	instr_ptr += sizeof(DOCYLINDER);
}

 void shape::dontpoints(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("93");
#endif
	DONTPOINTS_PTR ntp_ptr;
	
	ntp_ptr = (DONTPOINTS_PTR )instr_ptr;

	NEXTT_PTR next_ptr;

	next_ptr = (NEXTT_PTR )(instr_ptr + sizeof(DONTPOINTS));

	R3DMATRIX tmat;
	HMATRIX tmatp=HMATRIX(intptr_t(&tmat));

	UWord			rpm;

	ANGLES	h,p,r;

	h =	p = r = ANGLES_0Deg;

	SLong	roll_angle;

	if (ntp_ptr->flag)
	{
		if (ntp_ptr->isWord)
		{
			UWordP	adptr2 = (UWordP) &GlobalAdptr[ntp_ptr->flag];
			rpm = *adptr2;
		}
		else
			rpm = GlobalAdptr[ntp_ptr->flag] * 257;

	}
	else
		rpm = ntp_ptr->fixedrpm;

	if (rpm)
	{

		if (!ntp_ptr->notrpm)
		{
			if (rpm > 750)
			{
				rpm = 30;
				if (rpm < 1500)
					rpm += (((1500-rpm)*720)/750);
			}

			Float	fRollAngle = REV_PER_MIN * Float(rpm) * Float(globalanimtime.centisec);
			ULong	uroll = fastMath.DoubleToULong(fRollAngle);

			roll_angle = SLong(uroll);

		}
		else
			roll_angle = rpm;

		switch (ntp_ptr->hpr_data)
		{
			case 1:
				h = (Angles )roll_angle;
				break;
			case 2:
				p = (Angles )roll_angle;
				break;
			case 4:
				r = (Angles )roll_angle;
				break;
		}
	}

	g_lpLib3d->LoadIdentity(tmatp);
	g_lpLib3d->Rotate(tmatp,AXIS_HEADING,(Angles)(int)h);
	g_lpLib3d->Rotate(tmatp,AXIS_PITCH,(Angles)(int)p);
	g_lpLib3d->Rotate(tmatp,AXIS_ROLL,(Angles)-(int)r);

	SWord	vertex = ntp_ptr->start_vertex;

	SLong	basex,basey,basez;

	basex = ntp_ptr->base_x;
	basey = ntp_ptr->base_y;
	basez = ntp_ptr->base_z;

	D3DVECTOR	t;
	t.dvX=basex;
	t.dvY=basey;
	t.dvZ=basez;

	g_lpLib3d->Translate(tmatp,t);

	int	j = (int )ntp_ptr->count;
#ifndef	_NOPOINTS_

	while(j--)
	{
		R3DVALUE mag;

		newco[vertex].setPosition(	next_ptr->xcoord-basex,
									next_ptr->ycoord-basey,
									next_ptr->zcoord-basez	);
		
		g_lpLib3d->Transform(tmatp,newco[vertex]);

		vertex++;
		next_ptr++;
	}
#endif
	instr_ptr += ntp_ptr->count * sizeof(NEXTT) + sizeof(DONTPOINTS);
}

 void shape::dosetmapoff(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("94");
#endif
}

 void shape::dosetmappingplaner(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("95");
#endif
}

 void shape::dosetmappingtan(UByte *& )
{
#ifdef	_PROCDEBUG_
	Bollox("96");
#endif
}

 void shape::dosmktrail(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("97");
#endif
#ifndef	_NOPOINTS_

	VapAnimDatPtr	vapptr = (VapAnimDatPtr) &object_obj3d->AngR;

	if (vapptr->drawit && !Three_Dee.shapecheat)
	{
		if (object_obj3d->objtype == SMOKE_OBJECT)
		{
			Coords3DList*		apoint = (Coords3DList*) object_obj3d->AnimPtr;
 			SLong				fadedepth = vapptr->depth;
			MyGroundVectorPtr	WCylStartP = NULL;					
			MyGroundVectorPtr	WCylEndP = NULL;					
			Coords3DList*		lastapoint = NULL;
			Coords3DList*		nextpoint;
			SLong				view_x = object_obj3d->Body.X.i;
 			SLong				view_y = object_obj3d->Body.Y.i;
 			SLong				view_z = object_obj3d->Body.Z.i;
			SLong				dpx, dpy, dpz;
			SLong				reltoviewx, reltoviewy, reltoviewz;
			SLong				degcnt,degrade;
			D3DVECTOR			pos;
			ULong				clipflag0,clipflag1;
			SLong				dist0,dist1;
			SLong				oldradius;

			degrade = 0x7FFFFFFF;
			degcnt = 0;

			WCylStartP = WCylEndP = &apoint->trailpoint;

			reltoviewx = WCylEndP->gx-view_x;
			reltoviewy = WCylEndP->gy-view_y;
			reltoviewz = WCylEndP->gz-view_z;

			pos.x = D3DVALUE(reltoviewx);
			pos.y = D3DVALUE(reltoviewy);
			pos.z = D3DVALUE(reltoviewz);

			clipflag1 = 0;

			fastMath.FloatToInt(&dist1,fastMath.FastSqrt((pos.x*pos.x)+(pos.y*pos.y)+(pos.z*pos.z)));
			dist0 = dist1;
			oldradius = 0;

			newco[0].setPosition(	reltoviewx,
									reltoviewy,
									reltoviewz	);

			if (apoint->next)
			{
				newco[1].setPosition(	apoint->next->trailpoint.gx - view_x,
										apoint->next->trailpoint.gy - view_y,
										apoint->next->trailpoint.gz - view_z	);

				Smoke_Trails.radius = apoint->radius;
				Smoke_Trails.Init();
			}

			while (apoint)
			{
				nextpoint = apoint->next;
				if (!degcnt || !nextpoint)
				{
					if (lastapoint)
					{
						WCylEndP = &apoint->trailpoint;

						newco[0].setPosition(	reltoviewx,
												reltoviewy,
												reltoviewz	);

						reltoviewx = WCylEndP->gx-view_x;
						reltoviewy = WCylEndP->gy-view_y;
						reltoviewz = WCylEndP->gz-view_z;

						pos.x = D3DVALUE(reltoviewx);
						pos.y = D3DVALUE(reltoviewy);
						pos.z = D3DVALUE(reltoviewz);

						fastMath.FloatToInt(&dist1,fastMath.FastSqrt((pos.x*pos.x)+(pos.y*pos.y)+(pos.z*pos.z)));

						g_lpLib3d->VisibleCheck(&pos,1,&clipflag1);

						if ((clipflag0 == 0) || (clipflag1==0))
						{
							newco[1].setPosition(	reltoviewx,
													reltoviewy,
													reltoviewz	);

							DoDrawTrail(	instr_ptr,
											apoint,
											WCylStartP,
											WCylEndP,
											fadedepth,
											dist0,
											dist1,
											oldradius	);
						}
					}

					degcnt = dist1 / degrade;

					oldradius = apoint->radius;
					dist0 = dist1;
					clipflag0 = clipflag1;
					WCylStartP = WCylEndP;
				}
				else
					degcnt--;

				lastapoint = apoint;
				apoint = nextpoint;
			}
		}

	}
#endif
	instr_ptr += sizeof(DOSMKTRAIL);
}

void shape::SunItemAnim(SunAnimData* adptr)
{
#ifdef	_PROCDEBUG_
	Bollox("98");
#endif
#ifndef _NOLENSFLARE_
	{
		Float	sunXpos,
				sunYpos;
		DoPointStruc	dps,dps2;

		adptr->wasdrawn=TRUE;

		Land_Scape.sun_glare = 0;

		if (Land_Scape.strongSun)
		{

			dps.setPosition(object_obj3d->Body.X.f,
							object_obj3d->Body.Y.f,
							object_obj3d->Body.Z.f	);
 
			float	origin_x = vd_originx;
			float	origin_y = vd_originy;
			R3DVALUE screenx,screeny,screenz;
			g_lpLib3d->BodyToScreen(dps.getR3DVert(),screenx,screeny,screenz);

			sunXpos = (screenx-origin_x)/origin_x;
			sunYpos = (screeny-origin_y)/origin_y;

			Land_Scape.sun_screen_x = sunXpos;
			Land_Scape.sun_screen_y = sunYpos;

			if (	(screenx < float(vd_width))
				&&	(screenx > 0)
				&&	(screeny < float(vd_height))
				&&	(screeny > 0)			)
			{
				Float	disx, disy;
				Float	abssunXpos,abssunYpos;
				Float	brightbox = 100;

				sunXpos *= 180.3;
				sunYpos *= 180.3;

				abssunXpos = sunXpos<0?-sunXpos:sunXpos;
 				abssunYpos = sunYpos<0?-sunYpos:sunYpos;

				disx = abssunXpos;
				disy = abssunYpos;

				if (View_Point && !View_Point->PolyPitEnabled())
				{
					int			i;
					Float		dx, dy, dz;
					Float		dx2, dy2, dz2;
					Float		bdz;
					SLong		fade;
					D3DVECTOR	pos;
					float		fdx,fdy,fdz;

					dps2.setPosition(	object_obj3d->Body.X.f,
										object_obj3d->Body.Y.f,
										object_obj3d->Body.Z.f	);

					g_lpLib3d->Transform(MATRIX_OBJECT,dps2);
					g_lpLib3d->Transform(MATRIX_VIEWER,dps2);

					fastMath.FloatToInt(&fade,fastMath.FastSqrt(float(abssunXpos*abssunXpos+abssunYpos*abssunYpos)));

					bdz = 100;

					dps2.getPosition(fdx,fdy,fdz);
					float	rintensity = fastMath.FastInvSqrt(fdx*fdx+fdy*fdy+fdz*fdz);
					
					rintensity *= (100. / 9.);

					fdx *= rintensity;
					fdy *= rintensity;
					fdz *= rintensity;

					dx = fdx;
					dy = fdy;
					dz = fdz;

					pos.x = -fdx*3.;
					pos.y = -fdy*3.;
					pos.z = 100-(fdz*3.);

					dps.setPosition(pos.x,pos.y,pos.z);

					dx2 = dx * 0.1;
					dy2 = dy * 0.1;
					dz2 = dz * 0.1;

					fade = 255 - fade;

					if (Land_Scape.haveSunGlare)
						Land_Scape.sun_glare = float(fade)/255.0;
					else
						Land_Scape.sun_glare = 0;

					for (i=0; i < 10; i++)
					{
						switch (i)
						{
						case 0:
							Three_Dee.AddLensObject(&dps,LNHALS,0,fade);
							pos.x += dx2;	
							pos.y += dy2;
							pos.z += dz2;
							break;
						case 1:
							Three_Dee.AddLensObject(&dps,LNHALB,0,fade);
							pos.x += dx2;	
							pos.y += dy2;
							pos.z += dz2;
							break;
						case 2:
							Three_Dee.AddLensObject(&dps,DUMMY5,0,fade);
							pos.x += dx2;	
							pos.y += dy2;
							pos.z += dz2;
							break;
						case 3:
							Three_Dee.AddLensObject(&dps,LNSOLS,0,fade);
							pos.x += dx;	
							pos.y += dy;
							pos.z += dz;
							break;
						case 4:
							Three_Dee.AddLensObject(&dps,DUMMY4,0,fade);
							pos.x += (dx/2.0);	
							pos.y += (dy/2.0);
							pos.z += (dz/2.0);
							break;
						case 5:
							Three_Dee.AddLensObject(&dps,LNSOLS,0,fade);
							pos.x += (dx/2.0);	
							pos.y += (dy/2.0);
							pos.z += (dz/2.0);
							break;
						case 6:
							Three_Dee.AddLensObject(&dps,DUMMY5,0,fade);
							pos.x += dx*2;	
							pos.y += dy*2;
							pos.z += dz*2;
							break;
						case 7:
							Three_Dee.AddLensObject(&dps,DUMMY5,0,fade);
							pos.x += dx*2;	
							pos.y += dy*2;
							pos.z += dz*2;
							break;
						case 8:
							Three_Dee.AddLensObject(&dps,DUMMY5,0,fade);
							pos.x += dx*2;	
							pos.y += dy*2;
							pos.z += dz*2;
							break;
						}

						dps.setPosition(pos.x,pos.y,pos.z);
					}
				}

 				if (abssunXpos<brightbox && abssunYpos<brightbox)
 				{
 					SunInVision = TRUE;
 				}
			}
		}
	}
#endif
}

 void shape::dooffsetpnt(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("99");
#endif
	instr_ptr += sizeof(DOOFFSETPNT);
}

 void shape::doicylinder(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("a0");
#endif
	DOICYLINDER_PTR ptr= (DOICYLINDER_PTR )instr_ptr;
	UWord	frameno = 0;
	ImageMapNumber	imap;
	UByte			fadedepth;
	SWord			oldGlobalAlpha = -1;

	if (ptr->fadeoff)	
	{
		fadedepth = GlobalAdptr[ptr->fadeoff];
		if (!fadedepth)
		{
			instr_ptr += sizeof(DOICYLINDER);
			return;
		}

		ULong val=ULong(fadedepth);
		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,&val);
		oldGlobalAlpha=val;
	}

	if (ptr->flagoffset)
	{
		frameno = GlobalAdptr[ptr->flagoffset] / ptr->factor;
		if (ptr->image2 && (frameno >= ptr->framelimit))
		{
			frameno -= ptr->framelimit;
			imap = (ImageMapNumber) ptr->image2;
		}
		else
			imap = (ImageMapNumber) ptr->image;
	}
	else
		imap = (ImageMapNumber) ptr->image;

	SHAPE.imapcylinder(	ptr->point0,
						ptr->point1,
						ptr->radius,
						imap,
					   	ptr->min_ix,ptr->min_iy,
					  	ptr->width,ptr->height,
						frameno,
						0	);

	if (oldGlobalAlpha > -1)
		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,ULong(oldGlobalAlpha));

	instr_ptr += sizeof(DOICYLINDER);
}

 void shape::drawbetween(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("a1");
#endif
	DRAWBETWEEN_PTR ptr;

	ptr = (DRAWBETWEEN_PTR) instr_ptr;

	SLong dist;

	fastMath.FloatToInt(&dist,float(object_obj3d->realbz.f*DistScale));

	if ((dist >= ptr->mindist)&& (dist < ptr->maxdist))
	{
		instr_ptr += (UWord )ptr->offset;
	}
	else
	{
		if (!IsSubShape) current_level++;
		instr_ptr += sizeof(DRAWBETWEEN);
	}
}

 void shape::dolauncher(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("a2");
#endif
	instr_ptr += sizeof(DOLAUNCHER);
}

 void shape::dodial(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("a3");
#endif
	DODIAL_PTR	ptr = (DODIAL_PTR )instr_ptr;
	SLong		cx,cy,cz;
	SLong		radius;						
	SLong		tipx,tipy,tipz;
	SWord		ex,ey;
	SLong		xpos2,ypos2,zpos2;
	SLong		xpos3,ypos3,zpos3;
	SWord		sin_ang,cos_ang,radius2;
	SLong		flag=0;
	SLong		arc;
	SWord		totalangle = ptr->startangle;
	UWord		flagsize = ptr->flagsize;

	switch (flagsize)
	{
		case 8:
			flag = GlobalAdptr[ptr->animflag];
			break;
		case 16:
			flag = *((SWordP)&GlobalAdptr[ptr->animflag]);
			flagsize--;
			break;
		case 32:
			flag = *((SLongP)&GlobalAdptr[ptr->animflag]);
			flagsize--;
			break;
	}

	arc = (flag*ptr->arc)>>flagsize;
#if defined(BOB_LINUX)
	{
		static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_DIALS") ? 1 : 0;
		if (tr) { static unsigned long n = 0, nfat = 0; ++n; if (ptr->fatneedle) ++nfat;
			if (n % 500 == 1 || (n > 5000 && n <= 5040))
				fprintf(stderr, "[dial] n=%lu fat=%lu | this: fat=%d animflag=%u flagsize=%u flag=%ld arc=%ld start=%d r=%d r2=%d pos=(%d,%d,%d) colour=%d\n",
				        n, nfat, (int)ptr->fatneedle, (unsigned)ptr->animflag, (unsigned)ptr->flagsize, (long)flag, (long)arc,
				        (int)ptr->startangle, (int)ptr->radius, (int)ptr->radius2, (int)ptr->xpos, (int)ptr->ypos, (int)ptr->zpos, (int)shape::colour); }
	}
#endif

	radius = ptr->radius;
	radius2 = ptr->radius2;
	ex = 0;
	ey = 0;

	totalangle += arc;

	Math_Lib.high_sin_cos((Angles) totalangle,sin_ang,cos_ang);
	tipx = (sin_ang * radius) / ANGLES_FRACT;
	tipy = (cos_ang * radius) / ANGLES_FRACT;

	cx = ptr->xpos;
	cy = -ptr->ypos;
	cz = ptr->zpos;

	tipx += cx;
	tipy += cy;
	tipz = cz;

	if (radius2)
	{
		ex = (sin_ang * radius2) / ANGLES_FRACT;
		ey = (cos_ang * radius2) / ANGLES_FRACT;
	}

#if defined(BOB_LINUX)
	static int ndHalf = -1, ndCol = -2;
	if (ndHalf < 0) { const char* e = getenv("BOB_NEEDLE_HALFDEG"); ndHalf = e ? atoi(e) : 3; if (ndHalf < 1 || ndHalf > 10) ndHalf = 5; }
	if (ndCol == -2) { const char* e = getenv("BOB_NEEDLE_COLOUR"); ndCol = e ? atoi(e) : 31; }
	const SWord ndA = (SWord)((SLong)ANGLES_5Deg * ndHalf / 5);
#else
	const SWord ndA = ANGLES_5Deg;
#endif
	if (ptr->fatneedle)
	{
		totalangle -= ndA;
		Math_Lib.high_sin_cos((Angles) totalangle,sin_ang,cos_ang);

		radius *= 3;
		radius >>= 2;

		xpos2 = (sin_ang * radius) / ANGLES_FRACT;
		ypos2 = (cos_ang * radius) / ANGLES_FRACT;

		totalangle += 2*ndA;
		Math_Lib.high_sin_cos((Angles) totalangle,sin_ang,cos_ang);

		xpos3 = (sin_ang * radius) / ANGLES_FRACT;
		ypos3 = (cos_ang * radius) / ANGLES_FRACT;

		xpos2 += cx;
		ypos2 += cy;
		zpos2 = cz;

		xpos3 += cx;
		ypos3 += cy;
		zpos3 = cz;
	}

	cx += ex;
	cy += ey;

#ifndef	_NOPOINTS_
	newco[0].setPosition(cx,cy,cz);
	newco[1].setPosition(tipx,tipy,tipz);
#endif
	if (ptr->fatneedle)
	{
#ifndef	_NOPOINTS_

		newco[2].setPosition(xpos2,ypos2,zpos2);
		newco[3].setPosition(xpos3,ypos3,zpos3);
#endif
#ifndef	_NOPOLYS_

#if defined(BOB_LINUX)
		Lib3DPoint*	pRVerts = g_lpLib3d->BeginPoly(HMATERIAL((shape::colour == 16 && ndCol >= 0 && ndCol < 256) ? (UByte)ndCol : shape::colour),4);
#else
		Lib3DPoint*	pRVerts = g_lpLib3d->BeginPoly(HMATERIAL(shape::colour),4);
#endif
		pRVerts[0]=newco[0];
		pRVerts[1]=newco[2];
		pRVerts[2]=newco[1];
		pRVerts[3]=newco[3];
		g_lpLib3d->EndPoly();
#endif
	}
	else
	{
		DOLINE	doinst;
		UByteP	pinst = (UByteP) &doinst;

		doinst.start_vertex = 0;
		doinst.end_vertex = 1;

		doline(pinst);
	}
	instr_ptr += sizeof(DODIAL);
}

void shape::docompass(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("a4");
#endif
	
	instr_ptr += sizeof(DOCOMPASS);
}

 void shape::doiswitch(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("a5");
#endif
	instr_ptr += sizeof(DOISWITCH);
}

 void shape::doincln(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("a6");
#endif
	DOINCLN_PTR	ptr = (DOINCLN_PTR )instr_ptr;
	IFShare		cx,cy,cz;
	SLong		radius,radius2;						
	IFShare		tipx,tipy,tipz;
	IFShare		tipx2,tipy2,tipz2;
	IFShare		tipx3,tipy3,tipz3;
	IFShare		tipx4,tipy4,tipz4;
	SLong		ex,ey,ez;
	SWord		sin_ang,cos_ang;
	DOLINE		doinst;
	UByteP		pinst = (UByteP) &doinst;
	SWord		pitch = object_obj3d->AngC;
	SWord		l1;

	radius = (-pitch * ptr->radius) / ANGLES_20Deg;
	if (radius > ptr->radius)
		radius = ptr->radius;
	else
	{
		if (radius < -ptr->radius)
			radius = -ptr->radius;
	}

	radius2 = ((radius<0)?-radius:radius);

	cx.i = ptr->xpos;
	cy.i = -ptr->ypos;
	cz.i = ptr->zpos;

	Math_Lib.high_sin_cos(object_obj3d->AngR,sin_ang,cos_ang);
	l1 = (ptr->radius * Math_Lib.Cos_ArcSin((radius2<<8)/ptr->radius)) >> 15;

	ex = (cos_ang * l1) / ANGLES_FRACT;
	ey = (sin_ang * l1) / ANGLES_FRACT;

	sin_ang = -sin_ang;

	cx.i += ((sin_ang * radius) / ANGLES_FRACT);
	cy.i += ((cos_ang * radius) / ANGLES_FRACT);

	tipx.i = cx.i - ex;
	tipy.i = cy.i - ey;
	tipz.i = cz.i;

	tipx2.i = cx.i + ex;
	tipy2.i = cy.i + ey;
	tipz2.i = cz.i;

	tipx3.i = (tipx2.i<<15)-(sin_ang*3);
	tipy3.i = (tipy2.i<<15)-(cos_ang*3);
	tipz3.i = (tipz2.i<<15);

	tipx4.i = (tipx.i<<15)-(sin_ang*3);
	tipy4.i = (tipy.i<<15)-(cos_ang*3);
	tipz4.i = (tipz.i<<15);

	_matrix.transformNC(fpobject_matrix,tipx,tipy,tipz);
	_matrix.transformNC(fpobject_matrix,tipx2,tipy2,tipz2);
	_matrix.transformNC(fpobject_matrix,tipx3,tipy3,tipz3);
	_matrix.transformNC(fpobject_matrix,tipx4,tipy4,tipz4);

#ifndef	_NOPOINTS_
	newco[0].setPosition(	tipx.f + object_obj3d->Body.X.f,
							tipy.f + object_obj3d->Body.Y.f,
							tipz.f + object_obj3d->Body.Z.f	);

	newco[1].setPosition(	tipx2.f + object_obj3d->Body.X.f,
							tipy2.f + object_obj3d->Body.Y.f,
							tipz2.f + object_obj3d->Body.Z.f	);

	newco[2].setPosition(	(tipx3.f*0.00003052) + object_obj3d->Body.X.f,
							(tipy3.f*0.00003052) + object_obj3d->Body.Y.f,
							(tipz3.f*0.00003052) + object_obj3d->Body.Z.f	);

	newco[3].setPosition(	(tipx4.f*0.00003052) + object_obj3d->Body.X.f,
							(tipy4.f*0.00003052) + object_obj3d->Body.Y.f,
							(tipz4.f*0.00003052) + object_obj3d->Body.Z.f	);
#endif
	SWord	minx,miny,maxx,maxy;

	minx = ptr->minx;
	miny = ptr->miny;
	maxx = ptr->maxx;
	maxy = ptr->maxy;

#ifndef	_NOPOLYS_

	Lib3DPoint*	pRVerts = g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr((ImageMapNumber) ptr->imagamap)),4);
	pRVerts[0]=newco[0];
	pRVerts[1]=newco[1];
	pRVerts[2]=newco[2];
	pRVerts[3]=newco[3];
	g_lpLib3d->EndPoly();
#endif
	tipx.i = (ptr->xpos) - ptr->radius;
	tipy.i = (-ptr->ypos);
	tipz.i = (ptr->zpos);

	tipx2.i = tipx.i + (ptr->radius<<1);
	tipy2.i = tipy.i;
	tipz2.i = tipz.i;

	_matrix.transformNC(fpobject_matrix,tipx,tipy,tipz);
	_matrix.transformNC(fpobject_matrix,tipx2,tipy2,tipz2);

#ifndef	_NOPOINTS_
	newco[0].setPosition(	tipx.f + object_obj3d->Body.X.f,
							tipy.f + object_obj3d->Body.Y.f,
							tipz.f + object_obj3d->Body.Z.f	);

	newco[1].setPosition(	tipx2.f + object_obj3d->Body.X.f,
							tipy2.f + object_obj3d->Body.Y.f,
							tipz2.f + object_obj3d->Body.Z.f	);
#endif
	doinst.start_vertex = 0;
	doinst.end_vertex = 1;

	pinst = (UByteP) &doinst;
	doline(pinst);

	instr_ptr += sizeof(DOINCLN);
}

 void shape::dosetglassrange(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("a7");
#endif
	DOSETGLASSRANGE_PTR ptr;

	ptr = (DOSETGLASSRANGE_PTR) instr_ptr;
	
	UByte MAPPING_BASE;
	UByte MAPPING_RANGE;

	MAPPING_BASE = ptr->base;
	MAPPING_RANGE = ptr->spread;

	instr_ptr += sizeof(DOSETGLASSRANGE);
}

 void shape::docreatebpoly(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("a8");
#endif
	instr_ptr += sizeof(DOCREATEBUMPPOLY);
}

 void shape::docopybvert(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("a9");
#endif
	instr_ptr += sizeof(DOCOPYBVERT);
}

 void shape::dodrawbpoly(UByte *&)
{
#ifdef	_PROCDEBUG_
	Bollox("b0");
#endif
}

 void shape::doanimation(UByte *&instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("b1");
#endif
	DOANIMATION_PTR	ptr = (DOANIMATION_PTR) instr_ptr;
	SByte			toggleflag;
	SLong			framecounter;
	SLong			cntinc, speedinc;
	MinAnimData*	mad = (MinAnimData*) GlobalAdptr;
	bool			doit = false;
	bool			cheattrigger = false;
	AtMax			MaxAction = AtMax(ptr->maxaction);
	ClockType		ClockInc = ClockType(ptr->increment);
	UByte			ThisState = 1 << mad->itemstate;
	UByte			Condition = ptr->activatenow;
	SLong			themax = ptr->maxframes;
	int				animtimer = ptr->flagoffset;
	float			fcntinc,frameScale;

	if (ptr->damagetoggle)
	{
		ThisState = GlobalAdptr[ptr->damageoffset];
		ThisState /= 96;
		ThisState = 1 << ThisState;
	}

	if (ThisState & Condition)
		doit = true;
											
	if (ptr->toggleoffset)
	{
		toggleflag = GlobalAdptr[ptr->toggleoffset];
		if (toggleflag)
			cheattrigger = doit = true;
		else
			toggleflag = 1;
	}
	else
		toggleflag = 1;

	if (ptr->fadeoffset && GlobalAdptr[ptr->fadedepth])
	{
		animtimer = ptr->fadeoffset;
		themax = ptr->maxfadeframes;
	}

	framecounter = GlobalAdptr[animtimer];
 	if (!doit && framecounter)
 		cheattrigger = doit = true;

	if (doit)
	{
		frameScale = ptr->framescale * float(toggleflag);

		cntinc = View_Point->DrawFrameTime();
		if (cntinc)
		{
			switch (ClockInc)
			{
				case PER_FRAME:
					cntinc = 1;
					fcntinc = 1.f;
					frameScale = float(toggleflag);
					break;
				case PER_SEC10:
					fcntinc = float(cntinc+animlag) * 0.1f;
					break;
				case PER_SEC100:
					fcntinc = float(cntinc+animlag);
					break;
			}
		}
		else
			fcntinc = 0;

		if (ptr->timeroffset)
			fcntinc = float(GlobalAdptr[ptr->timeroffset]);

		fastMath.FloatToInt(&cntinc,fcntinc * frameScale);
		framecounter += cntinc;

		if (ptr->toggleoffset)
			GlobalAdptr[ptr->toggleoffset] = toggleflag;

		if (toggleflag > 0)
		{
			if (framecounter > themax)
			{
				switch (MaxAction)
				{
					case MAX_STAY:
						framecounter = themax;
						break;
					case MAX_RESET_ZERO:
						if (cheattrigger)
							framecounter = cntinc;
						else
							framecounter = 0;
						break;
					case MAX_RESET_ONE:
						framecounter = cntinc;
						break;
					case MAX_DECREMENT:
						framecounter = themax - cntinc;
						GlobalAdptr[ptr->toggleoffset] = -GlobalAdptr[ptr->toggleoffset];
						break;
					case MAX_FADEOUT:
						framecounter = themax;
						if (!GlobalAdptr[ptr->fadedepth])
							GlobalAdptr[ptr->fadedepth] = 1;
						break;
				}
			}
		}
		else
		{
			if (framecounter < 0)
			{
				switch (MaxAction)
				{
					case MAX_STAY:
						framecounter = 0;
						break;
					case MAX_RESET_ZERO:
						framecounter = themax;
						break;
					case MAX_RESET_ONE:
						framecounter = themax + cntinc;
						break;
					case MAX_DECREMENT:
						framecounter = 0;
						if (ptr->loopoffset)
						{
							if (GlobalAdptr[ptr->loopoffset])
							{
								GlobalAdptr[ptr->loopoffset]--;
								framecounter = cntinc;
								GlobalAdptr[ptr->toggleoffset] = -GlobalAdptr[ptr->toggleoffset];
							}
						}
						break;
				}
			}
		}

		GlobalAdptr[animtimer] = framecounter;
		if (animtimer == ptr->fadeoffset)
		{
			GlobalAdptr[ptr->fadedepth] = (framecounter * 254)/themax;
			GlobalAdptr[ptr->fadedepth]++;
		}
	}
	else
	{
		if (MaxAction == MAX_STAY)
		{
			if (toggleflag > 0)
			{
				if (framecounter > themax)
					GlobalAdptr[animtimer] = themax;
			}
			else
			{
				if (framecounter < 0)
					GlobalAdptr[animtimer] = 0;
			}
		}


	}

	instr_ptr += sizeof(DOANIMATION);
}

 void shape::dodamage(UByte *&instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("b2");
#endif
	if (CollisionOn)		
	{
		DODAMAGE_PTR	ptr = (DODAMAGE_PTR) instr_ptr;
		UWord			damageflag;
		ItemPtr			itemhit = damage_ItemPtr;
		ULong			thisdead = BS_DEAD;
		WeapAnimData*	weapon = NULL;
		MinAnimData*	mad = (MinAnimData*) damage_AnimPtr;
#ifndef NDEBUG
		AirStrucPtr ac = NULL;
		if(itemhit->Status.size == AIRSTRUCSIZE)
			ac = AirStrucPtr(itemhit);
#endif

		if (!HitThisOffset)
		{
			if (ptr->stationno)
			{
				MoveGunAnimData* adptr = (MoveGunAnimData*)damage_AnimPtr;
				SLong	realstationno = ptr->stationno-1;
				SLong	fxindex = adptr->weaponlaunchers[adptr->nolaunchers-1].launcherIndex;
				if (realstationno >= fxindex)
				{
					realstationno = adptr->nolaunchers+fxindex-ptr->stationno;
					if (realstationno < 0)
						realstationno = 0;
				}

				weapon = (WeapAnimData*) &adptr->weaponlaunchers[realstationno];
				laststationdamage[0] = weapon->SubDamage;
				if (weapon->SubDamage < 31)
				{
					ULong	destruction = damage_AnimPtr[ptr->flagoffset];
					if (destruction == BS_DEAD)
						weapon->SubDamage = 31;
					else
					{
						ULong	dmain,drand;
						ULong	damage;

						dmain = (destruction * 7)>>3;
						drand = (destruction - dmain)<<1;

 						damage = dmain + ((_DPlay.damageRandom * drand)>>16);
						damage = dmain + drand;

						if (damage > 255)
							damage = 255;

						damage *= 31;
						damage /= 255;

						laststationdamage[0] = weapon->SubDamage;

						weapon->SubDamage = damage;
#ifdef	_REPLAYCOL_
			::AfxTrace("WD: %d ... %d\n",int(ptr->flagoffset),int(damage));
#endif
					}
				}

				instr_ptr += sizeof(DODAMAGE);
				return;
			}

			lastdamptr = &damage_AnimPtr[ptr->flagoffset];
			if (ptr->flagoffset)
			{
				ULong		vulnerability = ptr->vulnerability;
				ULong		realinc = ptr->increment;
#ifdef	_FXTEST_
				if (	(ptr->flagoffset == AOFF_ENGLEFT)
					||	(ptr->flagoffset == AOFF_ENGRIGHT)	)
				{
					logDamage = true;
					UWord cw=GETFPCW();
					::AfxTrace("Collision:\t%d\n",ptr->flagoffset);
					SETFPCW(cw);
				}
				else
					logDamage = false;
#endif
				damageflag = damage_AnimPtr[ptr->flagoffset];
				lastdamage[0] = damageflag;

				if (bob_trace_guns())
				{	static unsigned seen[64]; static int ns = 0;
					const unsigned vb = (vulnerability >> (BoxCol::HitterDamageType<<3)) & 0xFF;
					const unsigned key = (unsigned(BoxCol::HitterStrength) << 16) ^ (unsigned(BoxCol::HitterDamageType) << 8) ^ vb; int k = 0;
					for (; k < ns; k++) if (seen[k] == key) break;
					if (k == ns && ns < 64) { seen[ns++] = key; fprintf(stderr, "[dmg] strength=%d type=%d vulbyte=%u hits_to_kill=%u\n", int(BoxCol::HitterStrength), int(BoxCol::HitterDamageType), vb, (BoxCol::HitterStrength && vb) ? vb / unsigned(BoxCol::HitterStrength) : 0u); } }
				vulnerability >>= (BoxCol::HitterDamageType<<3);
				vulnerability &= 0xFF;
				if (vulnerability)
				{
					if (BoxCol::HitterStrength)
					{
						ULong	nohitstokill = vulnerability / BoxCol::HitterStrength;
						if (nohitstokill)
						{
							realinc = (thisdead*BoxCol::HitterStrength)/vulnerability;
							damageflag += realinc;
						}
						else
							damageflag = thisdead;
					}
					else
						damageflag = thisdead;

					if (	(vulnerability == 255)
						&&	(damageflag >= thisdead)	)
						damageflag = thisdead-1;
				}

#ifdef	_REPLAYCOL_
			::AfxTrace("D: %d ... %d (%d) -> %d\n",int(ptr->flagoffset),int(BoxCol::HitterStrength),int(vulnerability),int(damageflag));
#endif
			}
			else
			{
				ULong		vulnerability = ptr->vulnerability;
				ULong		destruction, hitstrength;

   				thisdead = 3;
				vulnerability >>= (BoxCol::HitterDamageType*8);
				vulnerability &= 0xFF;

				lastdamage[0] = mad->itemstate;
				damageflag = mad->itemstate;

				if (vulnerability)
				{
					ULong	nohitstokill;
					if (damage_GrpTokenDep != NULL)
						vulnerability += vulnerability*(thisdead-((MinAnimData*)damage_GrpTokenDep)->itemstate);
					if (BoxCol::HitterStrength)
						nohitstokill = vulnerability / BoxCol::HitterStrength;
					else
						nohitstokill=1;
					if (nohitstokill)
					{
						UWord	randno = Math_Lib.rnd();

						destruction = ((thisdead<<16)*BoxCol::HitterStrength)/vulnerability;
						if (randno < destruction)
						{
							SLong	notchsize = (destruction<<1)/65535;
							if (notchsize < 3)
								notchsize = 2;
							else
							{
								if (notchsize > 5)
									notchsize = 6;
								else
									notchsize = 4;
							}

							damageflag+=(notchsize>>1);
						}
					}
					else
						damageflag = thisdead;

					if (	(vulnerability == 255)
						&&	(damageflag >= thisdead)	)
						damageflag = thisdead-1;
				}
			}
		}
		else
		{
			if (ptr->stationno)
			{
				MoveGunAnimData* adptr = (MoveGunAnimData*)damage_AnimPtr;
				SLong	realstationno = ptr->stationno-1;
				SLong	fxindex = adptr->weaponlaunchers[adptr->nolaunchers-1].launcherIndex;
				if (realstationno >= fxindex)
				{
					realstationno = adptr->nolaunchers+fxindex-ptr->stationno;
					if (realstationno < 0)
						realstationno = 0;
				}

				weapon = (WeapAnimData*)&adptr->weaponlaunchers[realstationno];
				laststationdamage[0] = weapon->SubDamage;
				if (weapon->SubDamage < 31)
				{
					ULong	damage = (damage_AnimPtr[ptr->flagoffset] * 31)/255;
					weapon->SubDamage = damage;
#ifdef	_REPLAYCOL_
			::AfxTrace("FWD: %d ... %d\n",int(ptr->flagoffset),int(damage));
#endif
				}

				instr_ptr += sizeof(DODAMAGE);
				return;
			}
			else
			{
				lastdamptr = &damage_AnimPtr[ptr->flagoffset];
				if (ptr->flagoffset)
				{
					damageflag = damage_ItemState;
#ifdef	_REPLAYCOL_
					::AfxTrace("FD: %d ... %d\n",int(ptr->flagoffset),int(damageflag));
#endif
				}
				else
				{
   					thisdead = 3;
					damageflag = mad->itemstate;
				}
			}
		}

		if (damageflag > thisdead)
			damageflag = thisdead;

		if (bob_trace_guns() && itemhit && itemhit->Status.size == AirStrucSize)
			fprintf(stderr, "[dmg2] tgt=%lx shooter=%lx fo=%d str=%d type=%d before=%d after=%d dead=%d\n", (unsigned long)itemhit->uniqueID.count, BoxCol::Col_Shooter ? (unsigned long)BoxCol::Col_Shooter->uniqueID.count : 0ul, int(ptr->flagoffset), int(BoxCol::HitterStrength), int(BoxCol::HitterDamageType), int(lastdamage[0]), int(damageflag), int(thisdead));

		{ extern void bob_inner_hit(AirStrucPtr); if (itemhit && itemhit->Status.size == AirStrucSize) bob_inner_hit(AirStrucPtr(itemhit)); }
		{ extern void bdg_tact_hit(AirStrucPtr, ItemPtr); if (itemhit && itemhit->Status.size == AirStrucSize) bdg_tact_hit(AirStrucPtr(itemhit), BoxCol::Col_Shooter); }
		if (lastdamage[0] != damageflag)
		{
			Bool	isplane = FALSE;
			bool	isKillable = true;

			if (itemhit->Status.size == AirStrucSize)
			{
				if (	(itemhit == Persons2::PlayerSeenAC)
					&&	(Persons2::PlayerSeenAC->classtype->aerobaticfactor != AEROBATIC_LOW)	)
					isKillable = false;

				isplane = TRUE;
				if (BoxCol::Col_Shooter)
				{
					if (!AirStrucPtr(itemhit)->lasthitter.count && BoxCol::Col_Shooter->Status.size==AIRSTRUCSIZE)
					{
						if (AirStrucPtr(itemhit)->ai.diaryptr!=AirStrucPtr(BoxCol::Col_Shooter)->ai.diaryptr)
						{
								{
									Persons2::UpdateLog	(AirStrucPtr(itemhit),0,EventLog::ATTACKEDBYOTHERS);
									Persons2::UpdateLog	(AirStrucPtr(BoxCol::Col_Shooter),0,EventLog::ATTACKEDBYOTHERS);
								}
						}
					}

					if (itemhit->uniqueID.count != BoxCol::Col_Shooter->uniqueID.count)
						((AirStrucPtr)itemhit)->lasthitter.count <<= BoxCol::Col_Shooter->uniqueID.count;

					if (!_Replay.Playback && !_Replay.Record && !_DPlay.Implemented)
					{									
						if (BoxCol::ShoveX || BoxCol::ShoveY || BoxCol::ShoveZ)
						{
							AirStrucPtr	ac = (AirStrucPtr) itemhit;

							const float fact = 0.00004;
							ac->fly.pModel->RotVel.x += (Float(BoxCol::ShoveX) * fact);
							ac->fly.pModel->RotVel.y += (Float(BoxCol::ShoveY) * fact);
							ac->fly.pModel->RotVel.z += (Float(BoxCol::ShoveZ) * fact);
						}
					}
				}

				if (	((damageflag >= 63) && (damageflag < thisdead))
					&&	(mad->itemstate < DAMMAGED)	)
					mad->itemstate = DAMMAGED;
			}

			if (damageflag == thisdead)
			{
				ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(damage_Shape);

				if ((BoxCol::Col_Shooter == Manual_Pilot.ControlledAC2) && !isplane)
					View_Point->PossDirectorAction(BoxCol::colpos_hitgrp);

				if (damage_GrpElmt > -1)
				{
					ShapeDescPtr	supersdptr = (ShapeDescPtr) damage_Sdptr;
					SLong			timedead, supertimedead;
					SLong			ndam,odam;
					GrpMinAnimData		*madder;
					DOGROUP_PTR		gptr;
					SLong			Col_NextDep = 0;
					SLong			Col_PrevDep = 0;
					Coords3D		pPos,nPos;
					GrpMinAnimData*	gmad = (GrpMinAnimData*) mad;
					UWord			panimoff,nanimoff;


					if (ptr->setinvisible)
						gmad->IsInvisible = 1;

					panimoff = nanimoff = 0;

					if (damage_GrpPrev)
					{
						gptr = (DOGROUP_PTR) damage_GrpPrev;
						Col_NextDep = gptr->element_next;
						madder = (GrpMinAnimData*) damage_GrpAnimPrev;
						if (madder->itemstate == DEAD)
						{
							Col_NextDep = 0;
						}
						else
						{
							if (Col_NextDep)
							{
								pPos.X = gptr->xoffset + itemhit->World.X;
								pPos.Y = gptr->yoffset + itemhit->World.Y;
								pPos.Z = gptr->zoffset + itemhit->World.Z;
								panimoff = damage_GrpAnimPrev - itemhit->Anim;
							}
						}
					}

					if (damage_GrpNext)
					{
						gptr = (DOGROUP_PTR) damage_GrpNext;
						Col_PrevDep = gptr->element_prev;
						madder = (GrpMinAnimData*) damage_GrpAnimNext;
						if (madder->itemstate == DEAD)
						{
							Col_PrevDep = 0;
						}
						else
						{
							if (Col_PrevDep)
							{
								nPos.X = gptr->xoffset + itemhit->World.X;
								nPos.Y = gptr->yoffset + itemhit->World.Y;
								nPos.Z = gptr->zoffset + itemhit->World.Z;
								nanimoff = damage_GrpAnimNext - itemhit->Anim;
							}
						}
					}

					if (Col_PrevDep || Col_NextDep)
					{
						Trans_Obj.LaunchGroupThug(	itemhit,
													FIST,
													damage_GrpElmt-1,
													Col_NextDep,
													Col_PrevDep,
													pPos,
													nPos,
													panimoff,
													nanimoff,
													BoxCol::Col_Shooter);
					}

					if (itemhit->Status.size == AIRSTRUCSIZE)
					{
						if (	(mad->itemstate < DYING)
							&&	!itemhit->Status.deadtime	)
						{
							mad->itemstate = DYING;

							AirStrucPtr	sag = AirStrucPtr(itemhit);
							if((sag->fly.numinsag) && (!sag->fly.expandedsag))
							{
								if(sag->ShouldDumpAndRun(false, true))
									sag->DumpAndRun();

								if(Art_Int.CountSquadronSize(sag) == 1)
								{
									itemhit->Status.deadtime = 7;
									sag->DestroySag();
								}
							}
						}
					}
					else
					{
						timedead = sdptr->DeadTime + itemhit->Status.deadtime;
						supertimedead = supersdptr->DeadTime;

						if (supertimedead < timedead)
							itemhit->Status.deadtime = supertimedead;
						else
						{
							itemhit->Status.deadtime = timedead;
						}
					}

					itemhit->Status.deadscale = supersdptr->DeadScale;
				}
				else
				{
					if (ptr->setinvisible)
						mad->IsInvisible = 1;

					if (	(itemhit != Manual_Pilot.ControlledAC2)
						&&	isplane
						&&	(mad->itemstate < DYING)	)
						mad->itemstate = DYING;

					if (itemhit->Status.deadtime == FALSE)
					{
						if (ptr->isfatal || isKillable)
						{

							if (_DPlay.Implemented && isplane)
							{
								_DPlay.SetScore((AirStrucPtr)itemhit,BoxCol::Col_Shooter);

							}

							if (itemhit->Status.size == FORMATIONSIZE)
								FormationItemPtr(itemhit)->BreakForm();
							else
							{
								if (isplane)
								{
									if  (Manual_Pilot.ControlledAC2 == itemhit)
										_Miles.SequenceAudible(FIL_MUSIC_SPIRALLING);
									Manual_Pilot.DeathSequenceOverride(itemhit,AUTO_DEATHSEQUENCE);

									((AirStrucPtr)itemhit)->BreakForm();
									mad->itemstate = DYING;
								}
							}

							itemhit->Status.deadtime = sdptr->DeadTime;
							itemhit->Status.deadscale = sdptr->DeadScale;
	 						itemhit->Status.deaded = TRUE;
							if (itemhit == Persons2::PlayerSeenAC)
							{
								Persons2::PlayerGhostAC->Status.deadtime = sdptr->DeadTime;
								Persons2::PlayerGhostAC->Status.deadscale = sdptr->DeadScale;
								Persons2::PlayerGhostAC->Status.deaded = TRUE;
							}

						}
					}
				}

				if (ptr->isejected)
				{
					WorldStuff*	worldptr = mobileitem::currworld;

					BoxCol::AddEffect(FX_VISUAL,BS_DEAD,ANIM_SMALLFLASH,0,NULL,damage_GrpElmt,damage_Shape);

					Trans_Obj.LaunchBitsOffPart(itemhit,
												damage_Shape,
												damage_AnimPtr,
												&damage_AnimPtr[ptr->flagoffset],
												*worldptr,
												lastdamage[0],
												lastdamptr,
												BoxCol::HitterStrength);
				}

				if (!isplane)
				{
					if (BoxCol::Col_Shooter == Persons2::PlayerSeenAC)
						Trans_Obj.NewRaid(itemhit->SGT);

					Squad_Diary.HitTarget(BoxCol::Col_Shooter,itemhit,BoxCol::Col_GroupPtr);
				}
			}
		}
		if (ptr->flagoffset)
		{
#if defined(BOB_LINUX)
			if (itemhit->Status.size == AIRSTRUCSIZE && damageflag > damage_AnimPtr[ptr->flagoffset])
			{	extern void bob_coolant_hit(ItemPtr, int, int, int);
				bob_coolant_hit(itemhit, int(ptr->flagoffset), int(damage_AnimPtr[ptr->flagoffset]), int(damageflag)); }
#endif
			damage_AnimPtr[ptr->flagoffset] = damageflag;
		}
		else
			mad->itemstate = damageflag;
	}

	instr_ptr += sizeof(DODAMAGE);
}

 void shape::doeffect(UByte *&instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("b3");
#endif
	if (CollisionOn)					
	{
		DOEFFECT_PTR	ptr = (DOEFFECT_PTR) instr_ptr;
		UWord			damageflag;
		ULong			knockval;
		Bool			doit = FALSE;
		EffectType		thetype = (EffectType) ptr->type;
		WeapAnimData	*weapon = NULL;
		UWord			EffectVal = ptr->enumvalue;
		SWord			damtype = ptr->damagetype - 1;
		MinAnimData		*mad = (MinAnimData*) damage_AnimPtr;
		UByte			maxscale = 255;
		UByte			lastdamval = lastdamage[ptr->damindexold];

		if ((damtype == -1) || (damtype == BoxCol::HitterDamageType))
		{
			UByte	levelactive = ptr->levelactive;
			if (ptr->flagoffset == 0)
			{
				damageflag = mad->itemstate;
				maxscale = 3;
			}
			else
			{
				if (ptr->stationno)
				{

					MoveGunAnimData*	adptr = (MoveGunAnimData*)damage_AnimPtr;
					SLong				realstationno = ptr->stationno-1;
					SLong				fxindex = adptr->weaponlaunchers[adptr->nolaunchers-1].launcherIndex;

					if (realstationno >= fxindex)
					{
						EffectVal = ANIM_FUELDAMAGE;

						realstationno = adptr->nolaunchers+fxindex-ptr->stationno;
						if (realstationno < 0)
							realstationno = 0;
					}
					else
						EffectVal = ANIM_WEAPONDAMAGE;

					weapon = (WeapAnimData*)&adptr->weaponlaunchers[realstationno];

					lastdamval = laststationdamage[ptr->damindexold];
					damageflag = weapon->SubDamage;
					maxscale = 31;
				}
				else
					damageflag = damage_AnimPtr[ptr->flagoffset];
			}

			if (ptr->levelactive)
			{
				UByte	levellimit = BS_DAMLV1;

				levelactive = (maxscale * levelactive)/255;
				if (thetype < FX_ALIGN)
				{
#ifdef	_FXTEST_
	if (logDamage)
	{
		UWord cw=GETFPCW();
		::AfxTrace("...check:\t%d < \t%d < %d\n",lastdamval,levelactive,damageflag);
		SETFPCW(cw);
	}
#endif
					if (	(damageflag >= levelactive)
						&&	(lastdamval < levelactive) )
						doit = TRUE;
				}
				else
				{
					switch (ptr->levelactive)
					{
						case BS_DAMLV1:
							levellimit = BS_DAMLV2;
							break;
						case BS_DAMLV2:
						case BS_DEAD:
							levellimit = BS_DEAD;
							break;
					}

					levellimit = (maxscale*levellimit)/255;

					if (	(damageflag >= levelactive)
						&&	(damageflag < levellimit)	)
					{
						doit = TRUE;
						if (	(EffectVal == ANIM_FUELDAMAGE)
							&&	(ptr->levelactive == BS_DEAD)	)
							thetype = FX_EJECT;
					}
				}
			}
			else
			{
				if (HitThisOffset == FALSE)
				{
					if (damage_GrpElmt > -1)
					{
						GrpMinAnimData*	gmad = (GrpMinAnimData*) mad;
						if (!gmad->IsBullied)
							doit = TRUE;
					}
					else
						doit = TRUE;
				}
			}
		
			if (doit)
			{
#ifdef	_FXTEST_
	if (logDamage)
	{
		UWord cw=GETFPCW();
		::AfxTrace("...do FX\t%d\t%d\n",thetype,EffectVal);
		SETFPCW(cw);
	}
#endif
				switch (thetype)
				{
					case FX_SFX:
						BoxCol::AddEffect(thetype,ptr->levelactive,ptr->enumvalue,ptr->randomdelta,NULL,damage_GrpElmt,damage_Shape);
						break;

					case FX_RADIO:
					{
						if ((BoxCol::Col_Shooter)&&
							BoxCol::Col_Shooter->Status.size >= AIRSTRUCSIZE)
							BoxCol::AddEffect(thetype,ptr->levelactive,EffectVal,ptr->randomdelta,(UByteP)weapon,damage_GrpElmt,damage_Shape);
					}
					break;
					case FX_VISUAL:
						if (weapon)
						{
							if ((weapon->LauncherType & LT_MASK) != LT_SMKTRAILS)
							{
								weapon->LauncherType = LT_CONTACT;
								weapon->hdg = 0;
								weapon->pitch = -1;
							}

							weapon->launcherIndex = ptr->stationno-1;
						}

						BoxCol::AddEffect(thetype,ptr->levelactive,EffectVal,ptr->randomdelta,(UByteP)weapon,damage_GrpElmt,damage_Shape);
						break;
					case FX_EJECT:
					{
						{
							WorldStuff*	worldptr = mobileitem::currworld;
							UByte		lastdam = damage_AnimPtr[ptr->enumvalue];
							UByteP		lastptr = &damage_AnimPtr[ptr->enumvalue];

							if (lastdam != BS_DEAD)
							{
								BoxCol::AddEffect(FX_VISUAL,ptr->levelactive,ANIM_SMALLFLASH,ptr->randomdelta,(UByteP)weapon,damage_GrpElmt,damage_Shape);

								Trans_Obj.LaunchBitsOffPart(damage_ItemPtr,
															damage_Shape,
															damage_AnimPtr,
															lastptr,
															*worldptr,
															lastdam,
															lastptr,
															ptr->randomdelta);

								damage_AnimPtr[ptr->enumvalue] = BS_DEAD;
							}
						}
					}
					break;
					case FX_INCREMENT:
					{
						UWord	maxhit = ((damageflag - lastdamage[0]) * ptr->randomdelta)/100;
						if (maxhit)
						{
							SLong	hitrand = (_DPlay.effectRandom * (maxhit>>3))>>16;

							knockval = damage_AnimPtr[ptr->enumvalue] + maxhit - (maxhit>>4) + hitrand;
							if (knockval > BS_DEAD)
								knockval = BS_DEAD;

							lastdamage[ptr->damindexnew] = damage_AnimPtr[ptr->enumvalue];

							damage_AnimPtr[ptr->enumvalue] = knockval;
						}
						break;
					}
					case FX_IMPACTFUZZY:
					{
						SLong	oldDamage = damage_AnimPtr[ptr->enumvalue];
						SLong	fuzzyDamage = (damageflag + oldDamage)>>1;
						if (fuzzyDamage)
						{
							SLong	fuzzyDifference = ((damageflag - oldDamage)*ptr->randomdelta)/100;

							fuzzyDamage += ((_DPlay.effectRandom*fuzzyDifference)>>16) - (fuzzyDifference>>1);
							if (fuzzyDamage < oldDamage)
								fuzzyDamage = oldDamage;
							else
							{
								if (fuzzyDamage > BS_DEAD)
									fuzzyDamage = BS_DEAD;
							}

							lastdamage[ptr->damindexnew] = oldDamage;

							damage_AnimPtr[ptr->enumvalue] = UByte(fuzzyDamage);
						}
					}
					break;
				}
			}
		}
	}

	instr_ptr += sizeof(DOEFFECT);
}

 void shape::docollision(UByte *&instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("b4");
#endif
	if (FixUpCollision)
	{
		DOCOLLISION_PTR	ptr = DOCOLLISION_PTR(instr_ptr);
		if (ptr->radius)
		{
			lastColBox.pos.X = ptr->xoff;
			lastColBox.pos.Y = ptr->yoff;
			lastColBox.pos.Z = ptr->zoff;
			lastColBox.radius = ptr->radius << 4;
		}

		CollisionCnt++;
		instr_ptr += sizeof(DOCOLLISION);
	}
	else
	{
		DOCOLLISION_PTR	ptr = (DOCOLLISION_PTR) instr_ptr;
		UByte			flag = damage_AnimPtr[ptr->flagoffset];
		Bool			hitit = FALSE;

		if (HitThisOffset)
		{
			if (ptr->flagoffset == HitThisOffset)
			{
				DOLAUNCHER	thislaunch;
				Coords3D	*cptr = &BoxCol::colpos_impact;

				collisionDepth++;

				CollisionOn = TRUE;
				DamageNow = TRUE;
			
				thislaunch.posx = ptr->xoff;
				thislaunch.posy = ptr->yoff;
				thislaunch.posz = ptr->zoff;

				SHAPE.LauncherToWorld(damage_ItemPtr,(UByteP)&thislaunch,damage_Scale,cptr->X,cptr->Y,cptr->Z,damage_GrpOffset);

				instr_ptr += sizeof(DOCOLLISION);

				if ((_DPlay.Implemented || _Replay.Record) 
					&& damage_ItemPtr==Persons2::PlayerSeenAC)
				{
#ifdef	_REPLAYCOL_
	::AfxTrace("FC_S: %d\n",int(ptr->flagoffset));
#endif
					_Replay.FakeCollisionOn=true;

					SHAPE.LogCollision(	damage_ItemPtr,
										BoxCol::Col_Shooter,
										damage_Shape,
										instr_ptr,
										damage_GrpElmt,
										FORCE_SET+BoxCol::HitterDamageType,
										(damage_ItemState * FORCE_MAX)/BS_DEAD,
										3);
				}
#ifdef	_REPLAYCOL_
				else
				{
					::AfxTrace("FC_R: %d\n",int(ptr->flagoffset));
				}
#endif
			}
			else
				instr_ptr += sizeof(DOCOLLISION);
		}
		else
		{
			if (ptr->radius > 0)
			{
 				if (ptr->flagoffset == 0)
 					flag = BS_ALIVE;
 
 				if (flag != BS_DEAD)	
 				{
					if (BoxCol::Col_ExplodeIt)
						hitit = TRUE;
					else
	 					hitit = BoxCol::TestCol2(ptr->xoff,
												 ptr->yoff,
												 ptr->zoff,
												 ptr->sx,
												 ptr->sy,
												 ptr->sz);
 				}

  				CollisionOn = hitit;
			}
			else
				CollisionOn = hitit = BoxCol::DetailedTest();

			if (hitit)
			{
				instr_ptr += sizeof(DOCOLLISION);
				if (ptr->radius)
					collisionDepth++;

				SLong	send;

				DamageNow = TRUE;
				if (_DPlay.PossTransmitColl(damage_ItemPtr,BoxCol::Col_Hitter,send))
				{
					if (collisionDepth)
					{
#ifdef	_REPLAYCOL_
						if (ptr->radius)
							::AfxTrace("C_S: %d\n",int(ptr->flagoffset));
						else
							::AfxTrace("OUTER!\n");
#endif
						_Replay.FakeCollisionOn=true;

						if (send==-1)
						{

						}

						SHAPE.LogCollision(	damage_ItemPtr,
											BoxCol::Col_Shooter,
											damage_Shape,
											instr_ptr,
											damage_GrpElmt,
											BoxCol::HitterDamageType,
											BoxCol::HitterStrength,
 											send);
					}
				}
#ifdef	_REPLAYCOL_
				else
				{
					if (ptr->radius)
						::AfxTrace("C_R: %d\n",int(ptr->flagoffset));
					else
						::AfxTrace("OUTER!\n");
				}
#endif
			}
			else
				instr_ptr += ptr->fail;
		}
	}
}

 void shape::dodrawstation(UByte *&instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("b5");
#endif
	DODRAWSTATION_PTR	ptr = (DODRAWSTATION_PTR) instr_ptr;
	MoveGunAnimData*	adptr = (MoveGunAnimData*) GlobalAdptr;
	WeapAnimData		weap = adptr->weaponlaunchers[ptr->stationno];

	if (weap.stationshape)
	{
		DOCALLSHAPE			subptr;
		LauncherAnimData	newadptr;
		MinAnimData*		mad;
		animptr				oldadptr;

		subptr.vertex = 0;
		subptr.shape = (ShapeNum) weap.stationshape;
		subptr.hdg = ANGLES_0Deg;
		subptr.pitch = ANGLES_0Deg;
		subptr.roll = ANGLES_0Deg;

		mad = (MinAnimData*) &newadptr;
		*mad = *((MinAnimData*) GlobalAdptr);
		mad->itemstate = ALIVE;

		if (SHAPESTUFF.GetShapePtr(ShapeNum(object_obj3d->Shape))->AnimDataSize == AIRCRAFTANIM)
		{
			AircraftAnimData*	adptr = (AircraftAnimData*)GlobalAdptr;

			newadptr.ammoleft = weap.LoadedStores;
			newadptr.LEFTWINGIN = adptr->LEFTWINGIN;
			newadptr.LEFTWINGOUT = adptr->LEFTWINGOUT;
			newadptr.RIGHTWINGIN = adptr->RIGHTWINGIN;
			newadptr.RIGHTWINGOUT= adptr->RIGHTWINGOUT;
			newadptr.OTHER = adptr->OTHER;
		}
		else
		{
			SimpleAircraftAnimData*	adptr = (SimpleAircraftAnimData*)GlobalAdptr;

			newadptr.ammoleft = weap.LoadedStores;
			newadptr.LEFTWINGIN = adptr->LEFTWINGIN;
			newadptr.LEFTWINGOUT = adptr->LEFTWINGOUT;
			newadptr.RIGHTWINGIN = adptr->RIGHTWINGIN;
			newadptr.RIGHTWINGOUT= adptr->RIGHTWINGOUT;
			newadptr.OTHER = adptr->OTHER;
		}

		oldadptr = GlobalAdptr;
		GlobalAdptr = (UByteP)mad;
		GlobalAdptr = (AnimSizeField) sizeof(LauncherAnimData);
		GlobalAdptr = (AnimFlagField) (1<<MINANIM)+ (1<<LAUNCHERANIM);

		DrawSubShape((UByteP)&subptr);

		GlobalAdptr = oldadptr;
	}

	instr_ptr += sizeof(DODRAWSTATION);
}

 void shape::docaserange(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("b6");
#endif
	DOCASERANGE_PTR ptr = (DOCASERANGE_PTR )instr_ptr;
	SWord			flag;
	SWord			thisjump;
	UByteP			offset;
	int				i;
	SWord			range;
	SWord			possiblejump;
	
	if (!ptr->useword)
		flag = GlobalAdptr[ptr->flag] / ptr->factor;
	else
		flag = *((SWordP) &GlobalAdptr[ptr->flag]);

	offset = instr_ptr + sizeof(DOCASERANGE);

	possiblejump = ptr->failjump;

	for (i=0; i < ptr->nofields; i++)
	{
		range = *(SWordP)offset;
		offset += sizeof(SWord);

		thisjump = *(SWordP)offset;
		offset += sizeof(SWord);

		if (flag >= range)
			possiblejump = thisjump;
		else
			break;
	}

	instr_ptr += possiblejump;
}

 void shape::doifpiloted(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("b7");
#endif
	DOIFPILOTED_PTR ptr = (DOIFPILOTED_PTR )instr_ptr;
	
	if (BoxCol::Col_Shooter == Manual_Pilot.ControlledAC2)
		instr_ptr += sizeof(DOIFPILOTED);
	else
		instr_ptr += ptr->offset;
}

 void shape::doniverts(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("b8");
#endif
	DONIVERTS_PTR ptr = (DONIVERTS_PTR )instr_ptr;
	NEXTMAP_PTR	  mapit;
	int		counter;
	int		i;
	DoPointStruc*	dp = &newco[ptr->vertex];

	counter = ptr->count;

	instr_ptr += sizeof(DONIVERTS);
	mapit = (NEXTMAP_PTR) instr_ptr;

	for (i=0; i < counter; i++)
	{
#ifndef	_NOPOINTS_
		dp->setIMapCoords(mapit->ix,mapit->iy);
#endif
		dp++;

		mapit++;
	}

	instr_ptr = UByteP(mapit);
}

 void shape::dotrifan(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("b9");
#endif
	DOTRIFAN_PTR ptr = (DOTRIFAN_PTR )instr_ptr;

	instr_ptr += sizeof(DOTRIFAN);
	
	HMATERIAL hMaterial;

	if (ptr->material)
		hMaterial=HMATERIAL(Image_Map.GetImageMapPtr((ImageMapNumber)ptr->material));
	else
		hMaterial=HMATERIAL(shape::colour);

	Lib3DPoint*	pRVerts = g_lpLib3d->BeginFan(hMaterial,ptr->edges);
	pRVerts[0]=newco[ptr->rootpnt];
	for (int i=1;i<ptr->edges;i++)
		pRVerts[i]=newco[*instr_ptr++];
	g_lpLib3d->EndFan();

}

 void shape::dotrizag(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("c0");
#endif
	DOTRIZAG_PTR ptr = (DOTRIZAG_PTR )instr_ptr;
	int		tricnt;
	UByte	vertex[3];
	int		counter;
	Bool	clockwise = (Bool) ptr->direction;
	int		p1, p2, p3;

	counter = ptr->edges;
	tricnt = 0;

	instr_ptr += sizeof(DOTRIZAG);

	HMATERIAL hMaterial;

	if (ptr->material)
		hMaterial=HMATERIAL(Image_Map.GetImageMapPtr((ImageMapNumber)ptr->material));
	else
		hMaterial=HMATERIAL(shape::colour);

	DOCREATEIPOLY	tmpinst;
	UByteP			tmpptr;

	tmpinst.image_no = ptr->material;
	tmpptr = (UByteP) &tmpinst;
	docreateipoly(tmpptr);

	while (counter)
	{
		vertex[tricnt] = *((UByteP) instr_ptr);

		counter--;

		if (tricnt < 2)
		{
			tricnt++;
			instr_ptr += sizeof(UByte);
		}
		else
		{
			tricnt = 0;

			if (clockwise)
			{
				p1 = 0;
				p2 = 2;
				p3 = 1;
				clockwise = FALSE;
			}
			else
			{
				p1 = 0;
				p2 = 1;
				p3 = 2;
				clockwise = TRUE;
			}
#ifndef	_NOPOLYS_

			Lib3DPoint*	pRVerts = g_lpLib3d->BeginPoly(hMaterial,3);
			*pRVerts++=newco[vertex[p1]];
			*pRVerts++=newco[vertex[p2]];
			*pRVerts++=newco[vertex[p3]];
			g_lpLib3d->EndPoly();
#endif

			if (counter)
			{
				instr_ptr -= sizeof(UByte);
				counter+=2;

				tmpptr = (UByteP) &tmpinst;
			}
		}
	}

	instr_ptr += sizeof(UByte);

}

 void shape::dotrifanflat(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("c1");
#endif
	DOTRIFANFLAT_PTR ptr = (DOTRIFANFLAT_PTR )instr_ptr;
	instr_ptr += sizeof(DOTRIFANFLAT);

	HMATERIAL hMaterial;

	if (ptr->material)
		hMaterial=HMATERIAL(Image_Map.GetImageMapPtr((ImageMapNumber)ptr->material));
	else
		hMaterial=HMATERIAL(shape::colour);

	Lib3DPoint*	pRVerts = g_lpLib3d->BeginFan(hMaterial,ptr->edges);
	pRVerts[0]=newco[ptr->rootpnt];
	for (int i=1;i<ptr->edges;i++)
		pRVerts[i]=newco[*instr_ptr++];
	g_lpLib3d->EndFan();

}

 void shape::dotrizagflat(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("c2");
#endif
	DOTRIZAGFLAT_PTR ptr = (DOTRIZAGFLAT_PTR )instr_ptr;
 	int		tricnt;
	UByte	vertex[3];
	int		counter;
	Bool	clockwise = (Bool) ptr->direction;
	int		p1,p2,p3;

	counter = ptr->edges;
	tricnt = 0;

	instr_ptr += sizeof(DOTRIZAGFLAT);

	HMATERIAL hMaterial;

	if (ptr->material)
		hMaterial=HMATERIAL(Image_Map.GetImageMapPtr((ImageMapNumber)ptr->material));
	else
		hMaterial=HMATERIAL(shape::colour);

	DOCREATEIPOLY	tmpinst;
	UByteP			tmpptr;

	tmpinst.image_no = ptr->material;
	tmpptr = (UByteP) &tmpinst;

	while (counter)
	{
		vertex[tricnt] = *((UByteP) instr_ptr);

		counter--;

		if (tricnt < 2)
		{
			tricnt++;
			instr_ptr += sizeof(UByte);
		}
		else
		{
			tricnt = 0;

			if (clockwise)
			{
				p1 = 0;
				p2 = 2;
				p3 = 1;
				clockwise = FALSE;
			}
			else
			{
				p1 = 0;
				p2 = 1;
				p3 = 2;
				clockwise = TRUE;
			}
#ifndef	_NOPOLYS_

			Lib3DPoint*	pRVerts = g_lpLib3d->BeginPoly(hMaterial,4);
			*pRVerts++=newco[vertex[p1]];
			*pRVerts++=newco[vertex[p2]];
			*pRVerts++=newco[vertex[p3]];
			g_lpLib3d->EndPoly();
#endif
			if (counter)
			{
				instr_ptr -= sizeof(UByte);
				counter+=2;

				tmpptr = (UByteP) &tmpinst;
			}
		}
	}
	instr_ptr += sizeof(UByte);

}

 void shape::dostretchpoint(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("c3");
#endif
	DOSTRETCHPOINT_PTR  ptr = (DOSTRETCHPOINT_PTR )instr_ptr;
	int					nokills = GlobalAdptr[ptr->killflag];
	Float				xdiff, ydiff, zdiff;
	int					killfrac,killdiff;
	float				r16 = 1./16.;

 	newco[ptr->outpoint] = newco[ptr->minpoint];

	if (nokills)
	{
		D3DVALUE	oldX,oldY,oldZ;

		newco[ptr->minpoint].getPosition(oldX,oldY,oldZ);

		xdiff = (newco[ptr->maxpoint].getPosX() - oldX)*r16;
		ydiff = (newco[ptr->maxpoint].getPosY() - oldY)*r16;
		zdiff = (newco[ptr->maxpoint].getPosZ() - oldZ)*r16;

		killfrac = nokills / 16;
		killdiff = nokills - (killfrac * 16);

		ydiff *= (killfrac+1);
		xdiff *= (killdiff+1);
		zdiff *= (killdiff+1);

#ifndef	_NOPOINTS_
		newco[ptr->outpoint].setPosition(	oldX+xdiff,
											oldY+ydiff,
											oldZ+zdiff	);
#endif
	}

	instr_ptr += sizeof(DOSTRETCHPOINT);
}

 void shape::dostretchmap(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("c4");
#endif
	DOSTRETCHMAP_PTR ptr = (DOSTRETCHMAP_PTR )instr_ptr;
	int				 nokills = GlobalAdptr[ptr->killflag];
	Float			 xdiff, ydiff, zdiff;
	int				 killfrac,killdiff;
	float			r16 = 1./16.;

 	newco[ptr->outpoint] = newco[ptr->minpoint];

	if (nokills)
	{
		SWord	oldIX, oldIY;

		newco[ptr->minpoint].getIMapCoords(oldIX,oldIY);

		xdiff = newco[ptr->maxpoint].getIMapX() - oldIX;
		ydiff = newco[ptr->maxpoint].getIMapY() - oldIY;

		xdiff *= r16;
		ydiff *= r16;

		killfrac = nokills / 16;
		killdiff = nokills - (killfrac * 16);

		ydiff *= (killfrac+1);
		xdiff *= (killdiff+1);

#ifndef	_NOPOINTS_
		newco[ptr->outpoint].setIMapCoords(	oldIX + xdiff,
											oldIY + ydiff	);
#endif
	}

	instr_ptr += sizeof(DOSTRETCHMAP);
}

void shape::doflipvector(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("c5");
#endif
	DOFLIPVECTOR_PTR ptr=(DOFLIPVECTOR_PTR )instr_ptr;
	DoPointStruc& dp=newco[ptr->vertex];
#ifndef	_NOPOINTS_

	dp.setNormal(-dp.getNormalX(),-dp.getNormalY(),-dp.getNormalZ());
#endif
	instr_ptr+=sizeof(DOFLIPVECTOR);
}

void shape::doflipnvec(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("c6");
#endif
	DOFLIPNVEC_PTR ptr=(DOFLIPNVEC_PTR )instr_ptr;
	DoPointStruc* pDpFrom=newco+ptr->vertex;
	DoPointStruc* pDpTo=newco+ptr->nopoints;

	instr_ptr+=sizeof(DOFLIPNVEC);

#ifndef	_NOPOINTS_
	pDpTo->setNormal(pDpFrom->getNormalX(),pDpFrom->getNormalY(),pDpFrom->getNormalZ());
#endif
}

 void shape::domorphpoint(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("c7");
#endif
	DOMORPHPOINT_PTR  ptr = (DOMORPHPOINT_PTR )instr_ptr;
	DOPOINT			ptr2;
	UByteP			instptr2 = (UByteP) &ptr2;
	SLong			TotDist;
	SWord			sin_ang,cos_ang;
	SLong			xdelta, ydelta, zdelta;
	UByteP			timedeltap = &GlobalAdptr[ptr->framecntoffset];
	UWord			timedelta = *((UWordP)timedeltap);

	xdelta = (timedelta*(ptr->mxcoord - ptr->xcoord))/ptr->growtime;
	ydelta = (timedelta*(ptr->mycoord - ptr->ycoord))/ptr->growtime;
	zdelta = (timedelta*(ptr->mzcoord - ptr->zcoord))/ptr->growtime;

	ptr2.vertex = ptr->vertex;
	ptr2.xcoord = ptr->xcoord + xdelta;
	ptr2.ycoord = ptr->ycoord + ydelta;
	ptr2.zcoord = ptr->zcoord + zdelta;

	dopoint(instptr2);

	instr_ptr += sizeof(DOMORPHPOINT);
}

void shape::domorphnpoints(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("c8");
#endif
	DOMORPHNPOINTS_PTR  ptr = (DOMORPHNPOINTS_PTR )instr_ptr;
	MORPHNNEXT_PTR		ptr2;
	SLong			xdelta, ydelta, zdelta;
	UByteP			timedeltap = &GlobalAdptr[ptr->framecntoffset];
	UWord			timedelta = *((UWordP)timedeltap);
	ULong			count;
	SLong			timefrac = (timedelta<<13)/ptr->growtime;
	DoPointStruc*	dp = &newco[ptr->startvertex];

	count = ptr->nopoints;
	instr_ptr += sizeof(DOMORPHNPOINTS);
	ptr2 = (MORPHNNEXT_PTR) instr_ptr;
	instr_ptr += (sizeof(MORPHNNEXT)*count);
	if (timefrac)
	{
		float	fTimeFrac = float(timefrac)*0.0001220703125;
		while (count)
		{
#ifndef	_NOPOINTS_
			dp->setPosition(float(ptr2->xcoord) + (fTimeFrac*float(ptr2->mxcoord - ptr2->xcoord)),
							float(ptr2->ycoord) + (fTimeFrac*float(ptr2->mycoord - ptr2->ycoord)),
							float(ptr2->zcoord) + (fTimeFrac*float(ptr2->mzcoord - ptr2->zcoord))	);
#endif
			ptr2++;
			count--;
			dp++;
		}
	}
	else
	{
		while (count)
		{
#ifndef	_NOPOINTS_
			dp->setPosition(ptr2->xcoord,ptr2->ycoord,ptr2->zcoord);
#endif
			ptr2++;
			count--;
			dp++;
		}
	}
}

void shape::douserealtime(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("c9");
#endif
	DOUSEREALTIME_PTR  ptr = (DOUSEREALTIME_PTR )instr_ptr;
	ULongP			btimep = (ULongP) &GlobalAdptr[ptr->birthtimeoffset];
	ULong			btime = *btimep;
	int				theTime = View_Point->TotalDrawFrameTime();

	if (btime == 0)
		*btimep = theTime;
 	else
 	{
		if (	ptr->loopset
			&&	((theTime-btime)>ptr->looptime))
 			*btimep = theTime;
 	}

	instr_ptr += sizeof(DOUSEREALTIME);
}

void shape::dotimerphase(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("d0");
#endif
	DOTIMERPHASE_PTR  ptr = (DOTIMERPHASE_PTR )instr_ptr;
	ULongP			btimep = (ULongP) &GlobalAdptr[ptr->birthtimeoffset];
	UWordP			dtimep = (UWordP) &GlobalAdptr[ptr->deltatimeoffset];
	ULong			btime = *btimep;
	UWord			nophases = ptr->nophases;
	UWord			count;
	ULong			phasetdelta;
	UWord			lowtime = 0;
	ULong			tdelta;
	TPHASESTEP_PTR	ptr2;
	UByteP			instr_ptr2 = instr_ptr;

	tdelta = View_Point->TotalDrawFrameTime() - btime;

	instr_ptr2 += sizeof(DOTIMERPHASE);
	ptr2 = (TPHASESTEP_PTR) instr_ptr2;
	instr_ptr2 += (nophases * sizeof(TPHASESTEP));

	for (count=0; count < nophases; count++)
	{
		phasetdelta = ptr2->timedelta;
		if (phasetdelta == 65535)
			tdelta = 65534;

		if (	(tdelta >= lowtime)
			&&	(tdelta < phasetdelta)	)
		{
			*dtimep = (UWord)(tdelta - lowtime);
			instr_ptr += ptr2->objjump;
			instr_ptr2 = instr_ptr;
			break;
		}

		lowtime = phasetdelta;
		ptr2++;
	}

	instr_ptr = instr_ptr2;
}

void shape::dowheeldamage(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("d1");
#endif
	DOWHEELDAMAGE_PTR  ptr = (DOWHEELDAMAGE_PTR )instr_ptr;
	UByteP				oldinstr_ptr = instr_ptr;
	MinAnimData*		mad = (MinAnimData*) GlobalAdptr;

	if (mad->itemstate != DEAD)
	{
		if (GlobalAdptr[ptr->suspoffset])
		{
			if (GlobalAdptr[ptr->underoffset])
			{
				ULong	damage = (GlobalAdptr[ptr->suspoffset] * ((GlobalAdptr[ptr->underoffset]<<8)/ptr->animmax))>>8;
				if (damage > BS_DEAD)
					damage = BS_DEAD;

				SHAPE.ForceDamage(	object_obj3d->ItemPtr,
									object_obj3d->ItemPtr,
									&GlobalAdptr[ptr->damageoffset],
									(BitStates) damage	);

			}
		}

		instr_ptr = oldinstr_ptr;
	}
	instr_ptr += sizeof(DOWHEELDAMAGE);
}

void shape::doblobline(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("d2");
#endif
	LINETYPE	ltLine;
	struct		vertex	startVertex,endVertex;

 	SWord start_vertex,end_vertex;
	Float	z0,z1;
 	
 	DOBLOBLINE_PTR ptr = (DOBLOBLINE_PTR )instr_ptr;
 
 	start_vertex = (SWord )ptr->start_vertex;
 	end_vertex	 = (SWord )ptr->end_vertex;

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[start_vertex],newco[end_vertex]);
 
	instr_ptr += sizeof(DOBLOBLINE);
}

void shape::dolight(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("d3");
#endif
	DOLIGHT_PTR	ptr = (DOLIGHT_PTR) instr_ptr;
	UWord		frametime;
	LIGHTDATA_PTR	ldataptr = (LIGHTDATA_PTR) SHAPE.GetLightDataPtr((ShapeNum)object_obj3d->Shape,ptr->lightoffset);

	if (ldataptr)
	{
		DOPOINT dopointno;
		UByteP	instr_ptr2 = (UByteP) &dopointno;
		SWord	minx,miny,maxx,maxy;
		UWord	radius = ptr->radius;

		minx = ptr->minx;
		miny = ptr->miny;
		maxx = ptr->minx + ptr->width;
		maxy = ptr->miny + ptr->height;

		if (ptr->animoff)
		{
			if (ptr->isword)
				frametime = *((UWordP)&GlobalAdptr[ptr->animoff]);
			else
				frametime = GlobalAdptr[ptr->animoff];

			if (frametime >= ptr->timeoff)
			{
				if (frametime < ptr->timeup)
				{

				}
				else
				{
					if (frametime < ptr->timeon)
					{
						ImageMapDescPtr imptr;
						SLong			nofx;
						SLong			stepy, stepx;

						imptr = Image_Map.GetImageMapPtr((ImageMapNumber)ptr->imagemap);
						
						nofx = imptr->w / ptr->width;

						stepy = 1 / nofx;
						stepx = 1 - (stepy*nofx);

						minx += stepx*ptr->width;
						miny += stepy*ptr->height;

						maxx = minx + ptr->width;
						maxy = miny + ptr->height;

						radius += 3;
					}
				}
			}
		}

		if (ptr->radius)
		{
			dopointno.vertex = 0;
			dopointno.xcoord = ldataptr->xpos;
			dopointno.ycoord = ldataptr->ypos;
			dopointno.zcoord = ldataptr->zpos;

			dopoint(instr_ptr2);

			SHAPE.imapsphere(0,radius,(ImageMapNumber)ptr->imagemap,minx,miny,maxx,maxy);
		}
	}

	instr_ptr += sizeof(DOLIGHT);
}

void shape::dolighttimer(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("d4");
#endif
	DOLIGHTTIMER_PTR	ptr = (DOLIGHTTIMER_PTR) instr_ptr;
	UWordP				wordptr = (UWordP)&GlobalAdptr[ptr->animoff];
	UWord				frametime;
	LightTimerTypes		timertype = (LightTimerTypes)ptr->timertype;

	if (	(timertype&LGT_ONLY_DARK)
		&&	!Three_Dee.lightson			)
	{
		frametime = 0;
	}
	else
	{
		if (ptr->isword)
			frametime = *wordptr;
		else
			frametime = GlobalAdptr[ptr->animoff];

		if (frametime && (timertype&LGT_PERIODIC))
		{
			frametime += View_Point->DrawFrameTime();
			if (frametime > ptr->duration)
				frametime = Timer_Code.FRAMETIME;
		}
	}

	if (ptr->isword)
		*wordptr = frametime;
	else
		GlobalAdptr[ptr->animoff] = frametime;

	instr_ptr += sizeof(DOLIGHTTIMER);
}

void shape::dodigitdial(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("d5");
#endif
	DODIGITDIAL_PTR	ptr = (DODIGITDIAL_PTR) instr_ptr;
	UWordP				wordptr = (UWordP)&GlobalAdptr[ptr->animoff];
	Float				dx, dy, dz;
	Float				dx2, dy2, dz2;
	DoPointStruc		dopoint0, dopoint1, dopoint2, dopoint3;
	int					i;
	int					nodigits = ptr->nodigits;
	ImageMapNumber		imapno;
	SWord				minx,miny,maxx,maxy;
	UWord				theno = *wordptr;
	UByteP				digits;
	UWord				thenoleft;
	int					dcnt = 0;
	Float				digdiv = 1.0 / Float(nodigits);

	digits = new UByte[nodigits];
	dcnt = nodigits-1;

	while (dcnt > -1)
	{
		thenoleft = theno;
		theno /= 10;

		thenoleft -= (theno*10);

		digits[dcnt--] = thenoleft;
	}

	imapno = (ImageMapNumber) ptr->imagemap;
	ImageMapDescPtr imptr = Image_Map.GetImageMapPtr(imapno);
	SLong	noxframes = imptr->w / ptr->width;
	SLong	stepy,stepx;

	D3DVALUE	v0x,v0y,v0z;
	D3DVALUE	v1x,v1y,v1z;
	D3DVALUE	v2x,v2y,v2z;
	D3DVALUE	v3x,v3y,v3z;

	newco[ptr->vertex0].getPosition(v0x,v0y,v0z);
	newco[ptr->vertex1].getPosition(v1x,v1y,v1z);
	newco[ptr->vertex2].getPosition(v2x,v2y,v2z);
	newco[ptr->vertex3].getPosition(v3x,v3y,v3z);

	dx = v1x - v0x;
	dy = v1y - v0y;
	dz = v1z - v0z;

	dx2 = v2x - v3x;
	dy2 = v2y - v3y;
	dz2 = v2z - v3z;

	dx *= digdiv;
	dy *= digdiv;
	dz *= digdiv;

	dx2 *= digdiv;
	dy2 *= digdiv;
	dz2 *= digdiv;

	dopoint1 = newco[ptr->vertex0];
	dopoint2 = newco[ptr->vertex3];

	maxx = ptr->width;
	minx = 0;
#ifndef	_NOPOINTS_

	for (i=0; i < nodigits; i++)
	{
		stepy = digits[i]/noxframes;
		stepx = digits[i] - (stepy*noxframes);

		miny = 32 + (stepy * ptr->height);
		minx = stepx * ptr->width;
		maxx = minx + ptr->width;
		maxy = miny + ptr->height;

		dopoint0 = dopoint1;
		dopoint1.incPos(dx,dy,dz);

		dopoint3 = dopoint2;
		dopoint2.incPos(dx2,dy2,dz2);

		dopoint3.setIMapCoords(minx,miny);
		dopoint2.setIMapCoords(maxx,miny);
		dopoint1.setIMapCoords(maxx,maxy);
		dopoint0.setIMapCoords(minx,maxy);
#ifndef	_NOPOLYS_

		Lib3DPoint*	pRVerts = g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),4);
		pRVerts[0]=dopoint3;
		pRVerts[1]=dopoint2;
		pRVerts[2]=dopoint1;
		pRVerts[3]=dopoint0;
		g_lpLib3d->EndPoly();
#endif
	}
#endif
	delete[] digits;

	instr_ptr += sizeof(DODIGITDIAL);
}

void shape::donianimverts(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("d6");
#endif
	DONIANIMVERTS_PTR	ptr = (DONIANIMVERTS_PTR) instr_ptr;
	NEXTMAP_PTR			mapit;
	int					counter;
	int					i;
	UByte				frameno = GlobalAdptr[ptr->animoff];
	int					minx, miny;
	int					nofx;
	int					stepx,stepy;
	int					animscale = ptr->factor;
	DoPointStruc*		dp = &newco[ptr->vertex];

	if (ptr->isthresh)
	{
		if (frameno > animscale)
			frameno = 1;
		else
			frameno = 0;
	}
	else
	{
		frameno /= animscale;
		if (ptr->mapscale)
		{
			UByte	totframes = frameno;

			frameno /= ptr->mapscale;
			frameno = totframes - (frameno * ptr->mapscale);
		}
	}

	nofx = ptr->noxframes;

	stepy = frameno/nofx;
	stepx = frameno - (stepy*nofx);

	miny = stepy * ptr->framewy;
	minx = stepx * ptr->framewx;

	instr_ptr += sizeof(DONIANIMVERTS);

	counter = ptr->count;

	mapit = (NEXTMAP_PTR) instr_ptr;
	for (i=0; i < counter; i++)
	{

#ifndef	_NOPOINTS_
		dp->setIMapCoords(SWord(minx+mapit->ix),SWord(miny+mapit->iy));
#endif

		dp++;
		mapit++;
	}
	instr_ptr = (UByteP)mapit;
}

void shape::dosetluminosity(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("d7");
#endif
	DOSETLUMINOSITY_PTR	ptr = (DOSETLUMINOSITY_PTR) instr_ptr;
	UByte				depth;

	if (ptr->animoff)
		depth = GlobalAdptr[ptr->animoff] / ptr->animscale;
	else
		depth = ptr->brightness;

	if (depth > LUM_MAX)
		depth = LUM_MAX;

	g_lpLib3d->SetGlobal(TOGGLE_GLOBALLUMINOSITY,ULong(depth));

	instr_ptr += sizeof(DOSETLUMINOSITY);
}

void shape::dobitsoffcock(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("d8");
#endif
	DOBITSOFFCOCK_PTR	ptr = (DOBITSOFFCOCK_PTR )instr_ptr;
	ULong	flag = *((ULongP)&GlobalAdptr[ptr->animflag]);

	flag >>= ptr->bitflag;
	flag &= 1;

	if (!flag)
		instr_ptr += ptr->offset;
	else
		instr_ptr += sizeof(DOBITSOFFCOCK);
}

void shape::doheathaze(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("d9");
#endif
	DOHEATHAZE_PTR	ptr = (DOHEATHAZE_PTR) instr_ptr;
	SWord			colour;
	SWord			radius = ptr->radius;

	SWord			minx, maxx;
	SWord			miny, maxy;
	SWord			width, height;

	radius /= 2;

	minx = ptr->minx;							
	miny = ptr->miny;						 	
	width = ptr->width;							
	height = ptr->height;						

	SHAPE.AnimMap(GlobalAdptr,ptr->image,ptr->animflag,ptr->animscale,minx,miny,width,height);

	maxx = minx + width - 1;							
	maxy = miny + height;	

	SHAPE.imapsphere(ptr->vertex,radius,(ImageMapNumber)ptr->image,minx,miny,maxx,maxy);

	instr_ptr += sizeof(DOHEATHAZE);
}

void shape::doifhard3d(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("e0");
#endif
	DOIFHARD3D_PTR	ptr = (DOIFHARD3D_PTR) instr_ptr;

		instr_ptr += ptr->offset;
}

void shape::domorphnsphrs(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("e1");
#endif
	DOMORPHNSPHRS_PTR ptr = (DOMORPHNSPHRS_PTR )instr_ptr;
	SLong		 radius;
	UWord		timeframe;
	SLong		timefrac;
	int			lumtype;
	int			transp;
	int			growth = ptr->MrphGrowtime;
	int			delta;
	UByte		animflag;
	UByte		colour = ptr->colour;
	int			randcol;
	int			count = ptr->count;
	int			i = 0;
	MORPHSPHNEXT_PTR	ptr2;
	int			animscale = ptr->animscale;

	instr_ptr += sizeof(DOMORPHNSPHRS);

	lumtype = ptr->lumtype;
	transp = ptr->transp;

	timeframe = *((UWordP)&GlobalAdptr[ptr->MrphAnim]);
	timefrac = (timeframe << 15)/growth;

	delta = (timefrac*(ptr->MrphLumtype - lumtype))>>15;
	lumtype += delta;

	delta = (timefrac*(ptr->MrphTransp - transp))>>15;
	transp += delta;

	delta = (timefrac*(ptr->MrphColour - colour))>>15;
	colour += delta;

	while (i < count)
	{
		ptr2 = (MORPHSPHNEXT_PTR) instr_ptr;

		radius = ptr2->radius;

		delta = (timefrac*(ptr2->MrphRadius - radius))>>15;
		radius += delta;

		if (ptr->animflag && animscale && object_obj3d->ItemPtr)
		{
			animflag = GlobalAdptr[ptr->animflag];
			randcol = SHAPE.Noise(	object_obj3d->ItemPtr->World.X + animflag,
									object_obj3d->ItemPtr->World.Y + animflag,
									object_obj3d->ItemPtr->World.Z + animflag	);

			animflag++;

			randcol *= -animscale;
			randcol >>= 8;

			colour += randcol;
			GlobalAdptr[ptr->animflag] = animflag;
		}

		i++;
		instr_ptr += sizeof(MORPHSPHNEXT);
	}
}

void shape::domorphnsphrsimapd(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("e2");
#endif
	DOMORPHNSPHRSIMAPD_PTR ptr = (DOMORPHNSPHRSIMAPD_PTR )instr_ptr;
	SLong		 radius;
	UWord		timeframe;
	SLong		timefrac;
	int			lumtype;
	int			transp;
	int			growth = ptr->MrphGrowtime;
	int			delta;
	UWord		imap;
	int			randcol;
	MORPHSPHNEXT_PTR	ptr2;
	int			vertex = ptr->vertex;
	int			i = 0;
	int			count = ptr->count;
	UByte		width, height;
	UWord		frameno = 0;
	UWord		minix, miniy;
	UWord		maxix, maxiy;
	SWord		stepx,stepy;
	SWord		nofx;
	ImageMapDescPtr imptr;
	UWord		jmpsize = sizeof(MORPHSPHNEXT);
	UByteP		pnt_base;
	UWord		angle;
	bool		pivoted = ptr->pivoted;
	SWord		oldalpha = -1;
	UByte		fadedepth;

	instr_ptr += sizeof(DOMORPHNSPHRSIMAPD);

	if (ptr->fadeoff)
	{
		fadedepth = GlobalAdptr[ptr->fadeoff];
		if (!fadedepth)
		{
			instr_ptr += count * sizeof(MORPHSPHNEXT);
			return;
		}

		ULong val=ULong(fadedepth);
		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,&val);
		oldalpha=val;
	}

	minix = ptr->minix;
	miniy = ptr->miniy;

	width = ptr->ix;
	height = ptr->iy;

	lumtype = ptr->lumtype;
	transp = ptr->transp;

	timeframe = *((UWordP)&GlobalAdptr[ptr->MrphAnim]);
	timefrac = (timeframe << 15)/growth;

	delta = (timefrac*(ptr->MrphLumtype - lumtype))>>15;
	lumtype += delta;

	delta = (timefrac*(ptr->MrphTransp - transp))>>15;
	transp += delta;

	if (ptr->animflag)
	{
		frameno = GlobalAdptr[ptr->animflag] / ptr->animscale;
		if (ptr->SwitchImagemap && (frameno >= ptr->framelimit))
		{
			frameno -= ptr->framelimit;
			imap = ptr->SwitchImagemap;
		}
		else
			imap = ptr->imagemap;

		imptr = Image_Map.GetImageMapPtr((ImageMapNumber )imap);

		nofx = imptr->w / width;				
														
		stepy = frameno / nofx;							
		stepx = frameno - (stepy*nofx);					
														
		minix += stepx * width;							
		miniy += stepy * height;
	}
	else
		imap = ptr->imagemap;

	maxix = minix + width;								
	maxiy = miniy + height;								

	if (count > 1)
	{
		for (i = 0; i < count; i++)
		{
			SHAPE.AddToTree(vertex);
			vertex++;
		}
	}

	i = 0;
	vertex = ptr->vertex;

	SLong	newcnt = SHAPE.EmptyTree();
	if (newcnt)
	{
		pnt_base = instr_ptr - (vertex * jmpsize);
		if (ptr->spinoff)
		{
			angle = *((UWordP)&GlobalAdptr[ptr->spinoff]);
			while (i < newcnt)
			{
				ptr2 = (MORPHSPHNEXT_PTR) (pnt_base + (SphereList[i]*jmpsize));
				
				radius = ptr2->radius;

				delta = (timefrac*(ptr2->MrphRadius - radius))>>15;
				radius += delta;

				SHAPE.imapspherespin(	SphereList[i],
										radius,
										(ImageMapNumber )imap,
										minix,
										miniy,
										maxix,
										maxiy,
										angle	);
				i++;
			}
		}
		else
		{
			while (i < newcnt)
			{
				ptr2 = (MORPHSPHNEXT_PTR) (pnt_base + (SphereList[i]*jmpsize));
				
				radius = ptr2->radius;

				delta = (timefrac*(ptr2->MrphRadius - radius))>>15;
				radius += delta;

				SHAPE.imapsphere(	SphereList[i],
									radius,
									(ImageMapNumber )imap,
									minix,
									miniy,
									maxix,
									maxiy,
									pivoted	);
				i++;
			}
		}
		instr_ptr += (count * jmpsize);
	}
	else
	{
		if (ptr->spinoff)
		{
			angle = *((UWordP)&GlobalAdptr[ptr->spinoff]);
			while (i < count)
	 		{
	 			ptr2 = (MORPHSPHNEXT_PTR) instr_ptr;
 
	 			radius = ptr2->radius;
 
 				delta = (timefrac*(ptr2->MrphRadius - radius))>>15;
 				radius += delta;
 
				SHAPE.imapspherespin(	vertex++,
										radius,
										(ImageMapNumber )imap,
										minix,
										miniy,
										maxix,
										maxiy,
										angle	);

				instr_ptr += sizeof(MORPHSPHNEXT);
 				i++;
 			}
		}
		else
		{
			while (i < count)
	 		{
	 			ptr2 = (MORPHSPHNEXT_PTR) instr_ptr;
 
	 			radius = ptr2->radius;
 
 				delta = (timefrac*(ptr2->MrphRadius - radius))>>15;
 				radius += delta;
 
				SHAPE.imapsphere(	vertex++,
									radius,
									(ImageMapNumber )imap,
									minix,
									miniy,
									maxix,
									maxiy,
									pivoted );

				instr_ptr += sizeof(MORPHSPHNEXT);
 				i++;
 			}
		}
	}

	if (oldalpha > -1)
		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,ULong(oldalpha));
}

 void shape::dosetpose(UByte *&instr_ptr )
{
#ifdef	_PROCDEBUG_
	Bollox("e3");
#endif
 	DOSETPOSE_PTR	ptr = (DOSETPOSE_PTR) instr_ptr;
 	SLong			pose = GlobalAdptr[ptr->animpose];
 	SLong			offset;
 	UByteP			sdptr = (UByteP) globalSdptr;
 	UWord			mainoff = *((UWordP)(sdptr - 2));
 	SLongP			staticrealbase = (SLongP) (sdptr + mainoff - 2);
 	SLongP			realbase = staticrealbase;
 	UByteP			posebase = (UByteP) realbase;
 	MAXANIMLIST_PTR	animptr;
 
 	realbase += pose;
 
 	offset = *realbase;	
 
 	posebase = posebase + offset;
 
 	theNextBlokeAnimPtr = theBlokeAnimPtr = posebase;
 
 	animptr = (MAXANIMLIST_PTR) posebase;

	if (animptr->tloopstart > 0)
 	{	
 		GlobalAdptr[ptr->loopable] = 1;
 		GlobalAdptr[ptr->looptog] = 1;
 	}
 	else
 		GlobalAdptr[ptr->loopable] = 0;

	if (GlobalAdptr[ptr->newanimpose] != pose)
	{
		pose = GlobalAdptr[ptr->newanimpose];

		realbase = staticrealbase;
 		posebase = (UByteP) realbase;
		realbase += pose;
 
 		offset = *realbase;	
 
 		posebase = posebase + offset;
 
 		theNextBlokeAnimPtr = posebase;

 		GlobalAdptr[ptr->looptog] = 0;
	}

	instr_ptr += sizeof(DOSETPOSE);
}

void shape::doenvanim(UByte *&instr_ptr )
{
#ifdef	_PROCDEBUG_
	Bollox("e4");
#endif
 	DOENVANIM_PTR	ptr = (DOENVANIM_PTR) instr_ptr;
 	MAXANIMLIST_PTR	animptr = (MAXANIMLIST_PTR) theBlokeAnimPtr;
 	ULong			animscale = animptr->frametime;
 
 	if (animscale)
 	{
 		UByte	looptog = GlobalAdptr[ptr->looptog];
 		UWord	tloopstart = animptr->tloopstart;
 		UWord	tloopend = animptr->tloopend - 1;
 		UByte	loopable = GlobalAdptr[ptr->loopable];
 		ULong	frameno,frametime;
		bool	transition = (theBlokeAnimPtr != theNextBlokeAnimPtr);
 
 		switch (ptr->flagsize)
 		{
 			case 16:
 				frametime = *((UWordP)&GlobalAdptr[ptr->animoff]);
 			break;
 			case 32:
 				frametime = *((ULongP)&GlobalAdptr[ptr->animoff]);
 			break;
 			default:
 				frametime = GlobalAdptr[ptr->animoff];
 			break;
 		}
 
 		if (loopable)
 		{
 			if (looptog)
 			{
				frametime += (ULong)View_Point->DrawFrameTime();

				frameno = (frametime << 7)/ animscale;
 
 				if (frametime >= tloopend)
				{
					anim_morphframe = (tloopstart<<7)/animscale;
	 				if (frametime > tloopend)
					{
						frameno = (tloopstart<<7)/animscale;
						anim_morphframe++;
 						frametime = tloopstart;
					}
				}
				else
					anim_morphframe = frameno+1;
 			}
 			else
 			{
				frametime += (ULong)View_Point->DrawFrameTime();
 
 				frameno = (frametime<<7)/ animscale;
				if (frametime >= tloopstart)
				{
					if (frametime >= tloopend)
					{
						anim_morphframe = (tloopend<<7)/animscale;
	 					if (frametime > tloopend)
						{
							frameno = anim_morphframe;

 							frametime = tloopend;
 							GlobalAdptr[ptr->swapnow] = 1;
						}
 					}
					else
						anim_morphframe = frameno+1;
				}
				else
				{
					tloopend = tloopstart;
					tloopstart = 0;

					GlobalAdptr[ptr->swapnow] = 1;
				}
 			}
 		}
 		else
 		{
			if (!GlobalAdptr[ptr->swapnow])
			{
	 			frametime += (ULong)View_Point->DrawFrameTime();
 				frameno = (frametime<<7)/ animscale;
 
				if (frametime >= tloopend)
				{
					anim_morphframe = (tloopend<<7)/animscale;
	 				if (frametime > tloopend)
					{
						frameno = anim_morphframe;

 						frametime = tloopend;
 						GlobalAdptr[ptr->swapnow] = 1;
					}
 				}
				else
					anim_morphframe = frameno+1;
 			}
			else
			{
				frameno = (frametime<<7)/ animscale;
				anim_morphframe = frameno;
			}
 		}
 
 		GlobalAdptr[ptr->animframe] = frameno;

		if (!transition)
			anim_interpolatemul = ((frametime<<21)/animscale)-(frameno<<14);
		else
		{
			SLong	lplength = tloopend-tloopstart;

			anim_morphframe = 0;
			anim_interpolatemul = ((lplength-tloopend+frametime)<<14)/lplength;
		}

 		switch (ptr->flagsize)
 		{
 			case 16:
 				*((UWordP)&GlobalAdptr[ptr->animoff]) = (UWord) frametime;
 			break;
 			case 32:
 				*((ULongP)&GlobalAdptr[ptr->animoff]) = frametime;
 			break;
 			default:
 				GlobalAdptr[ptr->animoff] = frametime;
 			break;
 		}
 	}
 	else
	{
		anim_morphframe = 0;
		anim_interpolatemul = 0;
 		GlobalAdptr[ptr->swapnow] = 1;
	}

	instr_ptr += sizeof(DOENVANIM);
}

 void shape::dontriangles(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("e5");
#endif
	DONTRIANGLES_PTR	ptr = (DONTRIANGLES_PTR) instr_ptr;
	TRINEXT_PTR			faceP;
	SLong				counter = ptr->count;
	SLong				i;
	SLong				vertex;
	bool 				clipping;
	bool				visible;
	DoPointStruc		dp[3];
	SWord				material = ptr->material;
	SWord				animframe = ptr->animoff;
	SWord				intensity[3];
	SWord				realintensity;

	if (animframe)
	{
		ULong	frame = GlobalAdptr[animframe];

		frame /= ptr->animscale;
		material += frame;
	}

	instr_ptr += sizeof(DONTRIANGLES);

	faceP = (TRINEXT_PTR) instr_ptr;

	instr_ptr += (sizeof(TRINEXT) * counter);

	while (counter)
	{
		for (i=0; i < 3; i++)
		{
			vertex = faceP->vertex[i];

#ifndef	_NOPOINTS_
			newco[vertex].setIMapCoords(SWord(faceP->ix[i]),SWord(faceP->iy[i]));

			dp[i] = newco[vertex];
#endif
		}

#ifndef	_NOPOLYS_
		Lib3DPoint*	pRVerts = g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr((ImageMapNumber)material)),3);

		for (i=0; i < 3; i++)
			*pRVerts++= dp[i];

 		g_lpLib3d->EndPoly();
#endif
		faceP++;
		counter--;
	}
}

 void shape::donmaxpoints(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("e6");
#endif
	DONMAXPOINTS_PTR	ptr = (DONMAXPOINTS_PTR) instr_ptr;
	SWord				counter = ptr->count;
	UWord				vertex = ptr->vertex;
	IFShare				wx,wy,wz;
	SLong				intensity2;
	Float				dotx, doty, dotz, intensity;
	SLong				swap;
	SLong				x,y,z;
	DoPointStruc*		dpPtr=&newco[vertex];

	instr_ptr += sizeof(DONMAXPOINTS);

	NMAXNEXT_PTR	vptr = (NMAXNEXT_PTR) instr_ptr;

	instr_ptr += (counter * sizeof(NMAXNEXT));

	if (fpanim_matrix)
	{
		double* mp=(double*)fpanim_matrix;
		double* ml=(double*)fplight_matrix;
		double	fptran_x = double(anim_translation.X);
		double	fptran_y = double(anim_translation.Y);
		double	fptran_z = double(anim_translation.Z);
		double	f[3];

		intensity2 = -1;
		while (counter)
		{

			f[0] = vptr->x;
			f[1] = vptr->y;
			f[2] = vptr->z;

#ifndef	_NOPOINTS_
			dpPtr->setPosition(	f[0]*mp[0]+f[1]*mp[1]+f[2]*mp[2]+fptran_x,
								f[0]*mp[6]+f[1]*mp[7]+f[2]*mp[8]+fptran_z,
								f[0]*mp[3]+f[1]*mp[4]+f[2]*mp[5]+fptran_y	);
#endif

			if (View_Point->isLightShaded)
			{
				f[0] = vptr->na;
				f[1] = vptr->nb;
				f[2] = vptr->nc;

#ifndef	_NOPOINTS_
				dpPtr->setNormal(	f[0]*ml[0]+f[2]*ml[2],
									f[0]*ml[6]+f[1]*ml[7]+f[2]*ml[8],
									f[0]*ml[3]+f[1]*ml[4]+f[2]*ml[5]	);
#endif
									
			}

			vptr++;
			counter--;
			dpPtr++;
		}
	}
}

 void shape::doanimmatrix(UByte *&instr_ptr )
{
#ifdef	_PROCDEBUG_
	Bollox("e7");
#endif
	DOANIMMATRIX_PTR	ptr = (DOANIMMATRIX_PTR) instr_ptr;
	MAXANIMLIST_PTR		posePtr = (MAXANIMLIST_PTR) theBlokeAnimPtr;

	if (posePtr	&& (SByte(ptr->node) != -1))
	{
		UByte	theNode = posePtr->nodemap[ptr->node];
		if (theNode)
		{
			SLong				frame = GlobalAdptr[ptr->animframe];
			SLong				offset;
			MAXANIMNODE_PTR		nodePtr;
			Float				*fpptr;
			Float				*fpptr2;
			SLong				i;
			Float				mscale;
			Float				mscale256;
			Float				mnumber;
			SLong				framesize;
			UByteP				posebase = (UByteP) posePtr;
			MAXANIMFRAME_PTR	framePtr;
			Float*				tmplm;
			Float*				tmpom;

			posebase += posePtr->rootnodecnt;

			framePtr = (MAXANIMFRAME_PTR) (posebase + sizeof(MAXANIMLIST));

			framesize = framePtr->noNodes * sizeof(MAXANIMNODE);
			framesize += sizeof(MAXANIMFRAME);

			posebase += sizeof(MAXANIMLIST);

			offset = sizeof(MAXANIMFRAME);
			offset += (theNode * sizeof(MAXANIMNODE));
			posebase += offset;

			posebase += (framesize * frame);

			nodePtr = (MAXANIMNODE_PTR) posebase;

			fpanim_matrix = &anim_matrix;

			tmpom = (Float*)fpanim_matrix;
			tmplm = (Float*)fplight_matrix;

			if (	(anim_morphframe != frame)
				&&	anim_interpolatemul			)
			{
				MAXANIMNODE_PTR		nodenextPtr;
				SWord				newHdg;
				SWord				newPitch;
				SWord				newRoll;
				
				posePtr = (MAXANIMLIST_PTR) theNextBlokeAnimPtr;
				if (!posePtr->nodemap[ptr->node])
					posePtr = (MAXANIMLIST_PTR) theBlokeAnimPtr;

				posebase = (UByteP) posePtr;
				posebase += posePtr->rootnodecnt;

				framePtr = (MAXANIMFRAME_PTR) (posebase + sizeof(MAXANIMLIST));

				framesize = framePtr->noNodes * sizeof(MAXANIMNODE);
				framesize += sizeof(MAXANIMFRAME);

				posebase += sizeof(MAXANIMLIST);

				offset = sizeof(MAXANIMFRAME);
				offset += (theNode * sizeof(MAXANIMNODE));
				posebase += offset;

				posebase += (framesize * anim_morphframe);

				nodenextPtr = (MAXANIMNODE_PTR) posebase;

				newHdg=nodenextPtr->hdg-nodePtr->hdg;
				newPitch=nodenextPtr->pitch-nodePtr->pitch;
				newRoll=nodenextPtr->roll-nodePtr->roll;

				newHdg = nodePtr->hdg + ((newHdg*anim_interpolatemul)>>14);
				newPitch = nodePtr->pitch + ((newPitch*anim_interpolatemul)>>14);
				newRoll = nodePtr->roll + ((newRoll*anim_interpolatemul)>>14);

				SLong	zoff = ULong(nodenextPtr->pz)-ULong(nodePtr->pz);
				anim_translation.X = nodePtr->px + (((nodenextPtr->px-nodePtr->px)*anim_interpolatemul)>>14);
				anim_translation.Y = nodePtr->py + (((nodenextPtr->py-nodePtr->py)*anim_interpolatemul)>>14);
				anim_translation.Z = ULong(nodePtr->pz) + ((zoff*anim_interpolatemul)>>14);

				_matrix.Generate3DS(tmpom,newHdg,newPitch,newRoll);
			}
			else
			{
				anim_translation.X = nodePtr->px;
				anim_translation.Y = nodePtr->py;
				anim_translation.Z = ULong(nodePtr->pz);

				_matrix.Generate3DS(tmpom,nodePtr->hdg,nodePtr->pitch,nodePtr->roll);
			}

			Float	theNum;
			SLong	tmpcnt = 0;
			while (tmpcnt < 9)
			{
				*tmplm++ = *tmpom*3.051851e-5;
				tmpom++;
				tmpcnt++;
			}
		}
		else
			instr_ptr--;
	}
	else
		fpanim_matrix = NULL;

	instr_ptr += sizeof(DOANIMMATRIX);
}

void shape::dobitsoffbloke(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("e8");
#endif
	DOBITSOFFBLOKE_PTR	ptr = (DOBITSOFFBLOKE_PTR )instr_ptr;
	UWord				flag = *((UWordP)&GlobalAdptr[ptr->animflag]);

	flag >>= ptr->bitflag;
	flag &= 1;

	instr_ptr += sizeof(DOBITSOFFBLOKE);

	if (!flag)
		instr_ptr--;
}

void shape::dosetmaterialtype(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("e9");
#endif
	DOSETMATERIALTYPE_PTR	ptr = (DOSETMATERIALTYPE_PTR)instr_ptr;

	instr_ptr += sizeof(DOSETMATERIALTYPE);
#ifdef BOB_LINUX
	if (g_bob_flash_guard_hot) {
		g_bob_flash_guard_hot = 0;
		if (getenv("BOB_TRACE_FLASHBIT")) {
			static int said = 0;
			if (said < 6) { said++;
				fprintf(stderr, "[flashbit] guarded dosetmaterialtype: flags=0x%lx -> lighting type %d\n",
				        (unsigned long)ptr->flags, (int)GetLightingType(ptr->flags));
				fflush(stderr); }
		}
	}
#endif

	if (	(ptr->flags == STEXT_REFLECTIVE)
		&&	!Save_Data.cockpit3Ddetail[COCK3D_SKYIMAGES]	)
		instr_ptr--;
	else
	{
		LIGHTFLAG	lf = LIGHTFLAG(GetLightingType(ptr->flags));
		g_lpLib3d->SetObjectLighting(lf);
	}
}

void shape::doanimtransform(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("f0");
#endif
	DOANIMTRANSFORM_PTR	ptr = (DOANIMTRANSFORM_PTR )instr_ptr;
	UWord				theAngle=0;
	SWord				minDef = ptr->mindef;
	SWord				maxDef = ptr->maxdef;
	bool				isBlank = false;
	SLong				isInteractive = ptr->interactivepnt;

	switch (ptr->nobits)
	{
	case 8:
		SLong				range;
		if (ptr->mindef < 0)
		{
			range = SByte(GlobalAdptr[ptr->animflag]);
			range += 128;

			range *= (maxDef-minDef);
			range >>= 8;

			theAngle = range + minDef;
		}
		else
		{
			range = GlobalAdptr[ptr->animflag];

			if (isInteractive == -1)
			{
				if (ptr->maxblank && (range == 255))
				{
					isBlank = true;
					break;
				}
				else
				{
					if (ptr->minblank && !range)
					{
						isBlank = true;
						break;
					}
				}
			}

			range *= (maxDef-minDef);
			theAngle = range >> 8;
		}
		break;
	case 16:
		theAngle = *((UWordP)&GlobalAdptr[ptr->animflag]);
		if (theAngle > maxDef)
			theAngle = maxDef;
		else
		{
			if (theAngle < minDef)
				theAngle = minDef;
		}
		break;
	}

	instr_ptr += sizeof(DOANIMTRANSFORM);
	if (isBlank)
		instr_ptr--;
	else
	{
		ANIMPOINT_PTR		vptr = (ANIMPOINT_PTR) instr_ptr;
		DoPointStruc* 		dp = &newco[ptr->vertex];
		SLong				count = ptr->count;
		SLong				nx,ny,nz;
		SLong				x,y,z;
		SWord				*bmat;
		SWordP				m;


		bmat = intAnimMatrixPtr = &ptr->Xx;
		m = intSubAnimMatrix;

		instr_ptr += sizeof(ANIMPOINT) * count;

		if (theAngle)
		{
			SWord	sin_pitch,cos_pitch;

			Math_Lib.high_sin_cos((Angles)theAngle,sin_pitch,cos_pitch);

			m[4] = m[8] = cos_pitch;
			m[7] = sin_pitch;
			m[5] = -sin_pitch;
		}
		else
		{
			m[4] = m[8] = 0x7FFF;
			m[7] = 0;
			m[5] = 0;
		}

		if (isInteractive > -1)
			count--;

		while (count)
		{
			x = vptr->x;
			y = vptr->z;
			z = vptr->y;

			ny = (m[4] * y)>>15;
			ny += (m[5] * z)>>15;

			nz = (m[7] * y)>>15;
			nz += (m[8] * z)>>15;

			y = nz;
			z = ny;

			nx = (bmat[0] * x)>>14;
			nx += (bmat[3] * y)>>14;
			nx += (bmat[6] * z)>>14;

			ny = (bmat[1] * x)>>14;
			ny += (bmat[4] * y)>>14;
			ny += (bmat[7] * z)>>14;

			nz = (bmat[2] * x)>>14;
			nz += (bmat[5] * y)>>14;
			nz += (bmat[8] * z)>>14;

#ifndef	_NOPOINTS_
			dp->setPosition(	nx + bmat[9],
								nz + bmat[11],
								ny + bmat[10]	);
#endif

			dp++;
			vptr++;
			count--;
		}

		if (isInteractive > -1)
		{
			ShapeDescPtr sdptr = (ShapeDescPtr) globalSdptr;
			DOINTERACTIVEHITBOX_PTR	hbptr = (DOINTERACTIVEHITBOX_PTR) ((UByteP)globalSdptr + sdptr->InteractiveOffset + 1 + (isInteractive * (sizeof(DOINTERACTIVEHITBOX)+1)));

			x = vptr->x;
			y = vptr->z;
			z = vptr->y;

			ny = (m[4] * y)>>15;
			ny += (m[5] * z)>>15;

			nz = (m[7] * y)>>15;
			nz += (m[8] * z)>>15;

			y = nz;
			z = ny;

			nx = (bmat[0] * x)>>14;
			nx += (bmat[3] * y)>>14;
			nx += (bmat[6] * z)>>14;

			ny = (bmat[1] * x)>>14;
			ny += (bmat[4] * y)>>14;
			ny += (bmat[7] * z)>>14;

			nz = (bmat[2] * x)>>14;
			nz += (bmat[5] * y)>>14;
			nz += (bmat[8] * z)>>14;

			InteractiveAnimData*	iadptr = (InteractiveAnimData*) &GlobalAdptr[hbptr->animflag];
			iadptr->anim_x = nx + bmat[9];
			iadptr->anim_y = nz + bmat[11];
			iadptr->anim_z = ny + bmat[10];
		}
	}
}

void shape::docreatemirror(UByte *& instr_ptr)
{
	if (getenv("BOB_TRACE_ASPECT")) { static int once = 0; if (!once++) {
		fprintf(stderr, "[aspect] docreatemirror REACHED (SKYIMAGES=%d)\n",
		        (int)(Save_Data.cockpit3Ddetail[COCK3D_SKYIMAGES] ? 1 : 0));
		fflush(stderr); } }
	if (Save_Data.cockpit3Ddetail[COCK3D_SKYIMAGES])
	{
		DOCREATEMIRROR_PTR	ptr = (DOCREATEMIRROR_PTR )instr_ptr;
		Coords3D			pos;

		pos.X = ptr->x;
		pos.Y = ptr->y;
		pos.Z = ptr->z;

		Three_Dee.UseMirror(ptr->material,pos,ptr->Ni,ptr->Nj,ptr->Nk,ANGLES_45Deg);

		instr_ptr += sizeof(DOCREATEMIRROR);
	}
}

void shape::dointeractivehitbox(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("f2");
#endif
	DOINTERACTIVEHITBOX_PTR	ptr = (DOINTERACTIVEHITBOX_PTR )instr_ptr;
	R3DVERTEX		dp0,dp1,dp2,dp3,dpcentre;
	R3DVERTEX		dpoints[4];
	IFShare			wx,wy,wz;
	float			radiusx,radiusy,radiusz;

	radiusx = float(ptr->radiusx);
	radiusy = float(ptr->radiusy);
	radiusz = float(ptr->radiusz);
	if (ptr->animflag)
	{
		InteractiveAnimData*	adptr = (InteractiveAnimData*) &GlobalAdptr[ptr->animflag];

		wx.i = adptr->anim_x;
		wy.i = adptr->anim_y;
		wz.i = adptr->anim_z;
	}
	else
	{
		wx.i = ptr->x;
		wy.i = ptr->y;
		wz.i = ptr->z;
	}

	dp0.x = wx.i;
	dp0.y = wy.i;
	dp0.z = wz.i;

	dpcentre = dp0;

	float	sx,sy,sz,zscale;
	float	radius;

	radius = fastMath.FastSqrt(radiusx*radiusx+radiusy*radiusy+radiusz*radiusz);

	g_lpLib3d->BodyToScreen(dpcentre,sx,sy,sz,&zscale);

	float	sradius = radius*zscale*Three_Dee.cockScale*1.25;
	float	minx,maxx,miny,maxy;
	float	mx,my;

	mx = float(lastMX);
	my = float(lastMY);

	minx = sx-sradius;
	maxx = sx+sradius;
	miny = sy-sradius;
	maxy = sy+sradius;

	dpoints[0] = dpoints[1] = dpoints[2] = dpoints[3] = dp0;

	dpoints[0].x -= radiusx;
	dpoints[0].y += radiusy;
	dpoints[0].z += radiusz;

	dpoints[1].x += radiusx;
	dpoints[1].y += radiusy;
	dpoints[1].z += radiusz;

	dpoints[2].x += radiusx;
	dpoints[2].y -= radiusy;
	dpoints[2].z -= radiusz;

	dpoints[3].x -= radiusx;
	dpoints[3].y -= radiusy;
	dpoints[3].z -= radiusz;

	if (	(mx > minx)
		&&	(mx < maxx)
		&&	(my > miny)
		&&	(my < maxy)	)
	{
		float	tl_x,tl_y,tl_z,tr_x,tr_y,tr_z,br_x,br_y,br_z,bl_x,bl_y,bl_z;
		SLong	passed=4;

		g_lpLib3d->BodyToScreen(dpoints[0],tl_x,tl_y,tl_z);
		g_lpLib3d->BodyToScreen(dpoints[1],tr_x,tr_y,tr_z);
		if ((tr_x - tl_x) > 20.)
		{
			g_lpLib3d->BodyToScreen(dpoints[2],br_x,br_y,br_z);
			g_lpLib3d->BodyToScreen(dpoints[3],bl_x,bl_y,bl_z);

			float	gradient;
			float	dx,dy, tmpx, testy, tmpy, testx;
			
			passed=0;

			dx = tr_x - tl_x;
			dy = tr_y - tl_y;
			if (dx)
			{
				gradient = dy/dx;
				tmpx = mx-tl_x;
				testy = tmpx * gradient;
				if (my > (tl_y + testy))
				{
					passed++;
					dx = br_x - bl_x;
					if (dx)
					{
						dy = br_y - bl_y;

						gradient = dy/dx;
						tmpx = mx-bl_x;
						testy = tmpx * gradient;
						if (my < (bl_y + testy))
						{
							passed++;
 							dx = bl_x - tl_x;
 							dy = bl_y - tl_y;
							if (dy)
							{
  								gradient = dx/dy;
 								tmpy = my-tl_y;
 								testx = tl_x + (tmpy * gradient);			
 								if (mx > testx)
 								{
 									passed++;
 									dx = br_x - tr_x;
									dy = br_y - tr_y;
									if (dy)
									{
 										gradient = dx/dy;
 										tmpy = my-tr_y;
 										testx = tr_x + (tmpy * gradient);
 										if (mx < testx)
 											passed++;
									}
								}
							}
						}
 					}
				}
			}
			else
			{
				if (	(mx > tl_x)
					&&	(my < bl_y)
					&&	(my > tr_y)
					&&	(mx < tr_x))
					passed+=4;
			}
		}

		if (passed == 4)
		{
			interactivefound = true;

			_Interactive.Collide((InstrumentKey)ptr->coltype,lastMPressed);
		}
	}

#ifdef	_DRAW_COLBOX_
	UByteP			tmpinstr_ptr;
	DOSETCOLOUR256	idosetcolour256;
	DOLINE			idoline;

#ifndef	_NOPOINTS_
	newco[0].setPosition(dpoints[0].x,dpoints[0].y,dpoints[0].z);
	newco[1].setPosition(dpoints[1].x,dpoints[1].y,dpoints[1].z);
	newco[2].setPosition(dpoints[2].x,dpoints[2].y,dpoints[2].z);
	newco[3].setPosition(dpoints[3].x,dpoints[3].y,dpoints[3].z);
#endif

	idosetcolour256.basecolour = (Colour)127;
	idosetcolour256.spread = 0;
	idosetcolour256.imap = 0xFF;
	tmpinstr_ptr = (UByteP)&idosetcolour256;
	
	SHAPE.dosetcolour256(tmpinstr_ptr);

	idoline.start_vertex = 0;
	idoline.end_vertex = 1;
	tmpinstr_ptr = (UByte*)&idoline;
	SHAPE.doline(tmpinstr_ptr);

	idoline.start_vertex = 1;
	idoline.end_vertex = 2;
	tmpinstr_ptr = (UByte*)&idoline;
	SHAPE.doline(tmpinstr_ptr);

	idoline.start_vertex = 2;
	idoline.end_vertex = 3;
	tmpinstr_ptr = (UByte*)&idoline;
	SHAPE.doline(tmpinstr_ptr);

	idoline.start_vertex = 3;
	idoline.end_vertex = 0;
	tmpinstr_ptr = (UByte*)&idoline;
	SHAPE.doline(tmpinstr_ptr);

#endif

	instr_ptr += sizeof(DOINTERACTIVEHITBOX);
}

void shape::dotmorphnpoints(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("f3");
#endif
	DOTMORPHNPOINTS_PTR  ptr = (DOTMORPHNPOINTS_PTR )instr_ptr;
	TMORPHNNEXT_PTR		ptr2;
	SLong			xdelta, ydelta;
	UByteP			timedeltap = &GlobalAdptr[ptr->framecntoffset];
	UWord			timedelta = *((UWordP)timedeltap);
	ULong			count;
	SLong			timefrac = (timedelta<<13)/ptr->growtime;
	DoPointStruc*	dp = &newco[ptr->startvertex];

	count = ptr->nopoints;										
																
	instr_ptr += sizeof(DOTMORPHNPOINTS);						
	ptr2 = (TMORPHNNEXT_PTR) instr_ptr;							
	instr_ptr += (sizeof(TMORPHNNEXT)*count);					
					
	if (timefrac)
	{
		while (count)												
		{															
			xdelta = (timefrac*(ptr2->ix2 - ptr2->ix))>>13;	
			ydelta = (timefrac*(ptr2->iy2 - ptr2->iy))>>13;
			 
#ifndef	_NOPOINTS_
			dp->setIMapCoords(SWord(ptr2->ix + xdelta),SWord(ptr2->iy + ydelta));
#endif

			ptr2++;													
			count--;												
			dp++;													
		}
	}
	else
	{
		while (count)												
		{
#ifndef	_NOPOINTS_
			dp->setIMapCoords(SWord(ptr2->ix),SWord(ptr2->iy));
#endif

			ptr2++;													
			count--;												
			dp++;													
		}
	}
}

void shape::doabsolutetimerphase(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("f4");
#endif
	DOABSOLUTETIMERPHASE_PTR  ptr = (DOABSOLUTETIMERPHASE_PTR )instr_ptr;
	UWordP			ltimep = (UWordP) &GlobalAdptr[ptr->lifetimeoffset];
	UWordP			dtimep = (UWordP) &GlobalAdptr[ptr->deltatimeoffset];
	UWord			lifetime = *ltimep;
	UWord			nophases = ptr->nophases;
	UWord			count;
	ULong			phasetdelta;
	UWord			lowtime = 0;
	ULong			tdelta;
	TPHASESTEP_PTR	ptr2;
	UByteP			instr_ptr2 = instr_ptr;

	instr_ptr2 += sizeof(DOABSOLUTETIMERPHASE);
	ptr2 = (TPHASESTEP_PTR) instr_ptr2;
	instr_ptr2 += (nophases * sizeof(TPHASESTEP));

	for (count=0; count < nophases; count++)
	{
		phasetdelta = ptr2->timedelta;
		if (phasetdelta == 65535)
			lifetime = 65534;

		if (	(lifetime >= lowtime)
			&&	(lifetime < phasetdelta)	)
		{
			*dtimep = (UWord)(lifetime - lowtime);
			instr_ptr += ptr2->objjump;
			instr_ptr2 = instr_ptr;
			break;
		}

		lowtime = phasetdelta;
		ptr2++;
	}

	instr_ptr = instr_ptr2;
}

void shape::doanimtransformhp(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("f5");
#endif

	DOANIMTRANSFORMHP_PTR	ptr = (DOANIMTRANSFORMHP_PTR )instr_ptr;
	ANIMPOINT_PTR			vptr;
 	DoPointStruc* 			dp = &newco[ptr->vertex];
 	SLong					count = ptr->count;
	float					tx = ptr->Tx;
	float					ty = ptr->Ty;
	float					tz = ptr->Tz;
	float					x, y, z;
	float					nx, ny, nz;
	float*					m = movegunmatrix;

	instr_ptr += sizeof(DOANIMTRANSFORMHP);
	vptr = (ANIMPOINT_PTR)instr_ptr;

	while (count)
	{
		x = vptr->x;
		y = vptr->y;
		z = vptr->z;

		nx = (m[0] * x)+(m[3] * y)+(m[6] * z);
		ny = (m[1] * x)+(m[4] * y)+(m[7] * z);
		nz = (m[2] * x)+(m[5] * y)+(m[8] * z);

#ifndef	_NOPOINTS_
		dp->setPosition(nx+tx,
						ny+ty,
						nz+tz	);
#endif

		vptr++;
		dp++;
		count--;
	}

	instr_ptr = (UByteP)vptr;
}

void shape::doontimer(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("f6");
#endif
	DOONTIMER_PTR	ptr = (DOONTIMER_PTR )instr_ptr;
	UWord			time = *((UWordP)&GlobalAdptr[ptr->animflag]);

	instr_ptr += sizeof(DOONTIMER);
	if (time < ptr->time)
		instr_ptr--;
}

void shape::dofinger(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("f7");
#endif
}

void shape::doambienton(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("f8");
#endif
	DOAMBIENTON_PTR	ptr = (DOAMBIENTON_PTR )instr_ptr;
	UByte			red= ptr->red;
	UByte			green= ptr->green;
	UByte			blue= ptr->blue;

	SetLightingColour(red,green,blue,Land_Scape.currentLighting);

	instr_ptr += sizeof(DOAMBIENTON);
}

void shape::doambientoff(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("f9");
#endif
	instr_ptr += sizeof(DOAMBIENTOFF);

	SetLightingColour(shadedRGBhi,shadedRGBlo,shadedRGBamb);
}

void shape::domovegun(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("g0");
#endif
	DOMOVEGUN_PTR	ptr = (DOMOVEGUN_PTR) instr_ptr;
	float*			m =	movegunmatrix;
	Float			sin_pitch, cos_pitch;
	Float			sin_hdg, cos_hdg;
	SWord			theHdg = *((UWordP)&GlobalAdptr[ptr->hdgflag]);
	SWord			thePitch = *((UWordP)&GlobalAdptr[ptr->pitchflag]);
	float			mh[9];
	float			mp[9];
	float*			mpp = mp;

	Math_Lib.high_sin_cos((Angles)thePitch,sin_pitch,cos_pitch);
	Math_Lib.high_sin_cos((Angles)-theHdg,sin_hdg,cos_hdg);

	mp[0] = 1.;
	mp[4] = mp[8] = cos_pitch;
	mp[7] = sin_pitch;
	mp[5] = -sin_pitch;
	mp[3] = mp[6] = mp[1] = mp[2] = 0.;

	mh[0] = mh[8] = cos_hdg;
	mh[6] = -sin_hdg;
	mh[2] = sin_hdg;
	mh[3] = mh[1] = mh[7] = mh[5] = 0.;
	mh[4] = 1.;

	for(int j=0;j<3;j++)
	{
		*m++	= (mpp[0] * mh[0])
				+ (mpp[1] * mh[3])
				+ (mpp[2] * mh[6]);

		*m++ 	= (mpp[0] * mh[1])
				+ (mpp[1] * mh[4])
				+ (mpp[2] * mh[7]);

		*m++ 	= (mpp[0] * mh[2])
				+ (mpp[1] * mh[5])
				+ (mpp[2] * mh[8]);

		mpp += 3;
	}

	instr_ptr += sizeof(DOMOVEGUN);
}

void shape::dobitsoffcockunset(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("g1");
#endif
	DOBITSOFFCOCK_PTR	ptr = (DOBITSOFFCOCK_PTR )instr_ptr;
	ULong	flag = *((ULongP)&GlobalAdptr[ptr->animflag]);

	flag >>= ptr->bitflag;
	flag &= 1;

	if (flag)
		instr_ptr += ptr->offset;
	else
		instr_ptr += sizeof(DOBITSOFFCOCK);
}

void shape::doneedle(UByte *& instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("g2");
#endif
	DONEEDLE_PTR	ptr = (DONEEDLE_PTR )instr_ptr;
	UByte			val = GlobalAdptr[ptr->animflag];
	SLong			realval=0;
	Float			scale=1;
	D3DVALUE		posx0;
	D3DVALUE		posy0;
	D3DVALUE		posx1;
	D3DVALUE		posy1;
	D3DVALUE		posy2 = newco[2].getPosY();
	D3DVALUE		posz0;
	D3DVALUE		posz1;

	newco[0].getPosition(posx0,posy0,posz0);
	newco[1].getPosition(posx1,posy1,posz1);

	Float			width = posx1 - posx0;
	Float			height = posy1 - posy2;
	Float			xpos,ypos,xoff,yoff;
	Float			valscale;

	switch (ptr->startzero)
	{
	case NEEDLE_BOT:
		scale = 0;
		realval = val;
	break;
	case NEEDLE_MID:
		scale = 0.5;
		realval = SByte(val);
	break;
	case NEEDLE_TOP:
		scale = 1;
		realval = -val;
	break;
	}

	valscale = Float(realval)/255.0;

	if (ptr->horiz)
	{
		xoff = 0;
		yoff = height;
		ypos = posy2;
		xpos = valscale*width;
		xpos = posx0 + (width*scale) + xpos;
	}
	else
	{
		xoff = width;
		yoff = 0;
		xpos = posx0;
		ypos = valscale*height;
		ypos = posy2 + (height*scale) + ypos;
	}

	if (ptr->fat)
	{


	}
	else
	{
		DOLINE	doinst;
		UByteP	pinst = (UByteP) &doinst;

		shape::colour = Colour(31);

#ifndef	_NOPOINTS_
		newco[0].setPosition(xpos,ypos,posz0);
		newco[1].setPosition(xpos + xoff,ypos - yoff,posz1);
#endif
		doinst.start_vertex = 0;
		doinst.end_vertex = 1;

		doline(pinst);
	}

	instr_ptr += sizeof(DONEEDLE);
}

void	shape::dosetblendtype(UByteP&	instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("g3");
#endif
	DOSETBLENDTYPE_PTR	ptr = (DOSETBLENDTYPE_PTR) instr_ptr;
	ImageMapDescPtr	imap = Image_Map.GetImageMapPtr(ImageMapNumber(ptr->material));

	imap->blendType = ptr->blendtype;

	instr_ptr += sizeof(DOSETBLENDTYPE);
}

void	shape::dousefadeenvelope(UByteP&	instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("g4");
#endif
	DOUSEFADEENVELOPE_PTR	ptr = (DOUSEFADEENVELOPE_PTR) instr_ptr;
	ULong					fadedepth = GlobalAdptr[ptr->animfadeoffset];

	g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,&fadedepth);

	alphaRestore[alphaRestoreCnt++] = fadedepth;

	instr_ptr += sizeof(DOUSEFADEENVELOPE);
}

void	shape::dorestorealpha(UByteP&	instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("g5");
#endif
	ULong	fadedepth = alphaRestore[--alphaRestoreCnt];

	g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,&fadedepth);

	instr_ptr += sizeof(DORESTOREALPHA);
}

void	shape::docollisiongoto(UByteP&	instr_ptr)
{
	if (FixUpCollision || !CollisionOn)
		instr_ptr += sizeof(DOCOLLISIONGOTO);
	else
		instr_ptr += *SWordP(instr_ptr+1);
}

void	shape::dosetzbias(UByteP&	instr_ptr)
{
	DOSETZBIAS_PTR	ptr = DOSETZBIAS_PTR(instr_ptr);

	g_lpLib3d->SetGlobal( TOGGLE_TRANSPARENT_ZBIAS, ULong(ptr->bias)<<5 );

	instr_ptr += sizeof(DOSETZBIAS);
}

 void	shape::DrawSubShape(UByteP	thisptr)
{
#ifdef	_PROCDEBUG_
	Bollox("g6");
#endif
	DOCALLSHAPE_PTR	ptr = (DOCALLSHAPE_PTR) thisptr;
	DoPointStruc	*const	subco=new DoPointStruc[64];
	Obj3D			tmpobj3d;
	Obj3D*			bakobj3dptr;
	int				index;
	DoPointStruc	*oldco;
	FPMATRIX bupMatrix=light_matrix;
	Bool			oldsubstate = IsSubShape;

	if (subco)
	{
		bakobj3dptr = object_obj3d;
		tmpobj3d = *object_obj3d;

		tmpobj3d.Shape = ptr->shape;

		tmpobj3d.Body.X.f = newco[ptr->vertex].getPosX();
		tmpobj3d.Body.Y.f = newco[ptr->vertex].getPosY();
		tmpobj3d.Body.Z.f = newco[ptr->vertex].getPosZ();

		tmpobj3d.AngH = Angles(ptr->hdg);
		tmpobj3d.AngC = Angles(ptr->pitch);
		tmpobj3d.AngR = Angles(ptr->roll);

		oldco = newco;
		newco = subco;

		IsSubShape = TRUE;
		SHAPE.draw_shape(&tmpobj3d);
		IsSubShape = oldsubstate;

		object_obj3d = bakobj3dptr;

		newco = oldco;

		delete[] subco;
	}
	light_matrix=bupMatrix;
}

 void	shape::InterpLoop(UByteP	instr_ptr)
{
#ifdef	_PROCDEBUG_
	Bollox("g7");
#endif
	UWord	instruction;
	UWord	lastinst = -1;
	SLong	instcnt = 0;

	for(;;)
	{
		instruction = (UWord )*instr_ptr;
		instr_ptr ++;

		if (instruction > dosetglassrangeno)
			_Error.EmitSysErr(__FILE__":Bollocks instruction!!");

		if(instruction==doretno) break;

		(*InterpTable[instruction]) (instr_ptr);

		lastinst = instruction;
		instcnt++;

	}
}

Bool	shape::TestHitBoxes(ItemPtr	itm, ShapeNum theShape,animptr& AnimPtr, UByteP	rsdptr)
{
	UByteP			instr_ptr;
	Bool			go = TRUE;
	UWord			instruction;
	ShapeDescPtr	sdptr = (ShapeDescPtr) rsdptr;
	damage_ItemPtr = itm;
	damage_AnimPtr = AnimPtr;
	damage_Shape = theShape;
	damage_Sdptr = (UByteP) SHAPESTUFF.GetShapePtr(itm->shape);

#ifdef	_FXTEST_
logDamage = false;
#endif

	collisionDepth = 0;
	CollisionOn = FALSE;
	HitThisOffset = 0;
	DamageNow = FALSE;
	CollisionCnt = 0;
	_Replay.FakeCollisionOn=false;

	Squad_Diary.SetAC(itm,AnimPtr);
	instr_ptr = (UByteP )sdptr + sdptr->CollisionOffset;
	while (go)
	{
		instruction = (UWord) *instr_ptr;
		instr_ptr ++;
		if (instruction > dosetglassrangeno)
			_Error.EmitSysErr(__FILE__":Bad instruction in collision (%d)",instruction);
		if (	((instruction == doretno) && collisionDepth)
			||	(instruction==doendno))
			break;
		if (_Replay.FakeCollisionOn)
		{
			collisionDepth++;
			CollisionOn=FALSE;
		}

		(*InterpTable[instruction]) (instr_ptr);

		if (_Replay.FakeCollisionOn)
			CollisionOn=TRUE;
	}
	_Replay.FakeCollisionOn=false;
	CollisionOn = DamageNow;
	Squad_Diary.UpdateACDamage();

	return(CollisionOn);
}

void	shape::ForceDamage(	ItemPtr		itm,
							ItemPtr		theShooter,
  							UByteP	 	damageptr,		
 							BitStates 	whatstate,
							UByte		HitterStrength,
							Bool		commsdamage)
{
#ifdef	_PROCDEBUG_
	Bollox("g8");
#endif
	if (*damageptr != whatstate)
	{
		animptr			adptr;
		UWord			offset;
		ShapeDescPtr	sdptr;
		UByteP			instr_ptr;
		Bool			go;
		UWord			instruction;
		Bool			oldcolflag;
		ULong			oldoffset;
		SLong			oldcollogcnt = ColLogCnt;

		BoxCol::ResetCollisionStuff();

		BoxCol::Col_Shooter = theShooter;

		bool	oldState = BoxCol::SetTestState(true);

		oldcolflag = CollisionOn;
		oldoffset = HitThisOffset;

		adptr = itm->Anim;
		offset = adptr.Offset(damageptr);
		sdptr = SHAPESTUFF.GetShapePtr(itm->shape);

		Squad_Diary.SetAC(itm,adptr);
		if ((sdptr->CollisionOffset != 0) && (offset != 0))
		{
			damage_ItemPtr = itm;
			damage_AnimPtr = adptr;
			damage_Shape = itm->shape;
			damage_GrpElmt = -1;
			damage_Sdptr = (UByteP) sdptr;

			go = TRUE;
			HitThisOffset = offset;

			lastdamage[0] = *damageptr;
			lastdamptr = damageptr;

			damage_ItemState = whatstate;
			CommsDamage = commsdamage;
			CollisionOn = FALSE;
			collisionDepth = 0;

			BoxCol::HitterStrength = HitterStrength;

			switch (SHAPESTUFF.GetShapeScale(sdptr))
			{
				case SHP_GRP:
					_Error.EmitSysErr(__FILE__":Bad shape type field (SHAPE NUMBER %d)",itm->shape);
					break;
				case SHP_1CM:
					damage_Scale = 0;										
					break;												
				case SHP_4CM:
					damage_Scale = 2;										
					break;												
				case SHP_16CM:
					damage_Scale = 4;										
					break;
			}

			instr_ptr = (UByteP )sdptr + sdptr->CollisionOffset;

			_Replay.FakeCollisionOn=false;
			while (go)
			{
				instruction = (UWord) *instr_ptr;

				instr_ptr ++;
				if (instruction > dosetglassrangeno)
					_Error.EmitSysErr(__FILE__":Bad instruction in collision (%d)",instruction);

				if (	((instruction == doretno) && collisionDepth)
					||	(instruction==doendno))
					break;

				if (_Replay.FakeCollisionOn)
				{
					CollisionOn=FALSE;
					collisionDepth++;
				}

				(*InterpTable[instruction]) (instr_ptr);

				if (_Replay.FakeCollisionOn)
					CollisionOn=TRUE;
			}

			_Replay.FakeCollisionOn=false;
			if (!oldcollogcnt)
			{
				FixUpColLog();
				BoxCol::ProcessEffectQueue(itm);
			}
		}

		Squad_Diary.UpdateACDamage();

		BoxCol::SetTestState(oldState);

		HitThisOffset = oldoffset;
		CommsDamage = FALSE;
		CollisionOn = oldcolflag;
	}
}

void	shape::GetGroupDeps(UByteP	inst_ptr,SLong	&nextdep, SLong &prevdep)
{
	SWord inst = *inst_ptr;

	if (inst != dogroupno)
	{
		nextdep = 0;
		prevdep = 0;
	}
	else
	{
		inst_ptr++;

		DOGROUP_PTR	temp = (DOGROUP_PTR) inst_ptr;
	
		prevdep = temp->element_prev;
		nextdep = temp->element_next;
	}
}

SLong shape::GetGroupElement(UByte *&instr_ptr,
							ShapeNum& shape,
							SLong& x, SLong& y, SLong& z,
							SLong range,
							UByteP	*PrevIptr,
							SWordP	heading,
							UByteP	*NextIptr	)
{
	SWord	inst;
	SLong	priority;

	inst = (SWord )*instr_ptr;
	instr_ptr ++;

	if(inst!=dogroupno)
		return(0);

	DOGROUP_PTR temp = (DOGROUP_PTR)instr_ptr;

	shape = (ShapeNum )temp->shapenum;

	x = temp->xoffset;
	y = temp->yoffset;
	z = temp->zoffset;
	priority = temp->element_number;
	if (PrevIptr)
		*PrevIptr = (UByteP)temp;
	if (heading)
		*heading = temp->angle;

	temp++;

	instr_ptr = (UByte *)temp;
	if (NextIptr)
	{
		if (*instr_ptr == dogroupno)
			*NextIptr = (instr_ptr + 1);
		else
			*NextIptr = NULL;
	}

	return(priority);
}

int shape::GetLiveElementPos(int num, ItemPtr itm, SLong& x, SLong& y, SLong& z)
{
	ShapeDescPtr sdptr,newshpp;
	SLong	ret_val;
	SByte	priority;
	int		actualeltnum=0;
	sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
	ShapeNum	newshp;
	if (SHAPESTUFF.GetShapeScale(sdptr)==SHP_GRP)
	{
		MinAnimData*	aptr = (MinAnimData*) itm->Anim;
		UByteP	li,instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		while ((priority = GetGroupElement(instr_ptr,newshp,x,y,z))!=0 )
		{
			actualeltnum++;
			if ((aptr->itemstate!=DEAD) && priority < 0)
			{
				if (num==0)	return(actualeltnum);
				num--;
			}
			aptr=(MinAnimData*)((intptr_t)aptr+GetElementAnimOffset(newshp));
		}
		x=y=z=0;
		return(0);
	}
	else
	{
		x=y=z=0;
		if (itm->Status.size==FORMATIONSIZE)
		{
			if (itm->Status.deadtime)
				num++;
			FormationItemPtr i2=*itm;

			{
				FormationItemPtr i3=i2;

				while (i3)
				{
					if (!i3->Status.deadtime)
					{
						num--;
					}
					if (num<=0)	break;
					i2=i3;
					i3=i3->follower;
				}

				if (i3)
					i2=i3;
			}

			if (i2)
			{
				x=itm->World.X-i2->World.X;
				y=itm->World.Y-i2->World.Y;
				z=itm->World.Z-i2->World.Z;
				return(1);
			}
			else
				return(0);
		}
		if (itm->Status.deadtime)
			return(0);
		else
			return(1);
	}
}

void	TraceChain(int yoff);
SLong shape::SetAnimData(itemptr itm,SWord pack)
{
	AnimWeaponPack = pack;
	SLong	animdatasize;
	SLong	animflagsize;

	animdatasize = GetAnimDataSize(itm->shape);

	if (itm->Anim != NULL)
		itm->Anim.Delete();
	UByteP	p;
#ifdef DEBUG_NEW_MODE
	#undef	new
	itm->Anim = p = new (__HERE__,itm->Status.size) UByte[animdatasize];
	#define	new DEBUG_NEW
#else
	itm->Anim = p = new UByte[animdatasize];
#endif
	
	for (int i=0;i<animdatasize;i++)
		p[i]=0;

#ifndef	NDEBUG

	itm->Anim = AnimSizeField(animdatasize);

	animflagsize = 0;
	SetAnimDataFlags(itm->shape,itm->Anim,animflagsize);
#endif
	
	InitAnimData(itm);

	return(animdatasize);
}

UByte shape::GetNumberOfLaunchers(ShapeNum shpno)
{
	ShapeDescPtr	sdptr;
	UByte 			*instr_ptr;
	UWord		 	instruction, last_inst;
	UByte			nolaunchers;
	DOLAUNCHER_PTR	lptr;

	nolaunchers = 0;

	sdptr = SHAPESTUFF.GetShapePtr(shpno);

	if (sdptr->LauncherDataSize)
	{
		Bool			go=TRUE;
		UByteP			launcher_ptr;

		launcher_ptr = (UByteP )sdptr + sdptr->LauncherDataSize;

		instr_ptr = launcher_ptr;

		while (go)
		{
			instruction = (UWord )*instr_ptr;

			instr_ptr ++;

			if(instruction>dosetglassrangeno || instruction==0)
				_Error.EmitSysErr(__FILE__":Bad instruction in launcher size (%d)",instruction);

			if(instruction==doretno || instruction==doendno)
				go=FALSE;
			else
			{
				switch (instruction)
				{
					case dolauncherno:
						{
							lptr = (DOLAUNCHER_PTR) instr_ptr;
							instr_ptr += sizeof(DOLAUNCHER);

							if (lptr->lnchrtype < LT_CONTACT)
								nolaunchers++;
						}
					break;
					default:
						_Error.EmitSysErr(__FILE__":Bad launcher instruction (%d)",instruction);
				}
			}

			last_inst = instruction;
		}
	}

	return(nolaunchers);
}

SLong shape::GetAnimDataSizeAndCheck(ShapeNum shpno, AnimSizes  theanim, Bool &isTrue)
{
	ShapeDescPtr	sdptr = (ShapeDescPtr) SHAPESTUFF.GetShapePtr(shpno);
	SLong			ret_val;
	SWord			animdatasize = sdptr->AnimDataSize;

	isTrue = FALSE;

	if (animdatasize > -1)									
	{
		if (animdatasize == theanim)
			isTrue = TRUE;

		switch (animdatasize)				
		{											
			case MINANIM:			RETURN(sizeof(MinAnimData));
			case POLYPITANIM:		RETURN(sizeof(PolyPitAnimData));
			case BLOKESANIM: 		RETURN(sizeof(BlokesAnimData));
			case SIMPLEAIRCRAFTANIM:		RETURN(sizeof(SimpleAircraftAnimData));
			case AIRCRAFTANIM:		RETURN(sizeof(AircraftAnimData));
			case SUNANIM:			RETURN(sizeof(SunAnimData ));
			case WINDSOCANIM:		RETURN(sizeof(WindsocAnimData ));
			case BARAGEANIM:		RETURN(sizeof(BarageAnimData ));
			case MOVEGUNANIM:		RETURN(sizeof(MoveGunAnimData ));
			case TANKANIM:			RETURN(sizeof(TwoGunAnimData ));
			case TRUCKANIM:			RETURN(sizeof(MoveGunAnimData ));
			case TRAINANIM:			RETURN(sizeof(TrainAnimData ));
			case TROOPANIM:			RETURN(sizeof(TroopAnimData ));
			case BRIDGEANIM:		RETURN(sizeof(MinAnimData ));
			case CLONEANIM:			RETURN(sizeof(CloneAnimData ));
			case FLAREANIM:			RETURN(sizeof(FlareAnimData ));
			case THUGANIM:			RETURN(sizeof(ThugAnimData ));
			case MISSILEANIM:		RETURN(sizeof(MissileAnimData ));
			case DEBRISANIM:		RETURN(sizeof(DebrisAnimData ));
			case SMOKETRAILANIM:	RETURN(sizeof(SmokeTrailAnimData ));
			case PARACHUTEANIM:		RETURN(sizeof(ParachuteAnimData ));
			case LAUNCHERANIM:		RETURN(sizeof(LauncherAnimData ));
			case BIRDLAUNCHERANIM:	RETURN(sizeof(BirdLauncherAnimData));
			case BALLOONANIM:		RETURN(sizeof(BalloonAnimData));
			case WIREANIM:			RETURN(sizeof(MinAnimData ));
			case AMBIENCEANIM:		RETURN(sizeof(MinAnimData ));
			case TWOGUNANIM:		RETURN(sizeof(TwoGunAnimData ));
			default:
				RETURN(3);										
		}
	}
	else
		return(-animdatasize);	
}

SLong shape::GetAnimDataSize(ShapeNum shpno)
{
	ShapeDescPtr sdptr,newshpp;
	SLong	ret_val;
	SWord	animdatasize;

	sdptr = SHAPESTUFF.GetShapePtr(shpno);
	ShapeNum	newshp;

	if (SHAPESTUFF.GetShapeScale(sdptr)==SHP_GRP)
		if (sdptr->AnimDataSize>1)
			RETURN(sdptr->AnimDataSize);
		else
		{
			ULong	elementcnt = 0;
			ULong	haslaunchers=0;
			SLong	tmp,
					animdatasize = 0;
			UByteP	instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
			UByteP	li = UByteP(sdptr);

			while (GetGroupElement(instr_ptr,newshp,tmp,tmp,tmp))
			{
				newshpp=SHAPESTUFF.GetShapePtr(newshp);
				animdatasize += GetElementAnimOffset(newshp);
				haslaunchers|=(ULong) newshpp->LauncherDataSize;
				li=instr_ptr;
				elementcnt++;
			}
			if (!elementcnt)
				animdatasize = sizeof(MinAnimData) + 1;

			sdptr->AnimDataSize=animdatasize;
			if (haslaunchers)
				sdptr->LauncherDataSize=li-(UByteP)sdptr;
		 	return(animdatasize);
		}
	else
	{
		animdatasize = sdptr->AnimDataSize;
		if (animdatasize > -1)
		{
			switch (animdatasize)
			{
				case MINANIM:			RETURN(sizeof(MinAnimData));
				case POLYPITANIM:		RETURN(sizeof(PolyPitAnimData));
				case BLOKESANIM: 		RETURN(sizeof(BlokesAnimData));
				case SIMPLEAIRCRAFTANIM: RETURN(sizeof(SimpleAircraftAnimData));
				case AIRCRAFTANIM:		RETURN(sizeof(AircraftAnimData));
				case SUNANIM:			RETURN(sizeof(SunAnimData ));
				case WINDSOCANIM:		RETURN(sizeof(WindsocAnimData ));
				case BARAGEANIM:		RETURN(sizeof(BarageAnimData ));
				case MOVEGUNANIM:		RETURN(sizeof(MoveGunAnimData ));
				case TANKANIM:			RETURN(sizeof(TwoGunAnimData ));
				case TRUCKANIM:			RETURN(sizeof(MoveGunAnimData ));
				case TRAINANIM:			RETURN(sizeof(TrainAnimData ));
				case TROOPANIM:			RETURN(sizeof(TroopAnimData ));
				case BRIDGEANIM:		RETURN(sizeof(MinAnimData ));
				case CLONEANIM:			RETURN(sizeof(CloneAnimData ));
				case FLAREANIM:			RETURN(sizeof(FlareAnimData ));
				case THUGANIM:			RETURN(sizeof(ThugAnimData ));
				case MISSILEANIM:		RETURN(sizeof(MissileAnimData ));
				case DEBRISANIM:		RETURN(sizeof(DebrisAnimData ));
				case SMOKETRAILANIM:	RETURN(sizeof(SmokeTrailAnimData ));
				case PARACHUTEANIM:		RETURN(sizeof(ParachuteAnimData ));
				case LAUNCHERANIM:		RETURN(sizeof(LauncherAnimData ));
				case BIRDLAUNCHERANIM:	RETURN(sizeof(BirdLauncherAnimData));
				case BALLOONANIM:		RETURN(sizeof(BalloonAnimData));
				case WIREANIM:			RETURN(sizeof(MinAnimData ));
				case AMBIENCEANIM:		RETURN(sizeof(MinAnimData ));
				case TWOGUNANIM:		RETURN(sizeof(TwoGunAnimData ));
				default:
					RETURN(3);
			}
		}
		else
			return(-animdatasize);
	}
}

SByte	shape::GetElementYDelta(ShapeNum	shpno, animptr	&adptr, Coords3D&	pos, SLong centreY)
{
	SByte			delta = 0;
	Bool			isTrue;
	MinAnimData*	mad = (MinAnimData*) adptr;

	adptr += GetAnimDataSizeAndCheck(shpno,BRIDGEANIM,isTrue);
	if (centreY)
	{	
		if (isTrue)
		{
			if (mad->itemstate == DEAD)
			{
				delta = (SByte) adptr[0];
				if (delta == -128)
				{
					SLong	ey = _Collide.AccurateGroundAltitude(pos);
					if (ey)
					{
						ey -= pos.Y;

						ey >>= 4;

						if (ey < -127)
							ey = -127;
						else
						{
							if (ey > 127)
								ey = 127;
						}

						delta = SByte(ey);
						adptr[0] = (UByte)delta;
					}
					else
					{
						delta = 0;
					}
				}
			}
		}
		else
		{
			delta = (SByte) adptr[0];
			if (delta == -128)
			{
				SLong	ey = _Collide.AccurateGroundAltitude(pos);
				if (ey)
				{
					ey -= pos.Y;
					ey >>= 4;
					if (ey < -127)
						ey = -127;
					else
					{
						if (ey > 127)
							ey = 127;
					}
					delta = SByte(ey);
					adptr[0] = (UByte)delta;
				}
				else
				{
					delta = 0;
				}
			}
		}
	}

	adptr += 1;

	return(delta);
}

void shape::InitAnimData(itemptr itm)
{
	DefaultAnimData(itm,itm->Anim);

}

SWord shape::InitItemAnim(animptr& adptr,ShapeNum shpno, SLong groupindex)
{
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(shpno);
	SWord			storesweight = 0;
	SWord			animdatasize = sdptr->AnimDataSize;
 	MinAnimData*	mad = (MinAnimData*) adptr;
	int				maxGuns = 1;
 
  	mad->IsInvisible = 0;

	if (animdatasize > -1)
	{
		switch (animdatasize)
		{
			default:
			case MINANIM:
				adptr += sizeof(MinAnimData);
			break;
			case WINDSOCANIM:
				adptr += sizeof(WindsocAnimData);
				break;
			case DEBRISANIM:
				adptr += sizeof(DebrisAnimData);
				break;

			case TRAINANIM:
			{
				TrainAnimData* aptr;
				aptr = (TrainAnimData* )adptr;
				InitLauncherAnim(adptr,shpno);
			}
				adptr += sizeof(TrainAnimData);
				break;
			case TRUCKANIM:
			case TANKANIM:
			{
				MoveGunAnimData*	mptr=(MoveGunAnimData*) adptr;	  	
				InitLauncherAnim(adptr,shpno);
				if (mptr->nolaunchers >2)
					_Error.EmitSysErr("Shape %x Num launchers %i !=1",shpno,mptr->nolaunchers);

				adptr+=sizeof(MoveGunAnimData);
		 		break;
			}
			case TWOGUNANIM:
				maxGuns = 2;
			case MOVEGUNANIM:
			{
				MoveGunAnimData*	mptr=(MoveGunAnimData*) adptr;	  	
				mptr->nolaunchers = 0;
				InitLauncherAnim(adptr,shpno);
				if (mptr->nolaunchers > maxGuns)
					_Error.EmitSysErr("Agh %i",shpno);

				adptr+=sizeof(MoveGunAnimData);
		 		break;
			}
			case POLYPITANIM:
				{
				PolyPitAnimData* aptr;
				aptr = (PolyPitAnimData* )adptr;
				aptr->detailmask = 0;

				aptr->detailmask |= (1 << COCK3D_DIALSROW1ON);
				aptr->detailmask |= (1 << COCK3D_DIALSROW2ON);
				aptr->detailmask |= (1 << COCK3D_DIALSROW3ON);
				aptr->detailmask |= (1 << COCK3D_DIALSROW4ON);
				aptr->detailmask |= (1 << COCK3D_PANELIMAPDSPLIT);
				aptr->detailmask |= (1 << COCK3D_PANELGLASSFRONT);

				}
				adptr += sizeof(PolyPitAnimData);
				break;

			case AIRCRAFTANIM:
				{
				AircraftAnimData* aptr;
				aptr = (AircraftAnimData* )adptr;
				aptr->nolaunchers = 0;
				storesweight = InitLauncherAnim(adptr,shpno,AnimWeaponPack);

				if (globinititem->Status.size != AIRSTRUCSIZE)
				{
					aptr->acleglowerl = 0;
					aptr->acleglowerf = 0;
					aptr->acleglowerr = 0;
				}

				adptr += sizeof(AircraftAnimData);

				}
				break;

			case SUNANIM:
				{
				SunAnimData *aptr;
				aptr = (SunAnimData* )adptr;
				aptr->wasdrawn=FALSE;
				}

				adptr += sizeof(SunAnimData);
				break;

			case BARAGEANIM:
				{
				BarageAnimData* aptr;
				aptr = (BarageAnimData* )adptr;
				aptr->countdown=0;
				}

				adptr += sizeof(BarageAnimData);
				break;

			case TROOPANIM:
			{
				TroopAnimData* aptr;								
				aptr = (TroopAnimData* )adptr;

				aptr->swapnow = 1;
				aptr->BITSOFFFLAGS = 0xFFFF;
				aptr->BITSOFFFLAGS &= ~(1<<BF_ONFIRE);
				aptr->BITSOFFFLAGS &= ~(1<<BF_HELMET);
				aptr->BITSOFFFLAGS &= ~(1<<BF_PARACHUTE);
				aptr->BITSOFFFLAGS &= ~(1<<BF_GUN);

				if (globinititem->Status.size >= MOBILESIZE)
				{
					if (Math_Lib.rnd() > 32700)
					{
						if (MobileItemPtr(globinititem)->nationality == NAT_RAF)
							aptr->stripno = CLOTHING_RAFPILOT;
						else
							aptr->stripno = CLOTHING_LWPILOT;
					}
					else
						aptr->stripno = CLOTHING_GROUND;
				}
				else
					aptr->stripno = CLOTHING_GROUND;
			}

			adptr += sizeof(TroopAnimData);					
			break;

			case CLONEANIM:
				adptr += sizeof(CloneAnimData);
				break;
			case FLAREANIM:
				adptr += sizeof(FlareAnimData);
				break;
			case THUGANIM:
				adptr += sizeof(ThugAnimData);
				break;
			case MISSILEANIM:
			{
				MissileAnimData*	aptr = (MissileAnimData*) adptr;

				aptr->hitstrength = 0;
				aptr->novirtualguns = 0;
				aptr->lastmissile = 0;

				adptr += sizeof(MissileAnimData);
				break;
			}
			case SMOKETRAILANIM:
			{
				MoveGunAnimData*	mptr=(MoveGunAnimData*) adptr;	  	
				mptr->nolaunchers = 0;
				InitLauncherAnim(adptr,shpno);
				if (mptr->nolaunchers >1)
					_Error.EmitSysErr("Agh %i",shpno);

				adptr+=sizeof(SmokeTrailAnimData);
		 		break;
			}
			case PARACHUTEANIM:
				adptr += sizeof(ParachuteAnimData);
				break;

			case BLOKESANIM:
			{
				adptr += sizeof(BlokesAnimData);
				break;
			}
			case BIRDLAUNCHERANIM:
			{
				BirdLauncherAnimData*	aptr = (BirdLauncherAnimData*)adptr;
				aptr->isPregnant = 1;
				aptr->theShape = sdptr->Type.shapenumber;
				aptr->countdown = 0;
				adptr+=sizeof(BirdLauncherAnimData);
				break;
			}
			case SIMPLEAIRCRAFTANIM:
			{
				SimpleAircraftAnimData* aptr;
				aptr = (SimpleAircraftAnimData* )adptr;
				aptr->nolaunchers = 0;
				
				if (groupindex == 0)
				{
					FakeLauncherAnim(adptr,shpno,AnimWeaponPack);
					aptr->IsInvisible = 1;
				}
				else
					InitLauncherAnim(adptr,shpno,AnimWeaponPack);

				adptr += sizeof(SimpleAircraftAnimData);
				break;
			}
			case BALLOONANIM:
				static UWord	ballcount=0;
				if (ballcount==0)
					ballcount=Math_Lib.rnd();
				if (!(ballcount&3))
					mad->IsInvisible=1;
				ballcount>>=2;

				adptr += sizeof(BalloonAnimData);
				break;
		}

		if (globinitairitem)
		{
			InitUndercarriageAnim(globinitairitem);
		}
	}
	else
	{
		animdatasize = -animdatasize;

		adptr += animdatasize;
	}

	return (storesweight);
}

void*	shape::FindWeapRecord(ShapeNum	shpno,SLong	&index)
{
	ShpToWeapTypeP	wprec = NULL;
	SLong			i = 0;
	
	index = 0;
	while (ShpToWeap[i].LchShape)
	{
		if (ShpToWeap[i].LchShape == shpno)
		{
			wprec = &ShpToWeap[i];
			index = i;
			break;
		}

		i++;
	}

	return ((void*)wprec);
}

SWord	shape::WeapInfo(int	weapindex, const LnchrType	lchtype)
{
	UWord	muzandweapIndex;

	if (weapindex > -1)
		muzandweapIndex = (weapindex << 8);
	else
		muzandweapIndex = 0;

	muzandweapIndex = muzandweapIndex | GetMuzzleIndex(lchtype);

	return SWord(muzandweapIndex);
}

bool	shape::FindWeaponRec(void*	WeapPtr,const LnchrType	lchtype, int& i)
{
	bool			foundweap = false;
	ShpToWeapTypeP	WeapRec = ShpToWeapTypeP(WeapPtr);

	i=-1;
	if (WeapRec)
	{
		i=0;
		while ((i < MaxWeapTypes) && (WeapRec->LchList[i].lnchr != LT_CONTACT))
		{
			if (WeapRec->LchList[i].lnchr == lchtype)
			{
				foundweap = true;
				break;
			}
			else
				i++;
		}
	}	

	return foundweap;
}

void  shape::AddWeapToAnim(	void*				WeapPtr,
	  						MoveGunAnimData* 	adptr,
	  						LnchrType			lchtype,
							int					stores,
	  						int					&index,
							int					&addweight,
							int					&adddrag,
							int					realIndex,
							int					noChildren,
							bool				isTwinned)
{
	int 			i,j,k;
	bool			foundweap;
	ShpToWeapTypeP	WeapRec = (ShpToWeapTypeP) WeapPtr;
	SLong			noWeapons = 1;
	SWord			defaultHdg = 0;
	SWord			defaultPitch = 0;

	if (globinitairitem)
	{
		if (UByte(lchtype) < UByte(globinitairitem->weap.weapontype))
			globinitairitem->weap.weapontype = lchtype;
	}
	
	foundweap = FindWeaponRec(WeapPtr,lchtype,i);

	addweight = 0;
	adddrag = 0;

	adptr->weaponlaunchers[index].launcherIndex = realIndex;
	if (isTwinned)
	{
		if ((index + 1) < MAX_WEAP_LAUNCHERS)
		{
			adptr->weaponlaunchers[index+1].launcherIndex = realIndex + noChildren;
			noWeapons = 2;
		}
		else
			_Error.EmitSysErr(__FILE__": Too many launchers!\n");
	}

	if (globinitairitem)
	{	const int s0 = stores;
		stores = bob_gun_stores(int(globinitairitem->classtype->visible), int(lchtype), stores, int(noWeapons));
		stores = bob_gunner_stores(int(globinitairitem->classtype->visible), int(lchtype), stores);
		if (bob_trace_guns() && (UByte(lchtype) & LT_MASK) != LT_BOMB)
			fprintf(stderr, "[gunst] type=%d lt=%d launchers=%d stores %d -> %d\n", int(globinitairitem->classtype->visible), int(lchtype), int(noWeapons), s0, stores); }
	UWord	muzandweapIndex;
	if (foundweap)
	{

		addweight = WeapRec->LchList[i].Weight;
		adddrag = WeapRec->LchList[i].Drag;
		if (lchtype == LT_FUEL)
		{
			stores *= 32767;
			stores /= 50000000;
		}

		muzandweapIndex = WeapInfo(i,lchtype);

		GetDefaultHdgPitch(lchtype,defaultHdg,defaultPitch);

		for (k=0; k < noWeapons; k++)
		{
			adptr->weaponlaunchers[index+k].LauncherType = lchtype;
			adptr->weaponlaunchers[index+k].stationshape = (UWord) WeapRec->LchList[i].StationShape[k];
			adptr->weaponlaunchers[index+k].target = UID_Null;
			adptr->weaponlaunchers[index+k].LaunchTime = muzandweapIndex;
  			adptr->weaponlaunchers[index+k].Stores = stores;
			adptr->weaponlaunchers[index+k].SubDamage = 0;
			adptr->weaponlaunchers[index+k].hdg = defaultHdg;
			adptr->weaponlaunchers[index+k].pitch = defaultPitch;
			adptr->weaponlaunchers[index+k].LoadedStores = stores;
		}

		index += noWeapons;
		adptr->nolaunchers += noWeapons;
	}
	else
	{
		GetDefaultHdgPitch(lchtype,defaultHdg,defaultPitch);

		if (lchtype == LT_FUEL)
			stores = 32767;

		SLong	masked = lchtype & LT_MASK;
		if ((masked == LT_SMKTRAILS) || (masked == LT_MOVEGUN))
		{
			if (noWeapons != 1)
				INT3;

			adptr->weaponlaunchers[index].LauncherType = lchtype;
			adptr->weaponlaunchers[index].stationshape = 0;
			adptr->weaponlaunchers[index].target = UID_Null;
			adptr->weaponlaunchers[index].LaunchTime = 0;
  			adptr->weaponlaunchers[index].Stores = stores;
			adptr->weaponlaunchers[index].SubDamage = 0;
			adptr->weaponlaunchers[index].hdg = defaultHdg;
			adptr->weaponlaunchers[index].pitch = defaultPitch;
			adptr->weaponlaunchers[index].LoadedStores = stores;
			if (masked==LT_MOVEGUN)
				adptr->nolaunchers += noWeapons;
			else
				adptr->nolaunchers = index+1;

			index += noWeapons;
		}
		else
		{
			for (k=0; k < noWeapons; k++)
			{
				adptr->weaponlaunchers[index+k].LauncherType = lchtype;
				adptr->weaponlaunchers[index+k].stationshape = 0;
				adptr->weaponlaunchers[index+k].target = UID_Null;
				adptr->weaponlaunchers[index+k].LaunchTime = GetMuzzleIndex(lchtype);
  				adptr->weaponlaunchers[index+k].Stores = stores;
				adptr->weaponlaunchers[index+k].SubDamage = 0;
				adptr->weaponlaunchers[index+k].hdg = 0;
				adptr->weaponlaunchers[index+k].pitch = 0;
				adptr->weaponlaunchers[index+k].LoadedStores = stores;
			}

			index += noWeapons;
			adptr->nolaunchers += noWeapons;
		}
	}
}

UByteP	shape::GetWeaponPack(ShapeNum	shape, int packno)
{
	UByteP	retval = NULL;
	int		i;

	i = 0;
	if ((packno >= 0) && (packno < MaxPackNo))
	{
		while (ShpToWeapPak[i].shape)
		{
			if (ShpToWeapPak[i].shape == shape)
			{
				retval = (UByteP) ShpToWeapPak[i].weappack[packno].stationlaunchers;
				break;
			}

			i++;
		}

	}

	return(retval);
}

void	shape::AddFuelLauncher(UByteP instr_ptr, int launcher, int index)
{
}

void	shape::AddMassAndDrag(UByteP	instr_ptr, int	launcher, int count, int mass, int drag, SLong wpIndex, SWord launcherindex)
{
	if (globinitairitem)
	{
		DOLAUNCHER_PTR lptr = (DOLAUNCHER_PTR) instr_ptr;
		SLong			dx = lptr->posx;
		weap_info		*WIPtrL;
		weap_info		*WIPtrR;
		weap_info		*WIPtrC;
		SLong			totmass,totdrag;

		globinitairitem->weap.shpweapindex = (UWord) wpIndex;

		WIPtrL = &globinitairitem->weap.left;
		WIPtrR = &globinitairitem->weap.right;
		WIPtrC = &globinitairitem->weap.centre;

		if ((dx < -40) || (dx > 40))
		{
			weap_info		*WIPtr;
			if (dx < 0)
				WIPtr = WIPtrL;
			else
				WIPtr = WIPtrR;

			if (launcher == LT_FUEL)
			{
				globinitairitem->weap.UseIntFuel = FALSE;
				globinitairitem->weap.FuelDumped = FALSE;
				globinitairitem->weap.StoresDumped = FALSE;
				totmass = mass;
				totdrag = drag;

			}
			else
			{
				totmass = mass * count;
				totdrag = drag * count;
				WIPtr->reloadmass += totmass;
 				WIPtr->reloaddrag += totdrag;
			}

			WIPtr->mass += totmass;
			WIPtr->drag += totdrag;
		}
		else
		{
			if (launcher == LT_FUEL)
			{
				globinitairitem->weap.UseIntFuel = FALSE;
				globinitairitem->weap.FuelDumped = FALSE;
				totmass = mass;
				totdrag = drag;

			}
			else
			{
				totmass = mass * count;
				totdrag = drag * count;
				WIPtrC->reloadmass += totmass;
				WIPtrC->reloaddrag += totdrag;
			}

			WIPtrC->mass += totmass;
			WIPtrC->drag += totdrag;
		}
	}
}

SWord shape::InitLauncherAnim(animptr& adptr,ShapeNum shpno,int  packno)
{
	ShapeDescPtr	sdptr;
	UByte 			*instr_ptr;
	LnchrType		lchtype,addExtStore;
	UWord		 	instruction, last_inst;
	Bool			go=TRUE;
	int				count=0;
	int				count2 = 0;
	SWord			storesweight = 0;
	void*			weaprec;
	LchrInfoP		lchlist;
	int				fiddlecnt = 0;
	int				addWeight, addDrag, addExtCount;
	SLong			masked;
	SLong			wpIndex;
	Bool			setMassDrag = FALSE;

	assert((packno==0)||(packno==1));

	lchlist = (LchrInfoP) GetWeaponPack(shpno,packno);
	sdptr = SHAPESTUFF.GetShapePtr(shpno);
	weaprec = FindWeapRecord(shpno,wpIndex);

	if (sdptr->LauncherDataSize)
	{
		MoveGunAnimData* aptr = (MoveGunAnimData*) adptr;
		SLong			realIndex = 0;
		SLong			nextIndex = 0;
		SLong			maxWeapLaunchers = 0;
		SLong			realMaxLaunchers = 1;
		WeapAnimData*	weapon = (WeapAnimData*) aptr->weaponlaunchers;
		
		switch (sdptr->AnimDataSize)
		{
		case AIRCRAFTANIM:
			realMaxLaunchers = MAX_WEAP_LAUNCHERS;
			maxWeapLaunchers = MAX_WEAP_LAUNCHERS-1;
		break;
		case TWOGUNANIM:
			realMaxLaunchers = 2;
		break;
		}

		aptr->nolaunchers = 0;

		instr_ptr = (UByteP )sdptr + sdptr->LauncherDataSize;

		while (go)
		{
			instruction = (UWord )*instr_ptr;

			instr_ptr ++;

			if(instruction>dosetglassrangeno || instruction==0)
				_Error.EmitSysErr(__FILE__":Bad instruction in launcher shape (%d)",instruction);

			if(instruction==doretno || instruction==doendno)
				go=FALSE;
			else
			{
				switch (instruction)
				{
					case dolauncherno:
					{
						DOLAUNCHER_PTR aptrsrc;
						aptrsrc = (DOLAUNCHER_PTR) instr_ptr;

						realIndex = nextIndex;

						if (aptrsrc->noChildren)
						{
							nextIndex = realIndex + aptrsrc->noChildren + 1;
							instr_ptr += ((sizeof(DOLAUNCHER)+1) * aptrsrc->noChildren);
						}
						else
							nextIndex = realIndex + 1;

						lchtype = (LnchrType) aptrsrc->lnchrtype;
						masked = lchtype & LT_MASK;
						if (count < realMaxLaunchers)
						{
							if (!weapon->Stores)
								weapon->LauncherType = LT_CONTACT;

							if (lchtype < LT_CONTACT)
							{
								if (count == count2)
								{
									setMassDrag = FALSE;
									switch (masked)
									{
									case LT_SMKTRAILS:
									{
										int	useindex = maxWeapLaunchers;
										
											AddWeapToAnim(	weaprec,
															aptr,
															lchtype,
															900,
															useindex,
															addWeight,
															addDrag,
															realIndex,
															aptrsrc->noChildren+1,
															aptrsrc->isTwinned);

										count2 = useindex;

										AddFuelLauncher(instr_ptr,lchtype,count);
									}
									break;
									case LT_WEAPON:
									{
										if (lchlist)
										{
											addExtStore = lchlist[fiddlecnt].lnchrtype;
											addExtCount = lchlist[fiddlecnt++].ammocount;
											AddWeapToAnim(	weaprec,
															aptr,
															addExtStore,
															addExtCount,
															count2,
															addWeight,
															addDrag,
															realIndex,
															aptrsrc->noChildren+1,
															aptrsrc->isTwinned);

											setMassDrag = TRUE;
											AddMassAndDrag(instr_ptr,addExtStore,addExtCount,addWeight,addDrag,wpIndex,count);
										}
									}
									break;
									case LT_MOVEGUN:
									{
										AddWeapToAnim(	weaprec,
														aptr,
														lchtype,
														900,
														count2,
														addWeight,
														addDrag,
														realIndex,
														aptrsrc->noChildren+1,
														aptrsrc->isTwinned);
									}
									break;
									}
								}
								else
								{
									if (setMassDrag)
										AddMassAndDrag(instr_ptr,addExtStore,addExtCount,addWeight,addDrag,wpIndex,count);
								}
							}
							else
								count2++;

							weapon++;
							count++;
						}
						else
						{
							if (masked < LT_SMKTRAILS)
								_Error.EmitSysErr(__FILE__":Weapon launcher index out of range; shape %d",shpno);
						}

						instr_ptr += sizeof(DOLAUNCHER);
					}
					break;
					default:
						_Error.EmitSysErr(__FILE__":Bad launcher instruction (%d)",instruction);
				}
			}

			last_inst = instruction;
		}

	}

	return (storesweight);
}

UByteP	shape::GetLightDataPtr(ShapeNum	shpno, int	index)
{
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(shpno);
	ULong			lsize = (index * (sizeof(LIGHTDATA) + 1)) + sdptr->LightDataOffset;
	UByteP			retval = NULL;

	if (sdptr->LightDataOffset)
		retval = (UByteP) ((uintptr_t)sdptr + lsize + 1);

	return(retval);
}

UByteP shape::GetLauncherPos(ShapeNum	shpno, UByte	offset)
{
	ShapeDescPtr	sdptr;
	UByte 			*instr_ptr;
	UWord		 	instruction, last_inst;
	DOLAUNCHER_PTR	launchfound = NULL;
	UByte			instsize = sizeof(DOLAUNCHER) + 1;

	sdptr = SHAPESTUFF.GetShapePtr(shpno);

	if (SHAPESTUFF.GetShapeScale(sdptr) != SHP_GRP)
	{
		if (sdptr->LauncherDataSize)
		{
			instr_ptr = (UByteP )sdptr + sdptr->LauncherDataSize + (instsize * offset);

			instruction = (UWord) *instr_ptr;
			instr_ptr++;

			if (instruction == dolauncherno)
				return(instr_ptr);
			else
			{
				if (	(instruction == doretno)
					 || (instruction == doendno)	)
					return(NULL);
				else
					_Error.EmitSysErr(__FILE__":Bad launcher instruction (%d)",instruction);
			}

		}
	}
	else
	{
		if (sdptr->AnimDataSize==0)
			SHAPE.GetAnimDataSize(shpno);	
 		if (sdptr->LauncherDataSize)
		{
			UByteP	instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
			Coords3D	g;
			ShapeNum	newshp;
			while	(GetGroupElement(instr_ptr,newshp,g.X,g.Y,g.Z))
			{
				sdptr = SHAPESTUFF.GetShapePtr(newshp);
				if (sdptr->LauncherDataSize)
				{
					if (offset--==0)
						RETURN((UByteP)sdptr + sdptr->LauncherDataSize +1);
				}
			}
		}
	}

	return((UByteP) launchfound);
}

void	shape::GetContactPoint(	itemptr itm,LnchrType ct,
	  							COORDS3D&	position,
	  							COORDS3D&	offset,
								COORDS3D&	dummyoffset)
{
	DOLAUNCHER_PTR	thislaunch = NULL;
	DOLAUNCHER_PTR	dummylaunch = NULL;
	ClassPtr		clstyp;
	ShapeDescPtr	sdptr;
	ShapeNum		shpno;
	UByte count 	= 0;
	UByte			thisscale = 0;
	MyGroundVectorPtr		goffset = NULL;
	SLong			xpos, ypos, zpos;

	shpno = itm->shape;

 	sdptr = SHAPESTUFF.GetShapePtr(shpno);
 
 	switch (SHAPESTUFF.GetShapeScale(sdptr))
 	{
 		case SHP_1CM:
 			thisscale = 0;
 			break;
 
 		case SHP_4CM:
 			thisscale = 2;
 			break;
 
 		case SHP_16CM:
 			thisscale = 4;
 			break;
 	}

	offset.X = 0;
	offset.Y = 0;
	offset.Z = 0;

	do
	{
		thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(shpno,count++);

		if (thislaunch)
		{

			if (thislaunch->lnchrtype == ct)
			{
 				xpos = thislaunch->posx << thisscale;
 				ypos = thislaunch->posy << thisscale;
 				zpos = thislaunch->posz << thisscale;

				offset.X = dummyoffset.X = xpos;
				offset.Y = dummyoffset.Y = ypos;
				offset.Z = dummyoffset.Z = zpos;

				dummylaunch = (DOLAUNCHER_PTR) GetLauncherPos(shpno,count);
				if (dummylaunch)
				{
					if (dummylaunch->lnchrtype == CT_DUMMY)
					{
 						dummyoffset.X = dummylaunch->posx << thisscale;
 						dummyoffset.Y = dummylaunch->posy << thisscale;
 						dummyoffset.Z = dummylaunch->posz << thisscale;
					}
				}
				break;
			}
		}
	}
	while (thislaunch);

	LauncherToWorld(itm,(UByteP )thislaunch,thisscale,position.X,position.Y,position.Z,goffset);

	if (goffset)	delete (goffset);

}

SLong shape::GetVapourPoint(itemptr itm,int index,int ltype,SLong &xpos,SLong &ypos,SLong &zpos)
{
	DOLAUNCHER_PTR	thislaunch = NULL;
	ShapeDescPtr	sdptr;
	ShapeNum		shpno;
	int				count 	= 0;
	SByte			thisscale = 0;
	int				vapindex = 0;

		count = index;

		shpno = itm->shape;
		sdptr = SHAPESTUFF.GetShapePtr(shpno);

		switch (SHAPESTUFF.GetShapeScale(sdptr))
		{
			case SHP_GRP:
				thisscale = -1;
				break;
			case SHP_1CM:
				thisscale = 0;
				break;

			case SHP_4CM:
				thisscale = 2;
				break;

			case SHP_16CM:
				thisscale = 4;
				break;
		}

		if (thisscale > -1)
		{
			do
			{
				thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(shpno,count++);
				if (thislaunch && (thislaunch->lnchrtype==ltype))
				{
					LauncherToWorld(itm,(UByteP) thislaunch,thisscale,xpos,ypos,zpos,NULL);

					vapindex = count;
					break;
				}
			}
			while (thislaunch);
		}

	return (vapindex);
}

WeapAnimData* shape::GetWeaponLauncher(itemptr	itm, UByte	index,
									   SLong&	xpos, SLong&	ypos,
									   SLong&	zpos,
									   ULong&	MuzzleVel,
									   UWord&	MuzzleDelay,
									   UWord&	MuzzleBurst,
									   SByte 	ltype,
									   UWord	*bulletShape
									   )
{
	WeapAnimData*		weapon=NULL;
	if (itm)
	{
		ShapeDescPtr		sdptr;
		DOLAUNCHER_PTR		thislaunch = NULL;
		animptr				animdataptr;
		UByteP				instr_ptr;
		ShapeNum			shape;
		ShapeDescPtr		tmpsdptr;
		MoveGunAnimData*	aptr;
		UByte				thisscale = 0;
		SLong				gx, gy, gz;
		MyGroundVectorPtr			goffset = NULL;
		int					cnt;
		Coords3D			eyeDelta;
		ULong				muzindex = 0;
		UWord				noLaunchers = 0;
		ShapeNum			scaleshape;
		Bool				nofix = FALSE;
		SLong				shapeIndex = index;


 		MuzzleVel = 8110000;
		MuzzleDelay = 15;
		MuzzleBurst = 8;
		shape= scaleshape = itm->shape;

		animdataptr = itm->Anim;

		aptr = (MoveGunAnimData*) animdataptr;
		sdptr = SHAPESTUFF.GetShapePtr(scaleshape);

		if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
		{
			SLong	tmp;

			if (sdptr->Type.haslaunchers)
			{
				instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
				while	(GetGroupElement(instr_ptr,shape,gx,gy,gz))
				{
					sdptr = SHAPESTUFF.GetShapePtr(shape);
					if (sdptr->LauncherDataSize && aptr->itemstate==ALIVE)
					{
						thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(shape,0);
						if ((thislaunch->lnchrtype & LT_MASK)!= LT_CONTACT)
							if (ltype==-1||(thislaunch->lnchrtype & LT_MASK)==ltype)
								if (index--==0)
								{
									GrpMinAnimData*	gmad;
									gmad = (GrpMinAnimData*) aptr;
									noLaunchers = gmad->nolaunchers;

									goffset=new MyGroundVector;
									goffset->gx=gx;
									goffset->gy=gy;
									goffset->gz=gz;
									break;
								}
					}
					aptr=(MoveGunAnimData*)((intptr_t)aptr+GetElementAnimOffset(shape));
				}
				if (index!=0xff)
					return(NULL);
				index=0;
			}
			else return(NULL);
		}
		else
			noLaunchers = aptr->nolaunchers;

		if ( (index >= 0) && (index < noLaunchers) && aptr->itemstate < DYING)
		{
			DOLAUNCHER	fiddledlauncher;

			switch(SHAPESTUFF.GetShapeScale(sdptr))
			{
				case SHP_1CM:
					thisscale = 0;
					break;												
				case SHP_4CM:
					thisscale = 2;										
					break;												
				case SHP_16CM:
					thisscale = 4;										
					break;
			}

			if (index < MAX_WEAP_LAUNCHERS)
			{
				weapon = &aptr->weaponlaunchers[index];
				if (weapon)
				{
					shapeIndex = weapon->launcherIndex;
					if (weapon->stationshape)
					{
						thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(shape,shapeIndex);
						if (thislaunch)
						{
							if (weapon->LoadedStores)
							{
								DOLAUNCHER_PTR	thislaunch2;

								index = weapon->Stores - weapon->LoadedStores;
								thislaunch2 = (DOLAUNCHER_PTR) GetLauncherPos((ShapeNum)weapon->stationshape,index);
								if (thislaunch2)
								{
									fiddledlauncher = *thislaunch;
									fiddledlauncher.posx += thislaunch2->posx;
									fiddledlauncher.posy += thislaunch2->posy;
									fiddledlauncher.posz += thislaunch2->posz;
									thislaunch = &fiddledlauncher;
									nofix = TRUE;
								}
							}
						}
					}
					else
						thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(shape,shapeIndex);
				}
				else
					thislaunch = NULL;
			}
			else
			{
				thislaunch = NULL;
				weapon = NULL;
			}

			if (thislaunch)
			{
				if (	(thislaunch->lnchrtype < LT_CONTACT)
					||	(thislaunch->lnchrtype > CT_DUMMY)	)
				{
					if (weapon == NULL)
						_Error.EmitSysErr(__FILE__":Weapon launcher index out of range!");
				}

				if (ltype > -1)
				{
					if (weapon)
					{
						if ((weapon->LauncherType & LT_MASK) != ltype)
						{
							thislaunch = NULL;
							weapon = NULL;
						}
						else
						{
							SLong	noGuns = thislaunch->noChildren;
							SLong	gunno = weapon->currGun;

							if (noGuns && gunno)
							{
								if (gunno > noGuns)
									weapon->currGun = 0;
								else
									thislaunch = (DOLAUNCHER_PTR) ((UByteP)thislaunch + ((1+sizeof(DOLAUNCHER))*gunno));
							}

							muzindex = weapon->LaunchTime & 0x00FF;
							if (muzindex > MaxMuzzles)
								muzindex = 0;
							MuzzleVel = launcherdata[muzindex].muzlvel;
							MuzzleDelay = launcherdata[muzindex].firingdelay;
							MuzzleBurst = launcherdata[muzindex].burstcount;
							if (bulletShape)
								*bulletShape = (UWord) launcherdata[muzindex].theShape;
						}

					}
				}
			}

			WeaponToWorld(itm,weapon,thislaunch,thisscale,xpos,ypos,zpos,goffset);
		}

		if (goffset)
			delete goffset;
	}

	return(weapon);
}

ShapeNum	shape::GetWeaponShape(WeapAnimData*	weapon)
{
	SLong	wpindex = weapon->LaunchTime & 0x00FF;
	
	if (wpindex > MaxMuzzles)
		wpindex = 0;
					
	return (ShapeNum)launcherdata[wpindex].theShape;	
}

Bool shape::GetNearestTrench(	itemptr	itm,
						     	SLong&	xpos, SLong&	ypos,
							 	SLong&	zpos, SWord&	hdg)
{
	ShapeDescPtr		sdptr;
	UByteP				animdataptr;
	UByteP				instr_ptr;
	ShapeNum			shape;
	SLong				gx, gy, gz;
	SLong				dx, dy, dz;
	SLong				tx, ty, tz;
	SLong				dist;
	SWord				thehdg,thepitch;
	Bool				foundone;
	SLong				nearest;

	sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
	foundone = FALSE;

	if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
	{
		tx = xpos;
		ty = ypos;
		tz = zpos;

		nearest = 0x7fffffff;

		instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		while	(GetGroupElement(instr_ptr,shape,gx,gy,gz))
		{
			if (	(shape == TrenchShapeBrit)
				||	(shape == TrenchShapeGerm)	)
			{
				foundone = TRUE;

				gx += itm->World.X;
				gy += itm->World.Y;
				gz += itm->World.Z;

				dx = gx - tx;
				dy = gy - ty;
				dz = gz - tz;

				Math_Lib.Intercept(dx,dy,dz,dist,thehdg,thepitch);

				if (dist < nearest)
				{
					nearest = dist;
					xpos = gx;
					ypos = gy;
					zpos = gz;

					hdg = thehdg;
				}
			}
		}
	}
	
	return(foundone);
}

void shape::RechargeWeapons(itemptr	itm)
{

	if (itm->Status.size == AirStrucSize)
	{
		Trans_Obj.ReloadWeapons(AirStrucPtr(itm));
	}
}

SLong	shape::WeapUnitWeight(LnchrType	lnchr)
{
	return(0);
}

SLong	shape::ReduceLauncherLoad(	AirStrucPtr	itm,
									SWord		index,
									SWord		count)
{
	SLong	mass = 0;
	if (index < MAX_WEAP_LAUNCHERS)
	{
		DOLAUNCHER_PTR		lptr;
		WeapAnimData*		weapon;
		MoveGunAnimData*	adptr = (MoveGunAnimData*) itm->Anim;
		ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
		UByte				instsize = sizeof(DOLAUNCHER) + 1;
		UByteP				instr_ptr;
		UByteP				base_ptr;
		UWord				instruction;
		SLong				stores;
		weap_info			*weapptr;
		Bool				isFuel=TRUE;
		SLong				xdelta, drag;

		base_ptr = (UByteP )sdptr + sdptr->LauncherDataSize;

		mass = 0;
		if (count)
		{
			weapon = (WeapAnimData*) &adptr->weaponlaunchers[index];
			if (((weapon->LauncherType == LT_FUEL) || (!Save_Data.gamedifficulty[GD_UNLIMITEDARM]))
				&& !(_DPlay.Implemented && _DPlay.GameType<DPlay::COMMSQUICKMISSION && weapon->LauncherType==LT_BOMB))
			{
				UWord			index_shpweap = itm->weap.shpweapindex;
				UWord			index_weap;
				ShpToWeapType	sweap = ShpToWeap[index_shpweap];

				instr_ptr = base_ptr + (instsize * (weapon->launcherIndex + weapon->currGun));

				lptr = DOLAUNCHER_PTR(instr_ptr+1);

				xdelta = lptr->posx;

				index_weap = (weapon->LaunchTime & 0xFF00)>>8;

				mass = sweap.LchList[index_weap].Weight;
				if (mass)
				{
					LnchrType	lchtype = (LnchrType) weapon->LauncherType;

					drag = sweap.LchList[index_weap].Drag;

					mass *= count;
					drag *= count;

					if ((xdelta < -40) || (xdelta > 40))
					{
						if (xdelta < 0)
							weapptr = &itm->weap.left;
						else
							weapptr = &itm->weap.right;
					}
					else
					{
						xdelta = 0;
						weapptr = &itm->weap.centre;
					}

					if (lchtype != LT_FUEL)
						isFuel = FALSE;

					if (mass > weapptr->mass)	mass = weapptr->mass;
					if (drag > weapptr->drag)	drag = weapptr->drag;
					weapptr->mass -= mass;
					weapptr->drag -= drag;

					itm->fly.pModel->RemoveStore(weapptr,xdelta,mass,drag,isFuel);
					if (isFuel)
					{
						int	tankindex;
						for (tankindex = 0; tankindex < 4; tankindex++)
						{
							if (	(xdelta==itm->classtype->fueltankxpos[tankindex])
								&&	(itm->classtype->fueltanktype[tankindex] == FT_DROPTANK)	)
								break;
						}

						if (tankindex != 4)
							itm->fly.fuel_content[tankindex]=0;
					}
				}
			}
		}
	}

	return(mass);
}

void	shape::LauncherToWorld(	itemptr	itm,
								UByteP position,
								UByte	thisscale,
								SLong& xpos, SLong& ypos, SLong& zpos,
								MyGroundVectorPtr	goffset	)
{
	SLong				tmpx, tmpy, tmpz;
	SLong				pivotx, pivoty, pivotz;
	DOLAUNCHER_PTR		thislaunch;
	mobileitem*			tmpitm = (mobileitem*) itm;
 	UWord				scaleback;

	thislaunch = (DOLAUNCHER_PTR) position;
	if (thislaunch)
	{
		tmpx = thislaunch->posx << thisscale;			
		tmpy = thislaunch->posy << thisscale;		
		tmpz = thislaunch->posz << thisscale;

		if (	(itm == Persons2::PlayerSeenAC)
			&&	!_Replay.Playback
			&&	!itm->Status.deadtime	)
 			((AirStrucPtr)tmpitm)->fly.pModel->CalcLauncherPos(tmpx,tmpy,tmpz);
		else
		{
			if (itm->Status.size >= MOBILESIZE)
			{
				MATRIX   			omat;						
				MATRIX_PTR			obj_matrix = &omat;

				_matrix.generate2(tmpitm->hdg,tmpitm->pitch,tmpitm->roll,obj_matrix);
			
				scaleback = _matrix.transform(obj_matrix,tmpx,tmpy,tmpz);

 				tmpx >>= (16-scaleback);
 				tmpy >>= (16-scaleback);
 				tmpz >>= (16-scaleback);
 			}
		}
	}
	else
	{
		tmpx = 0;
		tmpy = 0;
		tmpz = 0;
	}

	xpos = tmpx + itm->World.X;
	ypos = tmpy + itm->World.Y;
	zpos = tmpz + itm->World.Z;

	if (goffset)
	{
		xpos += goffset->gx;
		ypos += goffset->gy;
		zpos += goffset->gz;
	}
}

Float	shape::DoTrailPoint(UWord	vertex, SLong wx, SLong wy, SLong wz)
{

	return 0;
}

UByteP	shape::GetGroupItemAnim(itemptr	itm, ShapeNum& shape, SByte	index, MyGroundVectorPtr P)
{
	ShapeDescPtr		sdptr;
	ShapeNum			newshp;
	animptr				animdataptr;
	UByteP				indexedptr;
	UByteP				instr_ptr;
	int					totalsize;
	int					thisindex;
	animptr				dummyadptr;

	animdataptr = itm->Anim;
	indexedptr = &animdataptr[0];
	dummyadptr = animdataptr;

	shape = itm->shape;
	sdptr = SHAPESTUFF.GetShapePtr(shape);

	if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
	{
		SLong	tmpx,tmpy,tmpz,yDelta;
		
		instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		thisindex = 0;
		totalsize = 0;

		while	(GetGroupElement(instr_ptr,newshp,tmpx,tmpy,tmpz))
		{
			if (thisindex == index)
			{
				Coords3D	tmpworld;
				indexedptr = (UByteP) &animdataptr[totalsize];
				shape = newshp;
				tmpworld = itm->World;
				tmpworld.X += tmpx;
				tmpworld.Y += tmpy;
				tmpworld.Z += tmpz;

				dummyadptr = indexedptr;

				yDelta = GetElementYDelta(shape,dummyadptr,tmpworld,itm->World.Y);
				yDelta <<= 4;

				P->gx = tmpworld.X;
				P->gy = tmpworld.Y + yDelta;
				P->gz = tmpworld.Z;
				break;
			}
			else
			{
				thisindex++;
				totalsize += GetElementAnimOffset(newshp);
			}
		}
	}
	else
	{
		P->gx = itm->World.X;
		P->gy = itm->World.Y;
		P->gz = itm->World.Z;
	}

	return(indexedptr);
}

UByteP	shape::GetGroupItemAnimHdg(itemptr	itm, ShapeNum& shape, SByte	index, MyGroundVector* P, UWord& ghdg)
{
	ShapeDescPtr		sdptr;
	ShapeNum			newshp;
	animptr				animdataptr;
	UByteP				indexedptr = NULL;
	UByteP				instr_ptr;
	int					totalsize;
	int					thisindex;
	SWord				thehdg;
	animptr				dummyadptr;

	animdataptr = itm->Anim;
	dummyadptr = animdataptr;
	indexedptr = &animdataptr[0];

	shape = itm->shape;
	sdptr = SHAPESTUFF.GetShapePtr(shape);
	ghdg = 0;

	if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
	{
		SLong	tmpx,tmpy,tmpz,yDelta;
		
		instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		thisindex = 0;
		totalsize = 0;

		while	(GetGroupElement(instr_ptr,newshp,tmpx,tmpy,tmpz,0,NULL,&thehdg))
		{
			if (thisindex == index)
			{
				Coords3D	tmpworld;
				indexedptr = (UByteP) &animdataptr[totalsize];
				shape = newshp;
				ghdg = UWord(thehdg);

				tmpworld = itm->World;
				tmpworld.X += tmpx;
				tmpworld.Y += tmpy;
				tmpworld.Z += tmpz;

				dummyadptr = indexedptr;

				yDelta = GetElementYDelta(shape,dummyadptr,tmpworld,itm->World.Y);
				yDelta <<= 4;

				P->gx = tmpworld.X;
				P->gy = tmpworld.Y + yDelta;
				P->gz = tmpworld.Z;
				break;
			}
			else
			{
				thisindex++;
				totalsize += GetElementAnimOffset(newshp);
			}
		}
	}
	else
	{
		P->gx = itm->World.X;
		P->gy = itm->World.Y;
		P->gz = itm->World.Z;
		if (itm->Status.size >= HDGSIZE)
			ghdg = ((rotitem*)itm)->hdg;
	}

	return(indexedptr);
}

UByte	shape::GetGroupDeathToll(itemptr	itm)
{
	ShapeDescPtr		sdptr;
	ShapeNum			newshp;
	animptr				animdataptr;
	MinAnimData*		adptr = NULL;
	UByteP				instr_ptr;
	SLong				deathtoll;
	SLong				priority ;
	UByte				noimportant;

	animdataptr = itm->Anim;
	adptr = (MinAnimData*) animdataptr;

	sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
	deathtoll = 0;
	noimportant = 0;

	if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
	{
		SLong	tmp;
		
		instr_ptr = (UByteP )sdptr + sdptr->liveshpref;

		priority = GetGroupElement(instr_ptr,newshp,tmp,tmp,tmp);

		while(priority)
		{
			adptr = (MinAnimData*) animdataptr;
			if (adptr->itemstate == DEAD)
				deathtoll += priority;

			animdataptr += (int)GetElementAnimOffset(newshp);
			priority = GetGroupElement(instr_ptr,newshp,tmp,tmp,tmp);
		}

		if (deathtoll < 250)
			deathtoll = 0;
	}

	return(deathtoll);
}

UByteP shape::CopyAnimData(animptr& adptr,ShapeNum shpno)
{
	int	j;

	SLong	adsize;

	UByteP	dstptr,retval;

	adsize = GetAnimDataSize(shpno);

	dstptr =
		retval = new UByte [adsize];

	for (j=0; j < adsize; j++)
		dstptr[j] = adptr[j];

	return(retval);
}

void shape::ResetAnimFlags()
{
	UByteP	tmp = animflags;

	int	j;

	for (j=MAXANIMFLAG-2;j--;)
		*tmp++=0;
}

void shape::FlameItemAnim(FireAnimData* adptr)

{
}

void shape::BalloonItemAnim(BalloonAnimData* adptr, Obj3DPtr thisobj3d)
{
}

void shape::WindsockItemAnim(WindsocAnimData* adptr)
{
	SLong	windscale = 0;
	SLong	vx,vy,vz;

	float	vel = MissManCampSky().GetWind(object_obj3d->ItemPtr->World.Y,vx,vy,vz);
	if (vel)
	{
		object_obj3d->AngH = Angles(SLong(MissManCampSky().dir0) * 10430);

		vel*=0.00255;

		windscale = SLong(vel);
		if (windscale > 255)
			windscale = 255;
	}

	adptr->animclock = windscale;
}
void shape::MoveGunItemAnim(MoveGunAnimData* adptr)
{
	object_obj3d->AngH += Angles(adptr->weaponlaunchers[0].hdg);
	object_obj3d->AngC = ANGLES_0Deg;			
	object_obj3d->AngR = ANGLES_0Deg;		
}

void shape::TankItemAnim(MoveGunAnimData* adptr)
{
	SWord		pitchscale;
	UWord		framestep = ANGLES_90Deg / 6;			 
	ANGLES		thepitch;

	if ((adptr->itemstate == ALIVE)	&& !Three_Dee.IsPaused())
	{
		ShapeDescPtr	sdptr;

		sdptr = SHAPESTUFF.GetShapePtr(object_obj3d->ItemPtr->shape);
		if (SHAPESTUFF.GetShapeScale(sdptr) != SHP_GRP)
		{
			SByte		distance;
			WeapAnimData*	weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];

 			pitchscale = ((SWord)weapon->pitch / framestep);

			if (pitchscale < 0)
				pitchscale = 0;

			if (pitchscale > 5)
				pitchscale = 5;

			weapon->stationshape = pitchscale;

			if (object_obj3d->realbz.f > (Float)30000)
				distance = 1;
			else
				distance = 0;

			if (object_obj3d->ItemPtr->Status.size == FORMATIONSIZE)
			{
			}
		}
	}
}

void shape::TruckItemAnim(MinAnimData* adptr, UByteP	descptr)
{
}

void shape::TrainItemAnim(TrainAnimData* adptr)
{
	WeapAnimData*	weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];
	if (weapon)
	{
		SLong	index = weapon->hdg;

		if (adptr->itemstate != DEAD)
		{
			if (Math_Lib.rnd() > 65000)
				_Miles.PlayDelayed(FIL_SFX_TRAIN_WHISTLE,object_obj3d->ItemPtr);

			if (!index)
			{
				Trans_Obj.LaunchVapourStream((UByteP)weapon,(ShapeNum)object_obj3d->Shape);
				weapon->pitch = -1;
			}
		}
		else
		{
			if (index > 0)
			{
				pTrailItm = object_obj3d->ItemPtr;
				SHAPE.DetatchVapourStream(index,LIFETIME_VAPOUR);
			 	weapon->hdg = 0;
			}
		}
	}
}

void shape::TroopItemAnim(TroopAnimData* adptr,ItemPtr	theItem)
{
#ifndef	NOANIMATIONS

	if (adptr->swapnow)
	{
		adptr->animCtrl_current = adptr->animCtrl_new;
		if (adptr->newanimpose != adptr->animpose)
		{
			adptr->animtime = 0;
			adptr->animframe = 0;
			adptr->swapnow = 0;

			adptr->animpose = adptr->newanimpose;
		}
	}
#else
	adptr->animpose = 0;
#endif

	if (adptr->haschute)
	{
		TransientItem*	targ = (TransientItem*) *theItem;
		TransientItem*	theChute = (TransientItem*) *targ->Target; 
		if (theChute)
		{
			if (targ->pitch)
			{
				Float	sin_hdg, cos_hdg;
				Float	sin_pitch,cos_pitch;
				const	Float	bloke_height = 150.;
				float	bx, by, bz, bh;
				float	pos_x, pos_y, pos_z;


				Math_Lib.high_sin_cos(targ->pitch,sin_pitch,cos_pitch);
				Math_Lib.high_sin_cos(targ->hdg,sin_hdg,cos_hdg);

				bh = sin_pitch * bloke_height;
				by = cos_pitch * bloke_height;

				bx = bh * sin_hdg;
				bz = bh * cos_hdg;

				pos_x = object_obj3d->Body.X.f;
				pos_y = object_obj3d->Body.Y.f;
				pos_z = object_obj3d->Body.Z.f;

				object_obj3d->Body.X.f -= bx;
				object_obj3d->Body.Y.f -= (bloke_height - by);
				object_obj3d->Body.Z.f -= bz;

				Three_Dee.StuffInBinaryTree(theChute,object_obj3d);

				object_obj3d->Body.X.f = pos_x;
				object_obj3d->Body.Y.f = pos_y;
				object_obj3d->Body.Z.f = pos_z;
			}
			else
				Three_Dee.StuffInBinaryTree(theChute,object_obj3d);
		}
	}
	else
	{
		if (object_obj3d->copySize < MOBILESIZE)
			Trans_Obj.ControlDummyBloke(theItem);
	}

	if (object_obj3d->realbz.f < 20000.)
	{
		D3DVECTOR	pos;
		UByte		theArea;

		pos.x = object_obj3d->Body.X.f;
		pos.y = object_obj3d->Body.Y.f + Trans_Obj.GetGroundLevel(theItem,theArea) - theItem->World.Y;
		pos.z = object_obj3d->Body.Z.f;

		Three_Dee.AddObject(BLKSHD,pos,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg);
	}
}

void shape::BarageItemAnim(BarageAnimData* adptr)
{
	SLong	xpos, ypos, zpos;
	SWord	doit;

	if (!Three_Dee.IsPaused())
	{
		if (adptr->countdown <= 0)
		{
			ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(object_obj3d->Shape);

			doit = Math_Lib.rnd();
			if (doit > 16384)
			{
				WorldStuff*	worldptr = mobileitem::currworld;
				Coords3D	oldcoords = object_obj3d->ItemPtr->World;
				Coords3D	newcoords = oldcoords;
				SLong		sizex = sdptr->sx << 6;
				SLong		sizez = sdptr->sz << 6;

				if (doit < 32767)
				{
					newcoords.X += Math_Lib.rnd(sizex) - (sizex >> 1);
					newcoords.Z += Math_Lib.rnd(sizez) - (sizez >> 1);

					object_obj3d->ItemPtr->World = newcoords;

					Trans_Obj.LaunchDirtSmall((mobileitem*)object_obj3d->ItemPtr,*worldptr,false);

					object_obj3d->ItemPtr->World = oldcoords;
				}
				else
				{
					newcoords.X += Math_Lib.rnd(sizex>>1) - (sizex >> 2);
					newcoords.Z += Math_Lib.rnd(sizez>>1) - (sizez >> 2);
					newcoords.Y += Math_Lib.rnd(200);

					object_obj3d->ItemPtr->World = newcoords;

					Trans_Obj.LaunchGunDot((mobileitem*)object_obj3d->ItemPtr,*worldptr);

					object_obj3d->ItemPtr->World = oldcoords;
				}
			}

			adptr->countdown = 20 + Math_Lib.rnd(50);
		}
		else
			adptr->countdown -= Timer_Code.FRAMETIME;

		if (Math_Lib.rnd() > 63000)
			_Miles.PlayDelayed(FIL_SFX_MACHINE_GUN_LOOP1,object_obj3d->ItemPtr);
	}
}

void shape::FireballItemAnim(ExplodeAnimData* adptr)
{

}

void shape::BridgeItemAnim(ExplodeAnimData* adptr)
{

}	

void shape::PolyPitItemAnim(PolyPitAnimData* adptr)
{
 	AircraftAnim((AircraftAnimData *)adptr,TRUE);
	ULong		timesec = View_Point->TimeOfDay() / 100;

	Manual_Pilot.ControlledAC2->fly.pInst->SetCockpitAnims(Manual_Pilot.ControlledAC2,(UByteP)adptr);
	Manual_Pilot.ControlledAC2->fly.pInst->UpdateCockpitTimers(View_Point->DrawFrameTime());

	adptr->acclocksec = (timesec<<8)/60;
	timesec /= 60;
	adptr->acclockmin = (timesec<<8)/60;
	timesec /= 60;
	adptr->acclockhour = (timesec<<8)/12;
	adptr->acclockhour += ((adptr->acclockmin * 213)/2560);

	Float	ydsrange = RequiredRange;
	ydsrange *= 0.0984;

	UByte	gunswitch = 0;
	UByte	rocketswitch = 0;
	SLong	launcher = Manual_Pilot.ControlledAC2->weap.weapontype & LT_MASK;

	if (launcher != LT_BULLET)
	{
		gunswitch = 1;
		if (launcher != LT_ROCKET)
			rocketswitch = 1;
	}

	adptr->gunotherswitch = gunswitch;
	adptr->bombrocketswitch = rocketswitch;

	if (Manual_Pilot.ControlledAC2->weap.UseIntFuel)
		adptr->fuelswitch = 1;
	else
		adptr->fuelswitch = 0;

	if (_Replay.Record)
		adptr->lightguncamera = 1;
	else
		adptr->lightguncamera = 0;

	adptr->acgyrocompassflip = -adptr->acgyrocompass;

	if (radarTimer > -1)
	{
		radarTimer -= View_Point->DrawFrameTime();
		if (radarTimer < 0)
		{
			radarTimer = 0;
			adptr->lightgunsight = 1;
		}
	}
	else
		adptr->lightgunsight = 0;

	if (adptr->ENGINELEFT >= BS_DAMLV2)
		adptr->lightfire = 1;
	else
		adptr->lightfire = 0;

	if (adptr->reargunnershooting)
		adptr->reargunner += 128;

	adptr->canopyclock = adptr->accanopy;

	adptr->detailmask = Three_Dee.cockpitPrefs;
}

void shape::AircraftAnim(AircraftAnimData* adptr,Bool pitset)
{
	if (	object_obj3d->ItemPtr
		&&	(object_obj3d->ItemPtr->Status.size == AIRSTRUCSIZE)	)
	{
		AirStrucPtr	ac = (AirStrucPtr)object_obj3d->ItemPtr;
		ac->fly.pModel->Animations(ac);
		int vel = 0;
		if(ac->fly.pModel->GearTouched)
			vel = int(fastMath.DoubleToULong(double(ac->fly.pModel->Speed * 10000.0)));

		int delta = (View_Point->DrawFrameTime() * vel) >> 13;

		if (delta > 160)
			delta = 160;

		if(adptr->aclegsuspr)
			adptr->acwheelr -= delta;
		if(adptr->aclegsuspl)
			adptr->acwheell -= delta;
		if(adptr->aclegsuspb)
			adptr->acwheelb -= 2 * delta;

		if (View_Point->DrawFrameTime() && !View_Point->Accel())
		{
			if (adptr->gunshooting)
				adptr->muzzleflash = !adptr->muzzleflash;
			else
				adptr->muzzleflash = 0;
			if (adptr->cannonshooting)
				adptr->cannonflash = !adptr->cannonflash;
			else
				adptr->cannonflash = 0;
		}
		else
		{
			adptr->muzzleflash = 0;
			adptr->cannonflash = 0;
		}
	}
}

Bool	shape::SampleSmokePnt(	UByteP		smkinfo,
								SWord		&listindex,
								UByteP		instr_ptr,
								SWord		&Stores,
								UWord		LifeTime	)
{
	Bool	validpoint = TRUE;

	if (SamplePntTime)
	{
		DOLAUNCHER_PTR	ptr = (DOLAUNCHER_PTR) instr_ptr;
		TrailRecord*	trailptr = &traillist[listindex];
		SmokeTypeP		smkptr = (SmokeTypeP) smkinfo;
		SLong			xcoord = ptr->posx;
		SLong			ycoord = ptr->posy;
		SLong			zcoord = ptr->posz;
		SLong			lifetime;
		SLong			wx, wy, wz;
		SWord			index = listindex;
		MATRIX  		omat;										
		MATRIX_PTR		obj_matrix = &omat;							
		UWord			scaleback;

		if (!LifeTime)
			LifeTime = smkptr->LifeTime;

		trailptr->SampleTime -= View_Point->DrawFrameTime();
		if (trailptr->SampleTime < 0)
			trailptr->SampleTime = smkptr->SampleTime;
		else
			validpoint = FALSE;

		if (Stores != -1)
		{
			Stores-=Timer_Code.FRAMETIME;

			if (Stores < 0)
				Stores = 0;
		}

		if (Stores)
		{
			lifetime = LifeTime;

 			if (trailptr->nextlist)
 			{
 				Coords3DList*	nextptr = traillist[trailptr->nextlist].thelist;
 				if (nextptr)
 				{
 					wx = nextptr->trailpoint.gx;
 					wy = nextptr->trailpoint.gy;
 					wz = nextptr->trailpoint.gz;

 					SHAPE.AddNewVapourPoint(trailptr,wx,wy,wz,lifetime,smkptr->FadeTime);
 					lifetime = trailptr->lifetime;
 				}

 				trailptr->nextlist = 0;
 			}

 			wx = xcoord << shapescale;
 			wy = ycoord << shapescale;
 			wz = zcoord << shapescale;

			_matrix.generate2(	object_obj3d->AngH,
								object_obj3d->AngC,
								object_obj3d->AngR,
								obj_matrix);

			scaleback = _matrix.transform(obj_matrix,wx,wy,wz);
			wx >>= (16-scaleback);
			wy >>= (16-scaleback);
			wz >>= (16-scaleback);

			wx += trailptr->lastwx;
			wy += trailptr->lastwy;
			wz += trailptr->lastwz;

			AddNewVapourPoint(trailptr,wx,wy,wz,lifetime,smkptr->FadeTime);

			if (trailptr->nopoints > smkptr->MaxPoints)
			{
				switch (smkptr->DeadAction)
				{
				case DEADSMK_DEFAULT:
	 				trailptr->bitshift = 0;
					DetatchVapourStream(index,LIFETIME_VAPOUR);
					listindex = NextFreeVapour(0,0,0,smkinfo);
					if (listindex)
						AddNewVapourPoint(&traillist[listindex],wx,wy,wz,lifetime,smkptr->FadeTime);
					break;
				case DEADSMK_SMOKECLOUD:
					AddSmokeCloud(trailptr,smkptr->CloudShape,index);
					break;
				}
			}
		}
		else
		{
			listindex = 0;
			DetatchVapourStream(index,LIFETIME_VAPOUR);
		}
	}

	return(validpoint);
}

SLong	shape::DrawSmokeTrail(	SWord		index,
								UByteP		smkinfo,
								ULong		LifeTime,
								Bool		valid,
								bool		drawIt	)
{
	SLong	totpoints = 0;
	if (index)
	{
		if (index < 0)											
			index = -index;

		if (index > MAX_VAPOURS)
			_Error.EmitSysErr(__FILE__":(DOSMKTRAIL)    Shouldn't be this : %d\n",index);

		TrailRecordPtr	TrailPtr = &traillist[index];			
																
		if (smkinfo)											
			TrailPtr->SmkDescPtr = smkinfo;						
		else													
		{
			smkinfo = TrailPtr->SmkDescPtr;						
			LifeTime = TrailPtr->lifetime;						
		}

		if (smkinfo)
		{
			SmokeTypeP		ptr = (SmokeTypeP) smkinfo;
			Coords3DList*	apoint;
			Coords3DList*	*lastpointptr;						
			Coords3DList*	nextpoint;							
			Coords3DList*	lastpoint;							
			SLong			lifegone, lifeleft;
			SWord			grow2time = ptr->Growth;
			UWord			startradius = ptr->Radius;
			SWord			radius;
			SWord			radiusinc;
 			SByte			frameno;
			ShapeNum		trailshape = (ShapeNum) ptr->Shape;
			SLong			timesincebirth;
			SLong			totcount = 0;
			SWord			uy,vy;
			SWord			hdist;
			SLong			dragy;
			SWord			Acceleration;
			SLong			reallife;
			SLong			frametime;
			SLong			currtime = View_Point->TotalDrawFrameTime();
			SLong			wvelx,wvely,wvelz;
			VapAnimDat		AnimDat;
			VapAnimDatPtr	AnimDataPtr;
			double			centrex, centrey, centrez;
			double			maxx,maxy,maxz;
			Coords3D		worldpos;
			SLong			galaxyradius;
			UByteP			thisdrawnobj;

#ifdef	_SMOKETRAILDEBUG_
	TrailPtr->theItemPtr = pTrailItm;
#endif

			maxx = 0;
			maxy = 0;
			maxz = 0;

			centrex = 0;
			centrey = 0;
			centrez = 0;

			frametime = currtime - TrailPtr->currTime;

 			lastpointptr = &TrailPtr->thelist;

			lastpoint = NULL;
			apoint = TrailPtr->thelist;			
 			while (apoint)
 			{
 				nextpoint = apoint->next;
				lifeleft = reallife = apoint->lifeleft;
 				if (!Three_Dee.IsPaused())			   
 				{
					if (apoint->KillMe)				   
 					{
						apoint->next = TrailPtr->FakePointPtr;
						TrailPtr->FakePointPtr = apoint;
 
#ifdef	_SMOKETRAILDEBUG_
	if (nextpoint)	nextpoint->prevkilled = true;
	if (lastpoint)	lastpoint->nextkilled = true;
#endif

#ifdef	TRAILREPORT
	::AfxTrace("DSM: %x %x %x\n",int(apoint),int(&apoint->next),int(lastpointptr));
#endif
 						TrailPtr->nopoints--;
 						*lastpointptr = nextpoint;

						lifeleft = 0;
 					}
					else
					{
						reallife -= frametime;
						if (reallife <= 0)	  
							reallife = 0;	  
											  
						apoint->lifeleft = reallife;
					}
				}

 				if (!apoint->KillMe)
 				{
					if (!apoint->lifeleft)	apoint->KillMe = 1;
					if (apoint->LifeTime)					   
					{
						lifegone = apoint->LifeTime - lifeleft;
						if (lifegone >= 0)
							radius = startradius + ((startradius*lifegone)/grow2time);
						else
						{

							apoint->lifeleft = apoint->LifeTime;
							lifegone = 0;						
							radius = startradius;				
						}										

						apoint->isFirst = 0;
						if (totcount)
						{
							if (totcount == 1)
								apoint->isFirst = smokeFirstIsSpecial;
						}

						apoint->radius = radius;
					}

					double	fgx = double(apoint->trailpoint.gx);
					double	fgy = double(apoint->trailpoint.gy);
					double	fgz = double(apoint->trailpoint.gz);

					centrex += fgx;
					centrey += fgy;
					centrez += fgz;

					fgx *= fgx;
					fgy *= fgy;
					fgz *= fgz;
					if (fgx > maxx)
						maxx = fgx;

					if (fgy > maxy)
						maxy = fgy;

					if (fgz > maxz)
						maxz = fgz;

 					lastpointptr = &apoint->next;

					totcount++;
 				}
 
 				lastpoint = apoint;
 				apoint = nextpoint;
 			}

			apoint = TrailPtr->thelist;
			if (apoint && !valid && !TrailPtr->transient)
				apoint->KillMe = 1;

			totpoints = TrailPtr->nopoints;

 			if (View_Point->DrawFrameTime())
				TrailPtr->currTime = currtime;

			if (totcount && drawIt)
			{
				double	htot = 1./double(totcount);

				centrex *= htot;
				centrey *= htot;
				centrez *= htot;

				maxx -= centrex*centrex;
				maxy -= centrey*centrey;
				maxz -= centrez*centrez;

				fastMath.FloatToInt(&worldpos.X,float(centrex));
				fastMath.FloatToInt(&worldpos.Y,float(centrey));
				fastMath.FloatToInt(&worldpos.Z,float(centrez));

				galaxyradius = SLong(fastMath.DoubleToULong(double(fastMath.FastSqrt(float(maxx+maxy+maxz)))));

				Three_Dee.AddNewVapourObject(	trailshape,
												apoint,
												thisdrawnobj,
												worldpos,
												galaxyradius,
												pTrailItm	);

				if (thisdrawnobj)
				{
					AnimDat.depth = ptr->Depth;
					AnimDat.drawit = 1;

					AnimDataPtr = (VapAnimDatPtr) &((Obj3DPtr)thisdrawnobj)->AngR;
					*AnimDataPtr = AnimDat;
				}
			}
		}
	}

	return (totpoints);
}

void	shape::UpdateVapourCoords(itemptr	itm,animptr&	aptr, bool drawIt)
{
	ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
	int					wpnum, index, oldindex;
	WeapAnimData*		weapon;
	MoveGunAnimData*	adptr = (MoveGunAnimData*) aptr;
	SLong				wx = itm->World.X;
	SLong				wy = itm->World.Y;
	SLong				wz = itm->World.Z;
	int					weapcnt = 1;
	UByte				instsize = sizeof(DOLAUNCHER) + 1;
	DOLAUNCHER_PTR		lptr;
	UByteP				instr_ptr;
	UByteP				base_ptr;
	UWord				instruction;
	SmokeTypeP			smkptr = NULL;
	UWord				lifetime=0;
	ULong				reallifetime;
	SByte				TType;
	Bool				validpoint = TRUE;
	SLong				driftx,drifty,driftz;
	UByte				weaplaunchertype=0;
	SLong				nopoints;
	bool				validForContrails;

	bool				launchBlobInstead = false;

	if (	(Save_Data.detail_3d[DETAIL3D_TRANSSMOKE] != 0)
		&&	(itm->Status.size >= MOBILESIZE)
		&&	(MobileItemPtr(itm)->vel_ < 70000)	)
		launchBlobInstead = true;

	if (sdptr->AnimDataSize == AIRCRAFTANIM)
		validForContrails = true;
	else
		validForContrails = false;

	switch (SHAPESTUFF.GetShapeScale(sdptr))				
 	{														
 		case SHP_1CM:										
 			shapescale = 0;									
 			break;											
 		case SHP_4CM:										
 			shapescale = 2;									
 			break;											
 		case SHP_16CM:										
 			shapescale = 4;									
 			break;											
 	}			

	pTrailItm = itm;
	weapcnt = adptr->nolaunchers;

	base_ptr = (UByteP )sdptr + sdptr->LauncherDataSize;

	weapon = &adptr->weaponlaunchers[0];
	for (wpnum = 0; wpnum < weapcnt; wpnum++)
	{
		oldindex = 0;
		if (weapon && ((weapon->LauncherType & LT_MASK)==LT_SMKTRAILS))
		{
			instr_ptr = base_ptr + (instsize * weapon->launcherIndex);
			instr_ptr++;

			lptr = (DOLAUNCHER_PTR) instr_ptr;
			if (	!lptr->damageflag
				|| (aptr[lptr->damageflag] < lptr->damthresh)	)
			{
				TType = lptr->trailtype;
				if (TType < 0)
				{
					if (TType == -1)
					{
						if (	(weapon->LauncherType == LT_FUEL)
							||	(weapon->LauncherType == LT_INTFUEL)	)
						{
							TType = TRAIL_VAPOUR;
							smkptr = (SmokeTypeP) &SmokeTrlList[TRAIL_VAPOUR];
							lifetime = smkptr->LifeTime;

							weaplaunchertype = weapon->LauncherType;
						}
					}
					else
					{
						if (lptr->lnchrtype == LT_ENGINE)
						{
							UByte	dolaunch = LT_ENGINE;

							if (weapon->hdg > 0)
							{
								dolaunch = LT_FUEL;
 								TType = TRAIL_ENGINEPLUME;
 								smkptr = (SmokeTypeP) &SmokeTrlList[TType];
 								lifetime = smkptr->LifeTime;
							}

							weapon->LauncherType = weaplaunchertype = dolaunch;
						}
						else
						{
							smkptr = NULL;
							weaplaunchertype = LT_CONTACT;
						}
					}
				}
				else
				{
					smkptr = (SmokeTypeP) &SmokeTrlList[TType];
					lifetime = smkptr->LifeTime;

					weaplaunchertype = weapon->LauncherType;
				}

				if (TType != -1)
				{

					validpoint = TRUE;
					driftx = 0;
					drifty = 0;
					driftz = 0;

					index = weapon->hdg;

					switch (weaplaunchertype)
					{
						case LT_CONTRAIL:
						{
							if (MissManCampSky().Contrails((AirStrucPtr) itm, reallifetime))
							{
								lifetime = reallifetime;

								oldindex = Trans_Obj.LaunchVapourStream((UByteP)weapon,(ShapeNum)object_obj3d->Shape);
								index = weapon->hdg;
								if (index > 0)
								{
									traillist[index].lastwx = wx;
									traillist[index].lastwy = wy;
									traillist[index].lastwz = wz;
									traillist[index].nextlist = oldindex;

									validpoint = SampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime);
								}
							}
							else
							{
								index = weapon->hdg;
								if (index > 0)
								{
									SHAPE.DetatchVapourStream(index,LIFETIME_VAPOUR);
									weapon->hdg = 0;
								}
							}
							break;
						}
						case LT_FUNNEL:
						{
							index = weapon->hdg;
							if (index > 0)
							{

								traillist[index].lastwx = wx;
								traillist[index].lastwy = wy;
								traillist[index].lastwz = wz;

								validpoint = SampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime);
								DrawTempBlobTrail(index,(UByteP)smkptr,lifetime,validpoint);

								index = 0;
							}
							break;
						}
						case LT_INTFUEL:
						case LT_VAPOUR:
						case LT_FUEL:
						{
							index = weapon->hdg;
							if (index > 0)
							{
								if (	(TType == TRAIL_ENGINEPLUME)
									&&	launchBlobInstead	)
								{
									traillist[index].SampleTime -= View_Point->DrawFrameTime();
									if (traillist[index].SampleTime < 0)
									{
										traillist[index].SampleTime = 33;

										Coords3D	pos;

										TransformSmokePoint(instr_ptr,pos);

										pos.X += itm->World.X;
										pos.Y += itm->World.Y;
										pos.Z += itm->World.Z;

										Trans_Obj.LaunchSmokePuff2((mobileitem*)itm,pos,SBANKC,0,0,0,0,lifetime,lifetime,*mobileitem::currworld);
									}
								}
								else
								{
									if (traillist[index].thelist)
									{
										float	dx,dy,dz;

										dx = wx - traillist[index].lastwx;
										dy = wy - traillist[index].lastwy;
										dz = wz - traillist[index].lastwz;

										if ((dx*dx+dy*dy+dz*dz) >= MIN_SAMP_DIST_SQUARED)
										{
											traillist[index].lastwx = wx;
											traillist[index].lastwy = wy;
											traillist[index].lastwz = wz;
											traillist[index].nextlist = oldindex;

											validpoint = SampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime);
										}
										else
										{
											if (SamplePntTime)
											{
												SLong	oldx, oldy, oldz;

												oldx = traillist[index].lastwx;
												oldy = traillist[index].lastwy;
												oldz = traillist[index].lastwz;

												traillist[index].lastwx = wx;
												traillist[index].lastwy = wy;
												traillist[index].lastwz = wz;

												SampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime);
												validpoint = FALSE;

												traillist[index].lastwx = oldx;
												traillist[index].lastwy = oldy;
												traillist[index].lastwz = oldz;
											}
										}
									}
									else
									{
										traillist[index].lastwx = wx;
										traillist[index].lastwy = wy;
										traillist[index].lastwz = wz;
										traillist[index].nextlist = oldindex;

										validpoint = SampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime);
									}
								}
							}
							break;
						}
						case LT_DUST:
						{
							index = weapon->hdg;
							if (index > 0)
							{
								traillist[index].lastwx = wx;
								traillist[index].lastwy = Land_Scape.GetGroundLevel(itm);
								traillist[index].lastwz = wz;
								traillist[index].nextlist = oldindex;

								validpoint = SampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime);
							}
							break;
						}
						case LT_MUDDY:
						{
							index = weapon->hdg;
							if (index > 0)
							{
								if (traillist[index].thelist)
								{
									SLong	dist;
									SLong	dx,dy,dz;
									SLong	ox,oy,oz;

									ox = traillist[index].lastwx;
									oy = traillist[index].lastwy;
									oz = traillist[index].lastwz;

									dx = wx - ox;
									dy = wy - oy;
									dz = wz - oz;

									traillist[index].lastwx = wx;
									traillist[index].lastwy = wy;
									traillist[index].lastwz = wz;
									traillist[index].nextlist = oldindex;

									validpoint = SampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime);

									dist = Math_Lib.distance3d(dx,dy,dz);
									if (dist < 100)
									{
										if (SamplePntTime)
										{
											validpoint = FALSE;
											if (dist == 0)
												drifty = -View_Point->DrawFrameTime();
										}

										traillist[index].lastwx = ox;
										traillist[index].lastwy = oy;
										traillist[index].lastwz = oz;
									}
								}
								else
								{
									traillist[index].lastwx = wx;
									traillist[index].lastwy = wy;
									traillist[index].lastwz = wz;
									traillist[index].nextlist = oldindex;

									validpoint = SampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime);
								}
							}
							break;
						}
					}

					nopoints = DrawSmokeTrail(index,(UByteP)smkptr,lifetime,validpoint,drawIt);
					if (nopoints && validForContrails)
					{
						AircraftAnimData*	adptr = (AircraftAnimData*) aptr;
						adptr->hassmoked = 1;
					}
				}
			}
			else
			{
				if (weapon->hdg > 0)
				{
					SHAPE.DetatchVapourStream(weapon->hdg,LIFETIME_VAPOUR);
					weapon->hdg = 0;
				}
			}
		}
		weapon++;
	}

}

void	shape::UpdateSmokeDriftCoords(itemptr	itm,animptr&	aptr)
{
	ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
	int					index;
	WeapAnimData*		weapon;
	MoveGunAnimData*	adptr = (MoveGunAnimData*) aptr;
	SLong				wx = itm->World.X;
	SLong				wy = itm->World.Y;
	SLong				wz = itm->World.Z;
	DOLAUNCHER_PTR		lptr;
	UByteP				instr_ptr;
	UByteP				base_ptr;
	UWord				instruction;
	SWord				xdrift,ydrift,zdrift;
	SWord				sin_ang,cos_ang;
	SLong				distpframe;
	SmokeTypeP			smkptr;
	UWord				lifetime;
	Bool				validpoint;

	switch (SHAPESTUFF.GetShapeScale(sdptr))				
 	{														
 		case SHP_1CM:										
 			shapescale = 0;									
 			break;											
 		case SHP_4CM:										
 			shapescale = 2;									
 			break;											
 		case SHP_16CM:										
 			shapescale = 4;									
 			break;											
 	}

	v_sin_ang = 0;
	v_cos_ang = 0;

	base_ptr = (UByteP )sdptr + sdptr->LauncherDataSize;

	weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];
	if (weapon)
	{
		instr_ptr = base_ptr;
		instr_ptr++;

		lptr = (DOLAUNCHER_PTR) instr_ptr;
		if (	!lptr->damageflag
			|| (aptr[lptr->damageflag] < lptr->damthresh)	)
		{
			if (lptr->trailtype > -1)
			{
				smkptr = (SmokeTypeP) &SmokeTrlList[lptr->trailtype];
				lifetime = smkptr->LifeTime;

				index = weapon->hdg;
				if (index > 0)
				{
					traillist[index].lastwx = wx;
					traillist[index].lastwy = wy;
					traillist[index].lastwz = wz;
					traillist[index].nextlist = 0;
					validpoint = TRUE;

					SLong	dist = object_obj3d->realbz.f;
					if (SamplePntTime)
					{
						SLong		degradetime;
						Coords3D	pos = itm->World;
						pos.Y += 20000;

						if (dist < 40000)
							degradetime = 16;
						else
						{
							degradetime = 16 + ((100 * (dist-40000))/80000);
							if (degradetime > 150)	degradetime = 150;
						}

						if (degradetime < traillist[index].SampleTime)
							traillist[index].SampleTime = degradetime;

						if (traillist[index].SampleTime < 1)
						{
							SWord	stores = weapon->pitch;

							if (dist < 20000)
								lifetime = (dist * lifetime)/20000;

							traillist[index].SampleTime = degradetime;

							Land_Scape.AddSmokeCloud(pos,degradetime);

							stores -= 1;
							if (stores < 0)
							{
								SHAPE.DetatchVapourStream((SWord)weapon->hdg,0);
								weapon->hdg = 0;
								weapon->pitch = 0;
							}
							else
							{
								if (Save_Data.detail_3d[DETAIL3D_TRANSSMOKE] != 0)
								{
									Coords3D	pos;
									SLong		xcoord = lptr->posx << shapescale;
									SLong		ycoord = lptr->posy << shapescale;
									SLong		zcoord = lptr->posz << shapescale;

									xcoord += wx;
									ycoord += wy;
									zcoord += wz;

									pos.X = xcoord;
									pos.Y = ycoord;
									pos.Z = zcoord;

									weapon->pitch = (Angles) stores;

									WorldStuff	*world = mobileitem::currworld;
									SWord		vhori;

									if (degradetime)
									{
										vhori = Math_Lib.rnd(smkptr->VelHori/2);
										Trans_Obj.LaunchSmokePuff2((mobileitem*)itm,pos,SMKDRK,SMKMED,vhori*2000,smkptr->VelY*2000,Math_Lib.rnd(),lifetime,lifetime,*world);
									}
									else
									{
										SLong		sno;
										UWord		randval;
										SWord		poovel = smkptr->VelY>>1;
										SWord		poovelh = smkptr->VelHori>>1;
										UWord		reallife;

										randval = Math_Lib.rnd();
										vhori = Math_Lib.rnd(smkptr->VelHori);
										reallife = (lifetime * (smkptr->VelHori - vhori))/smkptr->VelHori;
										if (vhori > poovelh)
											Trans_Obj.LaunchSmokePuff2((mobileitem*)itm,pos,BSMKE,0,vhori*2000,(poovel+Math_Lib.rnd(poovel))*2000,Math_Lib.rnd(),reallife,65535,*world);
										else
										{
											if (randval > 45000)
												Trans_Obj.LaunchSmokePuff2((mobileitem*)itm,pos,SMKDRK,SMKMED,vhori*2000,smkptr->VelY*2000,Math_Lib.rnd(),reallife,lifetime,*world);
											else
												Trans_Obj.LaunchSmokePuff2((mobileitem*)itm,pos,SMKDRK,0,vhori*2000,(poovel+Math_Lib.rnd(poovel))*2000,Math_Lib.rnd(),(reallife*randval)/45000,65536,*world);
										}
									}
								}
							}
						}
						else
							traillist[index].SampleTime -= View_Point->DrawFrameTime();
					}
				}
			}
		}
	}
}

void	shape::AddNewVapourPoint(TrailRecord* trailptr,SLong	wx, SLong wy, SLong wz, ULong	lifetime, ULong fadetime)
{
	Coords3DList*	anewpoint;

	anewpoint = new Coords3DList;
	if (anewpoint)
	{
		anewpoint->next = trailptr->thelist;
		anewpoint->trailpoint.gx = wx;
		anewpoint->trailpoint.gy = wy;
		anewpoint->trailpoint.gz = wz;
		anewpoint->lifeleft = lifetime;
		anewpoint->radius = 1;
		anewpoint->LifeTime = lifetime;
		anewpoint->FadeTime = fadetime;
		anewpoint->KillMe = 0;

		trailptr->thelist = anewpoint;
		trailptr->lifetime = lifetime;
		trailptr->nopoints++;

#ifdef	_SMOKETRAILDEBUG_
		anewpoint->trailIndex = trailptr-traillist;
		anewpoint->nextkilled = false;
		anewpoint->prevkilled = false;
		anewpoint->probed = false;
#endif

#ifndef	NDEBUG
	if (!anewpoint->LifeTime)
		INT3;
#endif
	}
}

void	shape::KillVapourStream(int	index)
{
 	Coords3DList*		apoint, nextpoint;
	if (index < 0)											
		index = -index;

	if (index >= MAX_VAPOURS)					
		_Error.EmitSysErr(__FILE__":(KILL_VAPOUR)    Shouldn't be this : %d\n",index);

 	traillist[index].thelist->Wipe();
 	traillist[index].thelist = NULL;
 	traillist[index].lifetime = 0;
 	traillist[index].nopoints = 0;
 	traillist[index].bitshift = 0;
	traillist[index].nextlist = 0;
	traillist[index].beendrawn = 0;
	traillist[index].SampleTime = 0;
	traillist[index].SmkDescPtr = NULL;
	traillist[index].cloudlaunched = FALSE;
	traillist[index].transient = 0;
	traillist[index].currTime = 0;
}

SLong	shape::DetatchVapourStream(int	index,int	LifeTime, bool novapour)
{
	SLong	newlife = 0;
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(pTrailItm->shape);
	if (sdptr->Type.VapourType != TRAIL_OFF)
	{
		if (index > 0)
		{
			if (	traillist[index].thelist
				&&	LifeTime
				&& (traillist[index].nopoints > 1)
				&&	!novapour						)
			{
				ShapeNum	detachshape = (ShapeNum) 0;
				SmokeTypeP	smkdptr = (SmokeTypeP) traillist[index].SmkDescPtr;
				if (smkdptr)
					detachshape = smkdptr->DetachShape;

				if (detachshape > 0)
				{
					WorldStuff*	worldptr = mobileitem::currworld;
					TrailRecordPtr	TrailPtr = &traillist[index];
					Coords3DList*	apoint = TrailPtr->thelist;
					Coords3DList*	fpoint = apoint;
					SLong	lastx,lasty,lastz;

					lastx = lasty = lastz = 0;

 					while (apoint)
 					{
						if (apoint->next == NULL)
						{
							lastx = apoint->trailpoint.gx;
							lasty = apoint->trailpoint.gy;
							lastz = apoint->trailpoint.gz;
						}
						apoint = apoint->next;
 					}

					lastx += fpoint->trailpoint.gx;
					lasty += fpoint->trailpoint.gy;
					lastz += fpoint->trailpoint.gz;

					lastx >>= 1;
					lasty >>= 1;
					lastz >>= 1;

					TrailPtr->transient = 1;

  					if (!Trans_Obj.LaunchVapourTransient((mobileitem*) pTrailItm,
	  													lastx,
  														lasty,
  														lastz,
  														index,
  														500,
  														*worldptr,
  														SMKSHP))
						AddVapourStreamToDeadList(index,pTrailItm);
				}
				else
					AddVapourStreamToDeadList(index,pTrailItm);
			}
			else
				AddVapourStreamToDeadList(index,pTrailItm);
		}
		else
		{
			if (index)
			{
				SmokeTrailAnimData*	adptr = (SmokeTrailAnimData*) pTrailItm->Anim;

				if (adptr->nopoints || novapour)
				{
					if (adptr->nopoints)
					{
						MakeProbes[newprobecnt].action = PROBER_KILL;
						MakeProbes[newprobecnt++].itm = (TransientItem*) pTrailItm;
					}
					else
						AddVapourStreamToDeadList(-index,pTrailItm);
				}
				else
				{
					if (adptr->thelist == 0)
					{
						index = -index;

						Coords3DList*	apoint = traillist[index].thelist;
						while (apoint)
						{
							if (apoint->lifeleft > newlife)
								newlife = apoint->lifeleft;
					
							apoint = apoint->next;
						}
						if (newlife)
						{
							if (!adptr->isDegraded)
							{
								adptr->isDegraded = TRUE;

								MakeProbes[newprobecnt].action = PROBER_DEGRADE;
								MakeProbes[newprobecnt].index = index;
								MakeProbes[newprobecnt++].itm = (TransientItem*)pTrailItm;
							}
						}
						else
							AddVapourStreamToDeadList(index,pTrailItm);
					}
					else
					{
						Trans_Obj.RemoveTransientItemFromTrailList((TransientItemPtr)pTrailItm);
					}
				}
			}
		}
	}

	return(newlife);
}

void	shape::AddVapourStreamToDeadList(int	index, ItemPtr	itm)
{
	if (index > 0)
	{
		int	i;
		for (i=0; i < VapDeadCnt; i++)
		{
			if (VapDeadList[i] == index)
				break;
		}

		if (i==VapDeadCnt)
		{
			if (VapDeadCnt == REAL_MAX_VAPOURS)
				_Error.EmitSysErr(__FILE__":Vapour Dead List is full");
			else
			{
				SLong	absindex = index;
				if (absindex < 0)
					absindex = -absindex;

				if (absindex > MAX_VAPOURS)
					INT3;

				VapDeadList[VapDeadCnt++] = index;
			}
		}
	}
}

void	shape::KillVapourStreamDeadList()
{
	int	i;

		for (i=0; i < REAL_MAX_VAPOURS; i++)
		{
			traillist[i].FakePointPtr->Wipe();
			traillist[i].FakePointPtr = NULL;
		}

		for (i=0; i < VapDeadCnt; i++)
			KillVapourStream(VapDeadList[i]);

		VapDeadCnt = 0;
}

SLong	shape::DetatchAllVapourStreams(itemptr	itm,int	LifeTime, bool novapour)
{
	MinAnimData*		aptr = (MinAnimData*) itm->Anim;
	UWord				noLaunchers;
	ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
	SLong				newlife = 0;

	if (	(SHAPESTUFF.GetShapeScale(sdptr) != SHP_GRP)
		&&	(sdptr->Type.VapourType != TRAIL_OFF)		)
	{
		noLaunchers = aptr->nolaunchers;
		if (noLaunchers)
		{
			int					index;
			WeapAnimData*		weapon;
			MoveGunAnimData*	adptr = (MoveGunAnimData*) itm->Anim;

			pTrailItm = itm;

			for (index=0; index < noLaunchers; index++)
			{
				weapon = &adptr->weaponlaunchers[index];
				if (weapon && weapon->hdg)
				{
					if ((weapon->LauncherType & LT_MASK) == LT_SMKTRAILS)
					{
						newlife = DetatchVapourStream(weapon->hdg,LifeTime,novapour);
						if (newlife==0)
						{
							if (weapon->hdg < 0)
								newlife = -1;

							weapon->hdg = 0;
						}
					}
				}
			}
		}
	}

	return(newlife);
}

UByte	shape::NextFreeVapour(SWord	velh,SWord vely, SWord	resistance,UByteP smkptr)
{
	int		index;			
	UByte	retval = 0;

	if (View_Point)
	{
		for (index=1; index < MAX_VAPOURS; index++)
		{
			if (!traillist[index].thelist && !traillist[index].beendrawn)
			{
				if (smkptr)
				{
					SmokeTypeP	smkdptr = (SmokeTypeP) smkptr;

					velh = smkdptr->VelHori;
					vely = smkdptr->VelY;
					resistance = smkdptr->Resistance;
				}

				resistance = (resistance << 7) / 100;
				resistance = 128 - resistance;

				traillist[index].beendrawn = 1;
				traillist[index].SmkDescPtr = smkptr;
				traillist[index].cloudlaunched = FALSE;
				traillist[index].transient = 0;
				traillist[index].currTime = View_Point->TotalDrawFrameTime();

#ifdef	_SMOKETRAILDEBUG_
				traillist[index].theItemPtr = NULL;
#endif

				retval = index;
				break;
			}
		}
	}

	return(retval);
}

void shape::BlokesItemAnim(BlokesAnimData* adptr)
{
	if (object_obj3d->realbz.f < 80000.0)
	{
		bool	ejectblokes = false;

		ItemPtr		itm = NULL;
		SLong		placecnt = 0;
		Coords3D	*placelist = NULL;

		if (adptr->nearestuid)
		{
			itm = (ItemPtr)Persons2::ConvertPtrUID((UniqueID)adptr->nearestuid);
			if (itm && !itm->Status.deadtime)
			{
				if (!adptr->timer)
				{
					placelist = new Coords3D[48];
					if (placelist)
						placelist[0] = itm->World;

					ejectblokes = true;
				}
				else
				{
					SLong	realtime = adptr->timer;
					realtime -= View_Point->DrawFrameTime();
					if (realtime < 0)
						realtime = 0;

					adptr->timer = UWord(realtime);
				}
			}
		}
		else
		{
			if (adptr->itemstate == ALIVE)
			{
				ejectblokes = true;

				adptr->itemstate = DEAD;
				adptr->timer = 12000;

				itm = Three_Dee.NearestAliveThing(object_obj3d->ItemPtr);
				if (itm)
				{
					adptr->nearestuid = itm->uniqueID.count;
					
					placelist = new Coords3D[48];
					if (placelist)
						placelist[0] = itm->World;
				}
			}
		}

		if (ejectblokes)
		{
			if (itm && placelist)
			{
				ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
				animptr			adptrtmp = itm->Anim;
				ShapeNum		newshp;
				SLong			xpos,ypos,zpos;
				MinAnimData*	mad;

				if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
				{
					UByteP		instr_ptr = (UByteP )sdptr + sdptr->liveshpref;

					while (GetGroupElement(instr_ptr,newshp,xpos,ypos,zpos))
					{
						mad = (MinAnimData*) adptrtmp;
						if (mad->itemstate == ALIVE)
						{
							placelist[placecnt].X = xpos + itm->World.X;
							placelist[placecnt].Y = ypos + itm->World.Y;
							placelist[placecnt++].Z = zpos + itm->World.Z;
						}

						adptrtmp += SHAPE.GetElementAnimOffset(newshp);
					}
				}
				else
					placecnt = 1;
			}

			Trans_Obj.PointBlokes(object_obj3d->ItemPtr,BLOKE,object_obj3d->ItemPtr->World,12,placelist,placecnt);
		}

		if (placelist)
			delete []placelist;
	}
}

void shape::SetLauncherData(WeapAnimData* adptr, ShapeNum shpno)
{
}

void shape::imapsphere(	UWord vertex,
						UWord 	radius,	
						ImageMapNumber imapno,
						SWord	minx, SWord	miny,
						SWord	maxx, SWord	maxy,
						bool	ispivoted	)
{
	if (ispivoted)
	{
		static SWord myAngle=0;
		myAngle = -SWord(View_Point->roll);

		g_lpLib3d->DrawPivotedSphere(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),newco[vertex],radius,Angles(myAngle),minx,miny,maxx,maxy);
	}
	else
		g_lpLib3d->DrawSphere(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),newco[vertex],radius,ANGLES_0Deg,minx,miny,maxx,maxy);
}

void shape::imapsphereQuad(	UWord vertex,
							UWord 	radius,	
							ImageMapNumber imapno,
							SWord	minx, SWord	miny,
							SWord	maxx, SWord	maxy	)
{
}

void shape::imaptrailcyl(UWord   vertex1, UWord vertex2,
						ImageMapNumber imapno,
						SWord	minix, SWord	miniy,
						SWord	maxix, SWord	maxiy,
						UWord	width, UWord	height,
						UByte	divfactor,
						UByte	flagoffset,
						SWord	xoff0, SWord yoff0,
						SWord	xoff1, SWord yoff1)
{
}

void shape::plaintrailcyl(	UWord   vertex1,
							UWord	vertex2,
							SWord	col,
							SWord	xoff0, SWord yoff0,
							SWord	xoff1, SWord yoff1,
							SWord	fadedepth			)
{
}

void	shape::LineStream(	UWord	vertex0,
						 	UWord	vertex1,
						 	SWord	xoff0, SWord yoff0,
							SWord	xoff1, SWord yoff1,
							UWord	depth,
							SWord	StartRadius,
							SWord	EndRadius,
							MyGroundVectorPtr	WCylStartP,
							MyGroundVectorPtr	WCylEndP,
							SWord	col,
							SWord	transdepth	)
{
}

void shape::imapcylinder(	UWord   vertex1,
							UWord 	vertex2,
							SLong 	radius,
							ImageMapNumber imapno,
							UWord	minix, UWord	miniy,
							UWord	width, UWord	height,
							UWord	frameno,
							UWord	depth	)
{

	SWord	minx, miny, maxx, maxy;								
	ULong	thewidth, theheight;
 	Float	xoff, yoff;
  	SWord	angleofcylinder;									
 	SWord	sin_ang,cos_ang;
 	Bool	oldcross;
 	Float	opposite, adjacent;
 	ImageMapDescPtr imptr = Image_Map.GetImageMapPtr(imapno);
	SWord	stepx,stepy;
	SWord	nofx;


	minx = minix;		
	miny = miniy;

	if (frameno)										
	{													
		nofx = imptr->w / width;						
														
		stepy = frameno / nofx;							
		stepx = frameno - (stepy*nofx);					
														
		minx += stepx * width;							
		miny += stepy * height;							

		if (miny >= imptr->h)
			minx = miny = 0;
	}													
														
	maxx = minx + width-1;								
	maxy = miny + height;

	g_lpLib3d->DrawCylinder(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),newco[vertex1],newco[vertex2],radius,minx,miny,maxx,maxy);
 
}

void shape::omapcylinder(	UWord vertex,
							UWord depth,
							SLong radius,
							ImageMapNumber imapno,
							UWord	minix, UWord miniy,
							UWord	maxix, UWord maxiy,
							UWord	width, UWord height,
							UByte	divfactor,
							UByte	flagoffset)
{
}

void shape::SetPilotedAcAnim(AirStrucPtr pilotedac)
{
	int		count;

	PolyPitAnimData		*newanim = new PolyPitAnimData[1];
	AircraftAnimData	*oldanim = (AircraftAnimData* )pilotedac->Anim,
						*naa=newanim;

	animptr		thenewanim;

	*naa=*oldanim;

	thenewanim = pilotedac->Anim;
	thenewanim = (UByteP)newanim;

	newanim->detailmask = 0xFFFFFFFF;

	delete[] (UByteP)oldanim;

	pilotedac->Anim = thenewanim;
	pilotedac->Anim = (AnimSizeField)sizeof(PolyPitAnimData);
	pilotedac->Anim = (AnimFlagField) (1<<MINANIM)
									+ (1<<MOVEGUNANIM)
									+ (1<<AIRCRAFTANIM)
									+ (1<<POLYPITANIM);

	for (count=0; count < newanim->nolaunchers; count++)
		newanim->prevammo[count] = newanim->weaponlaunchers[count].LoadedStores;

	Trans_Obj.WeaponSearch(pilotedac);
};

void shape::DrawHitBox(Obj3DPtr obj3dptr,MATRIX_PTR matp)
{
 	if (!Three_Dee.shapecheat)
		return;

	SLong	dx,dy,dz;
	SLong	cx,cy,cz;

	ShapeDescPtr	sdp;

	DOSETCOLOUR256	idosetcolour256;
	DOPOINT			idopoint;
	DOLINE			idoline;

	UByte*			instp;

 	SLong		tmpscale=0;

	sdp = SHAPESTUFF.GetShapePtr((ShapeNum)obj3dptr->Shape);
  	switch(SHAPESTUFF.GetShapeScale(sdp))
  	{
  		case SHP_1CM:
  			tmpscale = 0;
  			break;
  
  		case SHP_4CM:
  			tmpscale = 2;
  			break;
  
  		case SHP_16CM:
  			tmpscale = 4;
  			break;
  	}

	cx = cy = cz = 0;

	dx = sdp->sx;
	dy = sdp->sy;
	dz = sdp->sz;

	if (sdp->CollisionOffset)
	{
		UWord	instruction;
		UByteP	instr_ptr = UByteP(sdp) + sdp->CollisionOffset;

		instruction = *instr_ptr;
		instr_ptr++;

		if (instruction == docollisionno)
		{
			DOCOLLISION_PTR	ptr = DOCOLLISION_PTR(instr_ptr);
			if (ptr->radius)
			{
				cx = ptr->xoff >> tmpscale;
				cy = ptr->yoff >> tmpscale;
				cz = ptr->zoff >> tmpscale;

				dx = ptr->sx;
				dy = ptr->sy;
				dz = ptr->sz;
			}
		}
	}

  	dx <<= (4-tmpscale);
  	dy <<= (4-tmpscale);
  	dz <<= (4-tmpscale);

	switch (Save_Data.targetsize)
	{
		case TS_LARGE:
			dx *= 48;
			dx >>= 4;
			dy *= 48;
			dy >>= 4;
			dz *= 48;
			dz >>= 4;
			break;
		case TS_MEDIUM:
			dx *= 32;
			dx >>= 4;
			dy *= 32;
			dy >>= 4;
			dz *= 32;
			dz >>= 4;
			break;
		case TS_SMALL:
			break;
	}

	if (	(	obj3dptr->ItemPtr
			 &&	!BoxCol::TargetAllowed(Persons2::PlayerSeenAC,obj3dptr->ItemPtr,0)	)
		||	(obj3dptr->AnimPtr.GetItemState() == DEAD)	)
		idosetcolour256.basecolour = 200;
	else
		idosetcolour256.basecolour = 254;

	idosetcolour256.spread = 1;
	idosetcolour256.imap = 0xFF;
	instp = (UByte*)&idosetcolour256;
	SHAPE.dosetcolour256(instp);

	DoPointStruc* dp=newco;
	dp->setPosition(-dx + cx,
					-dy + cy,
					-dz + cz	);

	dp++;
	dp->setPosition(-dx + cx,
					-dy + cy,
					dz + cz	);

	dp++;
	dp->setPosition(dx + cx,
					-dy + cy,
					dz + cz	);

	dp++;
	dp->setPosition(dx + cx,
					-dy + cy,
					-dz + cz	);

	dp++;
	dp->setPosition(-dx + cx,
					dy + cy,
					-dz + cz	);

	dp++;
	dp->setPosition(-dx + cx,
					dy + cy,
					dz + cz	);

	dp++;
	dp->setPosition(dx + cx,
					dy + cy,
					dz + cz	);

	dp++;
	dp->setPosition(dx + cx,
					dy + cy,
					-dz + cz	);

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[0],newco[1]);

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[1],newco[2]);

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[2],newco[3]);

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[3],newco[0]);

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[4],newco[5]);

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[5],newco[6]);

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[6],newco[7]);

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[7],newco[4]);

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[0],newco[4]);

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[1],newco[5]);

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[2],newco[6]);

	g_lpLib3d->DrawLine(HMATERIAL(shape::colour),newco[3],newco[7]);
}

SLong shape::Noise(SLong	wx, SLong	wy, SLong	wz)
{
	return RandTable[(RandTable[(RandTable[wx&0xFF]+wy)&0xFF]+wz)&0xFF];
}

void	shape::InitTrailFields(	UByteP		wptr,
								int			index,
								int			capacity,
								LnchrType	ltype		)
{
	if (wptr)			
	{
		WeapAnimData  *weapon = (WeapAnimData*) wptr;

		if (weapon->hdg==0)
		{
			weapon->LauncherType = ltype;
			weapon->LaunchTime = 0;
			weapon->hdg = index;
			weapon->pitch = capacity;
		}
	}
}

void	shape::WingSpanUp()
{
	WingSpan += 15;
	if (WingSpan > 4876)
		WingSpan = 4876;
}

void	shape::WingSpanDown()
{
	WingSpan -= 15;
	if (WingSpan < 609)		
		WingSpan = 609;
}

void	shape::GunRangeUp()
{
	RequiredRange += 100;
	if (RequiredRange > 50813)
		RequiredRange = 50813;
}

void	shape::GunRangeDown()
{
	RequiredRange -= 100;
	if (RequiredRange < 10000)
		RequiredRange = 10000;
}

Bool	shape::SampleDustPnt(	UByteP		smkinfo,
								SWord		&listindex,
								UByteP		instr_ptr,
								UWord		LifeTime,
								SLong		gheight,
								SWord		realpitch	)
{
	Bool	validpoint = TRUE;

	if (SamplePntTime)
	{
		DOLAUNCHER_PTR	ptr = (DOLAUNCHER_PTR) instr_ptr;
		TrailRecord*	trailptr = &traillist[listindex];
		SmokeTypeP		smkptr = (SmokeTypeP) smkinfo;
		SLong			xcoord = ptr->posx;
		SLong			ycoord = ptr->posy;
		SLong			zcoord = ptr->posz;
		SLong			lifetime;
		SLong			wx, wy, wz;
		SWord			index = listindex;
		MATRIX  		omat;										
		MATRIX_PTR		obj_matrix = &omat;							
		UWord			scaleback;
		SWord			sin_ang, cos_ang;
		SLong			hyp = 0;
		SLong			wwz;
		SLong			tailbit = zcoord << shapescale;
		SLong			tailfrac;
		ItemPtr			tmpitem;

		Math_Lib.high_sin_cos((Angles) realpitch,sin_ang,cos_ang);

		if (sin_ang)
			hyp = (gheight<<15) / sin_ang;

		tmpitem = new item;

		hyp -= tailbit;

		if (!LifeTime)											
			LifeTime = smkptr->LifeTime;						

		LifeTime = (LifeTime * -tailbit)/hyp;
		if (!LifeTime)
		{
			LifeTime = 10;
			hyp = -tailbit;
		}

		trailptr->SampleTime -= View_Point->DrawFrameTime();		
		if (trailptr->SampleTime < 0)							
			trailptr->SampleTime = smkptr->SampleTime;			
		else													
			validpoint = FALSE;									

		lifetime = LifeTime;							

 		if (trailptr->nextlist)
 		{
 			Coords3DList*	nextptr = traillist[trailptr->nextlist].thelist;
 			if (nextptr)
 			{
 				wx = nextptr->trailpoint.gx;
 				wy = nextptr->trailpoint.gy;
 				wz = nextptr->trailpoint.gz;

 				SHAPE.AddNewVapourPoint(trailptr,wx,wy,wz,lifetime,smkptr->FadeTime);
 				lifetime = trailptr->lifetime;
 			}

 			trailptr->nextlist = 0;
 		}

 		wx = xcoord << shapescale;
 		wy = ycoord << shapescale;
 		wz = -hyp;

		_matrix.generate2(	object_obj3d->AngH,
							object_obj3d->AngC,
							object_obj3d->AngR,
							obj_matrix);

		scaleback = _matrix.transform(obj_matrix,wx,wy,wz);
		wx >>= (16-scaleback);
		wy >>= (16-scaleback);
		wz >>= (16-scaleback);

		wx += trailptr->lastwx;
		wy += trailptr->lastwy;
		wz += trailptr->lastwz;

		tmpitem->World.X = wx;
		tmpitem->World.Y = wy;
		tmpitem->World.Z = wz;

		wy = Land_Scape.GetGroundLevel(tmpitem);
		if (wy <= trailptr->lastwy)
		{
			SHAPE.AddNewVapourPoint(trailptr,wx,wy,wz,lifetime,smkptr->FadeTime);
			if (trailptr->nopoints > 127)
			{
 				trailptr->bitshift = 0;
				listindex = 0;
				SHAPE.DetatchVapourStream(index,lifetime);
			}
		}

		delete tmpitem;
	}

	return(validpoint);
}

void	shape::InitUndercarriageAnim(AirStrucPtr	itm)
{
	if (itm->vel_)
		itm->fly.pModel->SetGearAnimPos(itm, ANIM_GEAR_UP);
	else
		itm->fly.pModel->SetGearAnimPos(itm, ANIM_GEAR_DOWN);
}

void	shape::RipStores(AirStrucPtr	ac)
{
	if(!Save_Data.flightdifficulty [FD_EXCESSIVEACCELDAMAGE])
		return;
	
	const FP MinGs = 5.0;
	const FP MaxGs = 8.0;

	if (ac->weap.FuelDumped == FALSE)
		if(ac->fly.pModel->Inst.I_NormalAcc > MinGs)
		{
			bool dodump = false;
			if(ac->fly.pModel->Inst.I_NormalAcc < MaxGs)
			{
				SLong gs = ((MaxGs - ac->fly.pModel->Inst.I_NormalAcc) * 65535.0) / (MaxGs - MinGs) + 1.0;
				gs = (100 * 65535) / gs;
				UWord chance = Math_Lib.rnd();
				if (chance < gs)
					dodump = true;
			}
			else
				dodump = true;

			if (dodump)
			{
				WorldStuff*	world = mobileitem::currworld;
				Trans_Obj.DumpFuel(ac,*world,TRUE);
			}
		}
}

Bool	shape::AnimMap(	animptr&	adptr,
						SWord	imap,
						SWord	animflag,
						SWord	animscale,
						SWord	&minx,
						SWord	&miny,
						SWord	width,
						SWord	height)
{
	Bool	retval = FALSE;
	if (animflag)
	{
		SWord			frameno;
		SWord			nofx,stepy,stepx;
		ImageMapDescPtr imptr = Image_Map.GetImageMapPtr((ImageMapNumber )imap);

		frameno = adptr[animflag]/animscale;

		nofx = imptr->w / width;						
		if (nofx)
		{
	 		stepy = frameno / nofx;					
			stepx = frameno - (stepy*nofx);		
												
			minx += stepx * width;					
			miny += stepy * height;
			if (miny >= imptr->h)
				minx = miny = 0;
		}
	}

	return(retval);
}

void	shape::GetRadarItem(ItemPtr	itm, SLong	range)
{
	if ((range > 100) && (range < radarRange))
	{
		FPMATRIX_PTR	matp = &radarMatrix;
		IFShare			wx, wy, wz;
		SLong			wxx,wyy,wzz;
		SLong			viewz;
		SLong			temp;

		wx.i = itm->World.X - viewer_x;
		wy.i = itm->World.Y - viewer_y;
		wz.i = itm->World.Z - viewer_z;

		_matrix.transform(matp,wx,wy,wz);

		wzz = SLong(wz.f);
		if (wzz > 0)
		{
			wxx = SLong(wx.f);
			wyy = SLong(wy.f);

			viewz = wzz;
			temp = (wxx<0?-wxx:wxx);
			if (temp<=viewz)
			{
				temp = (wyy<0?-wyy:wyy);
				if (temp <= viewz)
				{
					radarTmpItm = itm;
					radarRange = range;
				}
			}
		}
	}
}

void	shape::CalcRadarRange(AirStrucPtr	me)
{
	bool fixsight;
	if ((me->weap.weapontype & LT_MASK) == LT_BULLET)
		fixsight = false;
	else
		fixsight = true;
	me->fly.pModel->RememberForGunSight(fixsight,me);

	GunSightPos.X = me->World.X;
	GunSightPos.Y = me->World.Y;
	GunSightPos.Z = me->World.Z;

	GunSightHdg = me->hdg;
	GunSightPitch = me->pitch;
	GunSightRoll = me->roll;
}

void	shape::ClearRadar()
{
	RadarItemPtr = NULL;
	ResetRadar(NULL,0,0,0);
	radarTimer = -1;
}

void	shape::AddSmokeCloud(TrailRecord* trailptr, ShapeNum	cloudshape, int index)
{
}

void	shape::DefaultAnimData(itemptr itm, animptr&	adptr, Bool isReplay)
{
	ShapeDescPtr	sdptr;
	UByteP			instr_ptr;
	Bool			haslaunchers = FALSE;

	sdptr = SHAPESTUFF.GetShapePtr(itm->shape);

	animptr	animdataptr = adptr;

	globinitairitem = NULL;
	globinititem = itm;

	if ((itm->Status.size == AirStrucSize) && (isReplay == FALSE))
	{
		AirStrucPtr	asptr = (AirStrucPtr) itm;

		asptr->weap.Weapons = AnimWeaponPack;

		asptr->weap.shpweapindex = 0;

		asptr->weap.left.reloadmass = 0;
		asptr->weap.left.reloaddrag = 0;
		asptr->weap.left.mass = 0;
		asptr->weap.left.drag = 0;

		asptr->weap.centre.reloadmass = 0;
		asptr->weap.centre.reloaddrag = 0;
		asptr->weap.centre.mass = 0;
		asptr->weap.centre.drag = 0;

		asptr->weap.right.reloadmass = 0;
		asptr->weap.right.reloaddrag = 0;
		asptr->weap.right.mass = 0;
		asptr->weap.right.drag = 0;

		asptr->weap.UseIntFuel = TRUE;
		asptr->weap.FuelDumped = TRUE;
		asptr->weap.weapforce = 0;
		asptr->weap.Ejected = FALSE;
		asptr->weap.StoresDumped = TRUE;

		asptr->lasthitter.count = (UniqueID)0;

		globinitairitem = asptr;
		globinitairitem->weap.weapontype = LT_CONTACT;
	}


	switch (SHAPESTUFF.GetShapeScale(sdptr))
	{
		case SHP_GRP:
		{
			SLong		tmp;
			ShapeNum	newshp;
			SLong		gindex = 0;

			instr_ptr = (UByteP )sdptr + sdptr->liveshpref;

			while (GetGroupElement(instr_ptr,newshp,tmp,tmp,tmp))
			{
				if (GetNumberOfLaunchers(newshp) > 0)
					haslaunchers = TRUE;

				InitItemAnim(animdataptr,newshp,gindex);
				animdataptr[0] = 0x80;
				animdataptr += 1;
				gindex++;
			}

			sdptr->Type.haslaunchers = haslaunchers;

			break;
		}
		case SHP_1CM:
		case SHP_4CM:
		case SHP_16CM:

			InitItemAnim(animdataptr,itm->shape);
			break;
	}

	if (globinitairitem && globinitairitem->weap.weapontype >= LT_BOMB)
		globinitairitem->weap.weapontype = LT_BULLET_REAR;
}

int	shape::ScanAnimData(itemptr	itm)
{
	int	ChangeCnt = 0;

	SLong	animdatasize = GetAnimDataSize(itm->shape);
	if (itm->Anim != NULL)
	{
		UByteP	adptr2 = new UByte[animdatasize];
		if (adptr2)
		{
			UByteP	adptr = &itm->Anim[0];
			UByte	oldval, newval;
			UWord	newoffset = 0;
			UWord	oldoffset = 0;
			UByteP	temp;
			animptr newanimdata = itm->Anim;
			int		animcnt;

			temp=adptr2;
			newanimdata = adptr2;

			memset(adptr2,0,animdatasize);
			if (itm->Status.size == AIRSTRUCSIZE)
				AnimWeaponPack = ((AirStrucPtr)itm)->weap.Weapons;
			else
				AnimWeaponPack = 0;

			DefaultAnimData(itm,newanimdata,TRUE);

#ifndef NDEBUG
			int mycount=0;
#endif

			for (animcnt = 0; animcnt < animdatasize; animcnt++)
			{
				oldval = *adptr2;
				newval = *adptr;

				if (newval != oldval)
				{
					AnimDeltaList[ChangeCnt].deltaoffset = newoffset - oldoffset;
					AnimDeltaList[ChangeCnt++].newbyte = newval;

					oldoffset = newoffset;

#ifndef NDEBUG
					if (_DPlay.Implemented && _DPlay.GameType<DPlay::COMMSQUICKMISSION)
					{
						mycount+=AnimDeltaList[ChangeCnt-1].deltaoffset;
						if (mycount>animdatasize)
							INT3;
					}
#endif
				}

				newoffset++;

				adptr2++;
				adptr++;

			}

			adptr2=temp;
			delete[]adptr2;
		}
	}

	return(ChangeCnt);
}

void	shape::PatchAnimData(itemptr	itm, int count)
{
	int	ChangeCnt = 0;

	SLong	animdatasize = GetAnimDataSize(itm->shape);
	if (itm->Anim != NULL)
	{
		animptr	adptr = itm->Anim;
		UByte	newval;
		UWord	newoffset = 0;

		ChangeCnt = 0;
		newoffset = 0;

		do
		{
			newoffset += AnimDeltaList[ChangeCnt].deltaoffset;
			newval = AnimDeltaList[ChangeCnt++].newbyte;

			if (newoffset < animdatasize)
				adptr[newoffset] = newval;
			else
			{
#ifndef NDEBUG
				_Error.EmitSysErr(__FILE__": Playback anim data wrong size!");
#endif
				break;
			}

		}while (ChangeCnt < count);
	}
}

void	shape::LogCollision(	ItemPtr		itm,
								ItemPtr		killer,
								ShapeNum	shapehit,
								UByteP		instr_ptr,
								SLong		grpel,
								int			coltype,
								int			colstrength,
								UByte		send		)
{
	if (ColLogCnt < MaxColLogs)
	{
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(shapehit);
		UByteP			inst_base = (UByteP )sdptr + sdptr->CollisionOffset;

		ColLog[ColLogCnt].theShooter = killer;
		ColLog[ColLogCnt].item = itm;
		ColLog[ColLogCnt].shapehit = shapehit;
		ColLog[ColLogCnt].coloffset = instr_ptr - inst_base;
		ColLog[ColLogCnt].grpel = grpel + 1;
		ColLog[ColLogCnt].coltype = coltype;
		ColLog[ColLogCnt].send=send;
		ColLog[ColLogCnt++].colstrength = colstrength;
	}
}

void	shape::FixUpColLog()
{
	ShapeDescPtr	sdptr;
	UByteP			inst_col;
	int				index = 0;
	Bool			go=TRUE;
	UByteP			instr_ptr;
	Bool			oldcolon = CollisionOn;
	UWord			instruction;
	UWord			Hit_Offset;
	Bool			oldFixUpState = FixUpCollision;

	while (index < ColLogCnt)
	{
		sdptr = SHAPESTUFF.GetShapePtr((ShapeNum)ColLog[index].shapehit);
 
		instr_ptr = (UByteP )sdptr + sdptr->CollisionOffset;
		inst_col = instr_ptr + ColLog[index].coloffset;
		CollisionOn = FALSE;
		FixUpCollision = TRUE;
		CollisionCnt = 0;
		Hit_Offset = 0;

		while (go)
		{
			instruction = (UWord) *instr_ptr;
			instr_ptr ++;

			if ((instr_ptr == inst_col) || (instr_ptr > inst_col))
				break;

			(*InterpTable[instruction]) (instr_ptr);
		}

		if (ColLog[index].grpel == 0)
			Hit_Offset = CollisionCnt;
		else
		{
 			Hit_Offset = CollisionCnt << 6;
 			Hit_Offset |= (ColLog[index].grpel-1);
		}

		if (ColLog[index].send)
		{

			_DPlay.NewCollision2(ColLog[index].item->uniqueID.count,
								Hit_Offset,
								ColLog[index].coltype,
								ColLog[index].colstrength,
								ColLog[index].theShooter->uniqueID.count);

			if (ColLog[index].send==2)
			{

				if (ColLog[index].theShooter)
				{
					if (ColLog[index].theShooter->uniqueID.commsmove)
					{

						_DPlay.NewKillLauncher(ColLog[index].theShooter->uniqueID.count);
					}
				}
			}

		}

		index++;
	}

	FixUpCollision = oldFixUpState;
	CollisionOn = oldcolon;
	ColLogCnt = 0;
}

void	shape::AddToCollisionList(	SLong	uniqueid,
									SLong	element,
									SLong	hittype,
									SLong	hitstrength)
{
	ItemPtr	itm = (ItemPtr)Persons2::ConvertPtrUID(UniqueID(uniqueid));

	if (ColLogCnt < MaxColLogs)
	{
		SLong	grpel, hitel;
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
		if (SHAPESTUFF.GetShapeScale(sdptr)==SHP_GRP)
		{
			grpel = element & 63;
			hitel = (element >> 6) & 7;
		}
		else
		{
			grpel = -1;
			hitel = element;
		}

		ColLog[ColLogCnt].send=0;
		ColLog[ColLogCnt].item = itm;
		ColLog[ColLogCnt].coloffset = hitel;
		ColLog[ColLogCnt].grpel = grpel;
		ColLog[ColLogCnt].coltype = hittype;
		ColLog[ColLogCnt].colstrength = hitstrength;
		ColLog[ColLogCnt].shapehit=0;
		ColLog[ColLogCnt].theShooter=BoxCol::Col_Shooter;

		ColLogCnt++;

		CollisionPlayback();
	}
}

void	shape::CollisionPlayback()
{
	if (ColLogCnt)
	{
		UByteP			instr_ptr;
		UWord			instruction;
		Obj3D			tmpobj3d;
		ShapeDescPtr	sdptr;
		int				index = 0;
		Bool			go=TRUE;
		Bool			oldcolon = CollisionOn;
		ItemPtr			itm;
		Bool			isDifferent;
		SWord			new_damage_GrpElmt;
		UWord			new_damage_Shape;
		Coords3D		colpos_impact;
		Coords3D		colpos_hititem;
		Coords3D		colpos_hitgrp;
		SLong			last_vdeltax, last_vdeltay, last_vdeltaz;
		SLong			vdeltax, vdeltay, vdeltaz;
		SWord			sin_ang, cos_ang;
		ANGLES			theHdg, thePitch;
		SLong			theDist;
		SLong			dy=0,dh=0,dx=0,dz=0;
		bool			isRotated;
		ItemPtr			lastItem = NULL;
		MATRIX   		omat;						
		MATRIX_PTR		obj_matrix = &omat;
		mobileitem*		tmpitm;
		SLong			scaleback;
		Coords3D*		posptr = &lastColBox.pos;

		last_vdeltax = 0;
		last_vdeltay = 0;
		last_vdeltaz = 0;

		HitThisOffset = 0;
		DamageNow = TRUE;										
		CollisionCnt = 0;

		damage_Scale = 2;	
		
		bool	oldState = BoxCol::SetTestState(true);

		while (index < ColLogCnt)
		{
#ifdef	_REPLAYCOL_
			::AfxTrace("R!\n");
#endif
			itm = ColLog[index].item;
			new_damage_Shape = itm->shape;
			new_damage_GrpElmt = ColLog[index].grpel;
 			sdptr = SHAPESTUFF.GetShapePtr(new_damage_Shape);
			damage_Sdptr = (UByteP) sdptr;
			damage_AnimPtr = itm->Anim;

			BoxCol::Col_Shooter = ColLog[index].theShooter;

			colpos_hitgrp = itm->World;
			colpos_hititem = itm->World;
			colpos_impact = itm->World;

			posptr->X = 0;
			posptr->Y = 0;
			posptr->Z = 0;
			lastColBox.radius = sdptr->Size << 4;

			isRotated = true;

			if (new_damage_GrpElmt != -1)
			{
				UByteP	instr_ptr2 = (UByteP) damage_Sdptr + sdptr->liveshpref;
				UByte	groupel = -1;
				UByteP	Col_GroupPrev = NULL;
				UByteP	Col_GroupNext = NULL;
				animptr	Col_AnimPrevPtr;
				animptr	Col_AnimNextPtr = damage_AnimPtr;
				animptr	Col_TokenDepAnim;
				SLong	tmpx,tmpy,tmpz;

				forever
				{
					instruction = *instr_ptr2;

					instr_ptr2++;

					if (instruction == dogroupno)
					{
						DOGROUP_PTR	gptr = (DOGROUP_PTR) instr_ptr2;
						
						new_damage_Shape = gptr->shapenum;
						tmpx = gptr->xoffset;
						tmpy = gptr->yoffset;
						tmpz = gptr->zoffset;
						
						groupel++;

						instr_ptr2 += sizeof(DOGROUP);	

						damage_AnimPtr = Col_AnimNextPtr;

						if (groupel == new_damage_GrpElmt)
						{
							sdptr = SHAPESTUFF.GetShapePtr(new_damage_Shape);

							lastColBox.radius = sdptr->Size << 4;

							Col_AnimNextPtr += GetElementAnimOffset((ShapeNum)new_damage_Shape);

							instruction = *((UByteP)instr_ptr2);
							if (instruction == dogroupno)
								Col_GroupNext = (UByteP)instr_ptr2+1;
							else
								Col_GroupNext = NULL;

							colpos_hitgrp.X = colpos_hititem.X + tmpx;
							colpos_hitgrp.Y = colpos_hititem.Y + tmpy;
							colpos_hitgrp.Z = colpos_hititem.Z + tmpz;

							colpos_impact = colpos_hitgrp;

							SetGroupDamage(new_damage_GrpElmt,Col_GroupPrev,Col_GroupNext,Col_AnimPrevPtr,Col_AnimNextPtr,Col_TokenDepAnim);
							break;
						}
						else
						{
							Col_GroupPrev = instr_ptr2;

							Col_AnimPrevPtr = Col_AnimNextPtr;
							Col_AnimNextPtr += GetElementAnimOffset((ShapeNum)new_damage_Shape);
						}
					}
					else
						break;
				}
			}
			else
			{
				if (	((ColLog[index].coltype & FORCE_SET)==0)
					&&	(itm->Status.size >= MOBILESIZE)	)
				{
					isRotated = true;
					if (lastItem != itm)
					{
						tmpitm = MobileItemPtr(itm);

						_matrix.generate2(tmpitm->hdg,tmpitm->pitch,tmpitm->roll,obj_matrix);
					}
				}
			}

			lastItem = itm;

 			instr_ptr = (UByteP )sdptr + sdptr->CollisionOffset;

			collisionDepth = 0;
			CollisionOn = FALSE;
			CollisionCnt = 0;
			Bool	oldFixUpState = FixUpCollision;
			
			FixUpCollision = TRUE;
			isDifferent = FALSE;

			damage_ItemPtr = itm;
			damage_GrpElmt = new_damage_GrpElmt;
			damage_Shape = (ShapeNum)new_damage_Shape;

			Squad_Diary.SetAC(damage_ItemPtr,damage_AnimPtr);

			while (go)
			{
				instruction = (UWord) *instr_ptr;
				instr_ptr ++;

				if (CollisionCnt == ColLog[index].coloffset)
				{
					CollisionCnt = -1;
					CollisionOn = TRUE;
					collisionDepth++;

					if (ColLog[index].coltype & FORCE_SET)
					{
						damage_ItemState = BoxCol::HitterStrength = (ColLog[index].colstrength*BS_DEAD)/FORCE_MAX;
						BoxCol::HitterDamageType = ColLog[index].coltype - FORCE_SET;
						HitThisOffset = 1;
					}
					else
					{
						HitThisOffset = 0;
						BoxCol::HitterStrength = ColLog[index].colstrength;
						BoxCol::HitterDamageType = ColLog[index].coltype;

						if (isRotated)
						{
							isRotated = false;

							scaleback = _matrix.transform(obj_matrix,posptr->X,posptr->Y,posptr->Z);

 							posptr->X >>= (16-scaleback);
 							posptr->Y >>= (16-scaleback);
 							posptr->Z >>= (16-scaleback);
						}
					}

					colpos_impact.X += posptr->X;
					colpos_impact.Y += posptr->Y;
					colpos_impact.Z += posptr->Z;

					vdeltax = colpos_impact.X - View_Point->World.X;
					vdeltay = colpos_impact.Y - View_Point->World.Y;
					vdeltaz = colpos_impact.Z - View_Point->World.Z;

					if (	(vdeltax != last_vdeltax)
						||	(vdeltay != last_vdeltay)
						||	(vdeltaz != last_vdeltaz)	)
					{
						Math_Lib.Intercept(vdeltax,vdeltay,vdeltaz,theDist,theHdg,thePitch);
						theDist = lastColBox.radius + 50;

						Math_Lib.high_sin_cos(thePitch,sin_ang,cos_ang);

						dy = (sin_ang * theDist)/ANGLES_FRACT;
						dh = (cos_ang * theDist)/ANGLES_FRACT;

						Math_Lib.high_sin_cos(theHdg,sin_ang,cos_ang);

						dx = (sin_ang * dh)/ANGLES_FRACT;
						dz = (cos_ang * dh)/ANGLES_FRACT;
					}

					last_vdeltax = vdeltax;
					last_vdeltay = vdeltay;
					last_vdeltaz = vdeltaz;

					BoxCol::colpos_impact.X = colpos_impact.X - dx;
					BoxCol::colpos_impact.Y = colpos_impact.Y - dy;
					BoxCol::colpos_impact.Z = colpos_impact.Z - dz;

					BoxCol::colpos_hititem = colpos_hititem;
					BoxCol::colpos_hitgrp = colpos_hitgrp;
				}

				if (	((instruction == doretno) && collisionDepth)
					||	(instruction==doendno))
					break;

				(*InterpTable[instruction]) (instr_ptr);
			}

			Squad_Diary.UpdateACDamage();

			index++;
			FixUpCollision = oldFixUpState;

			BoxCol::ProcessEffectQueue(itm);
		}

		BoxCol::SetTestState(oldState);

		ColLogCnt = 0;
		CollisionOn = oldcolon;
	}
}

void	shape::AddToTree(int	vertex)
{
}

void	shape::RecurseTree(SphTreeTypeP 	TreeRoot)
{
}

SLong	shape::EmptyTree()
{

	return 0;
}

void	shape::SetCloudFade()
{
}

void	shape::InitCloudFade()
{
	DrawnClouds = FALSE;
	DoWhiteFade = 0;
}

#if BOB_LINUX
#include "BALLIST.H"
void bob_bulletdrag_selftest()
{	static const int idx[BR_COUNT] = { 0, 1, 2, 3 };
	for (int ft = 2; ft <= 5; ft += 3)
	for (int r = 0; r < BR_COUNT; r++)
	{	const long mv = (long) launcherdata[idx[r]].muzlvel;
		long vx = mv, vy = 0, vz = 0; double s = 0, t = 0; int mark = 0;
		fprintf(stderr, "[bdrag] %-12s muzzle %.0f m/s BC %.3f frame %d cs:", bob_round_name(r), mv * 1e-4, bob_round_bc(r), ft);
		while (mark < 3 && t < 5.0)
		{	bob_drag_apply(r, vx, vy, vz, 0.0, ft);
			const double v = vx * 1e-4, ds = v * ft * 0.01;
			if (s + ds >= 200.0 * (mark + 1))
			{	const double f = (200.0 * (mark + 1) - s) / ds;
				fprintf(stderr, "  %d m: v=%.0f t=%.3f", 200 * (mark + 1), v, t + f * ft * 0.01); mark++; }
			s += ds; t += ft * 0.01; }
		fprintf(stderr, "\n"); } }
#endif
UWord	shape::GetMuzzleIndex(LnchrType	launcher)
{
	UWord	cnt = 0;
	UWord	retval = 0;

	while (launcherdata[cnt].lnchrtype != LT_CONTACT)
	{
		if (launcherdata[cnt].lnchrtype == launcher)
		{
			retval = cnt;
			if (retval > MaxMuzzles)
				MaxMuzzles = retval;

			break;
		}

		cnt++;
	}

	return(retval);
}

WeapAnimData* shape::DirectWeaponLauncher(	itemptr	itm,
											UByte	index,
											UWord&	theShape,
											SLong&	xpos,
											SLong&	ypos,
											SLong&	zpos,
											ULong&	MuzzleVel,
											UWord&	MuzzleDelay,
											UByte&  ltype	)
{
	ShapeDescPtr		sdptr;
	DOLAUNCHER_PTR		thislaunch = NULL;
	animptr				animdataptr;
	UByteP				instr_ptr;
	ShapeNum			shape;
	WeapAnimData*		weapon=NULL;
	MoveGunAnimData*	aptr;
	UByte				thisscale = 0;
	SLong				muzindex;
	SLong				shapeIndex = index;

	shape= itm->shape;

	animdataptr = itm->Anim;

	ltype = LT_BULLET;
	theShape = (UWord) BULLET;

	aptr = (MoveGunAnimData*) animdataptr;
	sdptr = SHAPESTUFF.GetShapePtr(shape);

	if ((index >= 0) && (index < aptr->nolaunchers))
	{
		switch(SHAPESTUFF.GetShapeScale(sdptr))
		{
			case SHP_1CM:
				thisscale = 0;
				break;												
			case SHP_4CM:
				thisscale = 2;										
				break;												
			case SHP_16CM:
				thisscale = 4;										
				break;
		}
		DOLAUNCHER	fiddledlauncher;

		weapon = &aptr->weaponlaunchers[index];
		if (weapon)
		{
			shapeIndex = weapon->launcherIndex;
			if (weapon->stationshape)
			{
				thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(shape,shapeIndex);
				if (thislaunch)
				{
					DOLAUNCHER_PTR	thislaunch2;

					index = weapon->Stores - weapon->LoadedStores;
					thislaunch2 = (DOLAUNCHER_PTR) GetLauncherPos(ShapeNum(weapon->stationshape),index);
					if (thislaunch2)
					{
						fiddledlauncher = *thislaunch;
						fiddledlauncher.posx += thislaunch2->posx;
						fiddledlauncher.posy += thislaunch2->posy;
						fiddledlauncher.posz += thislaunch2->posz;
						thislaunch = &fiddledlauncher;
					}
				}
			}
			else
				thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(shape,shapeIndex);
		}
		else
			thislaunch = NULL;

		if (thislaunch)
		{
			SLong	noGuns = thislaunch->noChildren;
			SLong	gunno = weapon->currGun;

			if (	(thislaunch->lnchrtype < LT_CONTACT)
				||	(thislaunch->lnchrtype > CT_DUMMY)	)
			{
				if (weapon == NULL)
					_Error.EmitSysErr(__FILE__":Weapon launcher index out of range!");
			}

			ltype = weapon->LauncherType;

			if (noGuns && gunno)
			{
				if (gunno > noGuns)
					weapon->currGun = 0;
				else
					thislaunch = (DOLAUNCHER_PTR) ((UByteP)thislaunch + ((1+sizeof(DOLAUNCHER))*gunno));
			}

			muzindex = weapon->LaunchTime & 0x00FF;
			if (muzindex > MaxMuzzles)
				muzindex = 0;

			MuzzleVel = launcherdata[muzindex].muzlvel;
			MuzzleDelay = launcherdata[muzindex].firingdelay;

			theShape = UWord(launcherdata[muzindex].theShape);
		}
	}

 	LauncherToWorld(itm,(UByteP) thislaunch,thisscale,xpos,ypos,zpos,NULL);

	return(weapon);
}

Bool	shape::ResetAnimData_NewShape(ItemPtr	itm,ShapeNum	newshape,UByte  weappack,bool sendPacket)
{
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
	Bool	valid = FALSE;
	SLong	animdatasize;
	
	sdptr = SHAPESTUFF.GetShapePtr(newshape);

	if (itm!=Persons2::PlayerSeenAC)
		sendPacket=0;

	SLong olddatasize = GetAnimDataSize(itm->shape);
	animdatasize = GetAnimDataSize(newshape);
	if (olddatasize == animdatasize)
	{
		if (sendPacket && (_Replay.Record || _DPlay.Implemented))
		{
			_DPlay.NewShapePacket(itm->uniqueID.count,newshape);
		}
		else if (sendPacket && _Replay.Playback)
		{
		}
		else
		{
			animdatasize = GetAnimDataSize(newshape);
			UByteP		adptr = (UByteP) &itm->Anim[0];

			memset(adptr,0,animdatasize);

			itm->shape = newshape;

			AnimWeaponPack = weappack;

			DefaultAnimData(itm,itm->Anim,TRUE);
		}

		valid = TRUE;
	}

	return(valid);
}

void	shape::KillGear(ItemPtr	itm)
{
	if (itm->Status.size == AIRSTRUCSIZE)
	{
		AirStrucPtr	ac = (AirStrucPtr) itm;
		ac->fly.pModel->SetGearAnimPos(ac,ANIM_GEAR_AUTO,TRUE);
	}
}

void	shape::SetGroupDamage(	SLong	element,
								UByteP	gp,
								UByteP	gn,
								animptr	&gpa,
								animptr	&gna,
								animptr &tkndp	)
{
	damage_GrpElmt = element;					
	damage_GrpAnimPrev = gpa;					
	damage_GrpAnimNext = gna;
		damage_GrpPrev = gp;

		damage_GrpNext = gn;

	damage_GrpTokenDep = tkndp;
}

void	shape::FixUpGroupCol()
{
}

void ppTan(ANGLES ang,Float& tanAng)
{
	int iang=ang;
#if defined(BOB_LINUX)
	double angle = (double)(iang & 0x0000FFFF) * 3.14159265358979323846 / 32768.0;
	tanAng = (Float)tan(angle);
#else
	_asm
	{
	mov eax,iang;
	mov edx,tanAng;
	and eax,0x0000FFFF;
	fldpi;
	push eax;
	fild dword ptr ss:[esp];
	fmulp st(1),st;
	mov dword ptr ss:[esp],32768;
	fild dword ptr ss:[esp];
	fdivp st(1),st;
	fsincos;
	fdivp st(1),st;
	fstp qword ptr ds:[edx];
	add esp,4;
	}
#endif
}

void	shape::SetDistScale()
{

	Float	FoV;
	Float	aspectRatio;

	Angles viewConeAngle=Angles(UWord(Save_Data.fieldOfView)>>1);
	ppTan(viewConeAngle,FoV);

	View_Point->perspective_FoV = DistScale = FoV;

	ROWANSURFACEDESC	sdesc;
	sdesc.dwSize = sizeof(ROWANSURFACEDESC);
	if (g_lpLib3d->GetSurfaceDesc(&sdesc) == S_OK)
	{
		View_Point->perspective_Width = sdesc.dwWidth;
		DistScale *= Float(640)/Float(sdesc.dwWidth);

		DistScale *= 6.0 / (3.0 + Save_Data.contourDetail);

		aspectRatio = Float(sdesc.dwHeight)/Float(sdesc.dwWidth);
		aspectRatio *= FoV;

		SphereXScale=1./FoV;
		SphereYScale=1./aspectRatio;
	}
}

void	shape::ResetRadar(AirStrucPtr	eye, SLong vx, SLong vy, SLong vz)
{
	FPMATRIX_PTR	matp = &radarMatrix;

	if (eye)
		_matrix.GenerateRadar(eye->hdg,eye->pitch,eye->roll,matp);

	viewer_x = vx;
	viewer_y = vy;
	viewer_z = vz;
	
	radarRange = RANGE_RADAR;
 	radarTmpItm = NULL;
}

Bool	shape::SampleTrailList()
{
	SLong			index;
	ReplaySmkStruc	replaysmk;
	SLong			smkindex;

	ULong reallist=0;

	if (MAX_VAPOURS>32)
		_Error.SayAndQuit("MAX_VAPOURS>32");

	for (index=1; index < MAX_VAPOURS; index++)
	{
		if (traillist[index].thelist || traillist[index].beendrawn)
		{
			reallist|=1<<index;
		}
	}

	if (!_Replay.StoreSmkIndexData(reallist))
		return FALSE;

	for (index=1; index < MAX_VAPOURS; index++)
	{
		if (traillist[index].thelist || traillist[index].beendrawn)
		{
			if (traillist[index].SmkDescPtr)
			{
				smkindex = ((UByteP)(traillist[index].SmkDescPtr) - (UByteP)&SmokeTrlList[0]);
				smkindex /= sizeof(SmokeType);
			}
			else
				smkindex = -1;

			replaysmk.lifetime = traillist[index].lifetime;
			replaysmk.lastwx = traillist[index].lastwx;
			replaysmk.lastwy = traillist[index].lastwy;
			replaysmk.lastwz = traillist[index].lastwz;
			replaysmk.nextlist= traillist[index].nextlist;
			replaysmk.beendrawn= traillist[index].beendrawn;
			replaysmk.cloudlaunched= traillist[index].cloudlaunched;
			replaysmk.LaunchCountdown= traillist[index].LaunchCountdown;
			replaysmk.SampleTime= traillist[index].SampleTime;
			replaysmk.smkindex = smkindex;
			replaysmk.nopoints = traillist[index].nopoints;
			replaysmk.transient = traillist[index].transient;
			replaysmk.currTime = traillist[index].currTime;
							  	
			if (!_Replay.StoreSmkData(&replaysmk,(UByteP)traillist[index].thelist))
				return FALSE;

		}
	}

	UByte	smltrailtot = Trans_Obj.StaticTrailCnt;
	if (!_Replay.ReplayWrite(&smltrailtot,sizeof(smltrailtot)))
		return FALSE;

	ReplaySmlSmkStruc	replaysmlsmk;
	SmokeTrailAnimData*	adptr;
	for (index = 0; index < MaxTrails; index++)
	{
		if (Trans_Obj.StaticTrailList[index].item)
		{
			adptr = (SmokeTrailAnimData*) Trans_Obj.StaticTrailList[index].item->Anim;

			if (Trans_Obj.StaticTrailList[index].item->Launcher)
			{
				replaysmlsmk.uniqueid = Trans_Obj.StaticTrailList[index].item->Launcher->uniqueID.count;

#ifndef NDEBUG
				if (!(Persons2::ConvertPtrUID((UniqueID)(replaysmlsmk.uniqueid))))
					INT3;
#endif
			}
			else
			{
				replaysmlsmk.uniqueid = Persons2::PlayerSeenAC->uniqueID.count;
			}

			replaysmlsmk.lifetime = adptr->lifetime;
			replaysmlsmk.nopoints = adptr->nopoints;
			replaysmlsmk.smkindex = adptr->SmkDescIndex;
			replaysmlsmk.currTime = adptr->currTime;

			if (!_Replay.StoreSmlSmkData(&replaysmlsmk,PORT_H2P(UByteP, adptr->thelist)))
				return FALSE;
		}
	}

	return TRUE;
}

Bool	shape::GetSmokeTrailList(Bool dummy)
{
	ULong bigindex;
	ReplaySmkStruc	replaysmk;
	SLong index;
	UByteP	listptr;

	if (!_Replay.LoadSmkIndexData(bigindex))
		return FALSE;

	for (index=1; index < MAX_VAPOURS; index++)
	{
		if (bigindex&(1<<index))
		{
			listptr = NULL;
			if (!_Replay.LoadSmkData(&replaysmk,dummy,listptr))
				return FALSE;

			if (!dummy)
			{
				SLong	smkindex = replaysmk.smkindex;

				traillist[index].lifetime =	replaysmk.lifetime;
				traillist[index].lastwx	= replaysmk.lastwx;
				traillist[index].lastwy	= replaysmk.lastwy;
				traillist[index].lastwz	= replaysmk.lastwz;
				traillist[index].nextlist = replaysmk.nextlist;
				traillist[index].beendrawn = replaysmk.beendrawn;
				traillist[index].cloudlaunched = (Bool)replaysmk.cloudlaunched;
				traillist[index].LaunchCountdown = replaysmk.LaunchCountdown;
				traillist[index].SampleTime	= replaysmk.SampleTime;
				if (smkindex > -1)
					traillist[index].SmkDescPtr = (UByteP)&SmokeTrlList[smkindex];
				else
					traillist[index].SmkDescPtr = NULL;

				traillist[index].thelist = (Coords3DList*)listptr;
				traillist[index].nopoints = replaysmk.nopoints;
				traillist[index].nextlist = 0;
				traillist[index].transient = replaysmk.transient;
				traillist[index].currTime = replaysmk.currTime;
			}
		}
		else
		{
			if (!dummy)
			{

			}
		}
	}

	UByte	smltrailtot;
	if (!_Replay.SmokeRead(&smltrailtot,sizeof(smltrailtot)))
		return FALSE;

	ReplaySmlSmkStruc	replaysmlsmk;
	Coords3D	centrepos;
	for (index = 0; index < smltrailtot; index++)
	{
		listptr = NULL;								
		if (_Replay.LoadSmlSmkData(&replaysmlsmk,dummy,listptr,centrepos))
		{
			if (!dummy)
				Trans_Obj.LaunchReplayTrail(centrepos,(UByteP)&replaysmlsmk,listptr);
		}
		else
			return FALSE;
	}

	return TRUE;
}

void	shape::DeleteAllSmokeTrails()
{
	SLong	i;

	GenerateProbeTrails();

	for (i=0; i < REAL_MAX_VAPOURS; i++)
	{

		traillist[i].FakePointPtr->Wipe();
		traillist[i].FakePointPtr = NULL;
	}

	VapDeadCnt = 0;
	for (i=0; i < MAX_VAPOURS; i++)
		KillVapourStream(i);

	newprobecnt = 0;
	Trans_Obj.CleanUpTrailList();
}

void shape::imapspherespin(	UWord vertex,
							UWord 	radius,	
							ImageMapNumber imapno,
							SWord	minx, SWord	miny,
							SWord	maxx, SWord	maxy,
							SWord	angle	)
{
	ImageMapDesc *pmap=Image_Map.GetImageMapPtr(imapno);
	g_lpLib3d->DrawSphere(	HMATERIAL(pmap),
							SHAPE.newco[vertex],
							D3DVALUE(radius),
							Angles(-angle),
							minx,miny,maxx,maxy);
}

void	shape::DrawDirtTrail(	SWord		index,
								UByteP		smkinfo,
								ULong		LifeTime,
								Bool		valid	)
{
}

UWord	shape::CalcDirtDeltas(	Coords3DList*	apoint,
								Coords3DList*	lastpoint,
								UWord	radius,
								SWord	&xoff, SWord &yoff)
{
	DoPointStruc dopoint0,dopoint2;
	SLong		valid = 0;
	SWord		angleofcyl = 0;
	SWord		sin_ang, cos_ang;
	SLong		adjacent,opposite;

	xoff = 0;
	yoff = 0;

	adjacent = apoint->trailpoint.gx - lastpoint->trailpoint.gx;
	opposite = apoint->trailpoint.gz - lastpoint->trailpoint.gz;

	if (opposite || adjacent)
	{
		Float	res = 10430.37835047*FPATan(adjacent,opposite);
		angleofcyl = SWord(res);
 		angleofcyl -= ANGLES_90Deg;

		Math_Lib.high_sin_cos((Angles) angleofcyl,sin_ang,cos_ang);
		xoff = (sin_ang * radius) / ANGLES_FRACT;				
		yoff = (cos_ang * radius) / ANGLES_FRACT;

		valid = 1;
	}

	return(valid);
}

SLong	shape::LogFuelDamage(	ItemPtr		itm,
								UByteP		weapon,
								SLong		launcherindex	)
{
	SLong	foundtank = -1;
	SLong	fxpercent = 0;

	if (itm->Status.size == AIRSTRUCSIZE)
	{
		AirStrucPtr	ac = (AirStrucPtr) itm;
		SLong		weapelement = launcherindex;
		ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
		UByteP				instr_ptr;
		UWord				instruction;
		SLong				instsize = sizeof(DOLAUNCHER) + 1;
		SLong				tankindex = 0;
		WeapAnimData*		weapptr = NULL;
		bool				isfuel = true;


		if (weapon)
		{
			weapptr = (WeapAnimData*)weapon;
			weapelement = weapptr->launcherIndex;
		}

		if (sdptr->LauncherDataSize)
		{
			instr_ptr = (UByteP )sdptr + sdptr->LauncherDataSize + (instsize * weapelement);

			instruction = (UWord) *instr_ptr;
			instr_ptr++;

			if (instruction == dolauncherno)
			{
				DOLAUNCHER_PTR	ptr = (DOLAUNCHER_PTR) instr_ptr;
				if (weapptr)
				{
					if ((weapptr->LauncherType & LT_MASK) != LT_SMKTRAILS)
						weapptr->hdg = 0;

					weapptr->LauncherType = ptr->lnchrtype;

					if (ptr->hdg < 0)
						isfuel = false;
					else
						tankindex = ptr->hdg;			
				}
			}
		}
		
		if (isfuel)
		{	
			if (tankindex > 4)
				tankindex =0;
			if (ac->classtype->fueltankcap[tankindex] > 0)
				foundtank = tankindex;

			if (foundtank > -1)
			{
				fxpercent = (ac->fly.fuel_content[foundtank]*2)/(ac->classtype->fueltankcap[foundtank]*10);
			}
		}
		else
			fxpercent = 100;
	}

	return fxpercent;
}

void	shape::ProbeStaticTrail(UByteP	rsdptr, itemptr	itm,animptr&	aptr)
{
	int					wpnum, index, oldindex;
	WeapAnimData*		weapon;
	SmokeTrailAnimData*	adptr = (SmokeTrailAnimData*) aptr;
	SmokeTypeP			smkptr = NULL;
	UWord				lifetime=0;
	SByte				TType;

	smokeFirstIsSpecial = false;

	pTrailItm = itm;

	weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];
	if (adptr->nopoints == 0)
	{
		smkptr = NULL;

		DrawSmokeTrail((SWord)weapon->hdg,(UByteP)smkptr,lifetime,TRUE);
	}
	else
	{
		TrailRecordPtr	TrailPtr = &traillist[MAX_VAPOURS];
		SWord			index;

		if (adptr->thelist)
		{
			TrailPtr->thelist = PORT_H2P(Coords3DList*, adptr->thelist);
			TrailPtr->nopoints = adptr->nopoints;
			TrailPtr->lifetime = adptr->lifetime;
			TrailPtr->SmkDescPtr = (UByteP) &SmokeTrlList[adptr->SmkDescIndex];
 			TrailPtr->transient = 1;
			TrailPtr->beendrawn = 1;
			TrailPtr->currTime = adptr->currTime;

			index = MAX_VAPOURS;

			DrawSmokeTrail(index,NULL,TrailPtr->lifetime,TRUE);

			adptr->thelist = PORT_P2H(TrailPtr->thelist);
			adptr->currTime = TrailPtr->currTime;
		}
	}
}

void	shape::ReloadMassAndDrag(AirStrucPtr	ac)
{
	if (ac->Status.size == AirStrucSize)
	{
		weap_info		*WIPtrL = &ac->weap.left;
		weap_info		*WIPtrR = &ac->weap.right;
		weap_info		*WIPtrC = &ac->weap.centre;

		WIPtrL->mass = WIPtrL->reloadmass;
		WIPtrL->drag = WIPtrL->reloaddrag;

		WIPtrR->mass = WIPtrR->reloadmass;
		WIPtrR->drag = WIPtrR->reloaddrag;

		WIPtrC->mass = WIPtrC->reloadmass;
		WIPtrC->drag = WIPtrC->reloaddrag;

		if (!ac->weap.FuelDumped)
		{
			WIPtrL->mass += 4535970;
			WIPtrL->drag += 1250;

			WIPtrR->mass += 4535970;
			WIPtrR->drag += 1250;
		}
	}
}

void	shape::SetGrpTokenVisibility(UByteP	instr_ptr, animptr& astart, animptr& adptr)
{
	MinAnimData*	mad = (MinAnimData*) adptr;
	DOGROUP_PTR		ptr = (DOGROUP_PTR) instr_ptr;

	if (ptr->tokenflag)
	{
		if (ptr->tokenflag < GRP_TKN_VIS)
			mad->IsInvisible = 1;
		else
		{
			if ((ptr->tokenflag == GRP_TKN_VIS_DEP) && ptr->tokendepanim)
			{
				MinAnimData*	mad2 = (MinAnimData*) &astart[ptr->tokendepanim-1];
				if (mad->itemstate > BS_DAMLV2)
					mad2->IsInvisible = 0;
				else
					mad2->IsInvisible = 1;
			}
		}
	}
}

SLong shape::GetGroupElementToken(	UByte *&instr_ptr,
									ShapeNum& shape,
									SLong& x, SLong& y, SLong& z,
									SLong range,
									UByteP	*PrevIptr,
									SWordP	heading,
									ULong&	animdepoff,
									UByteP&	nextgrpptr
									)
{
	SWord	inst;
	SLong	priority;

	inst = (SWord )*instr_ptr;
	instr_ptr ++;

	nextgrpptr = NULL;
	if(inst!=dogroupno)
		return(0);

	DOGROUP_PTR temp = (DOGROUP_PTR)instr_ptr;

	shape = (ShapeNum )temp->shapenum;

	x = temp->xoffset;
	y = temp->yoffset;
	z = temp->zoffset;
	priority = temp->element_number;
	if (PrevIptr)
		*PrevIptr = (UByteP)temp;
	if (heading)
		*heading = temp->angle;

	animdepoff = temp->tokendepanim;

	temp++;

	instr_ptr = (UByte *)temp;
	if (*instr_ptr == dogroupno)
		nextgrpptr = instr_ptr+1;

	return(priority);
}

void	shape::InitGlobalItem()
{
	globinitairitem = NULL;
}
void	shape::NavigationLightsActive(ItemPtr itm,Bool haveon)
{

	if (itm->Status.size == AIRSTRUCSIZE)
	{
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
		if (SHAPESTUFF.GetShapeScale(sdptr)!=SHP_GRP)
		{
			if (sdptr->AnimDataSize == AIRCRAFTANIM)
			{
				if (itm==Persons2::PlayerGhostAC)
					itm=Persons2::PlayerSeenAC;

				AircraftAnimData*	adptr = (AircraftAnimData*) itm->Anim;
				if (adptr->lighttoggle)
				{
					if (!haveon)
					{
						adptr->lighttoggle = 0;
						adptr->aclightclock1 = 0;
						adptr->aclightclock2 = 0;
					}
				}
				else
				{
					if (haveon)
					{
						adptr->lighttoggle = 1;
						adptr->aclightclock1 = Timer_Code.FRAMETIME;
						adptr->aclightclock2 = Timer_Code.FRAMETIME;
					}
				}
			}
		}
	}
}

void	shape::ActivateBombBays(ItemPtr itm)
{
	if (itm->Status.size == AIRSTRUCSIZE)
	{
		ShapeDescPtr sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
		if (sdptr->AnimDataSize == AIRCRAFTANIM)
		{
			AircraftAnimData*	adptr = (AircraftAnimData*) itm->Anim;
			if (adptr->animtoggle)									
				adptr->animtoggle = -adptr->animtoggle;				
			else													
				adptr->animtoggle = 1;	
		}
	}
}

Bool	AirStruc::AmISmoking()
{
	MoveGunAnimData*	adptr = (MoveGunAnimData*) Anim;
	SLong				weapcnt = adptr->nolaunchers;
	SLong				index;
	WeapAnimData*		weapon;
	Bool				retval = FALSE;

	for (index=0; index < weapcnt; index++)
	{
		weapon = (WeapAnimData*) &adptr->weaponlaunchers[index];
		if (weapon)
		{
			if (weapon->LauncherType == LT_ENGINE)
				break;
			else
			{
				if (weapon->LauncherType==LT_CONTRAIL)
				{
					retval = TRUE;
					break;
				}
			}
		}
	}

	return (retval);
}

void	shape::UpdateReplayVapourCoords(UByteP	rsdptr, itemptr	itm,animptr&	aptr)
{
	ShapeDescPtr		sdptr = (ShapeDescPtr) rsdptr;
	int					wpnum, index, oldindex;
	WeapAnimData*		weapon;
	MoveGunAnimData*	adptr = (MoveGunAnimData*) aptr;
	SLong				wx = itm->World.X;
	SLong				wy = itm->World.Y;
	SLong				wz = itm->World.Z;
	int					weapcnt = 1;
	UByte				instsize = sizeof(DOLAUNCHER) + 1;
	DOLAUNCHER_PTR		lptr;
	UByteP				instr_ptr;
	UByteP				base_ptr;
	UWord				instruction;
	SmokeTypeP			smkptr = NULL;
	UWord				lifetime=0;
	ULong				reallifetime;
	SByte				TType;
	Bool				validpoint = TRUE;
	SLong				driftx,drifty,driftz;
	UByte				weaplaunchertype=0;
	SWord				theHdg,thePitch,theRoll;

	switch (SHAPESTUFF.GetShapeScale(sdptr))				
 	{														
 		case SHP_1CM:										
 			shapescale = 0;									
 			break;											
 		case SHP_4CM:										
 			shapescale = 2;									
 			break;											
 		case SHP_16CM:										
 			shapescale = 4;									
 			break;											
 	}

	if (itm->Status.size >= ROTATEDSIZE)
	{
		theHdg = ((RotItemPtr)itm)->hdg;
		thePitch = ((RotItemPtr)itm)->pitch;
		theRoll = ((RotItemPtr)itm)->roll;
	}
	else
	{
		theHdg = thePitch = theRoll = 0;
	}

	pTrailItm = itm;
	weapcnt = adptr->nolaunchers;

	Math_Lib.high_sin_cos((ANGLES )((mobileitem*)itm)->hdg,v_sin_ang,v_cos_ang);

	base_ptr = (UByteP )sdptr + sdptr->LauncherDataSize;

	for (wpnum = 0; wpnum < weapcnt; wpnum++)
	{
		oldindex = 0;
		weapon = (WeapAnimData*) &adptr->weaponlaunchers[wpnum];
		if (weapon)
		{
			instr_ptr = base_ptr + (instsize * wpnum);
			instr_ptr++;

			lptr = (DOLAUNCHER_PTR) instr_ptr;
			if (	!lptr->damageflag
				|| (aptr[lptr->damageflag] < lptr->damthresh)	)
			{
				TType = lptr->trailtype;
				if (TType < 0)
				{
					if (TType == -1)
					{
						if (weapon->LauncherType == LT_FUEL)
						{
							TType = TRAIL_VAPOUR;
							smkptr = (SmokeTypeP) &SmokeTrlList[TRAIL_VAPOUR];
							lifetime = smkptr->LifeTime;

							weaplaunchertype = weapon->LauncherType;
						}
					}
					else
					{
						if (lptr->lnchrtype == LT_ENGINE)
						{
							UByte	dolaunch = LT_ENGINE;

							if (itm->Status.size == AirStrucSize)
							{

								if (aptr[lptr->damageflag] < BS_DAMLV2)
								{
									dolaunch = LT_CONTRAIL;
									TType = TRAIL_CONTRAIL;
									smkptr = (SmokeTypeP) &SmokeTrlList[TType];
									lifetime = smkptr->LifeTime;

								}
								else
								{
									dolaunch = LT_FUEL;
									TType = TRAIL_ENGINEPLUME;
									smkptr = (SmokeTypeP) &SmokeTrlList[TType];
									lifetime = smkptr->LifeTime;
								}
							
								index = weapon->hdg;
								if (index > 0)
								{
									if (traillist[index].SmkDescPtr != (UByteP)smkptr)
									{
										SHAPE.DetatchVapourStream(index,LIFETIME_VAPOUR);
										weapon->hdg = 0;
									}
									weapon->LauncherType = LT_ENGINE;
								}
								else
									weapon->LauncherType = LT_ENGINE;

								if (weapon->LauncherType != dolaunch)
								{
									if (dolaunch != LT_CONTRAIL)
									{
										weapon->LauncherType = dolaunch;
										oldindex = Trans_Obj.LaunchVapourStream((UByteP)weapon,itm->shape);
									}
									weapon->pitch = -1;
								}
							}

							weaplaunchertype = dolaunch;
						}
						else
						{

							smkptr = NULL;
							weaplaunchertype = LT_CONTACT;
						}
					}
				}
				else
				{
					smkptr = (SmokeTypeP) &SmokeTrlList[TType];
					lifetime = smkptr->LifeTime;

					weaplaunchertype = weapon->LauncherType;
				}

				if (TType != -1)
				{

					validpoint = TRUE;
					driftx = 0;
					drifty = 0;
					driftz = 0;

					switch (weaplaunchertype)
					{
						case LT_CONTRAIL:
						{
							if (MissManCampSky().Contrails((AirStrucPtr) itm, reallifetime))
							{
								lifetime = reallifetime;

								oldindex = Trans_Obj.LaunchVapourStream((UByteP)weapon,itm->shape);
								index = weapon->hdg;
								if (index > 0)
								{
									traillist[index].lastwx = wx;
									traillist[index].lastwy = wy;
									traillist[index].lastwz = wz;
									traillist[index].nextlist = oldindex;

									validpoint = ReplaySampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime,theHdg,thePitch,theRoll);
								}
							}
							else
							{
								index = weapon->hdg;
								if (index > 0)
								{
									SHAPE.DetatchVapourStream(index,LIFETIME_VAPOUR);
									weapon->hdg = 0;
								}
							}
							break;
						}
						case LT_FUNNEL:
						{
							break;
						}
						case LT_INTFUEL:
						case LT_FUEL:
						{
							index = weapon->hdg;
							if (index > 0)
							{
								if (traillist[index].thelist)
								{
									float	dx,dy,dz;

									dx = wx - traillist[index].lastwx;
									dy = wy - traillist[index].lastwy;
									dz = wz - traillist[index].lastwz;

									if ((dx*dx+dy*dy+dz*dz) >= MIN_SAMP_DIST_SQUARED)
									{

										traillist[index].lastwx = wx;
										traillist[index].lastwy = wy;
										traillist[index].lastwz = wz;
										traillist[index].nextlist = oldindex;

										validpoint = ReplaySampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime,theHdg,thePitch,theRoll);
									}
									else
									{
										if (SamplePntTime)
										{
											SLong	oldx, oldy, oldz;

											oldx = traillist[index].lastwx;
											oldy = traillist[index].lastwy;
											oldz = traillist[index].lastwz;

											traillist[index].lastwx = wx;
											traillist[index].lastwy = wy;
											traillist[index].lastwz = wz;

											ReplaySampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime,theHdg,thePitch,theRoll);
											validpoint = FALSE;

											traillist[index].lastwx = oldx;
											traillist[index].lastwy = oldy;
											traillist[index].lastwz = oldz;
										}
									}
								}
								else
								{
									traillist[index].lastwx = wx;
									traillist[index].lastwy = wy;
									traillist[index].lastwz = wz;
									traillist[index].nextlist = oldindex;

									validpoint = ReplaySampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime,theHdg,thePitch,theRoll);
								}
							}
							break;
						}
						case LT_DUST:
						{
							index = weapon->hdg;
							if (index > 0)
							{
								traillist[index].lastwx = wx;
								traillist[index].lastwy = Land_Scape.GetGroundLevel(itm);
								traillist[index].lastwz = wz;
								traillist[index].nextlist = oldindex;

								validpoint = ReplaySampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime,theHdg,thePitch,theRoll);
							}
							break;
						}
						case LT_MUDDY:
						{
							index = weapon->hdg;
							if (index > 0)
							{
								if (traillist[index].thelist)
								{
									SLong	dist;
									SLong	dx,dy,dz;
									SLong	ox,oy,oz;

									ox = traillist[index].lastwx;
									oy = traillist[index].lastwy;
									oz = traillist[index].lastwz;

									dx = wx - ox;
									dy = wy - oy;
									dz = wz - oz;

									traillist[index].lastwx = wx;
									traillist[index].lastwy = wy;
									traillist[index].lastwz = wz;
									traillist[index].nextlist = oldindex;

									validpoint = ReplaySampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime,theHdg,thePitch,theRoll);

									dist = Math_Lib.distance3d(dx,dy,dz);
									if (dist < 100)
									{
										if (SamplePntTime)
										{
											validpoint = FALSE;
											if (dist == 0)
												drifty = -View_Point->DrawFrameTime();
										}

										traillist[index].lastwx = ox;
										traillist[index].lastwy = oy;
										traillist[index].lastwz = oz;
									}
								}
								else
								{
									traillist[index].lastwx = wx;
									traillist[index].lastwy = wy;
									traillist[index].lastwz = wz;
									traillist[index].nextlist = oldindex;

									validpoint = ReplaySampleSmokePnt((UByteP)smkptr,(SWord&)weapon->hdg,instr_ptr,weapon->pitch,lifetime,theHdg,thePitch,theRoll);
								}
							}
							break;
						}
					}
				}
			}
		}
	}
}

void shape::replay_animate_shape(ItemPtr	itm)
{
	if (itm !=Persons2::PlayerGhostAC)						
	{
		ShapeDescPtr	sdptr;

		animptr	adptr;

		adptr = itm->Anim;

		sdptr = SHAPESTUFF.GetShapePtr((ShapeNum)itm->shape);

 		switch (SHAPESTUFF.GetShapeScale(sdptr))
 		{
 			case SHP_GRP:
				return;
 				break;
 			case SHP_1CM:
 				shapescale = 0;
 				break;
 			case SHP_4CM:
 				shapescale = 2;
 				break;
 			case SHP_16CM:
 				shapescale = 4;
 				break;
 		}

		UByte	vaptype = sdptr->Type.VapourType;

		if (sdptr->AnimDataSize > -1)
		{
			switch (sdptr->AnimDataSize)
			{
				case SMOKETRAILANIM:
					vaptype = TRAIL_OFF;
					break;
			}
		}

		switch (vaptype)
		{
			case TRAIL_NORMAL:
			case TRAIL_STATIC:
				UpdateReplayVapourCoords((UByteP)sdptr,itm,adptr);
				break;
			case TRAIL_GROUND:
				break;
		}
	}
}

Bool	shape::ReplaySampleSmokePnt(	UByteP		smkinfo,
										SWord		&listindex,
										UByteP		instr_ptr,
										SWord		&Stores,
										UWord		LifeTime,
										SWord		&hdg,
										SWord		&pitch,
										SWord		&roll
										)
{
	Bool	validpoint = TRUE;

	if (SamplePntTime)
	{
		DOLAUNCHER_PTR	ptr = (DOLAUNCHER_PTR) instr_ptr;
		TrailRecord*	trailptr = &traillist[listindex];
		SmokeTypeP		smkptr = (SmokeTypeP) smkinfo;
		SLong			xcoord = ptr->posx;
		SLong			ycoord = ptr->posy;
		SLong			zcoord = ptr->posz;
		SLong			lifetime;
		SLong			wx, wy, wz;
		SWord			index = listindex;
		MATRIX  		omat;										
		MATRIX_PTR		obj_matrix = &omat;							
		UWord			scaleback;

		if (!LifeTime)
			LifeTime = smkptr->LifeTime;

		trailptr->SampleTime -= View_Point->DrawFrameTime();
		if (trailptr->SampleTime < 0)
			trailptr->SampleTime = smkptr->SampleTime;
		else
			validpoint = FALSE;

		if (Stores != -1)
		{
			Stores-=1;											

			if (Stores < 0)
				Stores = 0;
		}

		if (Stores)
		{
			lifetime = LifeTime;

 			if (trailptr->nextlist)
 			{
 				Coords3DList*	nextptr = traillist[trailptr->nextlist].thelist;
 				if (nextptr)
 				{
 					wx = nextptr->trailpoint.gx;
 					wy = nextptr->trailpoint.gy;
 					wz = nextptr->trailpoint.gz;

 					SHAPE.AddNewVapourPoint(trailptr,wx,wy,wz,lifetime,smkptr->FadeTime);
 					lifetime = trailptr->lifetime;
 				}

 				trailptr->nextlist = 0;
 			}

 			wx = xcoord << shapescale;
 			wy = ycoord << shapescale;
 			wz = zcoord << shapescale;

			_matrix.generate2(	(Angles)hdg,
								(Angles)pitch,
								(Angles)roll,
								obj_matrix);

			scaleback = _matrix.transform(obj_matrix,wx,wy,wz);
			wx >>= (16-scaleback);
			wy >>= (16-scaleback);
			wz >>= (16-scaleback);

			wx += trailptr->lastwx;
			wy += trailptr->lastwy;
			wz += trailptr->lastwz;

			SHAPE.AddNewVapourPoint(trailptr,wx,wy,wz,lifetime,smkptr->FadeTime);

			if (trailptr->nopoints > smkptr->MaxPoints)
			{
				switch (smkptr->DeadAction)
				{
				case DEADSMK_DEFAULT:
	 				trailptr->bitshift = 0;
					SHAPE.DetatchVapourStream(index,LIFETIME_VAPOUR);
					listindex = NextFreeVapour(0,0,0,smkinfo);
					if (listindex)
						AddNewVapourPoint(&traillist[listindex],wx,wy,wz,lifetime,smkptr->FadeTime);
					break;
				case DEADSMK_SMOKECLOUD:
					SHAPE.AddSmokeCloud(trailptr,smkptr->CloudShape,index);
					break;
				}
			}
		}
		else
		{
			listindex = 0;
			SHAPE.DetatchVapourStream(index,LIFETIME_VAPOUR);
		}
	}

	return(validpoint);
}

Bool	AirStruc::HasSmoked()
{
	Bool	retval = FALSE;
	if (this)
	{
		ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(shape);

		if (sdptr->AnimDataSize == AIRCRAFTANIM)
		{
			AircraftAnimData*	adptr = (AircraftAnimData*) Anim;
			if (adptr->hassmoked)
				retval = TRUE;
		}
	}

	return(retval);
}

void	shape::GenerateProbeTrails()
{
	if (newprobecnt)
	{
		TrailRecordPtr		TrailPtr;
	 	SmokeTrailAnimData*	adptr;
		Coords3DList*		apoint;
		Coords3DList*		dpoint;
		Coords3DList*		npoint;
		Coords3DList*		*lpointptr;
		SLong				counter;
		SLong				howmany;
		SLong				divvy;
		SLong				staticlifeleft;
		SLong				realnopoints;

		int	index;
		for (index=0; index < newprobecnt; index++)
		{
			adptr = (SmokeTrailAnimData*) MakeProbes[index].itm->Anim;

			switch (MakeProbes[index].action)
			{
			case PROBER_KILL:
			{
				TrailPtr = &traillist[MAX_VAPOURS];
				apoint = PORT_H2P(Coords3DList*, adptr->thelist);
				while (apoint)
				{
					dpoint = apoint;
					apoint = apoint->next;

#ifdef	TRAILREPORT
	::AfxTrace("GPT: %x %x (%d)\n",int(dpoint),int(&dpoint->next),int(dpoint->KillMe));
#endif
					dpoint->next = TrailPtr->FakePointPtr;
					TrailPtr->FakePointPtr = dpoint;

#ifdef	_SMOKETRAILDEBUG_
					if (apoint)	apoint->prevkilled = true;
					dpoint->nextkilled = true;
					dpoint->probed = true;
#endif

				}

				adptr->thelist = NULL;

				Trans_Obj.RemoveTransientItemFromTrailList(MakeProbes[index].itm);
			}
			break;
			case PROBER_DEGRADE:
			{
				TrailPtr = &traillist[MakeProbes[index].index];
				apoint = TrailPtr->thelist;
				counter = 0;
				howmany = TrailPtr->nopoints;
				divvy = howmany / 6;
				staticlifeleft = 0;
				realnopoints = 0;

				if (divvy)
				{
					realnopoints++;

					howmany /= divvy;

#ifdef	_SMOKETRAILDEBUG_
					Coords3DList*	lastPoint = NULL;
#endif

					lpointptr = &apoint->next;
					apoint = apoint->next;
					while (apoint)
					{
						npoint = apoint;
						apoint = apoint->next;

						if (apoint && (counter != howmany))
						{
#ifdef	TRAILREPORT
	::AfxTrace("GPT2: %x %x %x (%d)\n",int(npoint),int(&npoint->next),int(lpointptr),int(npoint->KillMe));
#endif
								npoint->next = TrailPtr->FakePointPtr;
								TrailPtr->FakePointPtr = npoint;
								TrailPtr->nopoints--;

#ifdef	_SMOKETRAILDEBUG_
								if (apoint)	apoint->prevkilled = true;
								if (lastPoint)	lastPoint->nextkilled = true;
								npoint->probed = true;
#endif

							counter++;
						}
					  	else
					  	{
					  		*lpointptr = npoint;

					  		lpointptr = &npoint->next;
					  		counter = 0;
					  		realnopoints++;
					  	}

#ifdef	_SMOKETRAILDEBUG_
						lastPoint = npoint;
#endif

					}
				}
				else
					realnopoints = howmany;

				adptr->nopoints = realnopoints;
				adptr->thelist = PORT_P2H(TrailPtr->thelist);
				adptr->lifetime = TrailPtr->lifetime;
				adptr->SmkDescIndex = ((UByteP)TrailPtr->SmkDescPtr - (UByteP) &SmokeTrlList[0])/sizeof(SmokeType);
				adptr->currTime = TrailPtr->currTime;

	
				TrailPtr->thelist = NULL;							
				TrailPtr->lifetime = 0;
				TrailPtr->nopoints = 0;								
				TrailPtr->bitshift = 0;								
				TrailPtr->nextlist = 0;								
				TrailPtr->beendrawn = 0;								
				TrailPtr->SampleTime = 0;							
				TrailPtr->SmkDescPtr = NULL;						
				TrailPtr->cloudlaunched = FALSE;
				TrailPtr->transient = 0;
				TrailPtr->currTime = 0;

				Trans_Obj.AddTransientItemToTrailList(MakeProbes[index].itm);
			}
			break;
			}
		}

		newprobecnt = 0;
	}
}

void shape::dummy_animate_shape(ItemPtr	itm, UByteP	sptr,bool& trailvisible)
{
	if (itm && (itm->Status.size == AIRSTRUCSIZE))
	{
		ShapeDescPtr	sdptr = (ShapeDescPtr) sptr;
		switch (sdptr->Type.VapourType)
		{
			case TRAIL_NORMAL:
			case TRAIL_STATIC:
				HandleVapourCoords(sptr,itm,trailvisible);
				break;
		}
	}
}

void	shape::HandleVapourCoords(UByteP	rsdptr, itemptr	itm,bool& trailvisible)
{
	bool			hasSmoked;
	ShapeDescPtr	sdptr = (ShapeDescPtr) rsdptr;
	UWord			timeNotVisible = MAX_TIME_OFF_SCREEN_SMOKE;

	if (sdptr->AnimDataSize == AIRCRAFTANIM)
	{
		AircraftAnimData*	adptr = (AircraftAnimData*) itm->Anim;
		hasSmoked = adptr->hassmoked;

		adptr->timenotvis += View_Point->DrawFrameTime();

		timeNotVisible = adptr->timenotvis;
	}
	else
	{
		SimpleAircraftAnimData*	adptr = (SimpleAircraftAnimData*) itm->Anim;
		hasSmoked = adptr->hassmoked;
	}

	if (hasSmoked)
	{
		ShapeDescPtr		sdptr = (ShapeDescPtr) rsdptr;
		int					wpnum;
		WeapAnimData*		weapon;
		UByte				instsize = sizeof(DOLAUNCHER) + 1;
		DOLAUNCHER_PTR		lptr;
		UByteP				instr_ptr;
		UByteP				base_ptr;
		UWord				instruction;
		MoveGunAnimData*	adptr = (MoveGunAnimData*)itm->Anim;

		base_ptr = (UByteP )sdptr + sdptr->LauncherDataSize;

		for (wpnum = 0; wpnum < adptr->nolaunchers; wpnum++)
		{
			weapon = (WeapAnimData*) &adptr->weaponlaunchers[wpnum];
			if (	weapon
				&& ((weapon->LauncherType & LT_MASK)==LT_SMKTRAILS)
				&&	(weapon->hdg > 0)	)	
			{
				instr_ptr = base_ptr + (instsize * weapon->launcherIndex);
				instr_ptr++;

				lptr = (DOLAUNCHER_PTR) instr_ptr;
				switch (lptr->lnchrtype)
				{
				case LT_FUNNEL:
				{
					SHAPE.DetatchVapourStream(weapon->hdg,200);
					weapon->hdg = 0;
					weapon->LauncherType = lptr->lnchrtype;

					trailvisible = true;
				}
				break;
				case LT_FUEL:
				case LT_INTFUEL:
				case LT_VAPOUR:
				{
					DrawNonVisibleTrail(itm,weapon,TRAIL_VAPOUR,timeNotVisible,lptr->lnchrtype,MAX_TIME_OFF_SCREEN_VAPOUR);

					trailvisible = true;
				}
				break;
				case LT_ENGINE:
				{
					if (weapon->LauncherType != LT_ENGINE)
						DrawNonVisibleTrail(itm,weapon,TRAIL_ENGINEPLUME,timeNotVisible,lptr->lnchrtype,MAX_TIME_OFF_SCREEN_SMOKE);
					
					trailvisible = true;
				}
				break;
				}
			}
		}
	}
}

void	shape::ReplayAnimData_NewShape(UWord	uniqueid, UWord	theShape)
{
	ItemPtr		itm = (ItemPtr)Persons2::ConvertPtrUID((UniqueID)uniqueid);
	SLong		animdatasize = GetAnimDataSize((ShapeNum)theShape);

	memset(&itm->Anim[0],0,animdatasize);

	itm->shape = (ShapeNum)theShape;

	AnimWeaponPack = 0;

	DefaultAnimData(itm,itm->Anim,TRUE);
}

void	shape::FakeDustTrail(Coords3D& pos, SLong	vel, SWord	hdg, UByteP	descptr)
{
	if (vel > MPHHALF)
	{
		ShapeDescPtr	sdptr = (ShapeDescPtr)descptr;
		if (sdptr->LauncherDataSize && Trans_Obj.WithinVisibleRange(pos,50000))
		{
			SWord			direction = hdg + ANGLES_180Deg;
			UByteP			instr_ptr = (UByteP )sdptr + sdptr->LauncherDataSize;
			DOLAUNCHER_PTR	lptr;
			SLong			deltax, deltaz;
			SWord			sin_ang, cos_ang;
			SLong			distance = (vel * 800)/MPH30;

			if (distance > 800)	distance = 800;

			instr_ptr++;

			lptr = (DOLAUNCHER_PTR)instr_ptr;

			Math_Lib.high_sin_cos((Angles)direction,sin_ang,cos_ang);
			deltax = (cos_ang * distance) / ANGLES_FRACT;
			deltaz = (sin_ang * distance) / ANGLES_FRACT;

		}
	}
}

void	mobileitem::ResetACGears()
{
	AircraftAnimData*	adptr;
	MobileItemPtr		entry = ACList;
	AirStrucPtr			ac;

	while (entry)
	{
		if (	(entry->Status.size == AIRSTRUCSIZE)
			&&	(entry->vel_ >= MPH100)
			&&	(entry->movecode != AUTO_TAKEOFF)
			&&	(entry->movecode != AUTO_LANDING)	)
		{
			ac = (AirStrucPtr) entry;
			if (ac != Persons2::PlayerSeenAC)
			{
				SHAPE.NavigationLightsActive(entry,FALSE);

				if (SHAPESTUFF.GetShapePtr(entry->shape)->AnimDataSize == AIRCRAFTANIM)
				{
					adptr = (AircraftAnimData*) entry->Anim;
					adptr->acleglowerl = 255;
					adptr->acleglowerr = 255;
					adptr->acleglowerf = 255;
					adptr->acleglowerb = 255;
					adptr->animtoggle = 1;
				}

				ac->fly.pModel->ResetGearPos(false);
			}
			else
				ac->fly.pModel->ResetGearPos(true);
		}

		entry = entry->nextmobile;
	}
}

void	shape::DrawTempBlobTrail(SLong	index, UByteP smkinfo,SLong lifetime,Bool validpoint)
{
	if (index)
	{
		if (index < 0)											
			index = -index;

		if (index > MAX_VAPOURS)						
			_Error.EmitSysErr(__FILE__":(DOSMKTRAIL)    Shouldn't be this : %d\n",index);

		TrailRecordPtr	TrailPtr = &traillist[index];
													 
		if (smkinfo)								 
			TrailPtr->SmkDescPtr = smkinfo;			 
		else										 
		{
			smkinfo = TrailPtr->SmkDescPtr;			 
			lifetime = TrailPtr->lifetime;			 
		}

		if (smkinfo)
		{
			SmokeTypeP		ptr = (SmokeTypeP) smkinfo;
			Coords3DList*	apoint;

			apoint = TrailPtr->thelist;
			if (apoint)
			{
				Coords3D	pos;
				
				pos.X = apoint->trailpoint.gx;
				pos.Y = apoint->trailpoint.gy;
				pos.Z = apoint->trailpoint.gz;

				apoint->KillMe = 1;

				apoint->next = TrailPtr->FakePointPtr;
				TrailPtr->FakePointPtr = apoint;
				TrailPtr->nopoints--;

				if (validpoint)
				{
					SLong	velhori = ptr->VelHori;
					SLong	vely = ptr->VelY;
					SWord	hdg;

					if (pTrailItm->Status.size >= MOBILESIZE)
					{	
						vely += ((mobileitem*)pTrailItm)->vel_y;
						hdg = ((mobileitem*)pTrailItm)->hdg;
					}
					else
						hdg = Math_Lib.rnd();

					Trans_Obj.LaunchSmokePuff2((mobileitem*)pTrailItm,pos,SMFLSH,NULL,velhori*1000,vely*1000,hdg,lifetime,lifetime,*mobileitem::currworld);
				}

				TrailPtr->thelist = NULL;
			}
		}
	}
}

void	Coords3DList::Wipe()
{
	Coords3DList*	apoint = this;
	Coords3DList*	tmpptr;
	while (apoint)
	{
		tmpptr = apoint->next;
#ifdef	TRAILREPORT
	::AfxTrace("DEAD: %x\n",int(apoint));
#endif
		delete apoint;
		apoint = tmpptr;
	}
}

void	shape::BombBayDoors(AirStrucPtr	ac, SLong animval, bool setNow)
{
	if ((ac->shape == HE11) || (ac->shape == DO17))
	{
		if (SHAPESTUFF.GetShapePtr(ac->shape)->AnimDataSize == AIRCRAFTANIM)
		{
			AircraftAnimData*	adptr = (AircraftAnimData*) ac->Anim;

			if (setNow)
			{
				if (animval == ANIM_BOMBDOORS_OPEN)
					adptr->animtoggle = 1;
				else
					adptr->animtoggle = -1;
				adptr->acbombbays = animval;
			}
			else
			{
				if (adptr->animtoggle)
					adptr->animtoggle = -adptr->animtoggle;
				else
					adptr->animtoggle = 1;
			}
		}
		else
		{
			SimpleAircraftAnimData*	adptr = (SimpleAircraftAnimData*)ac->Anim;
			if (animval == ANIM_BOMBDOORS_OPEN)
				adptr->bombbaysopen = 1;
			else
				adptr->bombbaysopen = 0;
		}
	}
}

void	shape::ACtoSAG(AirStrucPtr	ac, animptr& to)
{
	AircraftAnimData*	adptr = (AircraftAnimData*) ac->Anim;
	SimpleAircraftAnimData*	adptr2 = (SimpleAircraftAnimData*) to;

	adptr2->itemstate = adptr->itemstate;

	SLong	realindex = adptr2->weaponlaunchers[0].launcherIndex;
	adptr2->weaponlaunchers[0] = adptr->weaponlaunchers[4];
	adptr2->weaponlaunchers[0].launcherIndex = realindex;

	adptr->weaponlaunchers[4].hdg = 0;
	adptr->weaponlaunchers[4].pitch = 0;

	if (	((adptr->weaponlaunchers[0].LauncherType & LT_MASK)==LT_SMKTRAILS)
		&&	adptr->weaponlaunchers[0].hdg	)
		adptr2->station1dead = 1;
	else
		adptr2->station1dead = 0;

	if (	((adptr->weaponlaunchers[1].LauncherType & LT_MASK)==LT_SMKTRAILS)
		&&	adptr->weaponlaunchers[1].hdg	)
		adptr2->station2dead = 1;
	else
		adptr2->station2dead = 0;

	if (	((adptr->weaponlaunchers[2].LauncherType & LT_MASK)==LT_SMKTRAILS)
		&&	adptr->weaponlaunchers[2].hdg	)
		adptr2->station3dead = 1;
	else
		adptr2->station3dead = 0;

	if (	((adptr->weaponlaunchers[3].LauncherType & LT_MASK)==LT_SMKTRAILS)
		&&	adptr->weaponlaunchers[3].hdg	)
		adptr2->station4dead = 1;
	else
		adptr2->station4dead = 0;
	
	adptr2->bombsdropped = 0;
	for (int i=0; i < adptr->nolaunchers; i++)
	{
		if (	((adptr->weaponlaunchers[i].LauncherType & LT_MASK)==LT_BOMB)
			&&	!adptr->weaponlaunchers[i].LoadedStores	)
		{
			adptr2->bombsdropped = 1;
			break;
		}
	}

	adptr2->LEFTWINGOUT = adptr->LEFTWINGOUT;
	adptr2->LEFTWINGIN = adptr->LEFTWINGIN;
	adptr2->RIGHTWINGOUT = adptr->RIGHTWINGOUT;
	adptr2->RIGHTWINGIN = adptr->RIGHTWINGIN;
	adptr2->ENGINELEFT = adptr->ENGINELEFT;
	adptr2->ENGINERIGHT = adptr->ENGINERIGHT;
	adptr2->OTHER = adptr->OTHER;

	if (adptr->acbombbays)
		adptr2->bombbaysopen = 1;
	else
		adptr2->bombbaysopen = 0;

	adptr2->hassmoked = adptr->hassmoked;
	adptr2->acrpm = adptr->acrpm;

	DetachUnwantedVapourStreams(ac);
	adptr->hasdust = FALSE;

}

void	shape::SAGtoAC(animptr&	from, animptr& to)
{
	SimpleAircraftAnimData*	adptr = (SimpleAircraftAnimData*) from;
	AircraftAnimData*	adptr2 = (AircraftAnimData*) to;

	adptr2->itemstate = adptr->itemstate;

	SLong	realindex = adptr2->weaponlaunchers[4].launcherIndex;
	adptr2->weaponlaunchers[4] = adptr->weaponlaunchers[0];
	adptr2->weaponlaunchers[4].launcherIndex = realindex;

	adptr->weaponlaunchers[0].hdg = 0;
	adptr->weaponlaunchers[0].pitch = 0;

	if (adptr->station1dead)
	{
		adptr2->weaponlaunchers[0].hdg = 0;
		adptr2->weaponlaunchers[0].pitch = 0;
		adptr2->weaponlaunchers[0].Stores = 0;
		adptr2->weaponlaunchers[0].LoadedStores = 0;
		adptr2->weaponlaunchers[0].IsArmed = 0;
		adptr2->weaponlaunchers[0].LauncherType = LT_FUEL;
	}

	if (adptr->station2dead)
	{
		adptr2->weaponlaunchers[1].hdg = 0;
		adptr2->weaponlaunchers[1].pitch = 0;
		adptr2->weaponlaunchers[1].Stores = 0;
		adptr2->weaponlaunchers[1].LoadedStores = 0;
		adptr2->weaponlaunchers[1].IsArmed = 0;
		adptr2->weaponlaunchers[1].LauncherType = LT_FUEL;
	}

	if (adptr->station3dead)
	{
		adptr2->weaponlaunchers[2].hdg = 0;
		adptr2->weaponlaunchers[2].pitch = 0;
		adptr2->weaponlaunchers[2].Stores = 0;
		adptr2->weaponlaunchers[2].LoadedStores = 0;
		adptr2->weaponlaunchers[2].IsArmed = 0;
		adptr2->weaponlaunchers[2].LauncherType = LT_FUEL;
	}

	if (adptr->station4dead)
	{
		adptr2->weaponlaunchers[3].hdg = 0;
		adptr2->weaponlaunchers[3].pitch = 0;
		adptr2->weaponlaunchers[3].Stores = 0;
		adptr2->weaponlaunchers[3].LoadedStores = 0;
		adptr2->weaponlaunchers[3].IsArmed = 0;
		adptr2->weaponlaunchers[3].LauncherType = LT_FUEL;
	}

	if (adptr->bombsdropped)
	{
		for (int i=0; i < adptr2->nolaunchers; i++)
		{
			if ((adptr2->weaponlaunchers[i].LauncherType&LT_MASK)==LT_BOMB)
				adptr2->weaponlaunchers[i].LoadedStores = 0;
		}
	}

	if (adptr->bombbaysopen)
		adptr2->acbombbays = 255;

	memcpy(&adptr2->LEFTWINGOUT,&adptr->LEFTWINGOUT,&adptr->ENGINERIGHT-&adptr->LEFTWINGOUT);
	adptr2->OTHER = adptr->OTHER;

	adptr2->hassmoked = adptr->hassmoked;
	adptr2->acrpm = adptr->acrpm;

}

void	shape::TestInteractive(ShapeNum	theShape, animptr& animdata)
{
	if (	Save_Data.flightdifficulty[FD_ENGINEMANAGMENT]
		&&	(Persons2::PlayerSeenAC->classtype->aerobaticfactor != AEROBATIC_LOW)	)
	{
		if (	(OverLay.disableInteractiveMouse==false)
			&&	!lastMActive	)
		{
			int		passed = 0;
			SLong	testx,testy;
			SLong	mx,my;

			if (_Analogue.ReadPosition(AU_VIEWH) == -0x8000)
			{
				mx = lastMX - vd_originx;
				my = lastMY - vd_originy;

				SLong	mxSquared = mx*mx;
				SLong	mySquared = my*my;
 				float	hRadius = fastMath.FastInvSqrt(float(mxSquared+mySquared)) * (6.f/14.f);
				
				passed = 2;
 
  				fastMath.FloatToInt(&testx,float(vd_width*mx) * hRadius);
  				fastMath.FloatToInt(&testy,float(vd_height*my) * hRadius);

				if (mxSquared <= (testx*testx))
				{
					passed--;
					mx = testx;
				}

				if (mySquared <= (testy*testy))
				{
					passed--;
					my = testy;
				}
			}

			if (passed)
				View_Point->AddHeadOffset(mx-testx,my-testy);
			else
			{
				ShapeDescPtr sdptr = SHAPESTUFF.GetShapePtr(theShape);

				if (sdptr->InteractiveOffset)
				{
					UByteP	instr_ptr = (UByteP )sdptr + sdptr->InteractiveOffset;
					UWord	instruction = UWord(*instr_ptr);

					lastMPressed = false;
					if (Key_Tests.KeyPress3d(MENUSELECT))
						lastMPressed = true;
					else
					{
						if (Key_Tests.KeyHeld3d(MENUSELECT))
							lastMPressed = true;
					}

					interactivefound = false;
					GlobalAdptr = animdata;

					while (instruction == dointeractivehitboxno)
					{
						instr_ptr++;

						(*InterpTable[instruction]) (instr_ptr);

						instruction = UWord(*instr_ptr);
						if (interactivefound)
							instruction = 0;
					}

					if (!interactivefound)
						_Interactive.ClearCollide(lastMPressed);
					else
					{
						ULong	theCol;
						ULong	stringresource = _Interactive.GetStringResource(theCol);
						if (stringresource)
						{
							const char*	theString;
							CString		tmpstring;
							tmpstring.LoadString(stringresource);
							SWord		screeny = lastMY-20;

							theString = (const char*)tmpstring;

							OverLay.PrintCentered(lastMX,screeny,theString,theCol);
						}
					}

					_Interactive.Process();
				}
			}
 		}

		OverLay.doInteractiveCockpit = true;
	}
}

void	shape::LogMousePos(SWord	mouseX, SWord mouseY, SLong swidth, SLong sheight, const bool isActive)
{
	lastMX = mouseX;
	lastMY = mouseY;
	lastMActive = isActive;

	_Interactive.LogMousePos(mouseX,mouseY,swidth,sheight);
}

void	shape::GroupAnimInherit(ShapeNum fromShape, ShapeNum toShape, ShapeNum subShape, animptr& fromAnim, animptr& toAnim)
{
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(fromShape);
	ShapeDescPtr	sdptr2 = SHAPESTUFF.GetShapePtr(toShape);
			
	if (	(SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
		&&	(SHAPESTUFF.GetShapeScale(sdptr2) == SHP_GRP)	)
	{
		UByteP		instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		UByteP		instr_ptr2 = (UByteP )sdptr2 + sdptr2->liveshpref;
		MinAnimData*	mad;
		MinAnimData*	mad2;
		animptr		adptr = fromAnim;
		animptr		adptr2 = toAnim;
		UWord		instruction, instruction2;

		forever
		{
			instruction = (UWord )*instr_ptr;
			instr_ptr ++;

			instruction2 = (UWord )*instr_ptr2;
			instr_ptr2 ++;

			if (	(instruction == dogroupno)
				&&	(instruction2 == dogroupno)	)
			{
				DOGROUP_PTR temp = (DOGROUP_PTR)instr_ptr;
				DOGROUP_PTR temp2 = (DOGROUP_PTR)instr_ptr2;

				mad = (MinAnimData*) adptr;
				mad2 = (MinAnimData*) adptr2;

				mad2->IsInvisible = mad->IsInvisible;

				temp2->xoffset = temp->xoffset;
				temp2->yoffset = temp->yoffset;
				temp2->zoffset = temp->zoffset;
				temp2->shapenum = subShape;

				adptr += SHAPE.GetElementAnimOffset((ShapeNum)temp->shapenum);
				adptr2 += SHAPE.GetElementAnimOffset((ShapeNum)temp2->shapenum);

				instr_ptr += sizeof(DOGROUP);
				instr_ptr2 += sizeof(DOGROUP);
			}
			else
				break;
		}
	}
}

void	shape::GroupMemberInherit(ItemBasePtr launcher, ShapeNum toShape, ShapeNum subShape,  animptr& toAnim)
{
	ShapeDescPtr	sdptr2 = SHAPESTUFF.GetShapePtr(toShape);
	const int MAXHORI=METRES2000,MAXVERT=METRES500,SQRT_MH2_MH2_MV2=METRES3000;
	sdptr2->sx=MAXHORI>>4;
	sdptr2->sz=MAXHORI>>4;
	sdptr2->sy=MAXVERT>>4;
	sdptr2->Size=SQRT_MH2_MH2_MV2;

	if ((SHAPESTUFF.GetShapeScale(sdptr2) == SHP_GRP)	)
	{
		UByteP		instr_ptr2 = (UByteP )sdptr2 + sdptr2->liveshpref;
		MinAnimData*	mad;
		MinAnimData*	mad2;
		animptr		adptr2 = toAnim;
		UWord		instruction, instruction2;
		AirStrucPtr SAG=AirStrucPtr(*launcher);
		int	grouplpos=SAG->fly.originalformpos&InFormMAX, 
			groupwpos=0;
		int totalac=SAG->fly.numinsag;
		SingleFormation	
			wingmanpos=Aircraft_Formations[(SAG->formation&FORMTYPE_WING)>>FORMTYPE_WING_SH];
		int perfl=wingmanpos->GetPerFl(totalac);
		AirStrucPtr l=SAG->fly.expandedsag;
		AirStrucPtr w=l;
		int		aclpos=w->fly.originalformpos&InFormMAX;
		int		acwpos=w->fly.originalformpos&InWingMAX; 

		forever
		{

			instruction2 = (UWord )*instr_ptr2;
			instr_ptr2 ++;

			if (	(instruction2 == dogroupno)	)
			{
				DOGROUP_PTR temp2 = (DOGROUP_PTR)instr_ptr2;

				mad2 = (MinAnimData*) adptr2;

				
				bool	invisible=true;
				COORDS3D* p=NULL;
				if (aclpos==grouplpos&&acwpos==groupwpos)
				{
					invisible=false;
					p=&w->World;
					w=w->Follower();
					if (!w)
						w=l=l->fly.nextflight;
					if (w)
					{
						aclpos=w->fly.originalformpos&InFormMAX; 
						acwpos=w->fly.originalformpos&InWingMAX; 
					}
					else
						aclpos=-1;
				}
				groupwpos++;
				if (groupwpos==perfl)
				{
					groupwpos=0;
					grouplpos++;
				}


				mad2->IsInvisible = invisible;

				if (!invisible)
				{
					temp2->xoffset = p->X-launcher->World.X;
					temp2->yoffset = p->Y-launcher->World.Y;
					temp2->zoffset = p->Z-launcher->World.Z;
					if (	temp2->xoffset>MAXHORI || temp2->xoffset<-MAXHORI
						||	temp2->zoffset>MAXHORI || temp2->zoffset<-MAXHORI
						||	temp2->yoffset>MAXVERT || temp2->yoffset<-MAXVERT
						)
						mad2->IsInvisible = true;
				}
				temp2->shapenum = subShape;

				adptr2 += SHAPE.GetElementAnimOffset((ShapeNum)temp2->shapenum);

				instr_ptr2 += sizeof(DOGROUP);
			}
			else
				break;
		}
	}




}
void	shape::SimpleGroupItemAnim(animptr& adptr, ShapeNum& shape, SLong index, Coords3D& position)
{
	ShapeDescPtr		sdptr;

	sdptr = SHAPESTUFF.GetShapePtr(shape);
	if ((SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP) && (index > -1))
	{
		UByteP		instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		UWord		instruction;
		DOGROUP_PTR temp;
		SLong		count = 0;

		forever
		{
			instruction = (UWord )*instr_ptr;
			instr_ptr ++;

			if (instruction != dogroupno)
				break;

			temp = (DOGROUP_PTR)instr_ptr;
				
			shape = (ShapeNum)temp->shapenum;

			if (count==index)
			{
				position.X = temp->xoffset;
				position.Y = temp->yoffset;
				position.Z = temp->zoffset;
				break;
			}
			else
			{
				adptr += GetElementAnimOffset(shape);

				instr_ptr += sizeof(DOGROUP);
				count++;
			}
		}
	}
}

void	shape::AllBombsDropped(ItemPtr	ac)
{
	SimpleAircraftAnimData*	aptr;
	ShapeDescPtr			sdptr = SHAPESTUFF.GetShapePtr(ac->shape);
	UByteP					instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
	UWord					instruction;
	DOGROUP_PTR				temp;
	animptr					adptr = ac->Anim;
	ShapeNum				shape;

	instruction = (UWord )*instr_ptr;
	while (instruction == dogroupno)
	{
		aptr = (SimpleAircraftAnimData*)adptr;
		if (!aptr->IsInvisible)
			aptr->bombsdropped = 1;

		instr_ptr ++;

		temp = (DOGROUP_PTR)instr_ptr;
				
		shape = (ShapeNum)temp->shapenum;

		adptr += GetElementAnimOffset(shape);

		instr_ptr += sizeof(DOGROUP);
		instruction = (UWord )*instr_ptr;
	}
}

void	shape::ForceWeaponDamage(	ItemPtr		theItem,
									ItemPtr		theShooter,
									ShapeNum	newShape,
									animptr&	adptr,
									SLong		elementindex,
									SLong		damageloc,
									SLong		damagetype,
									SLong		damageAmount,
									Coords3D*	groupoffset		)
{
	SLong	olddamage = adptr[(int)damageloc];
	SLong	newdamage = olddamage + damageAmount;

	if (newdamage > BS_DEAD)
		newdamage = BS_DEAD;

	if (damageloc && (olddamage != newdamage))
	{
		Squad_Diary.SetAC(theItem,adptr);

		ShapeDescPtr sdptr = SHAPESTUFF.GetShapePtr(newShape);
		if (sdptr->CollisionOffset)
		{
			SLong	oldoffset;
			bool	go;
			UByteP	instr_ptr;
			UWord	instruction;
			SLong	oldcollogcnt = ColLogCnt;
			Bool	oldcolflag;


			BoxCol::ResetCollisionStuff();
			BoxCol::Col_Shooter = theShooter;
			BoxCol::HitterStrength = damageAmount;
			BoxCol::HitterDamageType = damagetype;

			bool	oldState = BoxCol::SetTestState(true);

			if (SHAPESTUFF.GetShapeScale(SHAPESTUFF.GetShapePtr(theItem->shape))!=SHP_GRP)
			{
				elementindex = -1;
				newShape = theItem->shape;
			}

			oldcolflag = CollisionOn;
			oldoffset = HitThisOffset;

			damage_ItemPtr = theItem;
			damage_AnimPtr = adptr;		
			damage_Shape = newShape;	
			damage_GrpElmt = elementindex;		
			damage_Sdptr = (UByteP) sdptr;
			damage_ItemState = newdamage;
			damage_GrpPrev = NULL;
			damage_GrpNext = NULL;
			if ((elementindex != -1) && groupoffset)
			{
				damage_GrpOffset = new MyGroundVector;
				if (damage_GrpOffset)
				{
					damage_GrpOffset->gx=groupoffset->X;
					damage_GrpOffset->gy=groupoffset->Y;
					damage_GrpOffset->gz=groupoffset->Z;
				}
			}
			else
				damage_GrpOffset = NULL;

			go = true;
			HitThisOffset = damageloc;

			lastdamage[0] = UByte(olddamage);
			lastdamptr = &adptr[(int)damageloc];

			CommsDamage = FALSE;
			CollisionOn = FALSE;

			collisionDepth = 0;

			switch (SHAPESTUFF.GetShapeScale(sdptr))
			{
				case SHP_GRP:
					_Error.EmitSysErr(__FILE__":Bad shape type field (SHAPE NUMBER %d)",theItem->shape);
					break;
				case SHP_1CM:
					damage_Scale = 0;										
					break;												
				case SHP_4CM:
					damage_Scale = 2;										
					break;												
				case SHP_16CM:
					damage_Scale = 4;										
					break;
			}

			instr_ptr = (UByteP )sdptr + sdptr->CollisionOffset;

			_Replay.FakeCollisionOn=false;
			while (go)
			{
				instruction = (UWord) *instr_ptr;
				instr_ptr ++;
#ifndef	NDEBUG
				if (instruction > dosetglassrangeno)
					_Error.EmitSysErr(__FILE__":Bad instruction in collision (%d)",instruction);
#endif
				if (	((instruction == doretno) && collisionDepth)
					||	(instruction==doendno))
					break;

				if (_Replay.FakeCollisionOn)
				{
					CollisionOn=FALSE;
					collisionDepth++;
				}

				(*InterpTable[instruction]) (instr_ptr);

				if (_Replay.FakeCollisionOn)
					CollisionOn=TRUE;
			}

			delete damage_GrpOffset;
			damage_GrpOffset = NULL;

			_Replay.FakeCollisionOn=false;
			if (!oldcollogcnt)					
			{									
				FixUpColLog();					
				BoxCol::ProcessEffectQueue(theItem);
			}

			BoxCol::SetTestState(oldState);

			HitThisOffset = oldoffset;
			CommsDamage = FALSE;
			CollisionOn = oldcolflag;
		}

		Squad_Diary.UpdateACDamage();
	}
}

void	shape::BirdLauncherItemAnim(BirdLauncherAnimData*	adptr, Coords3D& itemCoords)
{
	if (!Three_Dee.IsPaused())
	{
		if (adptr->isPregnant)
		{
			if (!adptr->countdown)
			{
				if (	(object_obj3d->realbz.f < 50000.0)
					&& 	(Math_Lib.rnd() > 64000)			)
				{
					ItemPtr			theItem = object_obj3d->ItemPtr;
					Coords3D		theCoords = itemCoords;
					ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(object_obj3d->Shape);
					if (sdptr->LauncherDataSize)
					{
						SLong	instsize = sizeof(DOLAUNCHER) + 1;
						UByteP	instr_ptr = (UByteP )sdptr + sdptr->LauncherDataSize;
						UWord	instruction = (UWord)*instr_ptr;
						DOLAUNCHER_PTR	ptr;
						SLong			nolaunchers = 0;

						instr_ptr++;
						while (instruction == dolauncherno)
						{
							nolaunchers++;
							instruction = (UWord)*instr_ptr;
							instr_ptr++;
						}

						if (nolaunchers)
						{
							nolaunchers = Math_Lib.rnd(nolaunchers);

							instr_ptr = (UByteP)sdptr + sdptr->LauncherDataSize + (nolaunchers*instsize);
							instr_ptr++;
							ptr = (DOLAUNCHER_PTR)instr_ptr;

							theCoords.X += ptr->posx;
							theCoords.Y += ptr->posy;
							theCoords.Z += ptr->posz;
						}
					}

					adptr->countdown = 30000;

					Trans_Obj.LaunchBirds((mobileitem*)theItem,theCoords,(ShapeNum)adptr->theShape,8,*mobileitem::currworld);

					_Miles.PlayDelayed(FIL_SFX_AMB_WINGS,theItem);
				}
			}
			else
			{
				SLong	countdown = adptr->countdown;
				countdown -= View_Point->DrawFrameTime();
				if (countdown < 0)
					countdown = 0;

				adptr->countdown = countdown;
			}
		}
	}
}

SLong	shape::GetTotalPilots(ItemPtr	itm, animptr&	adptr)
{
	SLong			total = 0;
	MinAnimData*	mad;

	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
	if (SHAPESTUFF.GetShapeScale(sdptr)==SHP_GRP)
	{
		UByteP			instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		UWord			instruction;
		DOGROUP_PTR		ptr;
		animptr			tmpadptr = itm->Anim;
		UWord			theShape;
		UByteP			byteAddress = &adptr;

		forever
		{
			instruction = UWord(*instr_ptr);
			instr_ptr ++;

			if (instruction != dogroupno)
				break;

			ptr = DOGROUP_PTR(instr_ptr);
				
			theShape = ptr->shapenum;

			if (byteAddress == &tmpadptr)
			{
				mad = (MinAnimData*)tmpadptr;
				if (	(mad->itemstate < DYING)
					&&	!mad->IsInvisible	)
					total = GetTotalPilots(ShapeNum(theShape));

				break;
			}

			tmpadptr += GetElementAnimOffset(ShapeNum(theShape));
		 
			instr_ptr += sizeof(DOGROUP);
		}
	}
	else
	{
		mad = (MinAnimData*)adptr;
		if (	(mad->itemstate < DYING)
			&&	!mad->IsInvisible	)
			total = GetTotalPilots(itm->shape);
	}

	return total;
}

SLong	shape::GetTotalPilots(ShapeNum	theShape)
{
	SLong			total = 0;

	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(theShape);
	if (sdptr->LauncherDataSize)
	{
		UByteP			instr_ptr = (UByteP)sdptr + sdptr->LauncherDataSize;
		UWord			instruction;
		DOLAUNCHER_PTR	ptr;

		instruction = (UWord) *instr_ptr;
		while (instruction == dolauncherno)
		{
			instr_ptr++;

			ptr = (DOLAUNCHER_PTR)instr_ptr;
			if (ptr->lnchrtype == CT_PILOT)
			{
				total++;
				total += ptr->noChildren;
			}

			instr_ptr += sizeof(DOLAUNCHER);
			instruction = (UWord) *instr_ptr;
		}
	}

	return total;
}

void	shape::GetPilotPos(ItemPtr	itm,UWord index,Coords3D& pos, SWord& relypos)
{
	DOLAUNCHER_PTR	thislaunch = NULL;
	ShapeDescPtr	sdptr;
	UByte			thisscale = 0;
	SLong			count = 0;
	SLong			pilotcnt = 0;
	ShapeNum		theShape = itm->shape;

 	sdptr = SHAPESTUFF.GetShapePtr(theShape);
 	switch (SHAPESTUFF.GetShapeScale(sdptr))
 	{
 		case SHP_1CM:
 			thisscale = 0;
 			break;
 
 		case SHP_4CM:
 			thisscale = 2;
 			break;
 
 		case SHP_16CM:
 			thisscale = 4;
 			break;
 	}

	pos.X = 0;
	pos.Y = 0;
	pos.Z = 0;

	relypos = 0;

	do
	{
		thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(theShape,count++);
		if (thislaunch)
		{
			if (thislaunch->lnchrtype == CT_PILOT)
			{
				pilotcnt++;
				pilotcnt += thislaunch->noChildren;
				if (index < pilotcnt)
				{
					relypos= thislaunch->posy;
					break;
				}
			}
		}
	}
	while (thislaunch);

	LauncherToWorld(itm,(UByteP )thislaunch,thisscale,pos.X,pos.Y,pos.Z,NULL);
}

void	shape::FakeLauncherAnim(animptr&	adptr, ShapeNum	shpno, SLong weappak)
{
	AircraftAnimData	fakeanim;
	animptr				fakeadptr = adptr;
	ShapeNum			fakeshape;
	ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(shpno);
	SLong				wpindex, ltype;

	fakeadptr = (UByteP)&fakeanim;
	fakeshape = (ShapeNum)sdptr->Type.shapenumber;

	InitLauncherAnim(fakeadptr,fakeshape,weappak);

	for (wpindex = 0; wpindex < fakeanim.nolaunchers; wpindex++)
	{
		ltype = fakeanim.weaponlaunchers[wpindex].LauncherType;
		if ((ltype & LT_MASK)==LT_BOMB)
		{
			if (sdptr->LauncherDataSize)
			{
				SimpleAircraftAnimData* aptr = (SimpleAircraftAnimData*)adptr;
		
				aptr->nolaunchers = 1;
				aptr->weaponlaunchers[0] = fakeanim.weaponlaunchers[wpindex];
			}
			break;
		}
	}
}

WeapAnimData* shape::GetSuperLauncher(	itemptr		itm,
										Coords3D&	pos,
									 	UWord&		muzzleDelay,
										UWord&		bombsDropped,	
										SByte 		ltype,
										UWord		*bulletShape	)
{
	ShapeDescPtr		sdptr;
	DOLAUNCHER_PTR		thislaunch = NULL;
	animptr				animdataptr;
	UByteP				instr_ptr;
	ShapeNum			shape;
	ShapeDescPtr		tmpsdptr;
	WeapAnimData*		weapon=NULL;
	MoveGunAnimData*	aptr;
	UByte				thisscale = 0;
	int					cnt;
	ULong				muzindex = 0;
	ShapeNum			scaleshape;								
	SLong				shapeIndex = 0;						
	bool				foundone = false;
	SLong				xpos,ypos,zpos;						


	bombsDropped = 0;
	muzzleDelay = 15;
	shape= scaleshape = itm->shape;								

	animdataptr = itm->Anim;

	aptr = (MoveGunAnimData*) animdataptr;
	sdptr = SHAPESTUFF.GetShapePtr(scaleshape);

	if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
	{
		SLong	tmp;

		if (sdptr->Type.haslaunchers)
		{
			instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
			while (GetGroupElement(instr_ptr,shape,xpos,ypos,zpos))
			{
				ShapeDescPtr	mastersdptr = SHAPESTUFF.GetShapePtr(shape);
				if (mastersdptr->Type.shapenumber)
					shape = ShapeNum(mastersdptr->Type.shapenumber);

				foundone = true;
				break;
			}
		}
	}

	xpos = ypos = zpos = 0;
	if (foundone)
	{
		if (aptr->nolaunchers && aptr->itemstate==ALIVE)
		{
			DOLAUNCHER	fiddledlauncher;
			bool		noFix = false;

			sdptr = SHAPESTUFF.GetShapePtr(shape);	
			switch(SHAPESTUFF.GetShapeScale(sdptr))
			{
				case SHP_1CM:
					thisscale = 0;
					break;												
				case SHP_4CM:
					thisscale = 2;										
					break;												
				case SHP_16CM:
					thisscale = 4;										
					break;
			}

			weapon = &aptr->weaponlaunchers[0];
			if (weapon)
			{
				shapeIndex = weapon->launcherIndex;

				thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(shape,shapeIndex);

				if (weapon->stationshape)
				{
					if (thislaunch)
					{
						if (weapon->LoadedStores)
						{
							DOLAUNCHER_PTR	thislaunch2;

							SLong	index = weapon->Stores - weapon->LoadedStores;
							thislaunch2 = (DOLAUNCHER_PTR) GetLauncherPos(ShapeNum(weapon->stationshape),index);
							if (thislaunch2)
							{
								fiddledlauncher = *thislaunch;
								fiddledlauncher.posx += thislaunch2->posx;
								fiddledlauncher.posy += thislaunch2->posy;
								fiddledlauncher.posz += thislaunch2->posz;
								thislaunch = &fiddledlauncher;
								noFix = true;
							}
						}
					}
				}
			}
			else
				thislaunch = NULL;

			if (thislaunch)
			{
				if (	(thislaunch->lnchrtype < LT_CONTACT)
					||	(thislaunch->lnchrtype > CT_DUMMY)	)
				{
					if (weapon == NULL)
						_Error.EmitSysErr(__FILE__":Weapon launcher index out of range!");
				}

				if (ltype > -1)
				{
					if (weapon)
					{
						if ((weapon->LauncherType & LT_MASK) != ltype)
						{
							thislaunch = NULL;
							weapon = NULL;
						}
						else
						{
							bombsDropped = thislaunch->noChildren;
							if (!noFix)
							{
								SLong	gunno = weapon->currGun;

								bombsDropped = thislaunch->noChildren;
								if (bombsDropped && gunno)
								{
									if (gunno > bombsDropped)
										weapon->currGun = 0;
									else
										thislaunch = (DOLAUNCHER_PTR) ((UByteP)thislaunch + ((1+sizeof(DOLAUNCHER))*gunno));
								}
							}

							muzindex = weapon->LaunchTime & 0x00FF;						
							if (muzindex > MaxMuzzles)									
								muzindex = 0;											
																						
							muzzleDelay = launcherdata[muzindex].firingdelay;			
																						
							if (bulletShape)											
								*bulletShape = (UWord) launcherdata[muzindex].theShape;	
						}

					}
				}
			}

			if (thislaunch)
			{
				xpos = thislaunch->posx << thisscale;
				ypos = thislaunch->posy << thisscale;
				zpos = thislaunch->posz << thisscale;

				if (itm->Status.size >= MOBILESIZE)
				{
					MATRIX   	omat;						
					MATRIX_PTR	obj_matrix = &omat;
					SLong		scaleback;
					mobileitem*	tmpitm = (mobileitem*)itm;

					_matrix.generate2(tmpitm->hdg, tmpitm->pitch, tmpitm->roll, obj_matrix);
		
					scaleback = _matrix.transform(obj_matrix,xpos,ypos,zpos);

					xpos >>= (16-scaleback);
					ypos >>= (16-scaleback);
					zpos >>= (16-scaleback);
				}
			}
		}
	}

	pos.X = xpos;
	pos.Y = ypos;
	pos.Z = zpos;

	return(weapon);
}

void	shape::SwitchToRearGunner(AirStrucPtr	ac, int gunnerNumber)
{
	int	gunnerCount = -1;

	reargunner_cockpitindex = 0;
	if (reargunner_active == false)
	{
		AircraftAnimData*	adptr = (AircraftAnimData*)ac->Anim;
		SLong				index;
		SLong				launchindex;
		DOLAUNCHER_PTR		lptr;

		for (index=0; index < adptr->nolaunchers; index++)
		{
			if ((adptr->weaponlaunchers[index].LauncherType & LT_MASK)==LT_MOVEGUN)
			{
				gunnerCount++;
				if (gunnerCount == gunnerNumber)
					SetRearGunner(ac,index,index);
			}
		}

		if (gunnerCount == -1)
		{
			if (View_Point)
				View_Point->ForceToOutside();
		}
	}
	else
	{
		if (ac == reargunner_item)
		{
			SwitchToPilot();

			AircraftAnimData*	adptr = (AircraftAnimData*)ac->Anim;
			SLong				index;
			SLong				tmplauncher,tmpindex;
			SLong				launchindex;
			DOLAUNCHER_PTR		lptr;
	
			tmpindex = -1;
			for (index=0; index < adptr->nolaunchers; index++)
			{
				if ((adptr->weaponlaunchers[index].LauncherType & LT_MASK)==LT_MOVEGUN)
				{
					gunnerCount++;
					if (gunnerCount == gunnerNumber)
					{
						tmpindex = index;
						break;
					}
				}
			}

			if (tmpindex != -1)
				SetRearGunner(ac,tmpindex,tmpindex);
			else
			{
				if (gunnerCount != -1)
					SwitchToRearGunner(ac);
				else
				{
					if (View_Point)
						View_Point->ForceToOutside();
				}
			}
		}
		else
		{
			SwitchToPilot();
			SwitchToRearGunner(ac);
		}
	}

	if (	Manual_Pilot.ControlledAC2
		&&	(Manual_Pilot.ControlledAC2 == ac)	)
		Trans_Obj.SetTotalAmmo(ac);
}

void	shape::SwitchToPilot(bool entering3d)
{
	if (entering3d)
	{
		reargunner_cockpitindex = 0;
		reargunner_active = false;
	}
	else
	{
		if (reargunner_active == true)
		{
			AircraftAnimData*	adptr = (AircraftAnimData*)reargunner_item->Anim;

			if ((adptr->weaponlaunchers[reargunner_index].LauncherType & LT_MASK) < LT_SMKTRAILS)
			{
				adptr->weaponlaunchers[reargunner_index].LaunchTime = reargunner_launchtime;
				adptr->weaponlaunchers[reargunner_index].LauncherType = reargunner_launcher;
			}

			reargunner_active = false;
		}
	}
}

ShapeNum	shape::GetCockpitShape(Coords3D&	eyepos)
{
	ClassPtr	clsp = Persons2::PlayerSeenAC->classtype;
	ShapeNum	visShape;

	eyepos = reargunner_eyeoffset;
	if (reargunner_active)
	{
		AircraftAnimData*	adptr = (AircraftAnimData*)Persons2::PlayerSeenAC->Anim;		
		SWord	angHdg;
		SWord	angPitch;

		visShape = clsp->gunnerpit[reargunner_cockpitindex].theShape;
		View_Point->GetControlView(angHdg,angPitch);
		ClipGunner(angHdg,angPitch);

		if ((adptr->weaponlaunchers[reargunner_index].LauncherType & LT_MASK) < LT_SMKTRAILS)
		{
			Land_Scape.gunnerDead = false;

			adptr->weaponlaunchers[reargunner_index].hdg = angHdg;
			adptr->weaponlaunchers[reargunner_index].pitch = angPitch;
		}
		else
			Land_Scape.gunnerDead = true;

		eyepos = reargunner_eyeoffset;

#ifndef	NDEBUG
#endif
	}
	else
	{
		visShape = clsp->cockpit1;
	}

	return visShape;
}

SLong	shape::GetTotalFuelLaunchers(ShapeNum	theShape)
{
	SLong			total = 0;

	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(theShape);
	if (sdptr->LauncherDataSize)
	{
		UByteP			instr_ptr = (UByteP)sdptr + sdptr->LauncherDataSize;
		UWord			instruction;
		DOLAUNCHER_PTR	ptr;

		instruction = (UWord) *instr_ptr;
		while (instruction == dolauncherno)
		{
			instr_ptr++;

			ptr = (DOLAUNCHER_PTR)instr_ptr;
			if (ptr->lnchrtype == LT_INTFUEL)
				total++;

			instr_ptr += sizeof(DOLAUNCHER);
			instruction = (UWord) *instr_ptr;
		}
	}

	return total;
}

void	shape::GetFuelPos(ItemPtr	itm,UWord index,Coords3D& pos,SLong launchtype)
{
	DOLAUNCHER_PTR	thislaunch = NULL;
	ShapeDescPtr	sdptr;
	UByte			thisscale = 0;
	SLong			count = 0;
	SLong			fuelcnt = 0;
	ShapeNum		theShape = itm->shape;

 	sdptr = SHAPESTUFF.GetShapePtr(theShape);
 	switch (SHAPESTUFF.GetShapeScale(sdptr))
 	{
 		case SHP_1CM:
 			thisscale = 0;
 			break;
 
 		case SHP_4CM:
 			thisscale = 2;
 			break;
 
 		case SHP_16CM:
 			thisscale = 4;
 			break;
 	}

	pos.X = 0;
	pos.Y = 0;
	pos.Z = 0;

	do
	{
		thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(theShape,count++);
		if (thislaunch)
		{
			if (thislaunch->lnchrtype == launchtype)
			{
				if (index == fuelcnt)
					break;
				else
					fuelcnt++;
			}
		}
	}
	while (thislaunch);

	LauncherToWorld(itm,(UByteP )thislaunch,thisscale,pos.X,pos.Y,pos.Z,NULL);
}

void	shape::GetDirectLauncherPos(ItemPtr	itm,UWord index,Coords3D& pos)
{
	DOLAUNCHER_PTR	thislaunch = NULL;
	ShapeDescPtr	sdptr;
	UByte			thisscale = 0;
	ShapeNum		theShape = itm->shape;

 	sdptr = SHAPESTUFF.GetShapePtr(theShape);
 	switch (SHAPESTUFF.GetShapeScale(sdptr))
 	{
 		case SHP_1CM:
 			thisscale = 0;
 			break;
 
 		case SHP_4CM:
 			thisscale = 2;
 			break;
 
 		case SHP_16CM:
 			thisscale = 4;
 			break;
 	}

	pos.X = 0;
	pos.Y = 0;
	pos.Z = 0;

	thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(theShape,index);

	LauncherToWorld(itm,(UByteP )thislaunch,thisscale,pos.X,pos.Y,pos.Z,NULL);
}

void	shape::ShootFin(AirStrucPtr ac, UByteP	animdata, bool	rightfin)
{
	if (reargunner_active)
	{
		UByte	oldstate = *animdata;
		if (oldstate < 255)
		{
			MoveGunAnimData*	adptr = (MoveGunAnimData*)ac->Anim;
			UWord	gunhdg = adptr->weaponlaunchers[reargunner_index].hdg;
			UWord	gunpitch = adptr->weaponlaunchers[reargunner_index].pitch;
			UWord	hdgMin;
			UWord	hdgMax;
			UWord	pitch;
			if (rightfin)
			{
				hdgMin = ac->classtype->finrhdgmin;
				hdgMax = ac->classtype->finrhdgmax;
			}
			else
			{
				hdgMin = ac->classtype->finlhdgmin;
				hdgMax = ac->classtype->finlhdgmax;
			}
			pitch = ac->classtype->finpitch;

			if (	(gunhdg > hdgMin)
				&&	(gunhdg < hdgMax)
				&&	(gunpitch > 0)
				&&	(gunpitch < pitch)
				&&	(	(reargunner_launcher == LT_RAF_TURRET)
				 	||	(reargunner_launcher == LT_LUF_REARTOP))
				&&	(Math_Lib.rnd() < 1024) )
			{
				UWord	newstate = oldstate + 8;
				if (newstate > 255)	newstate = 255;

				ForceDamage(ac,ac,animdata,BitStates(newstate));
			}
		}
	}
}

SLong	shape::MostDamagedGroupItemAnim(animptr& adptr, ShapeNum& shape, Coords3D& position)
{
	ShapeDescPtr		sdptr;
	SLong				chosenindex = -2;

	sdptr = SHAPESTUFF.GetShapePtr(shape);
	if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
	{
		UByteP		instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		UWord		instruction;
		DOGROUP_PTR temp;
		SLong		count = 0;
		SLong		damindex;
		SLong		totdamage,maxdamage,flagend;
		MinAnimData*	mad;
		DOGROUP_PTR	chosenptr = NULL;
		static SLong		grplist[64];
		static DOGROUP_PTR	ptrlist[64];
		static animptr		adptrlist[64];
		animptr				tmpadptr = adptr;

		SLong		totcnt = 0;

		chosenindex = -1;

		maxdamage = -1;

		forever
		{
			instruction = (UWord )*instr_ptr;
			instr_ptr ++;

			if (instruction != dogroupno)
				break;

			temp = (DOGROUP_PTR)instr_ptr;
				
			shape = (ShapeNum)temp->shapenum;
			mad = (MinAnimData*)tmpadptr;
			if (	!mad->IsInvisible
				&&	(mad->itemstate != DEAD)	)
			{
				sdptr = SHAPESTUFF.GetShapePtr(shape);
				damindex = sdptr->DamageOffset;
				if (damindex)
				{
					grplist[totcnt] = count;
					ptrlist[totcnt] = temp;
					adptrlist[totcnt] = tmpadptr;

					if (count > 1)			
						totcnt++;

					flagend = SHAPE.GetAnimDataSize(shape);

					totdamage = 0;

					for (int k=damindex;k<flagend;k++)
						totdamage+=tmpadptr[k];

					if (totdamage > maxdamage)
					{
						maxdamage = totdamage;
						chosenindex = count;
						chosenptr = temp;
						adptr = tmpadptr;
					}
				}
			}

			tmpadptr += GetElementAnimOffset(shape);

			instr_ptr += sizeof(DOGROUP);
			count++;
		}

		if (chosenptr)
		{
			SLong	randno = Math_Lib.rnd();
			SLong	random_shift = 12;
			SLong	random_chance = 4096;

			if (	(chosenindex == 1)
				&&	(totcnt > 0)	)
			{
				random_shift = 16;
				random_chance = 65536;
			}

			if (randno < random_chance)
			{
				randno = (totcnt*randno)>>random_shift;
				chosenindex = grplist[randno];
				chosenptr = ptrlist[randno];
				adptr = adptrlist[randno];
			}

			position.X = chosenptr->xoffset;
			position.Y = chosenptr->yoffset;
			position.Z = chosenptr->zoffset;
		}
	}

	return chosenindex;
}

SLong	shape::DetachUnwantedVapourStreams(itemptr	itm)
{
	MinAnimData*		aptr = (MinAnimData*) itm->Anim;
	UWord				noLaunchers;
	ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(itm->shape);
	SLong				newlife = 0;

	if (	(SHAPESTUFF.GetShapeScale(sdptr) != SHP_GRP)
		&&	(sdptr->Type.VapourType != TRAIL_OFF)		)
	{
		noLaunchers = aptr->nolaunchers;
		if (noLaunchers)				
		{
			int					index;
			WeapAnimData*		weapon;
			MoveGunAnimData*	adptr = (MoveGunAnimData*) itm->Anim;

			if (noLaunchers == MAX_WEAP_LAUNCHERS)
				noLaunchers--;

			pTrailItm = itm;

			for (index=0; index < noLaunchers; index++)
			{
				weapon = &adptr->weaponlaunchers[index];
				if (weapon && weapon->hdg)
				{
					if ((weapon->LauncherType & LT_MASK) == LT_SMKTRAILS)
					{
						newlife = DetatchVapourStream(weapon->hdg,500,false);
						if (newlife==0)
						{
							if (weapon->hdg < 0)
								newlife = -1;	

							weapon->hdg = 0;	
						}
					}
				}
			}
		}
	}

	return(newlife);
}

bool	shape::SafestPlace(ItemPtr	tmpitem, ItemPtr blokeitem, Coords3D& position)
{
	ShapeDescPtr	sdptr;
	bool			foundone = false;
	Coords3D		currloc = blokeitem->World;
	ShapeNum		theShape;
	SLong			biggestsize;
	animptr			adptr;
	MinAnimData*	mad;
	bool			trythis;
	DOGROUP_PTR 	temp;
	SLong			deltax,deltaz;
	ULong			nearest,squared;

	sdptr = SHAPESTUFF.GetShapePtr(blokeitem->shape);
	biggestsize = sdptr->Size;

	nearest = 0xFFFFFFFF;

	while (tmpitem)
	{
		if (	(tmpitem->Status.size < MOVINGSIZE)
			&&	(tmpitem->uniqueID.count != RunwaySBAND)
			&&	(tmpitem->uniqueID.count != RunwayEBAND)	)
		{
			adptr = tmpitem->Anim;
			sdptr = SHAPESTUFF.GetShapePtr(tmpitem->shape);
			if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
			{
				UByteP			instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
				UWord			instruction;

				forever
				{
					instruction = (UWord )*instr_ptr;
					instr_ptr ++;

					if (instruction != dogroupno)
						break;

					temp = (DOGROUP_PTR)instr_ptr;
					
					theShape = (ShapeNum)temp->shapenum;
					mad = (MinAnimData*)adptr;
					if (	!mad->IsInvisible
						&&	(mad->itemstate == ALIVE)	)
					{
						sdptr = SHAPESTUFF.GetShapePtr(theShape);							
						if (sdptr->Size >= biggestsize)
						{
							biggestsize = sdptr->Size;

							deltax = tmpitem->World.X + temp->xoffset - blokeitem->World.X;
							deltaz = tmpitem->World.Z + temp->zoffset - blokeitem->World.Z;

							squared = ULong((deltax*deltax)+(deltaz*deltaz));
							if (squared < nearest)
							{
								nearest = squared;
							
								foundone = true;

								position.X = tmpitem->World.X + temp->xoffset;
								position.Y = tmpitem->World.Y + temp->yoffset;
								position.Z = tmpitem->World.Z + temp->zoffset;
							}
						}
					}

					adptr += GetElementAnimOffset(theShape);
					instr_ptr += sizeof(DOGROUP);
				}
			}
			else
			{
				mad = (MinAnimData*)adptr;
				if (	!mad->IsInvisible
					&&	(mad->itemstate == ALIVE)	
					&&	(sdptr->Size >= biggestsize)	)
				{
					biggestsize = sdptr->Size;

					deltax = tmpitem->World.X - blokeitem->World.X;
					deltaz = tmpitem->World.Z - blokeitem->World.Z;

					squared = ULong((deltax*deltax)+(deltaz*deltaz));
					if (squared < nearest)
					{
						nearest = squared;
				
						foundone = true;

						position.X = tmpitem->World.X;
						position.Y = tmpitem->World.Y;
						position.Z = tmpitem->World.Z;
					}
				}
			}
		}

		tmpitem = tmpitem->Next;
	}

	return foundone;
}

bool	shape::CheckForDamage(ItemPtr	tmpitem, Coords3D&	pos)
{
	ShapeDescPtr	sdptr;
	bool			foundone = false;
	ShapeNum		theShape;
	animptr			adptr;
	MinAnimData*	mad;
	DOGROUP_PTR 	temp;
	SLong			deltax,deltaz,distance;
	SLong			nearest;
	WorldStuff*		worldptr = mobileitem::currworld;
	UWord			uniqueid = tmpitem->SGT;
	ItemPtr			firstitem;
	MinAnimData*	foundMAD=NULL;
	SLong			trucksize = SHAPESTUFF.GetShapePtr(tmpitem->shape)->Size<<5;
	SLong			elementsize;


	nearest = 10000;

	firstitem = worldptr->getfirstitem(worldptr->GetSector(tmpitem));
	while (firstitem)
	{
		if (	(firstitem != tmpitem)
			&&	(firstitem->SGT == uniqueid)
			&&	(firstitem->Status.size < MOVINGSIZE)
			&&	(firstitem->uniqueID.count != RunwaySBAND)
			&&	(firstitem->uniqueID.count != RunwayEBAND)	)
		{
			adptr = firstitem->Anim;
			sdptr = SHAPESTUFF.GetShapePtr(firstitem->shape);
			if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
			{
				UByteP			instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
				UWord			instruction;

				forever
				{
					instruction = (UWord )*instr_ptr;
					instr_ptr ++;

					if (instruction != dogroupno)
						break;

					temp = (DOGROUP_PTR)instr_ptr;
					
					theShape = (ShapeNum)temp->shapenum;
					mad = (MinAnimData*)adptr;
					if (	!mad->IsInvisible
						&&	!mad->repair		)
					{
						elementsize = SHAPESTUFF.GetShapePtr(theShape)->Size<<5;
						if (elementsize > trucksize)
						{
							deltax = firstitem->World.X + temp->xoffset - tmpitem->World.X;
							deltaz = firstitem->World.Z + temp->zoffset - tmpitem->World.Z;

							fastMath.FloatToInt(&distance,fastMath.FastSqrt(float((deltax*deltax)+(deltaz*deltaz))));
							distance -= elementsize;
							distance=distance<0?-distance:distance;
							if (distance < nearest)
							{
								pos.X = firstitem->World.X + temp->xoffset;
								pos.Z = firstitem->World.Z + temp->zoffset;
								nearest = distance;
								foundMAD = mad;
							}
						}
					}

					adptr += GetElementAnimOffset(theShape);
					instr_ptr += sizeof(DOGROUP);
				}
			}
			else
			{
				mad = (MinAnimData*)adptr;
				if (	!mad->IsInvisible
					&&	!mad->repair		)
				{
					elementsize = sdptr->Size<<5;
					if (elementsize > trucksize)
					{
						deltax = firstitem->World.X - tmpitem->World.X;
						deltaz = firstitem->World.Z - tmpitem->World.Z;

						fastMath.FloatToInt(&distance,fastMath.FastSqrt(float((deltax*deltax)+(deltaz*deltaz))));
						distance -= elementsize;
						distance=distance<0?-distance:distance;
						if (distance < nearest)
						{
							pos.X = firstitem->World.X;
							pos.Z = firstitem->World.Z;
							nearest = distance;
							foundMAD = mad;
						}
					}
				}
			}
		}
		firstitem = firstitem->Next;
	}

	if (foundMAD && (foundMAD->itemstate != ALIVE))
	{
		foundone = true;
	}

	return foundone;
}

void	shape::DoDrawTrail(	UByteP				instr_ptr,
							Coords3DList*		currpoint,
							MyGroundVectorPtr	WCylStartP,
							MyGroundVectorPtr	WCylEndP,
							SLong				fadedepth,
							SLong				dist0,
							SLong				dist1,
							SLong				oldrad	)
{
	DOSMKTRAIL_PTR	ptr = (DOSMKTRAIL_PTR) instr_ptr;
	UByteP			tmpinstptr;
	SLong			radius;
	SLong			dx, dy, dz;
	SWord			MaxRadius, Degrade;
 	SWord			ThisDepth = (ptr->MaxTransparency * 255)>>2;
	UWord			FrameNo;
	SWord			minx, miny;
	SWord			MaxDepth = 64;
	ImageMapNumber	theImap;
	ImageMapNumber	theImap2;
	SWord			minx2,miny2,maxx2,maxy2;
	SWord			realfade = fadedepth;
	SLong			fadetime;
	SLong			lifegone;
	UWord			noframes = ptr->noframes - 1;
	SLong			realdist;
	SLong			linelength;

	radius = currpoint->radius;
	fadetime = currpoint->LifeTime - currpoint->FadeTime;
 	if (radius && (fadetime > 0))
	{
		lifegone = currpoint->LifeTime - currpoint->lifeleft;
 		if (lifegone > currpoint->FadeTime)
 		{
 			lifegone -= currpoint->FadeTime;
 			if (lifegone<0) lifegone=0;
 			realfade = (lifegone * fadedepth)/fadetime;
 			realfade = fadedepth - realfade;
 			if (realfade < 0)
 				realfade = 0;

 			if (realfade > 255)
 				realfade = 255;

 			ThisDepth = realfade;

 			FrameNo = noframes*lifegone;
 			FrameNo /= fadetime;
 		}
 		else
 		{
 			if (lifegone < 0)
 				lifegone=0;	 

 			ThisDepth = fadedepth;
 			if (ptr->frametime)
 			{
 				UWord	framepoo = lifegone / ptr->frametime;
 				ULong	frametot = framepoo * ptr->frametime;

 				FrameNo = ((lifegone - frametot)*noframes)/ptr->frametime;
 			}
 			else
 				FrameNo = 0;
 		}

 		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,ThisDepth);

		realdist = (dist0 + dist1)>>1;
 		if (realdist < ptr->FadeDist)
 		{
			SLong		linelength;
			SLong		avdiameter = oldrad + radius;
			SLong		pixpercyl;
			Float		fdx, fdy, fdz;
			D3DVALUE	fLineLength;
			D3DVALUE	v1x,v0x;
			D3DVALUE	v1y,v0y;
			D3DVALUE	v1z,v0z;

			newco[1].getPosition(v1x,v1y,v1z);
			newco[0].getPosition(v0x,v0y,v0z);

			fdx = v1x-v0x;
			fdy = v1y-v0y;
			fdz = v1z-v0z;

			fLineLength = fastMath.FastSqrt(D3DVALUE((fdx*fdx)+(fdy*fdy)+(fdz*fdz)));
			fastMath.FloatToInt(&linelength,fLineLength);

			Smoke_Trails.SetVisibility(fdx,fdy,fdz,fLineLength);

			pixpercyl = linelength / avdiameter;
 			
			minx = 0;
 			miny = 0;

 			theImap = (ImageMapNumber) ptr->Imagemap;
 			theImap2 = (ImageMapNumber) ptr->Imagemap2;
 			if (theImap)
 			{
 				ImageMapDescPtr imptr;
 				SLong			nofx;
 				SLong			stepy, stepx;

 				if (theImap2)
 				{
 					imptr = Image_Map.GetImageMapPtr(theImap2);

 					nofx = imptr->w / ptr->width2;
 					stepy = FrameNo / nofx;
 					stepx = FrameNo - (stepy*nofx);

 					minx2 = ptr->minix2;
 					miny2 = ptr->miniy2;

 					minx2 += stepx*ptr->width2;
 					miny2 += stepy*ptr->height2;

 					maxx2 = minx2 + ptr->width2;
 					maxy2 = miny2 + ptr->height2;
 				}

 				if (ptr->framelimit && (FrameNo >= ptr->framelimit))
 				{
 					SWord	framefrac = FrameNo / ptr->framelimit;
 					SWord	framestep = framefrac * ptr->framelimit;

 					FrameNo -= framestep;

 					minx = 0;
 					miny = 0;

 					theImap = (ImageMapNumber) (ptr->Imagemap + framefrac);
 				}
 				else
 				{
 					minx = ptr->MinIx;
 					miny = ptr->MinIy;
 				}

 				imptr = Image_Map.GetImageMapPtr(theImap);

 				nofx = imptr->w / ptr->Width;
 				stepy = FrameNo / nofx;
 				stepx = FrameNo - (stepy*nofx);

 				minx += stepx*ptr->Width;
 				miny += stepy*ptr->Height;
 			}

			Smoke_Trails.imagemap0 = theImap;
			Smoke_Trails.imagemap1 = theImap2;
			Smoke_Trails.minix0 = minx;
			Smoke_Trails.miniy0 = miny;
			Smoke_Trails.maxix0 = minx + ptr->Width;
			Smoke_Trails.maxiy0 = miny + ptr->Height;
			Smoke_Trails.minix1 = minx2;
			Smoke_Trails.miniy1 = miny2;
			Smoke_Trails.maxix1 = maxx2;
			Smoke_Trails.maxiy1 = maxy2;
			Smoke_Trails.fadedepth = ThisDepth;
			Smoke_Trails.oldradius = oldrad;
			Smoke_Trails.radius = radius;
			Smoke_Trails.distance = realdist;
			Smoke_Trails.traillength = linelength;
			Smoke_Trails.WCylStartP = WCylStartP;
			Smoke_Trails.WCylEndP = WCylEndP;
			Smoke_Trails.dist0 = dist0;
			Smoke_Trails.dist1 = dist1;
			Smoke_Trails.vertex0 = 0;
			Smoke_Trails.vertex1 = 1;

			Smoke_Trails.CalcCylinder();

 			switch (ptr->TrailType)
 			{
 				case SMK_SCATTER:
 				{
 					MaxRadius = (7*oldrad)>>3;

  					if (pixpercyl > MaxDepth)
  						pixpercyl = MaxDepth;

 					pixpercyl = (pixpercyl * ThisDepth)/100;
 					pixpercyl = (pixpercyl*ptr->Density)>>7;

					Smoke_Trails.pixpercyl = pixpercyl;
					Smoke_Trails.maxradius = MaxRadius;
					
					Smoke_Trails.CheckNearest();
 					Smoke_Trails.ParticleCylinderImapd();
 				}
 				break;
 				case SMK_STREAM:
 				{
 					SLong	realdist2 = (realdist << 7) / 7500;
 					if (realdist2 <= 0)
 						realdist2 = 128;

 					if (realdist2 > 65535)
 						realdist2 = 65535;

					Smoke_Trails.distance = realdist2;

					Smoke_Trails.CheckNearest();
 					Smoke_Trails.ParticleStreamImapd();
 				}
 				break;
 				case SMK_HEAVY_STREAM:
 				{
 					if (realdist < 6000)
 					{
 						MaxRadius = (7*oldrad)>>3;

 						pixpercyl = ThisDepth * ptr->Density;

						Smoke_Trails.pixpercyl = pixpercyl;
						Smoke_Trails.maxradius = MaxRadius;

						Smoke_Trails.CheckNearest();
 	 					Smoke_Trails.ParticleCylinderImapd();
 					}
 					else
 						Smoke_Trails.imaptrailcylWrapped();
 				}
 				break;
 				case SMK_LINES:
 				break;
 				case SMK_FISHPOO:
 				{
 					Smoke_Trails.imaptrailcylWrapped();
 				}
 				break;
 				case SMK_TRACER:
 				break;
 				case SMK_ENGINEFIRE:
 				{
 					if (realdist < 6000)
 					{
 						MaxRadius = (7*oldrad)>>3;

 						pixpercyl = ThisDepth * ptr->Density;

						Smoke_Trails.pixpercyl = pixpercyl;
						Smoke_Trails.maxradius = MaxRadius;

						Smoke_Trails.minix0 = minx2;
						Smoke_Trails.miniy0 = miny2;
						Smoke_Trails.maxix0 = maxx2;
						Smoke_Trails.maxiy0 = maxy2;

						Smoke_Trails.minix1 = Smoke_Trails.miniy1 = 0;
						Smoke_Trails.maxix1 = Smoke_Trails.maxiy1 = 64;

						Smoke_Trails.imagemap0 = Smoke_Trails.imagemap1;

						Smoke_Trails.CheckNearest();
 						if (currpoint->isFirst)
 	 						Smoke_Trails.DblParticleCylinderImapd();
 						else
 							Smoke_Trails.ParticleCylinderImapd();
 					}
 					else
					{
						Smoke_Trails.miniy0 = miny;
						Smoke_Trails.maxiy0 = miny+ptr->Height;

 						Smoke_Trails.imaptrailcylWrapped();
					}
 				}
 				break;
 				case SMK_CONTRAIL:
 				{
 					if (realdist < 6000)
 					{
 						MaxRadius = (7*oldrad)>>3;

 						pixpercyl = ThisDepth * ptr->Density;

						Smoke_Trails.pixpercyl = pixpercyl;

						Smoke_Trails.maxradius = MaxRadius;
						Smoke_Trails.minix0 = minx2;
						Smoke_Trails.miniy0 = miny2;
						Smoke_Trails.maxix0 = maxx2;
						Smoke_Trails.maxiy0 = maxy2;
				
						Smoke_Trails.CheckNearest();
 						if (currpoint->isFirst)
 	 						Smoke_Trails.FadeParticleCylinderImapd();
 						else
 							Smoke_Trails.ParticleCylinderImapd();
 					}
 					else
					{
						Smoke_Trails.miniy0 = miny;
						Smoke_Trails.maxiy0 = miny+ptr->Height;

 						Smoke_Trails.imaptrailcylWrapped();
					}
 				}
 				break;
 			}

			Smoke_Trails.Restore();
 		}
 		else
 		{
 			if (ptr->Colour)
 			{
 				DOLINE	tmpinst2;
 				DOSETCOLOUR256	tmpinst3;

 				tmpinst3.basecolour = ptr->Colour<<1;
 				tmpinst3.spread = 0;				 
 				tmpinst3.imap = 0xFF;

 				tmpinstptr = (UByteP) &tmpinst3;
 				dosetcolour256(tmpinstptr);		
 												
 				tmpinst2.start_vertex = 0;		
 				tmpinst2.end_vertex = 1;		
 												
 				tmpinstptr = (UByteP) &tmpinst2;

 				doline(tmpinstptr);

				Smoke_Trails.DuffButNecessary();
 			}					   
 		}

		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,SMOKED_OFF);
 	}
}

Bool	shape::ClipCylinder(DoPointStruc	&dp0,
							DoPointStruc	&dp1,
							DoPointStruc	&dp2,
							DoPointStruc	&dp3,
							SLong			xRadius,
							SLong			yRadius	)
{

	Bool	Clipped = TRUE;
																
	return(Clipped);
}

bool	shape::GetLauncherPoint(ItemPtr	itm, SLong& index, SLong ltype, Coords3D& pos, SLong& xoffset)
{
	ShapeNum		theShape = itm->shape;
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(theShape);
	SLong			thisscale = -1;
	DOLAUNCHER_PTR	thislaunch;
	bool			retval = false;

	pos = itm->World;

	switch (SHAPESTUFF.GetShapeScale(sdptr))
	{
	case SHP_GRP:
		break;
	case SHP_1CM:
		thisscale = 0;
		break;
	case SHP_4CM:
		thisscale = 2;
		break;
	case SHP_16CM:
		thisscale = 4;
		break;
	}

	if (thisscale > -1)
	{
		do
		{
			thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(theShape,index++);
			if (thislaunch && (thislaunch->lnchrtype==ltype))
			{
				xoffset = thislaunch->posx;
				LauncherToWorld(itm,(UByteP) thislaunch,thisscale,pos.X,pos.Y,pos.Z,NULL);
				retval = true;
				break;
			}
		}
		while (thislaunch);
	}

	return retval;
}

bool	shape::SufficientDamage(const ItemPtr itm, void*	groupptr)
{
	bool	retval = true;
	if (groupptr)
	{
		DOGROUP_PTR	ptr = (DOGROUP_PTR)groupptr;

		if (ptr->element_number < 50)
			retval = false;
	}
	return retval;
}

void	shape::GetEyePointAndHdg(ItemPtr	itm, Coords3D&	pos)
{
	SLong			searchindex = -1;
	SLong			index = 0;
	ShapeNum		theShape = itm->shape;
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(theShape);
	SLong			thisscale = -1;
	DOLAUNCHER_PTR	thislaunch;

	pos = itm->World;

	reargunner_eyeoffset.X = 0;
	reargunner_eyeoffset.Y = 0;
	reargunner_eyeoffset.Z = 0;

	switch (SHAPESTUFF.GetShapeScale(sdptr))
	{
	case SHP_GRP:
		break;
	case SHP_1CM:
		thisscale = 0;
		break;
	case SHP_4CM:
		thisscale = 2;
		break;
	case SHP_16CM:
		thisscale = 4;
		break;
	}

	if (thisscale > -1)
	{
		do
		{
			thislaunch = (DOLAUNCHER_PTR) GetLauncherPos(theShape,index++);
			if (	thislaunch
				&&	(thislaunch->lnchrtype==CT_EYE)	)
			{
				searchindex++;
				if (searchindex == reargunner_cockpitindex)
				{
					thisscale += 10;

					pos.X = buffetData.delta.X + (thislaunch->posx << thisscale);
					pos.Y = buffetData.delta.Y + (thislaunch->posy << thisscale);
					pos.Z = buffetData.delta.Z + (thislaunch->posz << thisscale);

					if (reargunner_active)
					{
						Coords3D	pivot;
						MoveGunAnimData*	adptr = (MoveGunAnimData*)itm->Anim;
						ANGLES		weaphdg,weappitch;
						D3DVECTOR	ori;
						SLong		tmpx,tmpy,tmpz;

						SWord	angHdg, angPitch, hdg, pitch;

						hdg = Persons2::PlayerSeenAC->classtype->gunnerpit[reargunner_cockpitindex].eyeHdg;
  						pitch = Persons2::PlayerSeenAC->classtype->gunnerpit[reargunner_cockpitindex].eyePitch;

						View_Point->GetControlViewNewEye(hdg,pitch,angHdg,angPitch);

						ClipGunner(angHdg,angPitch);

						if ((adptr->weaponlaunchers[reargunner_index].LauncherType & LT_MASK) < LT_SMKTRAILS)
						{
							adptr->weaponlaunchers[reargunner_index].hdg = angHdg;
							adptr->weaponlaunchers[reargunner_index].pitch = angPitch;
						}

#ifndef	NDEBUG
#endif
				
						weaphdg = Angles(adptr->weaponlaunchers[reargunner_index].hdg + hdg);
 						if (UWord(hdg) > ANGLES_90Deg)
 							weappitch = Angles(-adptr->weaponlaunchers[reargunner_index].pitch);
 						else
							weappitch = Angles(adptr->weaponlaunchers[reargunner_index].pitch);

						pivot.X = reargunner_pivotx << thisscale;
						pivot.Y = reargunner_pivoty << thisscale;
						pivot.Z = reargunner_pivotz << thisscale;

						tmpx = pos.X;
						tmpy = pos.Y;
						tmpz = pos.Z;

						MovePointWRTGun(weaphdg,weappitch,pivot,pos,ori);

						reargunner_eyeoffset = pos;
						reargunner_eyeoffset.X -= tmpx;
						reargunner_eyeoffset.Y -= tmpy;
						reargunner_eyeoffset.Z -= tmpz;

						LauncherToWorld(itm,pos);

						pos.X >>= 10;
						pos.Y >>= 10;
						pos.Z >>= 10;

						pos.X += itm->World.X;
						pos.Y += itm->World.Y;
						pos.Z += itm->World.Z;
					}
					else
					{
						LauncherToWorld(itm,pos);

						pos.X >>= 10;
						pos.Y >>= 10;
						pos.Z >>= 10;

						pos.X += itm->World.X;
						pos.Y += itm->World.Y;
						pos.Z += itm->World.Z;

						reargunner_eyeoffset = buffetData.delta;
					}

					break;
				}
			}
		}
		while (thislaunch);
	}
}

void	shape::ClipGunner(SWord&	angHdg, SWord&	angPitch)
{
	SWord	fiddle_arcHdg = gunner_arcHdg - ANGLES_5Deg;
	SWord	fiddle_arcPitch = gunner_arcPitch - ANGLES_5Deg;
	SWord	maxHdg = gunner_minHdg + fiddle_arcHdg;
	SWord	maxPitch = gunner_minPitch + fiddle_arcPitch;
	SLong	absarc;

	if (angHdg < 0)
	{
		absarc = SLong(UWord(angHdg) - UWord(gunner_minHdg));
		if (absarc > fiddle_arcHdg)
			angHdg = maxHdg;
		else
		{
			if (absarc < 0)
				angHdg = gunner_minHdg;
		}
	}
	else
	{
		absarc = angHdg - gunner_minHdg;
		if (absarc > fiddle_arcHdg)
			angHdg = maxHdg;
		else
		{
			if (absarc < 0)
				angHdg = gunner_minHdg;
		}
	}

	if (angPitch < 0)
	{
		absarc = SLong(UWord(angPitch) - UWord(gunner_minPitch));
		if (absarc > fiddle_arcPitch)
			angPitch = maxPitch;
		else
		{
			if (absarc < 0)
				angPitch = gunner_minPitch;
		}
	}
	else
	{
		absarc = angPitch - gunner_minPitch;
		if (absarc > fiddle_arcPitch)
			angPitch = maxPitch;
		else
		{
			if (absarc < 0)
				angPitch = gunner_minPitch;
		}
	}
}

void	shape::WeaponToWorld(	itemptr		itm,
								void*		weapptr,
								void*		position,
								UByte		thisscale,
								SLong& 		xpos,
								SLong& 		ypos,
								SLong& 		zpos,
								MyGroundVectorPtr	goffset	)
{
	DOLAUNCHER_PTR		thislaunch = (DOLAUNCHER_PTR) position;
	WeapAnimData*		weapon = (WeapAnimData*)weapptr;

	if (weapon && thislaunch)
	{
		MoveGunAnimData* adptr = (MoveGunAnimData*)itm->Anim;
		ANGLES		weaphdg;
		ANGLES		weappitch;
		bool		swivelgun = false;
		Coords3D	theGunPoint;

		theGunPoint.X = thislaunch->posx << thisscale;
		theGunPoint.Y = thislaunch->posy << thisscale;
		theGunPoint.Z = thislaunch->posz << thisscale;

		if (	(itm == Persons2::PlayerSeenAC)
			&&	reargunner_active
			&&	(weapon == &adptr->weaponlaunchers[reargunner_index])	)
			swivelgun = true;
		else
		{
			if ((weapon->LauncherType & LT_MASK) == LT_MOVEGUN)
				swivelgun = true;
		}

		if (swivelgun)
		{
			Coords3D	thePivot;
			D3DVECTOR	gunori;

			thePivot.X = thislaunch->pivotx << thisscale;			
			thePivot.Y = thislaunch->pivoty << thisscale;		
			thePivot.Z = thislaunch->pivotz << thisscale;

			weaphdg = Angles(weapon->hdg);
			weappitch = Angles(weapon->pitch);

			MovePointWRTGun(weaphdg,weappitch,thePivot,theGunPoint,gunori);

			if (itm == Persons2::PlayerSeenAC)
				((AirStrucPtr)itm)->fly.pModel->SetGunOri(gunori.x,gunori.y,gunori.z);
		}
		else
		{
			weapon->hdg = 0;
			weapon->pitch = 0;
		}

#ifdef	_BOMBBUG_
		if ((weapon->LauncherType & LT_MASK)==LT_BOMB)
			::AfxTrace("%d,%d,%d  -->  ",theGunPoint.X,theGunPoint.Y,theGunPoint.Z);
#endif
		LauncherToWorld(itm,theGunPoint);

#ifdef	_BOMBBUG_
		if ((weapon->LauncherType & LT_MASK)==LT_BOMB)
			::AfxTrace("%d,%d,%d\n",theGunPoint.X,theGunPoint.Y,theGunPoint.Z);
#endif
		theGunPoint.X += itm->World.X;
		theGunPoint.Y += itm->World.Y;
		theGunPoint.Z += itm->World.Z;

		xpos = theGunPoint.X;
		ypos = theGunPoint.Y;
		zpos = theGunPoint.Z;
	}
	else
	{
		xpos = itm->World.X;
		ypos = itm->World.Y;
		zpos = itm->World.Z;
	}

	if (goffset)
	{
		xpos += goffset->gx;
		ypos += goffset->gy;
		zpos += goffset->gz;
	}
}

void	shape::MovePointWRTGun(ANGLES&	weaphdg, ANGLES& weappitch, Coords3D& pivot, Coords3D& theeye, D3DVECTOR& ori)
{
	FPMATRIX		omat;
	FPMATRIX_PTR	omatp = &omat;
	Float			sh,sp,ch, cp;
	Float			sp_sh,sp_ch;
	float			nx,ny,nz;
	Float			f_nx,f_ny,f_nz;
	SLong			tmpx, tmpy, tmpz;

	Math_Lib.high_sin_cos(weaphdg,sh,ch);
	Math_Lib.high_sin_cos(weappitch,sp,cp);

	sp_sh = sp * sh;
	sp_ch = sp * ch;

	omat.L11 = ch;
	omat.L12 = -sp_sh;
	omat.L13 = cp * sh;

	omat.L21 = 0;
	omat.L22 = cp;
	omat.L23 = sp;

	omat.L31 = -sh;
	omat.L32 = -sp_ch;
	omat.L33 = cp * ch;

	tmpx = theeye.X - pivot.X;
	tmpy = theeye.Y - pivot.Y;
	tmpz = theeye.Z - pivot.Z;

	f_nx = tmpx;
	f_ny = tmpy;
	f_nz = tmpz;

	nx = (omatp->L11 * f_nx) + (omatp->L12 * f_ny) + (omatp->L13 * f_nz);
	ny = (omatp->L21 * f_nx) + (omatp->L22 * f_ny) + (omatp->L23 * f_nz);
	nz = (omatp->L31 * f_nx) + (omatp->L32 * f_ny) + (omatp->L33 * f_nz);

	fastMath.FloatToInt(&tmpx,nx);
	fastMath.FloatToInt(&tmpy,ny);
	fastMath.FloatToInt(&tmpz,nz);

	theeye.X = tmpx + pivot.X;
	theeye.Y = tmpy + pivot.Y;
	theeye.Z = tmpz + pivot.Z;

	ori.x = omat.L13;
	ori.y = omat.L23;
	ori.z = omat.L33;
}

void	shape::LauncherToWorld(ItemPtr	itm, Coords3D&	pos)
{
	if (	(itm == Persons2::PlayerSeenAC)
		&&	(Persons2::PlayerSeenAC->classtype->aerobaticfactor != AEROBATIC_LOW)
		&&	!_Replay.Playback
		&&	!itm->Status.deadtime	)
		((AirStrucPtr)itm)->fly.pModel->CalcLauncherPos(pos.X,pos.Y,pos.Z);
	else
	{
		if (itm->Status.size >= MOBILESIZE)
		{
			MATRIX   			omat;						
			MATRIX_PTR			obj_matrix = &omat;
			mobileitem*			tmpitm = (mobileitem*)itm;
			SLong				scaleback;

			_matrix.generate2(tmpitm->hdg,tmpitm->pitch,tmpitm->roll,obj_matrix);
		
			scaleback = _matrix.transform(obj_matrix,pos.X,pos.Y,pos.Z);

 			pos.X >>= (16-scaleback);
 			pos.Y >>= (16-scaleback);
 			pos.Z >>= (16-scaleback);
		}
	}
}

void	shape::SetCockpitBuffet(CockpitBuf* newBuffetData)
{
 	buffetData=*newBuffetData;
}

void	shape::SetLightingColour(const UByte& r, const UByte& g, const UByte& b, SLightingRGB& lightbase)
{
	SLayerRGB&		pLoCol = lightbase.shadedAmbientCollo;
	SLayerRGB&		pHiCol = lightbase.shadedAmbientColhi;
	SLayerRGB&		pAmbCol = lightbase.shadedAmbientColamb;
	UByte			hired = (r*pHiCol.red())>>8;
	UByte			higreen = (g*pHiCol.green())>>8;
	UByte			hiblue = (b*pHiCol.blue())>>8;
	UByte			lored = (r*pLoCol.red())>>8;
	UByte			logreen = (g*pLoCol.green())>>8;
	UByte			loblue = (b*pLoCol.blue())>>8;
	UByte			ambred = (r*pAmbCol.red())>>8;
	UByte			ambgreen = (g*pAmbCol.green())>>8;
	UByte			ambblue = (b*pAmbCol.blue())>>8;

	LIGHTINGDESC lightDesc;
	lightDesc.lowRGB=RGBMake(lored,logreen,loblue);
	lightDesc.highRGB=RGBMake(hired,higreen,hiblue);
	lightDesc.ambientRGB=RGBMake(ambred,ambgreen,ambblue);
	lightDesc.lowDot=0.f;
	lightDesc.highDot=1.f;
	lightDesc.specularRGB = 	Land_Scape.currentLighting.specularHighlight.col();
	g_lpLib3d->SetAmbientLighting(lightDesc);
}

void	shape::SetLightingColour(const UByte& r, const UByte& g, const UByte& b)
{
	LIGHTINGDESC lightDesc;
	lightDesc.ambientRGB = lightDesc.highRGB = lightDesc.lowRGB=RGBMake(r,g,b);
	lightDesc.lowDot=0.f;
	lightDesc.highDot=1.f;
	lightDesc.specularRGB = 	Land_Scape.currentLighting.specularHighlight.col();
	g_lpLib3d->SetAmbientLighting(lightDesc);
}

void	shape::SetLightingColour(const ULong& colHi, const ULong& colLo, const ULong& colAmb)
{
	LIGHTINGDESC lightDesc;
	lightDesc.lowRGB=colLo;
	lightDesc.highRGB=colHi;
	lightDesc.ambientRGB=colAmb;
	lightDesc.lowDot=0.f;
	lightDesc.highDot=1.f;	
	lightDesc.specularRGB = 	Land_Scape.currentLighting.specularHighlight.col();
	g_lpLib3d->SetAmbientLighting(lightDesc);
	g_lpLib3d->SetAmbientLighting(lightDesc);
}

void	shape::MistyMoistyMorning(const SLong&	mistHeight, const ULong& mistDensity)
{
#ifdef _NO_MIST
	return;
#endif
	if (	(mistHeight > 100)
		&&	(Save_Data.detail_3d[DETAIL3D_TRANSSMOKE] != 0)	)
	{
		DoPointStruc*	dp=SHAPE.newco;
		const SLong	sectorShift=20;
		const SLong	sectorSize=1<<sectorShift;
		const SLong sectorStep = sectorSize / 3;
		Coords3D		corner;
		Coords3D		curpos;
		ULong			sector_x, sector_z;
		SLong			RootX;
		SLong			x,y;
		Lib3DPoint*		pRVerts;
		ULong			aval = mistDensity;
		int				polynumber;
		static	int	plist[]={	0,1,2,3,		
								1,4,5,2,
								4,6,7,5,
								8,9,1,0,
								9,10,4,1,
								10,11,6,4,
								12,13,9,8,
								13,14,10,9,
								14,15,11,10};


		corner.X = Three_Dee.ViewerX();
		corner.Y = Three_Dee.ViewerY();
		corner.Z = Three_Dee.ViewerZ();

		sector_x = corner.X >> sectorShift;
		sector_z = corner.Z >> sectorShift;

		corner.X = sector_x << sectorShift;
		corner.Z = sector_z << sectorShift;
		corner.X -= sectorSize;
		corner.Z -= sectorSize;

		corner.X -= Three_Dee.ViewerX();
		corner.Y = mistHeight - Three_Dee.ViewerY();
		corner.Z -= Three_Dee.ViewerZ();

		if (corner.Y < 0)
		{
			shape::hMaterial=HMATERIAL(Colour(30));

			g_lpLib3d->PushMatrix(MATRIX_OBJECT);
			g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

			D3DVECTOR	t;
			t.dvX=0;
			t.dvY=0;
			t.dvZ=0;

			g_lpLib3d->Translate(MATRIX_OBJECT,t);

			staticRGBlo=	Land_Scape.currentLighting.staticAmbientCollo.col();
			staticRGBhi=	Land_Scape.currentLighting.staticAmbientColhi.col();
			staticRGBamb=	Land_Scape.currentLighting.staticAmbientColamb.col();
			shadedRGBlo=	Land_Scape.currentLighting.shadedAmbientCollo.col();
			shadedRGBhi=	Land_Scape.currentLighting.shadedAmbientColhi.col();
			shadedRGBamb=	Land_Scape.currentLighting.shadedAmbientColamb.col();

			LIGHTINGDESC lightDesc;
			lightDesc.lowRGB=staticRGBlo;
			lightDesc.highRGB=staticRGBhi;
			lightDesc.ambientRGB=staticRGBamb;
			lightDesc.lowDot=0.f;
			lightDesc.highDot=1.f;
			lightDesc.specularRGB=Land_Scape.currentLighting.specularHighlight.col();
			g_lpLib3d->SetAmbientLighting(lightDesc);

			LIGHTFLAG lf=LF_AMBIENT;
			g_lpLib3d->SetObjectLighting(lf);

			
			g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,&aval);

			RootX = corner.X;

			for (sector_z = 0; sector_z < 3; sector_z++)
			{
				corner.X = RootX;
				for (sector_x = 0; sector_x < 3; sector_x++)
				{
					polynumber = 0;
					curpos = corner;
					for (y=0; y < 3; y++)
					{
						curpos.X = corner.X;
						for (x=0; x < 3; x++)
						{
#ifndef	_NOPOLYS_
							pRVerts = g_lpLib3d->BeginPoly(shape::hMaterial,4);

							dp[plist[polynumber]].setPosition(curpos.X,curpos.Y,curpos.Z+sectorStep);
							dp[plist[polynumber]].setIMapCoords(0,0);
							pRVerts[0] = dp[plist[polynumber]];

							polynumber++;
							dp[plist[polynumber]].setPosition(curpos.X+sectorStep,curpos.Y,curpos.Z+sectorStep);
							dp[plist[polynumber]].setIMapCoords(63,0);
							pRVerts[1] = dp[plist[polynumber]];

							polynumber++;
							dp[plist[polynumber]].setPosition(curpos.X+sectorStep,curpos.Y,curpos.Z);
							dp[plist[polynumber]].setIMapCoords(63,63);
							pRVerts[2] = dp[plist[polynumber]];

							polynumber++;
							dp[plist[polynumber]].setPosition(curpos.X,curpos.Y,curpos.Z);
							dp[plist[polynumber]].setIMapCoords(0,63);
							pRVerts[3] = dp[plist[polynumber]];

							polynumber++;

							g_lpLib3d->EndPoly();
#endif
							curpos.X += sectorStep;
						}
						curpos.Z += sectorStep;
					}

					corner.X += sectorSize;
				}
				corner.Z += sectorSize;
			}

			g_lpLib3d->SetObjectLighting(lf);
			g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,aval);
			g_lpLib3d->PopMatrix(MATRIX_OBJECT);

		}
		else
		{
		}
	}
}

bool	shape::WriteReplayGroup(ItemPtr	tempitem)
{
	animptr			adptr = tempitem->Anim;
	UByte			numberofelements = UByte(NumInGroup(tempitem->shape));
	bool			isOk = false;

	if (numberofelements)
	{
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(tempitem->shape);
		UByteP			instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		UWord			instruction;
		MinAnimData*	mad;
		UWord			theShape;
		DOGROUP_PTR		ptr;
		ReplayGroupInfo	data;

		if (_Replay.ReplayWrite(&numberofelements,sizeof(UByte)))
		{
			isOk = true;

			instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
			forever
			{
				instruction = UWord(*instr_ptr);
				instr_ptr ++;

				if (instruction != dogroupno)
					break;

				ptr = DOGROUP_PTR(instr_ptr);
					
				theShape = ptr->shapenum;
					
				data.shape = SLong(theShape);
				data.xoffset = ptr->xoffset;
				data.yoffset = SLong(ptr->yoffset);
				data.zoffset = ptr->zoffset;
				data.animdata = SLong(adptr[0]);

				if (!_Replay.ReplayWrite(UByteP(&data),sizeof(ReplayGroupInfo)))
				{
					isOk = false;
					break;
				}

				adptr += GetElementAnimOffset(ShapeNum(theShape));

				instr_ptr += sizeof(DOGROUP);
			}
		}
	}
	else
	{
		return _Replay.ReplayWrite(&numberofelements,sizeof(UByte))!=FALSE;
	}

	return isOk;
}

bool	shape::ReadReplayGroup(ItemPtr	tempitem, UByte	noInGroup)
{
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(tempitem->shape);

	if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
	{
		ReplayGroupInfo	data;
		UByteP			instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		UWord			instruction;
		DOGROUP_PTR		ptr;
		animptr			adptr = tempitem->Anim;

		while (noInGroup)
		{
			instruction = UWord(*instr_ptr);
			instr_ptr ++;

			if (instruction != dogroupno)
			{
				_Error.EmitSysErr(__FILE__":REPLAY GROUP IS OUT OF STEP!");
				break;
			}

			if (!_Replay.ReplayRead(UByteP(&data),sizeof(ReplayGroupInfo)))
				return false;

			ptr = DOGROUP_PTR(instr_ptr);
			ptr->shapenum = UWord(data.shape);
			ptr->xoffset = data.xoffset;
			ptr->yoffset = data.yoffset;
			ptr->zoffset = data.zoffset;

			adptr[0] = UByte(data.animdata);

			adptr += GetElementAnimOffset(ShapeNum(ptr->shapenum));

			instr_ptr += sizeof(DOGROUP);

			noInGroup--;
		}
	}
	else
		_Error.EmitSysErr(__FILE__":REPLAY SHAPE IS NOT A GROUP!");

	return true;
}

void	shape::DrawNonVisibleTrail(const itemptr	itm, const void* weapPtr, const int trailType, const UWord& timeNotVisible, const UByte& theLauncher, const	ULong maxTime)
{
	WeapAnimData*	weapon = (WeapAnimData*)weapPtr;

	pTrailItm = itm;
	if (timeNotVisible >= maxTime)
	{
		SHAPE.DetatchVapourStream(weapon->hdg,200);
		weapon->hdg = 0;
		weapon->LauncherType = theLauncher;
	}
	else
	{
		int			index = weapon->hdg;
 		SmokeTypeP	smkptr = SmokeTypeP(&SmokeTrlList[trailType]);
 		int			lifetime = smkptr->LifeTime;

		DrawSmokeTrail(index,UByteP(smkptr),lifetime,TRUE);
	}
}

SLong	shape::NumInGroup(ShapeNum	theShape)
{
	SLong			numberofelements = 0;
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(theShape);
	
	if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
	{
		UByteP			instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		UWord			instruction;

		forever
		{
			instruction = UWord(*instr_ptr);
			instr_ptr ++;

			if (instruction != dogroupno)
				break;

			numberofelements++;

			instr_ptr += sizeof(DOGROUP);
		}
	}

	return numberofelements;
}

void	shape::InitialiseBalloonGroup(ItemPtr	tmpitem)
{
	SLong	elements = SHAPE.NumInGroup(tmpitem->shape);
	if (elements)
	{
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(tmpitem->shape);
		ULong			rand = (Math_Lib.rnd()<<16) + Math_Lib.rnd();
		UWord			instruction;
		UByteP			instr_ptr;
		DOGROUP_PTR		ptr;
		UWord			theShape;
		animptr			adptr;
		MinAnimData*	mad;

		SHAPE.SetAnimData(tmpitem,0);

		adptr = tmpitem->Anim;

		instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		forever
		{
			instruction = UWord(*instr_ptr);
			instr_ptr ++;

			if (instruction != dogroupno)
				break;

			ptr = DOGROUP_PTR(instr_ptr);
				
			theShape = ptr->shapenum;

			mad = (MinAnimData*)adptr;
			if ((rand & 1)==0)
			{
				mad->IsInvisible = 1;
				mad->itemstate = DEAD;
			}

			rand >>= 1;

			adptr += GetElementAnimOffset(ShapeNum(theShape));

			instr_ptr += sizeof(DOGROUP);
		}
	}
}

void	shape::BreakOffTrail(const ItemPtr	itm, const ShapeNum& theShape, animptr&	aptr)
{
	if (itm->Status.size == AIRSTRUCSIZE)
	{
		ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(theShape);
		int					wpnum;
		WeapAnimData*		weapon;
		MoveGunAnimData*	adptr = (MoveGunAnimData*) aptr;
		int					weapcnt = 1;
		UByte				instsize = sizeof(DOLAUNCHER) + 1;
		DOLAUNCHER_PTR		lptr;
		UByteP				instr_ptr;
		UByteP				base_ptr;
		UWord				instruction;
const	UWord				WING_NONE = 0;
const	UWord				WING_LEFT = 1;
const	UWord				WING_RIGHT = 2;
		UWord				animflag = WING_NONE;

		if (sdptr->AnimDataSize == AIRCRAFTANIM)
		{
			AircraftAnimData*	adptr = (AircraftAnimData*)	aptr;

			if (adptr->LEFTWINGIN == 255)
				animflag |= WING_LEFT;

			if (adptr->RIGHTWINGIN == 255)
				animflag |= WING_RIGHT;
		}
		else
		{
			if (sdptr->AnimDataSize == SIMPLEAIRCRAFTANIM)
			{
				SimpleAircraftAnimData*	adptr = (SimpleAircraftAnimData*)	aptr;

				if (adptr->LEFTWINGIN == 255)
					animflag |= WING_LEFT;

				if (adptr->RIGHTWINGIN == 255)
					animflag |= WING_RIGHT;
			}
		}

		if (animflag != WING_NONE)
		{
			weapcnt = adptr->nolaunchers;

			base_ptr = (UByteP )sdptr + sdptr->LauncherDataSize;

			weapon = &adptr->weaponlaunchers[0];
			for (wpnum = 0; wpnum < weapcnt; wpnum++)
			{
				if (	weapon
					&& ((weapon->LauncherType & LT_MASK)==LT_SMKTRAILS)
					&&	(weapon->hdg > 0)	)
				{
					instr_ptr = base_ptr + (instsize * weapon->launcherIndex);
					instr_ptr++;

					lptr = (DOLAUNCHER_PTR) instr_ptr;
					if (	(	(animflag & WING_LEFT)
							 &&	(lptr->posx < -180)	)
						||	(	(animflag & WING_RIGHT)
							 && (lptr->posx > 180)	)	)
					{
						SHAPE.DetatchVapourStream(weapon->hdg,LIFETIME_VAPOUR);
						weapon->hdg = 0;
					}
				}

				weapon++;
			}
		}
	}
}

inline int	shape::GetLightingType(const UByte&	theType)
{
	int	lflag = LF_AMBIENT;

	switch (theType)
	{
	case STEXT_DULL:
		lflag = LF_LIGHTING;
	break;
	case STEXT_SHINY:
		lflag = LF_SPECULAR;
	break;
	case STEXT_REFLECTIVE:
		lflag = LF_ALPHA;
	break;
	case STEXT_LIGHT:
		lflag = LF_LIGHTSOURCE;
	break;
	}

	return lflag;
}

void	shape::animate_shape_cockpit()
{
	Obj3D	theObj;
	
	object_obj3d = &theObj;

	theObj.ItemPtr = Persons2::PlayerSeenAC;
	theObj.AnimPtr = Persons2::PlayerSeenAC->Anim;
	theObj.AngH = Persons2::PlayerSeenAC->hdg;
	theObj.AngC = Persons2::PlayerSeenAC->pitch;
	theObj.AngR = Persons2::PlayerSeenAC->roll;
	theObj.Shape = Persons2::PlayerSeenAC->shape;
	theObj.Body.X.f = 0;
	theObj.Body.Y.f = 0;
	theObj.Body.Z.f = 0;
	theObj.realbz.f = 0;

	UpdateVapourCoords(Persons2::PlayerSeenAC,Persons2::PlayerSeenAC->Anim,true);
}

void	shape::SetRearGunner(const AirStrucPtr	ac, const SLong& index, const SLong& gunnerNumber)
{
	int					wpindex;
	SLong				wpindex2;
	void*				weaprec = FindWeapRecord(ac->shape,wpindex2);
	SLong				launchindex;
	DOLAUNCHER_PTR		lptr;
	MoveGunAnimData*	adptr = (MoveGunAnimData*)ac->Anim;

	FindWeaponRec(weaprec,LT_BULLET_REAR,wpindex);

	reargunner_launchtime = adptr->weaponlaunchers[index].LaunchTime;
	reargunner_launcher = adptr->weaponlaunchers[index].LauncherType;
	reargunner_index = index;
	reargunner_active = true;
	reargunner_item = ac;
	reargunner_cockpitindex = gunnerNumber;

	GetGunClip(reargunner_launcher,gunner_minHdg,gunner_arcHdg,gunner_minPitch,gunner_arcPitch);

	launchindex = adptr->weaponlaunchers[reargunner_index].launcherIndex;
	lptr = (DOLAUNCHER_PTR)GetLauncherPos(ac->shape,launchindex);

	reargunner_pivotx = lptr->pivotx;
	reargunner_pivoty = lptr->pivoty;
	reargunner_pivotz = lptr->pivotz;

	adptr->weaponlaunchers[index].LauncherType = LT_BULLET_REAR;
	adptr->weaponlaunchers[index].LaunchTime = WeapInfo(wpindex,LT_BULLET_REAR);
}					

void	shape::GetDefaultHdgPitch(int	launcherType, SWord& hdg, SWord& pitch)
{
	int	masked = launcherType & LT_MASK;

	if (masked == LT_MOVEGUN)
	{
		SWord	tmp_minHdg;
		SWord	tmp_minPitch;
		SWord	tmp_arcHdg;
		SWord	tmp_arcPitch;

		GetGunClip(launcherType,tmp_minHdg,tmp_arcHdg,tmp_minPitch,tmp_arcPitch);

		hdg = tmp_minHdg + (tmp_arcHdg >> 1);
		pitch = tmp_minPitch + (tmp_arcPitch >> 1);
	}
	else
	{
		hdg = pitch = 0;
	}
}

inline void	shape::TransformSmokePoint(const UByteP	instr_ptr, Coords3D&	pos)
{
	DOLAUNCHER_PTR	ptr = DOLAUNCHER_PTR(instr_ptr);
	SLong			wx = ptr->posx;
	SLong			wy = ptr->posy;
	SLong			wz = ptr->posz;
	MATRIX  		omat;										
	MATRIX_PTR		obj_matrix = &omat;	

	wx <<= shapescale;
 	wy <<= shapescale;
 	wz <<= shapescale;

	_matrix.generate2(	object_obj3d->AngH,
						object_obj3d->AngC,
						object_obj3d->AngR,
						obj_matrix);

	UWord	scaleback = _matrix.transform(obj_matrix,wx,wy,wz);

	wx >>= (16-scaleback);
	wy >>= (16-scaleback);
	wz >>= (16-scaleback);

	pos.X = wx;
	pos.Y = wy;
	pos.Z = wz;
}

void	shape::CopyGroup(const ShapeNum	fromShape, const ShapeNum	toShape)
{
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(fromShape);
	ShapeDescPtr	sdptr2 = SHAPESTUFF.GetShapePtr(toShape);
			
	if (	(SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
		&&	(SHAPESTUFF.GetShapeScale(sdptr2) == SHP_GRP)	)
	{
		UByteP		f_instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		UByteP		t_instr_ptr = (UByteP )sdptr2 + sdptr2->liveshpref;
		UWord		f_instruction, t_instruction;

		forever
		{
			f_instruction = (UWord )*f_instr_ptr;
			f_instr_ptr ++;

			t_instruction = (UWord )*t_instr_ptr;
			t_instr_ptr ++;

			if (	(f_instruction == dogroupno)
				&&	(t_instruction == dogroupno)	)
			{
				*DOGROUP_PTR(t_instr_ptr) = *DOGROUP_PTR(f_instr_ptr);

				f_instr_ptr += sizeof(DOGROUP);
				t_instr_ptr += sizeof(DOGROUP);
			}
			else
				break;
		}
	}
}

void shape::SetAnimDataFlags(ShapeNum shpno,animptr& adptr, SLong &animflags)
{
	ShapeDescPtr sdptr,newshpp;
	SLong	ret_val;
	SWord	animdatasize;
	SLong	flagstuff = 0;

	sdptr = SHAPESTUFF.GetShapePtr(shpno);
	ShapeNum	newshp;

	if (SHAPESTUFF.GetShapeScale(sdptr)!=SHP_GRP)				
	{
		animdatasize = sdptr->AnimDataSize;
		if (animdatasize > -1)
		{
			switch (animdatasize)
			{
				case MINANIM:
					flagstuff += 1<<MINANIM;
					break;
				case POLYPITANIM:
					flagstuff += 1<<MINANIM;
					flagstuff += 1<<MOVEGUNANIM;
					flagstuff += 1<<AIRCRAFTANIM;
					flagstuff += 1<<POLYPITANIM;
					break;
				
				case SIMPLEAIRCRAFTANIM:
					flagstuff += 1<<MINANIM;
					flagstuff += 1<<MOVEGUNANIM;
					flagstuff += 1<<SIMPLEAIRCRAFTANIM;
					break;

				case AIRCRAFTANIM:
					flagstuff += 1<<MINANIM;
					flagstuff += 1<<MOVEGUNANIM;
					flagstuff += 1<<AIRCRAFTANIM;
					break;
				case SMOKETRAILANIM:
					flagstuff += 1<<MINANIM;
					flagstuff += 1<<MOVEGUNANIM;
					flagstuff += 1<<SMOKETRAILANIM;
					break;
				case TRUCKANIM:
					flagstuff += 1<<MINANIM;
					flagstuff += 1<<MOVEGUNANIM;
					flagstuff += 1<<TRUCKANIM;
					break;
				case TRAINANIM:
					flagstuff += 1<<MINANIM;
					flagstuff += 1<<MOVEGUNANIM;
					flagstuff += 1<<TRAINANIM;
					break;
				case TWOGUNANIM:
					flagstuff += 1<<MINANIM;
					flagstuff += 1<<MOVEGUNANIM;
					flagstuff += 1<<TWOGUNANIM;
					break;
				default:
					flagstuff += 1<<MINANIM;
					flagstuff += 1<<animdatasize;
					break;
			}
		}
		else
			flagstuff = 1<<MINANIM;

		animflags |= flagstuff;
	}
	else
	{
		ShapeNum	newshp;
		SLong		tmp;
		UByteP		instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
		SLong		count = 0;

		while (GetGroupElement(instr_ptr,newshp,tmp,tmp,tmp))
		{
			SetAnimDataFlags(newshp,adptr,animflags);
			count++;
		}

		if (!count)
			animflags |= 1<<MINANIM;
	}

	adptr = (AnimFlagField)animflags;
}

UByte&	animptr::operator[] (int a)
{
#ifndef	NDEBUG
	assert(size>a);
#endif
	return UByteP(ptr)[a];
}

UByte&	animptr::operator[] (SWord a)
{
#ifndef	NDEBUG
	assert(size>a);
#endif
	return UByteP(ptr)[a];
}

UByte&	animptr::operator[] (UWord a)
{
#ifndef	NDEBUG
	assert(size>a);
#endif
	return UByteP(ptr)[a];
}

UByte&	animptr::operator[] (UByte a)
{
#ifndef	NDEBUG
	assert(size>a);
#endif
	return UByteP(ptr)[a];
}

void	animptr::operator += (int a)
{
	ptr = (void*)((UByteP)ptr + a);
#ifndef	NDEBUG
	assert(size >= a);
	size -= ULong(a);
	if (!size)	ptr = 0;
#endif
}

void	animptr::operator ++ ()
{
	ptr = (void*)((UByteP)ptr + 1);
#ifndef	NDEBUG
	assert(size >= 1);
	size -= 1;
	if (!size)	ptr = 0;
#endif
}

#ifndef	NDEBUG

animptr::operator MinAnimData*(){assert(flags & (1<<MINANIM)); return (MinAnimData*)ptr;};
animptr::operator GrpMinAnimData*(){assert(flags & (1<<MINANIM)); return (GrpMinAnimData*)ptr;};
animptr::operator SunAnimData*(){assert(flags & (1<<SUNANIM)); return (SunAnimData*)ptr;};
animptr::operator ExplodeAnimData*(){INT3; return (ExplodeAnimData*)ptr;};
animptr::operator FireAnimData*(){INT3; return (FireAnimData*)ptr;};
animptr::operator BalloonAnimData*(){assert(flags & (1<<BALLOONANIM)); return (BalloonAnimData*)ptr;};
animptr::operator BarageAnimData*(){assert(flags & (1<<BARAGEANIM)); return (BarageAnimData*)ptr;};
animptr::operator TroopAnimData*(){assert(flags & (1<<TROOPANIM)); return (TroopAnimData*)ptr;};
animptr::operator TrainAnimData*(){assert(flags & (1<<TRAINANIM)); return (TrainAnimData*)ptr;};
animptr::operator BlokesAnimData*(){assert(flags & (1<<BLOKESANIM)); return (BlokesAnimData*)ptr;};
animptr::operator MoveGunAnimData*(){assert(flags & (1<<MOVEGUNANIM)); return (MoveGunAnimData*)ptr;};
animptr::operator TwoGunAnimData*(){assert(flags & (1<<TWOGUNANIM)); return (TwoGunAnimData*)ptr;};
animptr::operator AircraftAnimData*(){assert(flags & (1<<AIRCRAFTANIM)); return (AircraftAnimData*)ptr;};
animptr::operator PolyPitAnimData*(){assert(flags & (1<<POLYPITANIM)); return (PolyPitAnimData*)ptr;};
animptr::operator LauncherAnimData*(){assert(flags & (1<<LAUNCHERANIM)); return (LauncherAnimData*)ptr;};
animptr::operator WindsocAnimData*(){assert(flags & (1<<WINDSOCANIM)); return (WindsocAnimData*)ptr;};
animptr::operator CloneAnimData*(){assert(flags & (1<<CLONEANIM)); return (CloneAnimData*)ptr;};
animptr::operator FlareAnimData*(){assert(flags & (1<<FLAREANIM)); return (FlareAnimData*)ptr;};
animptr::operator ParachuteAnimData*(){assert(flags & (1<<PARACHUTEANIM)); return (ParachuteAnimData*)ptr;};
animptr::operator ThugAnimData*(){assert(flags & (1<<THUGANIM)); return (ThugAnimData*)ptr;};
animptr::operator MissileAnimData*(){assert(flags & (1<<MISSILEANIM)); return (MissileAnimData*)ptr;};
animptr::operator DebrisAnimData*(){assert(flags & (1<<DEBRISANIM)); return (DebrisAnimData*)ptr;};
animptr::operator SmokeTrailAnimData*(){assert(flags & (1<<SMOKETRAILANIM)); return (SmokeTrailAnimData*)ptr;};
animptr::operator Coords3DList*(){return (Coords3DList*)ptr;};
animptr::operator SimpleAircraftAnimData*(){assert(flags & (1<<SIMPLEAIRCRAFTANIM)); return (SimpleAircraftAnimData*)ptr;};
animptr::operator BirdLauncherAnimData*(){assert(flags & (1<<BIRDLAUNCHERANIM)); return (BirdLauncherAnimData*)ptr;};
animptr::operator BlastAnimData*(){assert(flags & (1<<BLASTANIM)); return (BlastAnimData*)ptr;};
animptr::operator void*(){assert(flags & (1<<MINANIM)); return (void*)ptr;};

#endif

UByteP	animptr::operator & ()
{
#ifndef	NDEBUG
	if (size)
		return (UByteP)ptr;
	
	return NULL;
#else
	return (UByteP)ptr;
#endif	
};

int		animptr::operator - (animptr& a)
{
#ifndef	NDEBUG
	int	retval = (int)ptr - (int)a.ptr;

	assert((retval>=0)&&(retval<size));

	return (retval);
#else
	return (int)((intptr_t)ptr - (intptr_t)a.ptr);
#endif
}

ULong	animptr::Offset(void*	a)
{
#ifndef	NDEBUG
	SLong	offset = (UByteP)a - (UByteP)ptr;

	assert ((offset>=0)&&(offset<size));

	return ULong(offset);
#else
	return ULong((UByteP)a - (UByteP)ptr);
#endif
}

inline void	animptr::SetItemState(const int theState)
{
#ifndef	NDEBUG
	assert ((ptr!=NULL) && (size!=0));
#endif
	((MinAnimData*)ptr)->itemstate = theState;
}
	
inline int	animptr::GetItemState()
{
#ifndef	NDEBUG
	assert ((ptr!=NULL) && (size!=0));
#endif

	return int(((MinAnimData*)ptr)->itemstate);
}


#ifndef	NDEBUG

typedef struct _MemBlockStruc
{
        _MemBlockStruc*	pBlockHeaderNext;
		_MemBlockStruc*	pBlockHeaderPrev;
		char*			filename;
		ULong			nLine;
		ULong			nDataSize;
		ULong			nBlockUse;
		ULong			lrequest;
		UByte			gap[4];
		UByte			userdata[8];
} _MemBlockStruc;

void	DbgMemTest2(void*	ptr)
{
	if (ptr)
	{
		_MemBlockStruc*	memblock = (_MemBlockStruc*) (int(ptr)-32);
		if (	(memblock->gap[0]!=0xFD)
			||	(memblock->gap[1]!=0xFD)
			||	(memblock->gap[2]!=0xFD)
			||	(memblock->gap[3]!=0xFD)	)
		{
			INT3;
		}

		if (	(memblock->gap[4+memblock->nDataSize]!=0xFD)
			||	(memblock->gap[5+memblock->nDataSize]!=0xFD)
			||	(memblock->gap[6+memblock->nDataSize]!=0xFD)
			||	(memblock->gap[7+memblock->nDataSize]!=0xFD)	)
		{
			INT3;
		}
	}
}

void	animptr::MemTest()
{
	DbgMemTest2(ptr);
}


#endif
