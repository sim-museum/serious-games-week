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
#define	_SHAPE_DEBUG_
#define	_NO_MAP_ART_
#endif
#define	_NO_MAP_ART_	

	#include	"DOSDEFS.H"	
#define F_GRAFIX												
#define F_BATTLE
	#include 	"MYERROR.H"
	#include	"WORLD.H"
	#include 	"AAA.H"
	#include	"ANIMDATA.H"									

	#include	"3DCOM.H"
	#include	"MATRIX.H"

	#include	"BTREE.H"
	#include	"TILEMAKE.H"
	#include	"MIGLAND.H"										
	#include	"3DCODE.H"

	#include	"TRANSITE.H"										
	#include	"SAVEGAME.H"									
	#include	"WINMOVE.H"										
	#include	"SHPINSTR.H"									

	#include	"FILEMAN.H"
	#include	"MYMATH.H"
	#include	"POLYGON.H"
	#include	"LANDSCAP.H"
	#include	"VIEWSEL.H"
	#include	"SHAPES.H"
	#include	"FLYMODEL.H"
	#include	"MYTIME.H"
	#include	"AI.H"
	#include	"COLLIDED.H"

	#include	"MISSMAN2.H"
	#include	"PERSONS2.H"

	#include	"LGHTSHAD.H"
	#include	"MILES.H"

	#include "WORLDINC.H"
	#include "MODVEC.H"
	#include "MODEL.H"
	#include	<stdio.h>
	#include	"MONOTXT.H"

	#include "OVERLAY.H"
	#include "PROF.H"
	#include "FASTMATH.H"
	#include	"INTCOCK.H"
	#include	"SMKTRLS.H"
#include	"ANIMMOVE.H"
#include	"CSTRING.H"
#include	"GRID.H"

	class	ThreeDee	Three_Dee;
	
	extern	class	matrix 	_matrix;
	extern 	class	Wrapper _Wrapper;
	extern  class Replay _Replay;

#include "REPLAY.H"

	#if	DEBUGGING
	SLong	polygon_count;
	#endif

const	D3DVALUE	COCKPIT_NEARZ = 10.;
const	D3DVALUE	NON_COCKPIT_NEARZ = 200.;
const	ULong	RAM_DERESTHRESHOLD = 16777216;
const	SLong	MIRROR_RANGE=100000;
const	SLong	PERIPHBLOB_RANGE=400000;
const	float	BALLOON_WIRE_RANGE_SQD = 15000.f*15000.f;

#ifdef	_SHAPE_DEBUG_
static	char	shpdebugline[256];
static	int	playerPolys;
static	int	noShapesVisible;
static	int	noShapes;
static	Float	viewDist;
static	int	totalPolys;
#endif

#ifndef	NDEBUG
static int	global_cheatbitsoff;
#endif

#ifndef	NDEBUG

#define AFX_CDECL __cdecl
typedef char CHAR;
#define CONST               const
typedef CONST CHAR *LPCSTR, *PCSTR;
typedef LPCSTR LPCTSTR;
void AFX_CDECL AfxTrace(LPCTSTR lpszFormat, ...);

#endif

class	Bollox2
{
public:
	Bollox2(const char*	theName)
	{
	}

	~Bollox2()
	{
	}
};

CON	ThreeDee::ThreeDee()
{
	mirrorSeen = false;
	fogCol = 0x007098C8;
	b3DRunning=FALSE;
	MasterPalettePtr = NULL;
	NewPalettePtr = new RGBINFO[256*8];

	sunanimptr = new UByte[sizeof(SunAnimData)];
	sunanimptr = (AnimSizeField) sizeof(SunAnimData);
	sunanimptr = (AnimFlagField) (1<<MINANIM) + (1<<SUNANIM);
	pMigLand=NULL;
	pTMake=NULL;

	normalDataPtr=NULL;

	View_Point=NULL;
	nomorereallygetdata=false;

#ifndef	NDEBUG
	UByteP	newcheatptr = new UByte[1024];
	for (int i=0; i < 1024; i++)
		newcheatptr[i] = 0;

	CheatAnim = newcheatptr;
	CheatAnim = (AnimSizeField)1024;
	CheatAnim = (AnimFlagField)0xFFFFFFFF;

	global_cheatbitsoff = -1;
#endif

	lensflareanim = new UByte[sizeof(FlareAnimData)];
	lensflareanim = AnimSizeField(sizeof(FlareAnimData));
	lensflareanim = AnimFlagField((1<<MINANIM) + (1<<FLAREANIM));

	UByteP dummyanim = new UByte[64];
	for (int j=0; j < 64; j++)
		dummyanim[j] = 0;

	DummyAnimP = dummyanim;
	DummyAnimP = AnimSizeField(64);
	DummyAnimP = AnimFlagField(1<<MINANIM);

	mistHeight = 0;
	mistDensity = 0;

	sunItemP = new item;
  	sunItemP->shape=SUN;
 	sunItemP->Anim = sunanimptr;

}

DES	ThreeDee::~ThreeDee()
{
	delete []NewPalettePtr;
	if (normalDataPtr!=NULL) delete[]normalDataPtr,normalDataPtr=NULL;

	delete sunItemP;

#ifndef	NDEBUG
	CheatAnimSave = ANIM_NULL;
	CheatAnim.Delete();
#endif

	lensflareanim.Delete();

	DummyAnimP.Delete();


}

#if defined(BOB_LINUX)
#include <vector>
#include <map>
#include <string>
#include <fcntl.h>
#include <unistd.h>
void bob_convoy_draw(Obj3D*, SLong, SLong, SLong);
struct BobCapTri { float v[3][3]; unsigned char rgb[3]; };
extern int g_bobcap_on, g_bobcap_skipped_alpha;
extern std::vector<BobCapTri> g_bobcap_tris;
extern "C" void AllocResetPool(void);
static void bob_shapedump(CLib3D* lib3d, ViewPoint* vp, const char* outdir, const char* list)
{
	static const struct { const char* name; int shape; } types[] = {
		{"Spitfire",25},{"Hurricane",44},{"Bf-109",23},{"Bf-110",24},{"Ju-87",32},{"Ju-88",22},{"He-111",20},{"Do-17",19},
		{"Defiant",17},{"Blenheim",45}
	};
	std::string want = list ? std::string(",") + list + "," : std::string();
	for (size_t q = 0; q < want.size(); q++) want[q] = (char)tolower((unsigned char)want[q]);
	for (size_t t = 0; t < sizeof(types)/sizeof(types[0]); t++)
	{
		std::string fn; for (const char* c = types[t].name; *c; c++) fn += isalnum((unsigned char)*c) ? (char)tolower((unsigned char)*c) : '_';
		std::string lname = types[t].name; for (size_t q = 0; q < lname.size(); q++) lname[q] = (char)tolower((unsigned char)lname[q]);
		if (list && want.find("," + lname + ",") == std::string::npos && want.find("," + fn + ",") == std::string::npos) continue;
		static rotitem itm; memset((void*)&itm, 0, sizeof itm); itm.Status.size = RotatedSize;
		itm.shape = (ShapeNum)types[t].shape; itm.World.Y = 1;
		itm.Anim = ANIM_NULL;
		SHAPE.SetAnimData(&itm, 0);
		if (itm.Anim != NULL)
		{	AircraftAnimData* ad = (AircraftAnimData*)itm.Anim; ad->acleglowerf = ad->acleglowerl = ad->acleglowerr = ad->acleglowerb = ANIM_GEAR_UP; }
		Obj3D o; o.ItemPtr = &itm; o.AnimPtr = itm.Anim; o.Shape = itm.shape;
		o.AngR = ANGLES_0Deg; o.AngC = ANGLES_0Deg; o.AngH = ANGLES_0Deg;
		o.objtype = MOBILE_OBJECT; o.copySize = itm.Status.size;
		o.Body.X.f = o.Body.Y.f = o.Body.Z.f = 0; o.realbz.f = 0;
		ShapeDescPtr sdp = SHAPESTUFF.GetShapePtr((ShapeNum)types[t].shape);
		ScaleType st = SHAPESTUFF.GetShapeScale(sdp);
		float sc = (st == SHP_1CM) ? 0.01f : (st == SHP_4CM) ? 0.04f : 0.16f;
		g_bobcap_tris.clear(); g_bobcap_skipped_alpha = 0;
		lib3d->PushMatrix(MATRIX_OBJECT); lib3d->LoadIdentity(MATRIX_OBJECT);
		SHAPE.animate_shape(&o, itm.World);
		g_bobcap_on = 1;
		SHAPE.process_shape(lib3d, vp, &o, NULL, FALSE, NULL);
		g_bobcap_on = 0;
		lib3d->PopMatrix(MATRIX_OBJECT);
		std::map<long long, int> vid; std::vector<float> vx;
		std::string body; char buf[256]; float mn[3] = {1e30f,1e30f,1e30f}, mx[3] = {-1e30f,-1e30f,-1e30f};
		int ntri = 0;
		for (size_t i = 0; i < g_bobcap_tris.size(); i++)
		{
			const BobCapTri& tr = g_bobcap_tris[i]; int id[3];
			for (int k = 0; k < 3; k++)
			{
				float X = tr.v[k][2] * sc, Y = tr.v[k][0] * sc, Z = tr.v[k][1] * sc;
				long long key = ((long long)lrintf(X*1000) & 0x1FFFFF) | (((long long)lrintf(Y*1000) & 0x1FFFFF) << 21) | (((long long)lrintf(Z*1000) & 0x1FFFFF) << 42);
				std::map<long long,int>::iterator it = vid.find(key);
				if (it == vid.end()) { int n = (int)vid.size(); vid[key] = n; vx.push_back(X); vx.push_back(Y); vx.push_back(Z); id[k] = n;
					float p3[3] = {X,Y,Z}; for (int a = 0; a < 3; a++) { if (p3[a] < mn[a]) mn[a] = p3[a]; if (p3[a] > mx[a]) mx[a] = p3[a]; } }
				else id[k] = it->second;
			}
			if (id[0] == id[1] || id[1] == id[2] || id[0] == id[2]) continue;
			snprintf(buf, sizeof buf, "f %d %d %d %d %d %d\n", id[0]+1, id[1]+1, id[2]+1, tr.rgb[0], tr.rgb[1], tr.rgb[2]);
			body += buf; ntri++;
		}
		std::string path = std::string(outdir) + "/" + fn + ".mesh";
		int _fd = open(path.c_str(), O_WRONLY|O_CREAT|O_TRUNC, 0644);
		FILE* fp = _fd >= 0 ? fdopen(_fd, "w") : NULL;
		if (!fp) { fprintf(stderr, "[shapedump] cannot write %s\n", path.c_str()); continue; }
		fprintf(fp, "# name=%s shape=%d scale_m_per_unit=%g\n", types[t].name, types[t].shape, sc);
		fprintf(fp, "# span_m=%.2f length_m=%.2f height_m=%.2f\n", mx[1]-mn[1], mx[0]-mn[0], mx[2]-mn[2]);
		fprintf(fp, "# axes: x forward, y starboard (right), z up; metres; origin = shape origin; faces 1-based 'f i j k r g b'\n");
		fprintf(fp, "# lod=nearest (realbz=0) image=live gear=up damage=none\n");
		for (size_t i = 0; i < vx.size(); i += 3) fprintf(fp, "v %.3f %.3f %.3f\n", vx[i], vx[i+1], vx[i+2]);
		fputs(body.c_str(), fp); fclose(fp);
		fprintf(stderr, "[shapedump] %s shape=%d scale=%d verts=%d tris=%d skipped_alpha=%d bbox x[%.2f,%.2f] y[%.2f,%.2f] z[%.2f,%.2f] span=%.2f length=%.2f -> %s\n",
			types[t].name, types[t].shape, (int)st, (int)vid.size(), ntri, g_bobcap_skipped_alpha, mn[0], mx[0], mn[1], mx[1], mn[2], mx[2], mx[1]-mn[1], mx[0]-mn[0], path.c_str());
		AllocResetPool();
	}
	fflush(stderr); fflush(NULL);
	exit(0);
}
#endif

void ThreeDee::Init3D(CLib3D *lib3d,ViewPoint*	vp)				
{
	g_lpLib3d=lib3d;

	Save_Data.fieldOfView=ANGLES_45Deg;
#if BOB_LINUX
	if (!getenv("BOB_NO_BDG_FOV")) {
		extern double rowan_bdg_float(const char*, double);
		Save_Data.fieldOfView = (ANGLES)(Angles)(UWord)(rowan_bdg_float("FOV_INITIAL", 45.0) * 65536.0 / 360.0 + 0.5);
	}
#endif

	CockpitBuf	buffetData;
 	buffetData.hdg=
 		buffetData.pitch=
 		buffetData.roll=ANGLES_0Deg;
 
 	buffetData.delta.X=
 		buffetData.delta.Y=
 		buffetData.delta.Z=0;

	SHAPE.SetCockpitBuffet(&buffetData);


	View_Point=vp;
	
	b3DRunning=TRUE;
	bt = new btree(LandTreeSize,ObjectTreeSize);

	drawDescText = false;
	shapecheat = FALSE;
	oldtime = -1;
	time_minutes = -1;
	whereinpal = -1;
	whichpal = PAL_DAY;
	newpalettes = NULL;
	SHAPE.SunInVision = FALSE;
	if (Manual_Pilot.ControlledAC2)
		((AirStrucPtr)Manual_Pilot.ControlledAC2)->fly.gforce = 0;

	Trans_Obj.CloudTotal = 0;
	Trans_Obj.CloudTimer = 0;

	Trans_Obj.GScatterTimer = 0;
	Trans_Obj.GScatterCnt = 0;
	if (vp)
	{
		View_Point->isMagic = FALSE;
		View_Point->MagicCode = 0;
	}

	if (pMigLand==NULL)	
	{
		pMigLand=new CMigLand;
		pTMake=new TMake;
	}
	PaletteBlender(View_Point->TimeOfDay());
	pMigLand->BigInit(View_Point);
#if defined(BOB_LINUX)
	if (!nomorereallygetdata) pMigLand->BobCoarseGroundInit();
#endif

	pTMake->Init(vp->World.X,vp->World.Z,lib3d);
	OverLay.LoaderScreen((2<<8)+128+96);
	MaxShapeCount = FILEMAN.filesindir(DIR_SHAPES) - 1;
	if (getenv("BOB_OPCENSUS_ALL")) {
		fprintf(stderr, "[opcensus] loading ALL %d shapes...\n", (int)MaxShapeCount); fflush(stderr);
		int loaded = 0;
		for (int sn = 1; sn <= (int)MaxShapeCount; ++sn) {
			if (SHAPESTUFF.GetShapePtr((ShapeNumber)sn)) loaded++;
		}
		fprintf(stderr, "[opcensus] loaded %d of %d shapes\n", loaded, (int)MaxShapeCount);
		fflush(stderr);
	}
#if defined(BOB_LINUX)
	if (const char* _sdump = getenv("BOB_SHAPEDUMP")) bob_shapedump(lib3d, vp, _sdump, getenv("BOB_SHAPEDUMP_LIST"));
#endif
	MaxShape2Count = 255 + FILEMAN.filesindir(DIR_MOBSHPS);
	MaxGroupCount = 511 + FILEMAN.filesindir(DIR_GROUPS);
	MaxGroup2Count = 767 + FILEMAN.filesindir(DIR_MOBGROUPS);

	CheatStart[0] = 1;
	CheatStart[1] = 257;
	CheatStart[2] = 513;
	CheatStart[3] = 769;

	CheatEnd[0] = MaxShapeCount;
	CheatEnd[1] = MaxShape2Count;
	CheatEnd[2] = MaxGroupCount;
	CheatEnd[3] = MaxGroup2Count;

	if ((CheatEnd[0] - CheatStart[0]) < 0)
	{
		CheatStart[0] = 0;
		CheatEnd[0] = 0;
	}

	if ((CheatEnd[1] - CheatStart[1]) < 0)
	{
		CheatStart[1] = 0;
		CheatEnd[1] = 0;
	}

	if ((CheatEnd[2] - CheatStart[2]) < 0)
	{
		CheatStart[2] = 0;
		CheatEnd[2] = 0;
	}

	if ((CheatEnd[3] - CheatStart[3]) < 0)
	{
		CheatStart[3] = 0;
		CheatEnd[3] = 0;
	}


 	SHAPE.ClearRadar();

	SunAnimData*	adptr = (SunAnimData*) sunanimptr;
	adptr->frameno = 0;
	adptr->nolaunchers = 0;


	if (normalDataPtr==NULL)
		normalDataPtr=new NormalData[256];
	lastSunPos.X=lastSunPos.Y=lastSunPos.Z=0;

	ConstructNormalData();

	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(MAPZ);

	mapdistz = sdptr->sx << 6;
	mapoffx = mapoffy = 0;

	OverLay.LoaderScreen((2<<8)+128+96+16);

	radarOn = FALSE;
	groundlockOn = FALSE;

	supercheatitem = NULL;

	SHAPE.SphereXScale = 1;
	SHAPE.SphereYScale = 1;

	if (Save_Data.gamedifficulty[GD_PERFECTRADARASSISTEDGUNSIGHT])
		radarOn = TRUE;

	if (Save_Data.gamedifficulty[GD_REALISTICRADARASSISTEDGUNSIGHT])
	{
		radarOn = TRUE;
		groundlockOn = TRUE;
	}

	havematrix = false;

	OverLay.InitInfoTexts();

	OverLay.LoaderScreen((2<<8)+255);

	Land_Scape.smokePlaneOn = false;

	vp->move_time_ms = timeGetTime();
	view_dt = 0;
	draw_time = 0;
	last_time = vp->move_time_ms;
	viewer_oldhdg   = ANGLES_0Deg;
	viewer_oldpitch = ANGLES_0Deg;
	viewer_oldroll  = ANGLES_0Deg;

	ULong	textureRAM;
	g_lpLib3d->GetTextureRAM(textureRAM);

	cockpitPrefs = 0xFFFFFFFF;
	if (textureRAM < RAM_DERESTHRESHOLD)
		cockpitPrefs &= ~COCK3D_INTERACTIVEON;
#if BOB_LINUX
	if (getenv("BOB_TRACE_COCK")) { static int n=0; if(n++<2)
		fprintf(stderr,"[cock] textureRAM=%lu thresh=%lu derez=%d cockpitPrefs=0x%lx\n",
			(unsigned long)textureRAM,(unsigned long)RAM_DERESTHRESHOLD,(int)(textureRAM<RAM_DERESTHRESHOLD),
			(unsigned long)cockpitPrefs); }
#endif

	ULong	tmpdrawtime = Timer_Code.FRAMETIME*10;
	vp->SetDrawFrameTime(tmpdrawtime);

	g_lpLib3d->GetZDepth(theZBufferDepth);
#if defined(BOB_LINUX)
	{ static bool once=false; if (!once && getenv("BOB_TRACE_ZDEPTH")) { once=true;
		fprintf(stderr,"[zdepth] theZBufferDepth=%lu (fudge/FlushAsBackground path %s)\n",
			(unsigned long)theZBufferDepth, theZBufferDepth<24?"ACTIVE":"SKIPPED"); } }
#endif

	if (theZBufferDepth < 24)
		Save_Data.detail_3d %= DETAIL3D_HORIZONDIST;

	mistHeight = 0;
	mistDensity = 0;

	cockScale = 1;

	SHAPE.FixUpCollision = FALSE;

	includeClippedObjects = true;
	hasBeenMirror = false;

	if (View_Point->trackeditem)
	{
		viewer_x = View_Point->trackeditem->World.X;
		viewer_y = View_Point->trackeditem->World.Y;
		viewer_z = View_Point->trackeditem->World.Z;
	}

	Trans_Obj.realFPS = 25;
	SHAPE.LogMousePos(0,0,0,0,false);

	Land_Scape.gunnerDead = false;
}

void ThreeDee::Done3D()
{
#ifndef	NDEBUG
	if (shapecheat)
		Persons2::PlayerSeenAC->Anim = CheatAnimSave;
#endif
	b3DRunning=FALSE;
	if (pMigLand!=NULL)	delete pMigLand,pMigLand=NULL;
	if (pTMake!=NULL)
	{
		pTMake->Exit();
		delete pTMake;
		pTMake=NULL;
	}

	DeleteFor2D();

	aircraft_tree=NULL;
	Land_Scape.Exit();

	if (normalDataPtr!=NULL) delete[]normalDataPtr,normalDataPtr=NULL;

	SHAPE.DeleteAllSmokeTrails();
}

void	ThreeDee::DeleteFor2D()
{
	delete bt;
	bt = NULL;

	OverLay.ReleaseInfoTexts();
}

void	ThreeDee::FreeLandscapeTextures()
{
	if (pMigLand)
		pMigLand->FreeTextures();
}

static char	fnum=0;

inline	ShapeNum operator++ (ShapeNum& s,int) {return (ShapeNum)((*(UWord*)&s)++);}
inline	ShapeNum operator-- (ShapeNum& s,int) {return (ShapeNum)((*(UWord*)&s)--);}
__declspec(dllimport)
int
__stdcall
QueryPerformanceCounter(
    LARGE_INTEGER *lpPerformanceCount
    );
__declspec(dllimport)
int
__stdcall
QueryPerformanceFrequency(
    LARGE_INTEGER *lpPerformanceCount
    );

#if BOB_LINUX
static ANGLES bob_view_fov()
{
	extern bool rowan_headtrack_pose(float*, float*, float*, float*);
	extern int rowan_bdg_int(const char*, int);
	extern double rowan_bdg_float(const char*, double);
	static int sixdof = -1;
	static double fovMin, fovIni, fovMax;
	if (sixdof < 0) {
		sixdof = rowan_bdg_int("TRACKIR6DOF", 0);
		fovMin = rowan_bdg_float("FOV_MINIMAL", 45.0);
		fovIni = rowan_bdg_float("FOV_INITIAL", 45.0);
		fovMax = rowan_bdg_float("FOV_MAXIMAL", 60.0);
	}
	float hy, hp, hr, hz;
	if (!sixdof || !rowan_headtrack_pose(&hy, &hp, &hr, &hz)) return Save_Data.fieldOfView;
	double t = hz / 15.0; if (t > 1) t = 1; if (t < -1) t = -1;
	double deg = t < 0 ? fovIni + t * (fovIni - fovMin) : fovIni + t * (fovMax - fovIni);
	if (getenv("BOB_TRACE_FOV")) { static int n = 0; if (n++ % 120 == 0) fprintf(stderr, "[fov] lean z=%.1f cm -> %.1f deg\n", hz, deg); }
	return (ANGLES)(Angles)(UWord)(deg * 65536.0 / 360.0 + 0.5);
}
#define BOB_VIEW_FOV() bob_view_fov()
#else
#define BOB_VIEW_FOV() Save_Data.fieldOfView
#endif
#if BOB_LINUX
extern "C" int bob_panelwin_enabled(void);
extern "C" int bob_panelwin_begin(void);
extern "C" void bob_panelwin_end(void);
extern "C" int bob_panelwin_pitch(void);
extern "C" int bob_panelwin_fov(void);
extern "C" void bob_push_sdl_key(int sym, int down);
static int s_bobPanelPass = 0;
static int s_bobPanelAnimated = 0;
#endif
#if defined(BOB_LINUX)
static const bool bobCamViewOnly = getenv("BOB_CAM_VIEWONLY") && *getenv("BOB_CAM_VIEWONLY") != '0';
static rotitem* bobCamPose = NULL;
static bool BobCamHarnessPre(ViewPoint* View_Point, bool replayView)
{
	static bool bobCamSeenRun = false;
	if (!Three_Dee.IsPaused()) bobCamSeenRun = true;
	bool bobCamGo = !getenv("BOB_CAM_PAUSED") || (bobCamSeenRun && Three_Dee.IsPaused());
	if (replayView && !bobCamViewOnly) return false;
	if (bobCamViewOnly) { bobCamGo = true; if (!bobCamPose) bobCamPose = new rotitem; }
	if (bobCamGo && View_Point && View_Point->trackeditem &&
	    (getenv("BOB_CAM_X") || getenv("BOB_CAM_PITCH") || getenv("BOB_CAM_HDG") || getenv("BOB_CAM_ROLL")))
	{
		rotitem* t = bobCamViewOnly ? bobCamPose : (rotitem*)View_Point->trackeditem;
		if (getenv("BOB_CAM_X")) {
			t->World.X = atol(getenv("BOB_CAM_X"));
			t->World.Y = atol(getenv("BOB_CAM_Y"));
			t->World.Z = atol(getenv("BOB_CAM_Z"));
		}
		if (getenv("BOB_CAM_HDG"))   t->hdg   = (ANGLES)(Angles)atol(getenv("BOB_CAM_HDG"));
		if (getenv("BOB_CAM_PITCH")) t->pitch = (ANGLES)(Angles)atol(getenv("BOB_CAM_PITCH"));
		if (getenv("BOB_CAM_ROLL"))  t->roll  = (ANGLES)(Angles)atol(getenv("BOB_CAM_ROLL"));
		if (const char* seq = getenv("BOB_CAM_SEQ")) {
			static long camFrames = 0; static int camStep = -1;
			long per = getenv("BOB_CAM_SEQ_FRAMES") ? atol(getenv("BOB_CAM_SEQ_FRAMES")) : 2000;
			if (bobCamViewOnly) {
				extern unsigned g_bob_land_session; static unsigned camSession = 0;
				if (camSession != g_bob_land_session) { camSession = g_bob_land_session; camFrames = 0; camStep = -1; }
			}
			int step = int(camFrames++ / (per > 0 ? per : 2000));
			if (getenv("BOB_CAM_SEQ_ESC")) {
				int nEntries = 1; for (const char* q = seq; *q; q++) nEntries += *q == ',';
				const long into = camFrames - 1 - long(nEntries) * (per > 0 ? per : 2000);
				if (into == 0) { bob_push_sdl_key(27, 1); fprintf(stderr, "[cam] sequence done: Esc pressed\n"); }
				if (into == 30) bob_push_sdl_key(27, 0);
			}
			long y = 0, p = 0; int k = 0; const char* c = seq;
			long sx = 0, sz = 0, sh = 0; int spos = 0;
			while (*c) {
				long yy = atol(c), pp = 0; const char* colon = strchr(c, ':'); const char* comma = strchr(c, ',');
				if (colon && (!comma || colon < comma)) pp = atol(colon + 1);
				y = yy; p = pp;
				if (k == step || !comma) {
					long a3[3]; int na = 0; const char* q = colon ? strchr(colon + 1, ':') : 0;
					while (q && (!comma || q < comma) && na < 3) { a3[na++] = atol(q + 1); q = strchr(q + 1, ':'); }
					if (na == 3) { spos = 1; sx = a3[0]; sz = a3[1]; sh = a3[2]; }
					break;
				}
				c = comma + 1; k++;
			}
			t->World.Y = y; t->pitch = (ANGLES)(Angles)p;
			if (spos) { t->World.X = sx; t->World.Z = sz; t->hdg = (ANGLES)(Angles)sh; }
			if (step != camStep) {
				extern unsigned g_bob_frames;
				camStep = step;
				fprintf(stderr, "[cam] step %d at frame %u: y=%ld pitch=%ld\n", step, g_bob_frames, y, p);
			}
		}
	}
	return bobCamGo;
}
static void BobCamHarnessPost(ViewPoint* View_Point, bool bobCamGo)
{
	if ((getenv("BOB_CAM_LOCKVIEW") || bobCamViewOnly) && bobCamGo && View_Point && View_Point->trackeditem && getenv("BOB_CAM_X"))
	{	rotitem* t = bobCamViewOnly ? bobCamPose : (rotitem*)View_Point->trackeditem;
		View_Point->World = t->World; View_Point->hdg = t->hdg; View_Point->pitch = t->pitch; View_Point->roll = t->roll; }
}
#endif

#if BOB_LINUX
extern "C" void bob_scenery_arm(void);
#include "bob_period_sky.h"
extern "C" void bob_period_shadows_arm(void);
extern "C" void bob_look_set_view(const float* R9, const float* P16, float sx, float sy, float cx, float cy,
                                  double vx, double vy, double vz, double sunx, double suny, double sunz);
#endif
#if BOB_LINUX
#include "bob_period_smoke.h"
static int bob_replay_plaindraw(void)
{
	static int v = -1;
	if (v < 0) { const char* e = getenv("BOB_REPLAY_PLAINDRAW"); v = (e && *e && *e != '0') ? 1 : 0;
		if (v) { fprintf(stderr, "[replay] BOB_REPLAY_PLAINDRAW=1: the replay is drawn without the main view's look, sky and scenery (before 12-19)\n"); fflush(stderr); } }
	return v;
}
static void BobMainViewLandscapeBegin(CLib3D* g_lpLib3d, double vx, double vy, double vz, const LightVec& sun)
{
	{
		R3DMATRIX vm, pm; g_lpLib3d->GetMatrix(MATRIX_VIEWER, vm); g_lpLib3d->GetMatrix(MATRIX_PROJECTION, pm);
		D3DVALUE vsx, vsy, vcx, vcy; g_lpLib3d->GetViewPortDimensions(vsx, vsy, vcx, vcy);
		float R9[9] = { float(vm._11), float(vm._12), float(vm._13), float(vm._21), float(vm._22), float(vm._23),
		                float(vm._31), float(vm._32), float(vm._33) };
		float P16[16] = { float(pm._11), float(pm._12), float(pm._13), float(pm._14), float(pm._21), float(pm._22), float(pm._23), float(pm._24),
		                  float(pm._31), float(pm._32), float(pm._33), float(pm._34), float(pm._41), float(pm._42), float(pm._43), float(pm._44) };
		bob_look_set_view(R9, P16, vsx, vsy, vcx, vcy, vx, vy, vz, double(sun.ni.i), double(sun.nj.i), double(sun.nk.i));
	}
	{
		extern void bob_wx_frame_sky(); bob_wx_frame_sky();
	}
	{
		SLightingRGB& L = Land_Scape.currentLighting;
		bob_psky_tint_begin(&L.deepestSkyCol.r, &L.otherSkyColSun.r, &L.otherSkyColShade.r, &L.horizonColSun.r,
		                    &L.horizonColShade.r, &L.fogColSun.r, &L.fogColShade.r);
	}
}
static void BobMainViewLandscapeEnd(void) { bob_psky_tint_end(); }
static void BobMainViewObjectsArm(ViewPoint* vp)
{
	{ void bob_period_traffic_arm(int, long);
	  bob_period_traffic_arm( Save_Data.detail_3d[DETAIL3D_ROUTES] ? 1 : 0, long(vp ? vp->TimeOfDay() : 0) ); }
	{ void bob_period_ships_arm(long);
	  bob_period_ships_arm( long(vp ? vp->TimeOfDay() : 0) ); }
	bob_scenery_arm();
	bob_period_shadows_arm();
	{ void bob_period_london_arm(long);
	  bob_period_london_arm( long(vp ? vp->TimeOfDay() : 0) ); }
}
#endif
void ThreeDee::render3d(ViewPoint* vp,WorldStuff *world)
{ 
#ifdef	_PROCDEBUG_
	Bollox2("render");
#endif
	View_Point=vp;
	bt->SetupBTree(g_lpLib3d,vp);
#if defined(BOB_LINUX)
	if (getenv("BOB_DUMP_GROUND") && getenv("BOB_DUMP_GROUND_BLOCKS")) { pMigLand->BobDumpGround(getenv("BOB_DUMP_GROUND"), getenv("BOB_DUMP_GROUND_BLOCKS")); fflush(stderr); _Exit(0); }
	if (getenv("BOB_BUILD_HMAP")) { pMigLand->MaBuildHeightMap(getenv("BOB_BUILD_HMAP")); fflush(stderr); _Exit(0); }
#endif
#if defined(BOB_LINUX)
	if (!nomorereallygetdata) { pMigLand->BobCoarseGroundInit(); if (getenv("BOB_TEST_CLIFFS")) { pMigLand->BobTestCliffs(); fflush(stdout); fflush(stderr); _Exit(0); } if (getenv("BOB_TEST_COARSE_AGL")) { pMigLand->BobTestCoarseAgl(); fflush(stdout); fflush(stderr); _Exit(0); } }
#endif
	nomorereallygetdata=true;
	SHAPE.SetView(vp,g_lpLib3d);

	ROWANSURFACEDESC	sdesc;
	sdesc.dwSize = sizeof(ROWANSURFACEDESC);
	if (g_lpLib3d->GetSurfaceDesc(&sdesc) == S_OK)
	{
		SHAPE.vd_hoD = 1.;
		SHAPE.vd_originy = sdesc.dwHeight>>1;
		SHAPE.vd_originx = sdesc.dwWidth>>1;
		SHAPE.vd_width = sdesc.dwWidth;
		SHAPE.vd_height = sdesc.dwHeight;
	}

	if (!shapecheat)
	{
		if (Key_Tests.KeyHeld3d(NEXTSHAPEDN))
			Save_Data.fieldOfView+=ANGLES_2Deg;
		else if (Key_Tests.KeyHeld3d(NEXTSHAPEUP))
			Save_Data.fieldOfView-=ANGLES_2Deg;

#if BOB_LINUX
		static int bdgfov = -1;
		static double fovSmall, fovMedium, fovLarge, fovTS, fovTL, fovMin, fovMax;
		if (bdgfov < 0) {
			extern double rowan_bdg_float(const char*, double);
			bdgfov = getenv("BOB_NO_BDG_FOV") ? 0 : 1;
			fovSmall = rowan_bdg_float("FOV_SMALL", 25.0);   fovMedium = rowan_bdg_float("FOV_MEDIUM", 50.0);
			fovLarge = rowan_bdg_float("FOV_LARGE", 70.0);   fovTS = rowan_bdg_float("FOV_TOGGLE_SMALL", 35.0);
			fovTL = rowan_bdg_float("FOV_TOGGLE_LARGE", 70.0);
			fovMin = rowan_bdg_float("FOV_MINIMAL", 45.0);   fovMax = rowan_bdg_float("FOV_MAXIMAL", 60.0);
		}
		if (bdgfov) {
			const KeyVal3D kSmall = (KeyVal3D)(326*2), kMedium = (KeyVal3D)(327*2), kLarge = (KeyVal3D)(328*2),
			               kToggle = (KeyVal3D)(329*2);
			double want = -1;
			if (Key_Tests.KeyPress3d(kSmall))  want = fovSmall;
			if (Key_Tests.KeyPress3d(kMedium)) want = fovMedium;
			if (Key_Tests.KeyPress3d(kLarge))  want = fovLarge;
			if (Key_Tests.KeyPress3d(kToggle)) {
				const double cur = (UWord)Save_Data.fieldOfView * 360.0 / 65536.0;
				want = (cur - fovTS) * (cur - fovTS) < (cur - fovTL) * (cur - fovTL) ? fovTL : fovTS;
			}
			if (want > 0) {
				Save_Data.fieldOfView = (ANGLES)(Angles)(UWord)(want * 65536.0 / 360.0 + 0.5);
				if (getenv("BOB_TRACE_FOV")) fprintf(stderr, "[fov] key -> %.1f deg\n", want);
			}
			const ANGLES aMin = (ANGLES)(Angles)(UWord)(fovMin * 65536.0 / 360.0 + 0.5);
			const ANGLES aMax = (ANGLES)(Angles)(UWord)(fovMax * 65536.0 / 360.0 + 0.5);
			if ((UWord)Save_Data.fieldOfView < (UWord)aMin) Save_Data.fieldOfView = aMin;
			else if ((UWord)Save_Data.fieldOfView > (UWord)aMax) Save_Data.fieldOfView = aMax;
		} else
#endif
		if (Save_Data.fieldOfView<ANGLES_45Deg)
			Save_Data.fieldOfView=ANGLES_45Deg;
		else if (Save_Data.fieldOfView>ANGLES_60Deg)
			Save_Data.fieldOfView=ANGLES_60Deg;
	}

	SHAPE.SetDistScale();
	fnum++;

	while( ( timeGetTime())-last_time<OverLay.screenshot.minframetime)
		Sleep(1);

	View_Point->BlockTick(TRUE);

	SetFrameTime();

#if BOB_LINUX
	if (getenv("BOB_EXTVIEW") && View_Point) {
		static bool extSetup=false;
		if (!extSetup && Manual_Pilot.ControlledAC2) {
			extSetup=true; View_Point->SetToMapItem((itemptr)Manual_Pilot.ControlledAC2);
		}
		View_Point->viewnum.viewmode = VM_Track;
		if (getenv("BOB_LOWALT") && Manual_Pilot.ControlledAC2) {
			long cap = atol(getenv("BOB_LOWALT"));
			if (Manual_Pilot.ControlledAC2->World.Y > cap) Manual_Pilot.ControlledAC2->World.Y = cap;
		}
	}
	const bool bobCamGo = BobCamHarnessPre(View_Point, false);
#endif
	View_Point->SelectView();
#if defined(BOB_LINUX)
	BobCamHarnessPost(View_Point, bobCamGo);
#endif

	Bool	drawpolypit = View_Point->PolyPitEnabled();
#if BOB_LINUX
	if (getenv("BOB_NOCOCKPIT")) drawpolypit = FALSE;
#endif

#ifndef NDEBUG
	SLong			index;
	if (shapecheat)
	{
		MinAnimData*	adptr;
		SLong			ThisShape = Manual_Pilot.ControlledAC2->shape;

		if (Key_Tests.KeyPress3d(NEXTSHAPEUP))
		{
			global_cheatbitsoff = -1;
			for (int i=1; i < 1024; i++)
				CheatAnim[i] = 0;

			adptr = (MinAnimData*) Manual_Pilot.ControlledAC2->Anim;
			if (View_Point->deathview == TRUE)
				adptr->itemstate = DEAD;
			else
				adptr->itemstate = ALIVE;

			ThisShape++;
			if (ThisShape > CheatEnd[CheatPos])
			{
				CheatPos++;
				if (CheatPos > 3)
					CheatPos = 0;

				if (CheatStart[CheatPos] == 0)
				{
					CheatPos++;
					if (CheatPos > 3)
						CheatPos = 0;
					else
					{
						if (CheatStart[CheatPos] == 0)
						{
							CheatPos++;
							if (CheatPos > 3)
								CheatPos = 0;
							else
							{
								if (CheatStart[CheatPos] == 0)
								{
									CheatPos++;
									if (CheatPos > 3)
										CheatPos = 0;
								}
							}
						}
					}
				}

				ThisShape = CheatStart[CheatPos];
			}

			Manual_Pilot.ControlledAC2->shape = (ShapeNum) ThisShape;
		}

		if (Key_Tests.KeyPress3d(NEXTSHAPEDN))
		{
			global_cheatbitsoff = -1;
			for (int i=1; i < 1024; i++)
				CheatAnim[i] = 0;

			adptr = (MinAnimData*) Manual_Pilot.ControlledAC2->Anim;
			if (View_Point->deathview == TRUE)
				adptr->itemstate = DEAD;
			else
				adptr->itemstate = ALIVE;

			ThisShape--;
			if (ThisShape < CheatStart[CheatPos])
			{
				CheatPos--;
				if (CheatPos < 0)
					CheatPos = 3;

				if (CheatStart[CheatPos] == 0)
				{
					CheatPos--;
					if (CheatPos < 0)
						CheatPos = 3;
					else
					{
						if (CheatStart[CheatPos] == 0)
						{
							CheatPos--;
							if (CheatPos < 0)
								CheatPos = 3;
						}
					}
				}

				ThisShape = CheatEnd[CheatPos];
			}

			Manual_Pilot.ControlledAC2->shape = (ShapeNum) ThisShape;
		}

		if (Key_Tests.KeyPress3d(DROPBOMB))
		{
			adptr = (MinAnimData*) Manual_Pilot.ControlledAC2->Anim;
			if (adptr->itemstate == DEAD)
			{
				if (adptr->repair)
				{
					adptr->repair = 0;
					adptr->itemstate++;
				}
				else
				{
					adptr->repair = 1;
					adptr->itemstate = DYING;
				}
			}
			else
				adptr->itemstate++;
		}

		if (Key_Tests.KeyPress3d(SHOOT))
		{
			int					damend = SHAPE.GetAnimDataSize(Manual_Pilot.ControlledAC2->shape);
			ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(Manual_Pilot.ControlledAC2->shape);
			int					damindex = sdptr->DamageOffset;

			if (sdptr->DamageOffset && (sdptr->DamageOffset < damend))
			{
				while (CheatAnim[damindex] != 0)
				{
					if (damindex >= damend)
						break;

					damindex++;
				}

				if (damindex < damend)
				{
					global_cheatbitsoff = damindex - sdptr->DamageOffset;
					CheatAnim[damindex] = 255;		
				}
			}

			Anim_Control.SetPlayerAnim(Manual_Pilot.ControlledAC2,ANIMATION_WALK);
		}

		if (global_cheatbitsoff > -1)
		{
			ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(Manual_Pilot.ControlledAC2->shape);
			int					damindex = sdptr->DamageOffset + global_cheatbitsoff;

			if (Key_Tests.KeyPress3d(RPM_10))
				CheatAnim[damindex] = 0;

			if (Key_Tests.KeyPress3d(RPM_20))
				CheatAnim[damindex] = 64;

			if (Key_Tests.KeyPress3d(RPM_30))
				CheatAnim[damindex] = 128;

			if (Key_Tests.KeyPress3d(RPM_40))
				CheatAnim[damindex] = 192;

			if (Key_Tests.KeyPress3d(RPM_50))
				CheatAnim[damindex] = 255;	
		}
	}

	SuperShapeCheat();

	if (Key_Tests.KeyPress3d(SHAPECHEATTOG))
	{
		global_cheatbitsoff = -1;
		if (shapecheat)
		{
			Manual_Pilot.ControlledAC2->Anim = CheatAnimSave;
			Manual_Pilot.ControlledAC2->shape = CheatSave;
			shapecheat = FALSE;
		}
		else
		{
			CheatAnimSave = Manual_Pilot.ControlledAC2->Anim;
			CheatSave = Manual_Pilot.ControlledAC2->shape;
			Manual_Pilot.ControlledAC2->Anim = CheatAnim;
			CheatAnim[0] = CheatAnimSave[0];
			for (int i=1; i < 1024; i++)
				CheatAnim[i] = 0;

			for (index = 0; index < 4; index++)
			{
				if (	(CheatSave >= CheatStart[index])
					&&	(CheatSave <= CheatEnd[index])	)
				{
					CheatPos = index;
					break;
				}
			}

			shapecheat = TRUE;
		}
	}
#endif

	static SLong	time24hr = 0;
	static SLong	theHours = 0;

	time24hr = View_Point->TimeOfDay()%8640000;
	theHours = time24hr / (100*60*60);
	if (theHours < 8)
	{
		mistHeight = 5000 - ((5000 * (time24hr - 1440000))/1440000);
		mistDensity = (mistHeight * 245)/5000;
		if (mistDensity < 100)
			mistHeight = SLong(0x80000000);
	}
	else
		mistHeight = SLong(0x80000000);

	_matrix.SetZScale();							
	OverLay.SetViewpoint(View_Point);
	OverLay.SetScreen(g_lpLib3d);
	OverLay.SetInteractiveMode();

 	init_scene(world, vp);

 	pTMake->FrameInit(world,Three_Dee.SunLightVector);

 	Land_Scape.SetUpVisibleCones(	g_lpLib3d,
 									View_Point,								
 									viewer_x,viewer_y,viewer_z,		
 									vp->hdg);

#if BOB_LINUX
	{
		static int s_on = -1; if (s_on < 0) s_on = getenv("BOB_TRACE_VIEWANG") ? 1 : 0;
		static int s_vm = -99, s_n = 0;
		if (s_on) { int vm = (int)View_Point->viewnum.viewmode; if (vm != s_vm) { s_vm = vm; s_n = 0; }
			if (s_n++ < 40) fprintf(stderr, "[viewang] vp=%p%s vphdg=%d vm=%d hdg=%d pitch=%d roll=%d pos=(%d,%d,%d)\n", (void*)vp,
				(void*)vp == (void*)View_Point ? "(=View_Point)" : "", int(UWord(vp->hdg)) * 360 / 65536, vm,
				int(UWord(View_Point->hdg)) * 360 / 65536, int(SWord(View_Point->pitch)) * 360 / 65536, int(SWord(View_Point->roll)) * 360 / 65536,
				int(View_Point->World.X), int(View_Point->World.Y), int(View_Point->World.Z)); }
	}
#endif
	g_lpLib3d->BeginScene(RENDERTARGET_PRIMARY);
	g_lpLib3d->LoadIdentity(MATRIX_VIEWER);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_HEADING,(Angles)(int)View_Point->hdg);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_PITCH,(Angles)-(int)View_Point->pitch);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_ROLL,(Angles)-(int)View_Point->roll);

	R3DMATRIX	vmat;
	g_lpLib3d->GetMatrix(MATRIX_VIEWER,vmat);
	eye_x = vmat._13;
	eye_y = vmat._23;
	eye_z = vmat._33;

	_Miles.SetUpListener(View_Point->trackeditem,viewer_x,viewer_y,viewer_z,eye_x,eye_y,eye_z,View_Point->hdg,View_Point->pitch);

	ANGLES h,p,r;												
	if(drawpolypit)												
	{															
		g_lpLib3d->SetProjectionMatrix((Angles)(int)BOB_VIEW_FOV(),COCKPIT_NEARZ,Land_Scape.view_dist);	
		g_lpLib3d->SetNearClipPlane( NON_COCKPIT_NEARZ );
		if (Manual_Pilot.ControlledAC2)
		{

			Manual_Pilot.ControlledAC2->fly.pModel->BackupForGunsight();
		}

		View_Point->GetPolyPitAngles(h,p,r);
		_Miles.SetCockpit(TRUE);
	}
	else
	{
		g_lpLib3d->SetProjectionMatrix((Angles)(int)BOB_VIEW_FOV(),NON_COCKPIT_NEARZ,Land_Scape.view_dist);	

		_Interactive.Clear();

		if (View_Point->viewnum.viewmode == VM_InsideCheat)
			_Miles.SetCockpit(TRUE);
		else
			_Miles.SetCockpit(FALSE);
	}

	Smoke_Trails.SetViewPoint(vp);

	SHAPE.ResetRadar(Manual_Pilot.ControlledAC2,viewer_x,viewer_y,viewer_z);
	PaletteBlender(View_Point->TimeOfDay());
	if (Manual_Pilot.ControlledAC2)
	{
		ShapeNum manualPilotShape=Manual_Pilot.ControlledAC2->shape;

		GetVisibleObjects(world);

		Manual_Pilot.ControlledAC2->shape=manualPilotShape;
	}
	else do_ui_objects();

	OverLay.SetupCheatBox();

	View_Point->BlockTick(FALSE);

#if BOB_LINUX
	BobMainViewLandscapeBegin(g_lpLib3d, double(SLong(viewer_x)), double(SLong(viewer_y)), double(SLong(viewer_z)), SunLightVector);
#endif
	Land_Scape.RenderLandscape(	g_lpLib3d );
#if BOB_LINUX
	BobMainViewLandscapeEnd();
#endif

	Land_Scape.gunnerDead = false;

	SHAPE.InitCloudFade();

	SHAPE.MistyMoistyMorning(mistHeight,mistDensity);

	DrawVisibleObjects();
#if BOB_LINUX
	BobMainViewObjectsArm(View_Point);
#endif

	SHAPE.SetCloudFade();
#if BOB_LINUX
	bob_smoke_arm();
#endif

	OverLay.doInteractiveCockpit = false;
	bool	ZBufferFudge = false;
#ifndef _NO_SHAPES_
	if(drawpolypit)
	{

#if defined(BOB_LINUX)
		g_lpLib3d->FlushAsBackground();
#else
		if (theZBufferDepth < 24)
		{
			ZBufferFudge = true;
 			g_lpLib3d->FlushAsBackground();
		}
#endif

		add_cockpit(*vp,UNMASKED,h,p,r);
	}
#endif
#if defined(BOB_LINUX) && !defined(_NO_SHAPES_)
	if (bob_panelwin_enabled() && Manual_Pilot.ControlledAC2 && !SHAPE.UsingRearGunner() && !View_Point->deathview)
	{
		g_lpLib3d->FlushAsBackground();
		if (bob_panelwin_begin())
		{
			g_lpLib3d->PushMatrix(MATRIX_VIEWER);
			g_lpLib3d->LoadIdentity(MATRIX_VIEWER);
			g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_PITCH,(Angles)-bob_panelwin_pitch());
			g_lpLib3d->PushMatrix(MATRIX_PROJECTION);
			g_lpLib3d->SetProjectionMatrix((Angles)bob_panelwin_fov(),COCKPIT_NEARZ,Land_Scape.view_dist);
			s_bobPanelPass = 1;
			add_cockpit(*vp,UNMASKED,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg);
			s_bobPanelPass = 0;
			g_lpLib3d->FlushAsBackground();
			g_lpLib3d->PopMatrix(MATRIX_PROJECTION);
			g_lpLib3d->PopMatrix(MATRIX_VIEWER);
			g_lpLib3d->SetProjectionMatrix((Angles)(int)BOB_VIEW_FOV(),drawpolypit?COCKPIT_NEARZ:NON_COCKPIT_NEARZ,Land_Scape.view_dist);
			if (drawpolypit) g_lpLib3d->SetNearClipPlane( COCKPIT_NEARZ );
			bob_panelwin_end();
		}
	}
	s_bobPanelAnimated = 0;
#endif

#ifndef _NO_SHAPES_
#ifdef	_PROCDEBUG_
::AfxTrace("r1\n");
#endif
	OverLay.RenderInfoPanel();

#ifdef	_PROCDEBUG_
::AfxTrace("r2\n");
#endif
#endif
#ifdef	_PROCDEBUG_
::AfxTrace("r3\n");
#endif
	View_Point->BlockTick(TRUE);
#ifdef	_PROCDEBUG_
::AfxTrace("r4\n");
#endif
#ifndef _NO_SHAPES_
	if (Manual_Pilot.ControlledAC2 &&
		!Manual_Pilot.ControlledAC2->Status.deadtime)
	{
		if (Key_Tests.KeyPress3d(INFOPANEL))			OverLay.StepInfoBarUp();
		if (Key_Tests.KeyPress3d(TOGGLEMESSAGES))
		{
			if (Save_Data.gamedifficulty[GD_DISPLAYMESSAGES])
				Save_Data.gamedifficulty%=GD_DISPLAYMESSAGES;
			else
				Save_Data.gamedifficulty|=GD_DISPLAYMESSAGES;
		}

		if(		(Persons2::PlayerSeenAC->classtype->aerobaticfactor != AEROBATIC_LOW)	)
		{
			if(Key_Tests.KeyPress3d(RADIOCOMMS))
				OverLay.SetToRadioScreen();
			else if (Key_Tests.KeyPress3d(GROUPINFOMSG))	OverLay.HotKeyTriggerMenu(SEL_1);
			else if (Key_Tests.KeyPress3d(PRECOMBATMSG))	OverLay.HotKeyTriggerMenu(SEL_2);
			else if (Key_Tests.KeyPress3d(COMBATMSG))		OverLay.HotKeyTriggerMenu(SEL_3);
			else if (Key_Tests.KeyPress3d(POSTCOMBATMSG))	OverLay.HotKeyTriggerMenu(SEL_4);
			else if (Key_Tests.KeyPress3d(TOWERMSG))		OverLay.HotKeyTriggerMenu(SEL_5);
			else if (Key_Tests.KeyPress3d(FACMSG))			OverLay.HotKeyTriggerMenu(SEL_6);
			if (Key_Tests.KeyPress3d(ANYBANDITS))			OverLay.HotKeyTriggerMessage(SEL_3,SEL_3);
			if (Key_Tests.KeyPress3d(BREAK))				OverLay.HotKeyTriggerMessage(SEL_3,SEL_4);
			if (Key_Tests.KeyPress3d(CLEAR))				
			{
				if (Manual_Pilot.ControlledAC2->Leader()!=NULL)
				{
					OverLay.HotKeyTriggerMessage(SEL_3,SEL_6);
				}
				else
				{
					OverLay.HotKeyTriggerMessage(SEL_3,SEL_5);
				}
			}
		}
	}

	OverLay.ProcessUIScreen();
#ifdef	_PROCDEBUG_
::AfxTrace("r5\n");
#endif
#endif
	View_Point->BlockTick(FALSE);
#ifdef	_PROCDEBUG_
::AfxTrace("r6\n");
#endif
	g_lpLib3d->EndScene();
#ifdef	_PROCDEBUG_
::AfxTrace("r7\n");
#endif
	if (ZBufferFudge)
		Land_Scape.SetFogBand();

}

void ThreeDee::init_scene(WorldStuff *worldptr, ViewPoint* viewpoint)
{

	current_world = worldptr;

 	viewer_x = viewpoint->World.X;
 	viewer_y = viewpoint->World.Y;
 	viewer_z = viewpoint->World.Z;

	bt->Clear3DArea();

	SHAPE.UpdateGlobalFlags(viewpoint->DrawFrameTime());

	COORDS3D posn;
	GetSunPos(posn);

 	SunLightVector.ni.i = worldptr->sunpos.X;	
 	SunLightVector.nj.i = worldptr->sunpos.Y;	
 	SunLightVector.nk.i = worldptr->sunpos.Z;	
 
}

void ThreeDee::add_cockpit(rotitem& viewpoint,PitTypes pittype,ANGLES h,ANGLES p,ANGLES r)
{
	rotitem	tempitem,*tempitemptr=&tempitem;

	ShapeNum shape;

	ClassPtr clstyp=Manual_Pilot.ControlledAC2->classtype;
	Coords3D	eyepos;

	shape = SHAPE.GetCockpitShape(eyepos);
#if BOB_LINUX
	if (!SHAPE.UsingRearGunner())
	{
		extern double rowan_bdg_float(const char*, double);
		static double ex = -1e30, ey, ez;
		if (ex < -1e29) { ex = rowan_bdg_float("EYE_X_POS", 0); ey = rowan_bdg_float("EYE_Y_POS", 0); ez = rowan_bdg_float("EYE_Z_POS", 0); }
		const char* key = NULL;
		switch (clstyp->planetext)
		{
			case PT_ME109:	key = "EYE_Z_POS_109";	break;
			case PT_ME110:	key = "EYE_Z_POS_110";	break;
			case PT_JU87:	key = "EYE_Z_POS_87";	break;
			case PT_SPIT_A: case PT_SPIT_B:	key = "EYE_Z_POS_SPITFIRE";	break;
			case PT_HURR_A: case PT_HURR_B:	key = "EYE_Z_POS_HURRICANE";	break;
			default: break;
		}
		const double tz = key ? rowan_bdg_float(key, 0) : 0;
		eyepos.X += SLong(ex);
		eyepos.Y += SLong(ey);
		eyepos.Z += SLong(ez + tz);
		if (getenv("BOB_TRACE_EYEPOS")) { static int lastType = -1; if (lastType != clstyp->planetext) { lastType = clstyp->planetext;
			fprintf(stderr, "[eyepos] type %d (%s): eye offset (%.0f, %.0f, %.0f) -> eyepos (%d, %d, %d)\n", lastType, key ? key : "default",
			        ex, ey, ez + tz, (int)eyepos.X, (int)eyepos.Y, (int)eyepos.Z); } }
	}
#endif

	Obj3D obj3d;

	D3DVECTOR	eyeoff;

	cockScale = clstyp->cockscale;

	eyeoff.x = D3DVALUE(-eyepos.X) * 0.0009765625;
	eyeoff.y = D3DVALUE(-eyepos.Y) * 0.0009765625;
	eyeoff.z = D3DVALUE(-eyepos.Z) * 0.0009765625;

	tempitem.shape=shape;
	tempitem.World=viewpoint.World;
	tempitem.hdg=h;
	tempitem.pitch=p;
	tempitem.roll=r;
	animptr	adptr=Manual_Pilot.ControlledAC2->Anim;
	resetpit=FALSE;

	g_lpLib3d->PushMatrix(MATRIX_OBJECT);
	g_lpLib3d->PushMatrix(MATRIX_PROJECTION);
	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);
	if (theZBufferDepth < 24)
	{
		g_lpLib3d->SetProjectionMatrix((Angles)(int)BOB_VIEW_FOV(),COCKPIT_NEARZ,3000,true);
		g_lpLib3d->EnableFogging( false );
	}
	else
	{
		g_lpLib3d->SetNearClipPlane( COCKPIT_NEARZ );
	}

	obj3d.realbz.f = 0;
	obj3d.ItemPtr=Manual_Pilot.ControlledAC2;
	obj3d.AnimPtr=adptr;
	obj3d.Shape=tempitemptr->shape;
	obj3d.Body.X.f=0;
	obj3d.Body.Y.f=0;
	obj3d.Body.Z.f=0;
 	obj3d.copySize=tempitemptr->Status.size;
	obj3d.AngR=((rotitem*)tempitemptr)->roll;
	obj3d.AngC=((hpitem*)tempitemptr)->pitch;
	obj3d.AngH=((hdgitem *)tempitemptr)->hdg;
	obj3d.objtype=MOBILE_OBJECT;
#if BOB_LINUX
	if (!(s_bobPanelPass && s_bobPanelAnimated))
#endif
	SHAPE.animate_shape(&obj3d,tempitemptr->World);
#if BOB_LINUX
	s_bobPanelAnimated = 1;
#endif

	g_lpLib3d->Scale(MATRIX_OBJECT,cockScale);
	g_lpLib3d->Translate(MATRIX_OBJECT,eyeoff);
	g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_ROLL,(Angles)-(int)obj3d.AngR);
	g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_PITCH,(Angles)-(int)obj3d.AngC);
	g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_HEADING,(Angles)(int)obj3d.AngH);

	SHAPE.process_shape(g_lpLib3d,View_Point,&obj3d,NULL,FALSE,NULL);

	tempitemptr->Status.Drawn=TRUE;

#if BOB_LINUX
	if (!s_bobPanelPass)
#endif
	SHAPE.TestInteractive((ShapeNum)obj3d.Shape,obj3d.AnimPtr);

	g_lpLib3d->PopMatrix(MATRIX_OBJECT);
	g_lpLib3d->PopMatrix(MATRIX_PROJECTION);

	bt->Clear3DArea();

	tempitem.Anim=ANIM_NULL;
}

void ThreeDee::Add_PeripheralVision(const ItemPtr	ac, const D3DVECTOR& pos)
{
	if (ac && !_Replay.Playback)
	{
		R3DVERTEX	vertex;
		D3DVALUE	sx, sy, sz;

		vertex.x=pos.x;
		vertex.y=pos.y;
		vertex.z=pos.z;
		
		g_lpLib3d->BodyToScreen(vertex,sx,sy,sz);
		if (	(sz > 1.)
			&&	(	(sx <= 1.)
				||	(sx >= float(SHAPE.vd_width))
				||	(sy <= 1.)
				||	(sy >= float(SHAPE.vd_height))	))
		{
			bool		isLW = false;
			if (_DPlay.Implemented && _DPlay.GameType==DPlay::TEAMPLAY)
			{
				switch (AirStrucPtr(ac)->classtype->planetext)
				{
				case PT_SPIT_A:
				case PT_SPIT_B:
				case PT_HURR_A:
				case PT_HURR_B:
					isLW=false;
					break;
				case PT_ME109:
				case PT_ME110:
				case PT_JU87:
					isLW=true;
					break;
				}
			}
			else
			{
				if (AirStrucPtr(ac)->nationality != NAT_RAF)
					isLW = true;
				else
					isLW = false;
			}

			OverLay.AddPeripheralBlob(sx,sy,isLW);
		}
	}
}

void ThreeDee::Add_Sun(rotitem* vp,WorldStuff *worldptr)
{
 	Coords3D	sunpos=vp->World;
 	SLong		xdist, ydist, zdist;
 	vector		SunPos;
	SunAnimData*	adptr = (SunAnimData*) sunanimptr;

 	sunpos.X += worldptr->sunpos.X;
 	sunpos.Y += worldptr->sunpos.Y;
 	sunpos.Z += worldptr->sunpos.Z;
 
 	SHAPE.SunInVision = FALSE;
 
  	sunItemP->World = sunpos;

 	SLong	oldfaderange=Land_Scape.fade_band_end;
 	Land_Scape.fade_band_end=0x7FFFFFFF;

	if (sunpos.Y > (-354<<4))
	{
		SLong	horizfade = worldptr->sunrot;
		if (horizfade < 0)
			horizfade = -horizfade;

		if (horizfade < ANGLES_30Deg)
			horizfade = (255 * horizfade)/ANGLES_30Deg;
		else
			horizfade = 255;

		if (!lightson)
			adptr->itemstate = ALIVE;
		else
			adptr->itemstate = DEAD;

		adptr->fader = horizfade;

		if (!getenv("BOB_NO_SUN"))
 		do_object_dummy(sunItemP,STATIC_OBJECT,sunItemP);
		if (getenv("BOB_TRACE_SUN")) { static long _ns=0; if ((_ns++ % 600)==0)
			fprintf(stderr, "[sun] world=(%ld,%ld,%ld) fader=%ld state=%d\n",
			        (long)sunpos.X, (long)sunpos.Y, (long)sunpos.Z, (long)adptr->fader,
			        (int)adptr->itemstate); }
	}

 	Land_Scape.fade_band_end=oldfaderange;
}

void ThreeDee::Add_Shadow(AirStrucPtr	ac, bool dopiloted)
{
	const bool _trs = getenv("BOB_TRACE_SHADOW") != 0;
	static int _tn = 0;
	if (_trs && _tn < 12) { _tn++;
		fprintf(stderr,"[shadow] Add_Shadow: detail=%d dopiloted=%d isPlayer=%d acY=%ld\n",
		        (int)Save_Data.detail_3d[DETAIL3D_AIRCRAFTSHADOWS], (int)dopiloted,
		        (int)(ac == Manual_Pilot.ControlledAC2), (long)ac->World.Y); }
	if (!Save_Data.detail_3d[DETAIL3D_AIRCRAFTSHADOWS])
		return;
	if (getenv("BOB_NO_ACSHADOW"))
		return;

	if (dopiloted || (ac != Manual_Pilot.ControlledAC2))
	{
		if (	(ac->classtype->visible == ac->shape)
			&&	(ac->World.Y > -50)		)
		{
			MinAnimData*	mad = (MinAnimData*) ac->Anim;
			if (mad->itemstate != DEAD)
			{
				rotitem*		shaditem;
				ANGLES			newhdg,newpitch,newroll;
				rotitem	myshaditem;
				shaditem = &myshaditem;
				if (shaditem)
				{
					Coords3D	shadpos;
					Coords3D	acworld = ac->World;

					SLong	vdx,vdy,vdz;

					fastMath.FloatToInt(&vdx,velCorrect_x);
					fastMath.FloatToInt(&vdy,velCorrect_y);
					fastMath.FloatToInt(&vdz,velCorrect_z);

					acworld.X += vdx;
					acworld.Y += vdy;
					acworld.Z += vdz;

					if (mobileitem::currworld->sunpos.Y > (acworld.Y+5000))
					{
						SLong	heightOffGround = acworld.Y - ac->fly.pModel->GroundHeight;
						float	scale = float(heightOffGround) / float(mobileitem::currworld->sunpos.Y);
						float	xoffset;
						float	zoffset;

						shadpos.Y = ac->fly.pModel->GroundHeight;

						if (heightOffGround < 1000)
						{
							if (heightOffGround < 200)
								scale = 0;
							else
								scale = scale * (float(heightOffGround-200)/800.f);
						}

						xoffset = scale * float(-mobileitem::currworld->sunpos.X);
						zoffset = scale * float(-mobileitem::currworld->sunpos.Z);

						fastMath.FloatToInt(&vdx,xoffset);
						fastMath.FloatToInt(&vdz,zoffset);

						shadpos.X = acworld.X + vdx;
						shadpos.Z = acworld.Z + vdz;

						if ((xoffset*xoffset+zoffset*zoffset)<(150000.*150000.))
						{
							shaditem->shape = ac->classtype->shadowshpno;
							shaditem->World = shadpos;

							newhdg = ac->hdg;

							pMigLand->GetShadowAngles(shaditem->World,newhdg,newpitch,newroll);

							shaditem->World.Y += 16;
							if (getenv("BOB_TRACE_SHADOW")) { static int _sn=0; if (_sn++ < 12)
								fprintf(stderr,"[shadow] ac.Y=%ld ground=%ld hOff=%ld "
								               "shad=(%ld,%ld,%ld) sun.Y=%ld off=(%.0f,%.0f)\n",
								        (long)acworld.Y, (long)ac->fly.pModel->GroundHeight,
								        (long)heightOffGround,
								        (long)shaditem->World.X,(long)shaditem->World.Y,
								        (long)shaditem->World.Z,
								        (long)mobileitem::currworld->sunpos.Y,
								        (double)xoffset,(double)zoffset); }
							shaditem->hdg = newhdg;
							shaditem->pitch = newpitch;
							shaditem->roll = newroll;
							shaditem->Anim = ac->Anim;

							do_object_shad(shaditem,ac);
						}
					}
					
					shaditem->Anim = ANIM_NULL;
				}
			}
		}
	}
}

void	ThreeDee::AddLensObject(DoPointStruc	*dopointP, ShapeNum	shpno, int	frameno,int fader)
{
#ifndef	_NO_LENSFLARE_
		itemptr			tempitemptr = new item;
		FlareAnimData	*adptr;
		int				noObjects;
		D3DVECTOR		pos;

		pos.x = dopointP->getPosX();
		pos.y = dopointP->getPosY();
		pos.z = dopointP->getPosZ();

		tempitemptr->shape = shpno;
		tempitemptr->World = View_Point->World;
		tempitemptr->Anim = lensflareanim;

		Obj3DPtr	obj3dptr = (Obj3DPtr)StuffIntoVisibleList(tempitemptr,10,pos,STATIC_OBJECT);
		obj3dptr->ItemPtr = NULL;

		adptr = (FlareAnimData*) lensflareanim;
		adptr->colstep = frameno;
		adptr->depth = fader;

		tempitemptr->Anim = ANIM_NULL;

		delete tempitemptr;
#endif
}

SLong ThreeDee::AddVapourObject(ShapeNum	shape,
								UByteP		apoint1,
								UByteP		prevobj3d,
								UByteP		&thisobj3d,
								UWord		failedcnt)
{
	SLong		distz;
	rotitem*	VapItemP = new rotitem;
	if (VapItemP)
	{
		SLong		wx, wy, wz;
		Coords3DList*	currpoint = (Coords3DList*) apoint1;
		ULongP		lastobjptr = (ULongP) &VapItemP->hdg;

		wx = currpoint->trailpoint.gx;
		wy = currpoint->trailpoint.gy;
		wz = currpoint->trailpoint.gz;

		VapItemP->shape = shape;
 		VapItemP->World.X = wx;
 		VapItemP->World.Y = wy;
 		VapItemP->World.Z = wz;
		*lastobjptr = PORT_P2H(prevobj3d);
 		VapItemP->roll = ANGLES_0Deg;
		VapItemP->Anim = apoint1;
		VapItemP->Anim = (AnimFlagField)(1<<MINANIM);

		distz = do_object_vapour(VapItemP,thisobj3d,failedcnt);

 		VapItemP->Anim = ANIM_NULL;

		delete (VapItemP);
	}
	else
	{
		distz = 0;
		thisobj3d = NULL;
	}

	return(distz);
}

void ThreeDee::render_scene()
{
}

void ThreeDee::exit_3D()
{
	havematrix = false;
	delete fpviewer_matrix;
	delete fpinverse_matrix;

}

void ThreeDee::generate_matrix(rotitem& viewpoint)
{

	fpviewer_matrix = new FPMATRIX;
	fpinverse_matrix = new FPMATRIX;

	viewer_hdg=viewpoint.hdg;
	viewer_pitch=viewpoint.pitch;
	viewer_roll=viewpoint.roll;

	_matrix.Generate(viewer_hdg,viewer_pitch,viewer_roll,fpviewer_matrix);
	_matrix.inverse(viewer_hdg,viewer_pitch,viewer_roll,fpinverse_matrix);

	_matrix.GenerateXY(SHAPE.SphereXScale,SHAPE.SphereYScale);

	havematrix = true;
}

ULong ThreeDee::GetDistance(Obj3DPtr thisobj3d)
{
	ULong dist = 0;
	if (thisobj3d->ItemPtr)
	{
		SLong dx,dy,dz;

		dx= viewer_x - thisobj3d->ItemPtr->World.X;
		dy= viewer_y - thisobj3d->ItemPtr->World.Y;
		dz= viewer_z - thisobj3d->ItemPtr->World.Z;

	 	dist = Math_Lib.distance3d(dx,dy,dz);
	}

	return(dist);
}

Bool ThreeDee::zclipline(Bool draw,DoPointStruc ,DoPointStruc )
{
	return(draw);
}

SWord ThreeDee::IntensFromRange(SLong& range,
								SLong& fade_band_start,
								SLong& fade_band_end)
{
	if (range<=fade_band_start)	return (0);

	if (range>=fade_band_end)	return (255);

	SLong	rangedelta,fadedelta;

	SWord	retval;

	fadedelta = range - fade_band_start;

	rangedelta = fade_band_end - fade_band_start;

	if (fadedelta<0x7FFFFF)
		retval = (fadedelta<<8)/rangedelta;
	else
		retval = (fadedelta/(rangedelta>>8));

	if (retval<0)		retval=0x00;
	if (retval>0xFF)	retval=0xFF;

	return(retval);
}

inline SLong D3Distance(SLong a,SLong b,SLong c)
{
	float	dx = float(a);
	float	dy = float(b);
	float	dz = float(c);
	ULong	dist;

	dist = fastMath.DoubleToULong(Float(fastMath.FastSqrt(dx*dx+dy*dy+dz*dz)));

	return SLong(dist);
}

void ThreeDee::do_objects()
{
}

void ThreeDee::do_ui_objects()
{
	ShapeDescPtr		sdp;
	float				drelx,drely,drelz,fDist;
	SLong				rng;
	ITEM_STATUS 		copySize;
	itemptr 			tempitemptr = itemptr(current_world->pMapItemHead);
	btree::ObjectRec	*objectRec;
	
	objectRec=&bt->objectRec;
	objectRec->numItems=0;

	velCorrect_x = velCorrect_y = velCorrect_z = 0;

	while (tempitemptr)
	{
		copySize = tempitemptr->Status;
		if (	(copySize.size >= ITEMSIZE)
			&&	(copySize.size < TRANSIENTSIZE)	)
		{
			sdp=SHAPESTUFF.GetShapePtr(tempitemptr->shape);
				
			tempitemptr->Status.size=ITEMSIZE;

			if (!tempitemptr->World.Y)	tempitemptr->World.Y=_Collide.AccurateGroundAltitude(tempitemptr->World);

			drelx = float(tempitemptr->World.X) - float(viewer_x);
			drely = float(tempitemptr->World.Y) - float(viewer_y);
			drelz = float(tempitemptr->World.Z) - float(viewer_z);
			fDist = drelx*drelx + drely*drely + drelz*drelz;
			fastMath.FloatToInt(&rng,fastMath.FastSqrt(fDist));

			switch(SHAPESTUFF.GetShapeScale(sdp))
			{
			case SHP_GRP:
				ExpandPhotoGroup(objectRec,tempitemptr,rng);
				break;
			case SHP_1CM:
			case SHP_4CM:
			case SHP_16CM:
				AddToObjectRec(objectRec,tempitemptr,sdp->Size<<4,rng);
				tempitemptr->Status = copySize;
				break;
			}

			tempitemptr->Status = copySize;
		}
		tempitemptr = tempitemptr->Next;
	}

	somethingvisible=false;

	if (objectRec->numItems > 0)
	{
		g_lpLib3d->PushMatrix(MATRIX_OBJECT);
		g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

		g_lpLib3d->VisibleCheck(objectRec->pos,objectRec->rad,objectRec->numItems,objectRec->itemFlag);

		for (int i=0; i < objectRec->numItems; i++)
		{
			if (0L==objectRec->itemFlag[i])
			{
				somethingvisible = true;
				SetObjectAngles(&objectRec->obj3d[i]);

			}
		}
		
		g_lpLib3d->PopMatrix(MATRIX_OBJECT);
	}

	objectRec->somethingvisible = somethingvisible;
}

void ThreeDee::do_object(itemptr tempitemptr)
{
}

void ThreeDee::do_object_shad(rotitem* tempitemptr, itemptr	owner)
{
	if (getenv("BOB_TRACE_SHADOW")) { static int _dn=0; if (_dn++ < 6)
		fprintf(stderr,"[shadow] do_object_shad ENTERED (shadow object queued)\n"); }
#ifndef	_ONLYPILOTED_
	btree::ObjectRec*	objectRec = &bt->objectRec;
	ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(tempitemptr->shape);
	SLong				dx,dy,dz;

	dx = tempitemptr->World.X - SLong(viewer_x);
	dy = tempitemptr->World.Y - SLong(viewer_y);
	dz = tempitemptr->World.Z - SLong(viewer_z);

	MinAnimData*	mad = (MinAnimData*)tempitemptr->Anim;
	if (!mad->IsInvisible)
	{
		SLong	theRange = D3Distance(dx,dy,dz);
		if (theRange < RANGE_DEFAULT)
		{
			objectRec->pos[objectRec->numItems].x=dx;
			objectRec->pos[objectRec->numItems].y=dy;
			objectRec->pos[objectRec->numItems].z=dz;
			objectRec->rad[objectRec->numItems]=sdptr->Size<<4;
			objectRec->range[objectRec->numItems]=theRange;

			if (ConeCheck(objectRec->pos[objectRec->numItems],theRange,objectRec->rad[objectRec->numItems]))
			{

				Obj3D*	smpoptr = &objectRec->obj3d[objectRec->numItems];

				smpoptr->Body.X.f = objectRec->pos[objectRec->numItems].x;
				smpoptr->Body.Y.f = objectRec->pos[objectRec->numItems].y;
				smpoptr->Body.Z.f = objectRec->pos[objectRec->numItems].z;
				smpoptr->ItemPtr = owner;
				smpoptr->Shape = tempitemptr->shape;
				smpoptr->AngH=tempitemptr->hdg;
				smpoptr->AngC=tempitemptr->pitch;
				smpoptr->AngR=tempitemptr->roll;
 				smpoptr->copySize=0;
				smpoptr->AnimPtr=tempitemptr->Anim;
				smpoptr->objtype = SHADOW_OBJECT;
				smpoptr->realbz.f = Float(objectRec->range[objectRec->numItems]);

				if (objectRec->numItems < btree::ObjectRec::MAX_OBJECTS-1)
					objectRec->numItems++;
#ifdef	_BTREEFULL_
 				else
 					INT3;
#endif
			}
		}
	}
#endif
}

SLong ThreeDee::do_object_vapour(rotitem* tempitemptr, UByteP&	thisobj, UWord failedyet)
{

	D3DVECTOR 		pos;
	ULong 			clipcode;
	SLong			dx,dy,dz;
	SLong			range;

	dx = tempitemptr->World.X-SLong(viewer_x);
	dy = tempitemptr->World.Y-SLong(viewer_y);
	dz = tempitemptr->World.Z-SLong(viewer_z);

	range = D3Distance(dx,dy,dz);

	pos.x=dx;
	pos.y=dy;
	pos.z=dz;

	g_lpLib3d->PushMatrix(MATRIX_OBJECT);
	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);
	g_lpLib3d->VisibleCheck(&pos,1,&clipcode);
	g_lpLib3d->PopMatrix(MATRIX_OBJECT);

	thisobj = NULL;
	if ((clipcode==0) || !failedyet)
	{
		Obj3DPtr	obj3dptr;

		thisobj = StuffIntoVisibleList(tempitemptr,range,pos,SMOKE_OBJECT);
		
		obj3dptr = (Obj3DPtr)thisobj;
		obj3dptr->ItemPtr = NULL;
	}

	return range;
}

void ThreeDee::do_object_grp(itemptr tempitemptr)
{
}

void ThreeDee::InitPalette( CLib3D* lib3d )
{
	if (newpalettes == NULL)							
	{													
		LandMapNum lmn=LandMapNum(FIL_PALCLUSTMAP_NUM);	
											  			
		newpalettes = lmn.GetLandMapPtr();
		if (newpalettes)
		{
			ImageMapNumber	imapno;
			RGBINFO_PTR		src,paloffset;
			SWord			count;

			MasterPalettePtr = newpalettes->palette;

			src = (RGBINFO_PTR) MasterPalettePtr;
			paloffset = NewPalettePtr;			

			int	bigcount;														
			for (bigcount = 0; bigcount < 8; bigcount++)
			{
				count = 0;											
				while (count < 256)
				{
					paloffset->rval = src->gval;							
					paloffset->gval = src->bval;
					paloffset->bval = src->rval;

					src++;
					paloffset++;
					count++;
				}

				src += 768;
			}
			lib3d->SetPaletteTable((UByteP)NewPalettePtr);
		}
	}
	
}

void ThreeDee::PaletteBlender(SLong time)
{
	SLong			newtime_minutes;

	time /= 100;						
	newtime_minutes = time/60;			
	if (newtime_minutes != time_minutes)
	{
		time_minutes = newtime_minutes;	

		lightson = Land_Scape.SetLighting(time);

		if (newpalettes == NULL)							
		{													
			LandMapNum lmn=LandMapNum(FIL_PALCLUSTMAP_NUM);	
											  				
			newpalettes = lmn.GetLandMapPtr();
			if (newpalettes)
			{
				ImageMapNumber	imapno;
				RGBINFO_PTR		src,paloffset;
				SWord			count;

				MasterPalettePtr = newpalettes->palette;

				src = (RGBINFO_PTR) MasterPalettePtr;
				paloffset = NewPalettePtr;			

				int	bigcount;														
				for (bigcount = 0; bigcount < 8; bigcount++)
				{
					count = 0;											
					while (count < 256)
					{
						paloffset->rval = src->gval;							
						paloffset->gval = src->bval;
						paloffset->bval = src->rval;

						src++;
						paloffset++;
						count++;
					}

					src += 768;
				}
				g_lpLib3d->SetPaletteTable((UByteP)NewPalettePtr);
			}
		}
	}

}

void ThreeDee::ResetPalette(Bool	forceday)
{
	if (forceday)
		oldtime = -2;
	else
		oldtime = -1;

	whereinpal = -1;
}

void ThreeDee::ResetCompass()
{
	resetpit = TRUE;
}

void ThreeDee::InitialiseCache()
{
	if (pMigLand==NULL) pMigLand=new CMigLand( );
	if (pTMake==NULL) pTMake=new TMake;
}

void ThreeDee::DeleteCache()
{
	if (pMigLand!=NULL)	delete pMigLand,pMigLand=NULL;
	if (pTMake)
	{
		pTMake->Exit();
		delete pTMake;
		pTMake=NULL;
	}
}

Bool	ThreeDee::IsPaused()
{
 	if (View_Point->FrameTime())
		return(FALSE);

	return(TRUE);
}

void ThreeDee::ConstructNormalData()
{
	NormalData* pNormal=normalDataPtr;
	double PI;

#if defined(BOB_LINUX)
	PI = 3.14159265358979323846;
#else
	_asm
	{
	fldpi;
	fstp PI;
	}
#endif

	int x,y;

	double TOP=(3.5/360)*2*PI;
	const double STEP=(6.2/360)*2*PI;
	const int headingbands[15]={1,7,13,19,25,30,35,40,44,20,12,10,10,10,10};
	int pitchindex=0;
	double pitch,heading,nextheading,nextpitch,headingstep;
	int currentpoint=1;
	
	pNormal->dvX=pNormal->dvZ=0.f;
	pNormal->dvY=1.f;
	pNormal++;

	for (pitch=TOP,nextpitch=TOP;pitch<PI/2;pitch=nextpitch)
	{
		nextpitch+=STEP;
		pitchindex++;
		headingstep=(2*PI)/headingbands[pitchindex];
		if (pitchindex>10) nextpitch+=STEP;
		if (pitchindex>11) nextpitch+=STEP;
		for (heading=0,nextheading=0;heading<(2*PI)-0.01;heading=nextheading)
		{
			NormalData norm;
			nextheading+=headingstep;

			double 	ave_heading,ave_pitch;
			double 	sin_pitch,cos_pitch,
					sin_heading,cos_heading;

			ave_pitch=(pitch+nextpitch)/2;
			ave_heading=(heading+nextheading)/2;

#if defined(BOB_LINUX)
			cos_pitch=cos(ave_pitch);     sin_pitch=sin(ave_pitch);
			cos_heading=cos(ave_heading); sin_heading=sin(ave_heading);
#else
			_asm
			{
			fld ave_pitch;
			fsincos;
			fstp cos_pitch;
			fstp sin_pitch;
			fld ave_heading;
			fsincos;
			fstp cos_heading;
			fstp sin_heading;
			}
#endif

			norm.dvY=cos_pitch;
			norm.dvX=-sin_pitch*cos_heading;
			norm.dvZ=-sin_pitch*sin_heading;

			if (currentpoint<256)
			{
				currentpoint++;

				double mag=1/(norm.dvX*norm.dvX+norm.dvY*norm.dvY+norm.dvZ*norm.dvZ);
#if defined(BOB_LINUX)
				mag=sqrt(mag);
#else
				_asm
				{
				fld mag;
				fsqrt;
				fstp mag;
				}
#endif
				norm.dvX*=mag;
				norm.dvY*=mag;
				norm.dvZ*=-mag;
				*pNormal++=norm;
			}
		}
	}
}

inline void ThreeDee::GetSunPos(COORDS3D& pos)
{
	current_world->MakeSunPos(View_Point);
	pos=current_world->sunpos;

}

SLong	ThreeDee::GetLandType()
{
	return(pMigLand->GetAreaType());
}

void	ThreeDee::DoFlyBySound(AirStrucPtr	ac,SLong	distance)
{
	if (!IsPaused())
	{
		if (ac->vel_ && !ac->Status.deadtime)
		{
			SLong	dvx,dvy,dvz;
			SLong	eyevx, eyevy, eyevz, eyevel;
				eyevx = Manual_Pilot.ControlledAC2->vel_x/1000;
				eyevy = Manual_Pilot.ControlledAC2->vel_y/1000;
				eyevz = Manual_Pilot.ControlledAC2->vel_z/1000;
				eyevel = Manual_Pilot.ControlledAC2->vel_/1000;

			if (ac->Anim != NULL)
			{
				MinAnimData*	mad = (MinAnimData*)ac->Anim;
				if (mad->IsInvisible)
					return;
			}

			dvx = eyevx - ac->vel_x/1000;
			dvy = eyevy - ac->vel_y/1000;
			dvz = eyevz - ac->vel_z/1000;

			SLong	acvel = ac->vel_ / 1000;
			if (acvel==0)
				return;
			ULong magVelTot = Math_Lib.distance3d(dvx,dvy,dvz);
			if (magVelTot > 1500)
			{
				ULong	timetoreach = distance / magVelTot;
				if (timetoreach < 65)
				{
					ULong	maxVel = eyevel + acvel;
					magVelTot = (magVelTot << 16)/maxVel;
					if (eyevel)
					{
						SLong	vxa,vya,vza;
						SLong	vxb,vyb,vzb;
						SLong	intensity;

						vxa = (eyevx << 8)/eyevel;
						vya = (eyevy << 8)/eyevel;
						vza = (eyevz << 8)/eyevel;

						vxb = (ac->vel_x << 8)/acvel;
						vyb = (ac->vel_y << 8)/acvel;
						vzb = (ac->vel_z << 8)/acvel;
						
						intensity = -((vxa*vxb)+(vya*vyb)+(vza*vzb));

						magVelTot *= intensity;
						magVelTot >>= 16;

						if ((intensity > 60000) && (distance < 2000))
						{
							if (ac->nationality != Manual_Pilot.ControlledAC2->nationality)
							{

								{}
							}
						}
					}

					if (magVelTot > 24000)
					{
						FileNum	fastSound, slowSound;

						if (ac->classtype->aerobaticfactor == AEROBATIC_LOW)
						{
							fastSound = FIL_SFX_FLYBY_FAST_BOMBER;
							slowSound = FIL_SFX_FLYBY_SLOW_BOMBER;
						}
						else
						{
							if (ac->nationality == NAT_RAF)
							{
								fastSound = FIL_SFX_FLYBY_FAST_RAF;
								slowSound = FIL_SFX_FLYBY_SLOW_RAF;
							}
							else
							{
								fastSound = FIL_SFX_FLYBY_FAST_LUF;
								slowSound = FIL_SFX_FLYBY_SLOW_LUF;
							}
						}

						if (timetoreach < 20)
							_Miles.PlayDelayed(fastSound,ac,128,FALSE,FIL_SFX_FLYBY_SLOW_RAF,FIL_SFX_FLYBY_FAST_BOMBER);
						else
							_Miles.PlayDelayed(slowSound,ac,128,FALSE,FIL_SFX_FLYBY_SLOW_RAF,FIL_SFX_FLYBY_FAST_BOMBER);
					}
				}
			}
		}
	}
}

void ThreeDee::add_map(rotitem& viewpoint,Bool	isZoomed)
{

#ifndef	_NO_MAP_ART_	
	btree::ObjectRec *objectRec;

	objectRec=&bt->objectRec;

	item	tempitem,
			*tempitemptr;
	ShapeDescPtr	sdp = SHAPESTUFF.GetShapePtr(MAPZ);

	tempitemptr = &tempitem;
	tempitem.World.X = viewpoint.World.X;
	tempitem.World.Y = viewpoint.World.Y-320;
	tempitem.World.Z = viewpoint.World.Z;
	tempitem.shape = MAPZ;
	tempitem.Anim = CheatAnim;

	AddToObjectRec(objectRec,tempitemptr,sdp->Size<<4,0,STATIC_OBJECT);

	objectRec->obj3d[0].ItemPtr = NULL;
	objectRec->itemFlag[0]=0;

	tempitem.Anim = ANIM_NULL;
#endif
}

void ThreeDee::render(CLib3D *lib3d, ViewPoint* vp,WorldStuff *world)
{
	g_lpLib3d=lib3d;

	mirrorSeen = false;
	
	if (vp->drawSpecialFlags)
	{
		_Interactive.Clear();

		if (vp->drawSpecialFlags & VIEW_SPECIAL_REPLAY)
			renderreplay(vp,world);
		else
		{
			if (OverLay.fZoomedMap)		renderzoomedmap(vp,world);
			else						rendermap(vp,world);
		}
	}
	else
#pragma warnmsg("**** RENDER TIME MONOTEXT REMOVED **** //CSB")
			render3d(vp,world);

	exit_3D();

static SWord curTime=0;
	curTime-=(SWord)View_Point->FrameTime();
	if (curTime<0)
	{
		curTime=8;
	}
}

void ThreeDee::rendermap(ViewPoint* vp,WorldStuff *world)
{
	ANGLES	oldfov = Save_Data.fieldOfView;
	Save_Data.fieldOfView = ANGLES_90Deg;

	View_Point=vp;
	SHAPE.SetView(vp,g_lpLib3d);

	fnum++;
	
	ROWANSURFACEDESC	sdesc;
	sdesc.dwSize = sizeof(ROWANSURFACEDESC);
	if (g_lpLib3d->GetSurfaceDesc(&sdesc) == S_OK)
	{
		SHAPE.vd_hoD = 1.;
		SHAPE.vd_originy = sdesc.dwHeight>>1;
		SHAPE.vd_originx = sdesc.dwWidth>>1;
		SHAPE.vd_width = sdesc.dwWidth;
		SHAPE.vd_height = sdesc.dwHeight;
	}

	View_Point->BlockTick(TRUE);
	SetFrameTime();
	View_Point->SelectView();

	

	OverLay.SetViewpoint(View_Point);
	OverLay.SetScreen(g_lpLib3d);

	const int horizDistToCorner = 64*LandScape::_blockWidth;
	static int fudge = 10;
	const int worldY = horizDistToCorner-(fudge*LandScape::_blockWidth);
	View_Point->World.Y = worldY;

	init_scene(world, vp);

	PaletteBlender((MissManDawnTime() + 2000)*100);

	int x = viewer_x>>Grid_Base::WORLDSPACEMOD;
	int z = viewer_z>>Grid_Base::WORLDSPACEMOD;

	if ( x <= LandScape::_halfAreaSizeMIN+7 || z <= LandScape::_halfAreaSizeMIN+7 || z >= 511-(LandScape::_halfAreaSizeMIN+7) || x >= 511-(LandScape::_halfAreaSizeMIN+7) )
		OverLay.CancelAccel();

	Land_Scape.UpdateHorizTextureIfMoved( x, z );

	g_lpLib3d->BeginScene(RENDERTARGET_PRIMARY);
	g_lpLib3d->LoadIdentity(MATRIX_VIEWER);
	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_HEADING,(Angles)(int)View_Point->hdg);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_PITCH,(Angles)-(int)View_Point->pitch);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_ROLL,(Angles)-(int)View_Point->roll);

	btree::ObjectRec *objectRec;

	objectRec=&bt->objectRec;
	objectRec->numItems=0;

 	GetVisibleMapObjects();

	add_map(*vp);

	View_Point->BlockTick(FALSE);
	
	g_lpLib3d->EnableFogging( false );
	g_lpLib3d->SetProjectionMatrix( (Angles)(int)Save_Data.fieldOfView,NON_COCKPIT_NEARZ, Land_Scape.view_dist,true);
	LIGHTFLAG lf = LF_LIGHTSOURCE;
	g_lpLib3d->SetObjectLighting( lf );

	Lib3DPoint *cornerVert = g_lpLib3d->BeginFan(HMATERIAL(Land_Scape.horizonImg),4 );

#pragma warnmsg ( "should be modulo arithmetic" )
	int xOff = viewer_x-(x<<Grid_Base::WORLDSPACEMOD);
	int zOff = viewer_z-(z<<Grid_Base::WORLDSPACEMOD);
	zOff = LandScape::_blockWidth - zOff;
	xOff = LandScape::_blockWidth - xOff;

	g_lpLib3d->Scale( MATRIX_OBJECT, 1.f/16.f );

#define MAP_SCALE( arg ) ( (arg) )

	cornerVert->setPosition(
		MAP_SCALE( -(horizDistToCorner)+xOff ),
		MAP_SCALE( -worldY ),
		MAP_SCALE( horizDistToCorner+zOff )
	);
	cornerVert->setIMapCoords( 0, 256 );
	cornerVert++;

	cornerVert->setPosition(
		MAP_SCALE( horizDistToCorner+xOff ),
		MAP_SCALE( -worldY ),
		MAP_SCALE( horizDistToCorner+zOff )
	);
	cornerVert->setIMapCoords( 256, 256 );
	cornerVert++;

	cornerVert->setPosition(
		MAP_SCALE( horizDistToCorner+xOff ),
		MAP_SCALE( -worldY ),
		MAP_SCALE( -(horizDistToCorner)+zOff )
	);

	cornerVert->setIMapCoords( 256, 0 );
	cornerVert++;

	cornerVert->setPosition(
		MAP_SCALE( -(horizDistToCorner)+xOff ),
		MAP_SCALE( -worldY ),
		MAP_SCALE( -(horizDistToCorner)+zOff )
	);
	cornerVert->setIMapCoords( 0, 0 );

	g_lpLib3d->EndFan();

	g_lpLib3d->Scale( MATRIX_OBJECT, 0.9f );

	renderAircraftRoute();

#undef MAP_SCALE

	DrawVisibleObjects();

	bt->Clear3DArea();

	g_lpLib3d->End3DScene();

	View_Point->BlockTick(TRUE);
 	OverLay.ProcessUIScreen();
	View_Point->BlockTick(FALSE);

	g_lpLib3d->EndScene();	
	Save_Data.fieldOfView = oldfov;
}

void ThreeDee::renderzoomedmap(ViewPoint* vp,WorldStuff *world)
{
	ANGLES	oldfov = Save_Data.fieldOfView;
	Save_Data.fieldOfView = ANGLES_90Deg;
	View_Point=vp;

	View_Point->BlockTick(TRUE);
	SetFrameTime();
	View_Point->SelectView();

	OverLay.SetViewpoint(View_Point);
	OverLay.SetScreen(g_lpLib3d);
	init_scene(world, vp);
	PaletteBlender((MissManDawnTime() + 2000)*100);

 	GetVisibleMapObjects(true);

	add_map(*vp);

	Land_Scape.SetUpVisibleCones(	g_lpLib3d,
									View_Point,								
									viewer_x,viewer_y,viewer_z,		
									vp->hdg, true);

	g_lpLib3d->BeginScene(RENDERTARGET_PRIMARY);
	g_lpLib3d->LoadIdentity(MATRIX_VIEWER);
	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

	g_lpLib3d->SetProjectionMatrix((Angles)(int)Save_Data.fieldOfView,NON_COCKPIT_NEARZ,Land_Scape.view_dist);
	g_lpLib3d->EnableFogging( false );

	SHAPE.SetView(vp,g_lpLib3d);

	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_HEADING,(Angles)(int)View_Point->hdg);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_PITCH,(Angles)-(int)View_Point->pitch);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_ROLL,(Angles)-(int)View_Point->roll);

	LIGHTFLAG lf = LF_LIGHTSOURCE;
	g_lpLib3d->SetObjectLighting( lf );

	View_Point->BlockTick(FALSE);

	Land_Scape.RenderLandscape(	g_lpLib3d );

	g_lpLib3d->Scale( MATRIX_OBJECT, 0.3f );
	renderAircraftRoute();

	DrawVisibleObjects();

	bt->Clear3DArea();
	g_lpLib3d->End3DScene();
	View_Point->BlockTick(TRUE);
	OverLay.ProcessUIScreen();
	View_Point->BlockTick(FALSE);
	g_lpLib3d->EndScene();
	Save_Data.fieldOfView = oldfov;
}

void ThreeDee::renderreplay(ViewPoint* vp,WorldStuff *world)
{
	View_Point=vp;
	bt->SetupBTree(g_lpLib3d,vp);
	SHAPE.SetView(vp,g_lpLib3d);

	SHAPE.SetDistScale();

	fnum++;

	View_Point->BlockTick(TRUE);

	SetFrameTime();

#if BOB_LINUX
	const bool bobCamGo = BobCamHarnessPre(View_Point, true);
#endif
	View_Point->SelectView();
#if BOB_LINUX
	BobCamHarnessPost(View_Point, bobCamGo);
#endif
	
	if (_Replay.UpdateLandscape)
	{
		_Replay.UpdateLandscape=false;
		Land_Scape.PossibleTeleport();
	}

	OverLay.SetViewpoint(View_Point);
	OverLay.SetScreen(g_lpLib3d);

	init_scene(world, vp);

	pTMake->FrameInit(world,Three_Dee.SunLightVector);

	ShapeNum manualPilotShape=Manual_Pilot.ControlledAC2->shape;

	Land_Scape.SetUpVisibleCones(	g_lpLib3d,
									View_Point,								
									viewer_x,viewer_y,viewer_z,		
									vp->hdg);

	g_lpLib3d->BeginScene(RENDERTARGET_PRIMARY);
	g_lpLib3d->SetProjectionMatrix((Angles)(int)Save_Data.fieldOfView,NON_COCKPIT_NEARZ,Land_Scape.view_dist);

	g_lpLib3d->LoadIdentity(MATRIX_VIEWER);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_HEADING,(Angles)(int)View_Point->hdg);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_PITCH,(Angles)-(int)View_Point->pitch);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_ROLL,(Angles)-(int)View_Point->roll);

	R3DMATRIX	vmat;
	g_lpLib3d->GetMatrix(MATRIX_VIEWER,vmat);
	eye_x = vmat._13;
	eye_y = vmat._23;
	eye_z = vmat._33;

	_Miles.SetUpListener(View_Point->trackeditem,viewer_x,viewer_y,viewer_z,eye_x,eye_y,eye_z,View_Point->hdg,View_Point->pitch);

	Smoke_Trails.SetViewPoint(vp);
	PaletteBlender(View_Point->TimeOfDay());
	GetVisibleObjects(world);
	Manual_Pilot.ControlledAC2->shape=manualPilotShape;

	View_Point->BlockTick(FALSE);

	PaletteBlender(View_Point->TimeOfDay()); 
#if BOB_LINUX
	const bool bobMainLook = !bob_replay_plaindraw();
	if (bobMainLook)
		BobMainViewLandscapeBegin(g_lpLib3d, double(SLong(viewer_x)), double(SLong(viewer_y)), double(SLong(viewer_z)), SunLightVector);
#endif
	Land_Scape.RenderLandscape(	g_lpLib3d );
#if BOB_LINUX
	if (bobMainLook)
		BobMainViewLandscapeEnd();
#endif

	SHAPE.InitCloudFade();									
	DrawVisibleObjects();
#if BOB_LINUX
	if (bobMainLook)
		BobMainViewObjectsArm(View_Point);
#endif
	SHAPE.SetCloudFade();
#if BOB_LINUX
	if (bobMainLook)
		bob_smoke_arm();
#endif
	bt->Clear3DArea();

	g_lpLib3d->End3DScene();
	View_Point->BlockTick(TRUE);
	OverLay.ProcessUIScreen();
	View_Point->BlockTick(FALSE);

	g_lpLib3d->EndScene();	
}

void ThreeDee::add_replay(rotitem& viewpoint)
{
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(RPLAY);
	if (sdptr)
	{
		Obj3DPtr	obj3dptr;										
		IFShare		wx,wy,wz;
		IFShare		bzoffset;
		item		tempitem,
					*tempitemptr;

		tempitemptr = &tempitem;

		tempitem.World.Z = viewpoint.World.Z;
		tempitem.World.X = viewpoint.World.X;
		tempitem.World.Y = viewpoint.World.Y;
		tempitemptr->Anim = Manual_Pilot.ControlledAC2->Anim;
		tempitem.shape = RPLAY;

		wx.f = 0;								
		wy.f = 0;													
		wz.f = (sdptr->sx << 4);

		obj3dptr = (Obj3DPtr )bt->Get3DArea(STATIC_OBJECT);

		bzoffset.f=0;

		SetObj3D(obj3dptr,tempitemptr,wx,wy,wz,bzoffset);

		obj3dptr->objtype = MAP_OBJECT;
		obj3dptr->AnimPtr= Manual_Pilot.ControlledAC2->Anim;

		bt->insert_object2(obj3dptr);

		tempitem.Anim=ANIM_NULL;	
	}
}

void	ThreeDee::SuperShapeCheat()
{
#if !defined(NDEBUG)
	if (shapecheat)
	{
		if (Key_Tests.KeyPress3d(GROUPINFOMSG))
		{
 			WorldStuff	*worldptr = mobileitem::currworld;
 			ItemPtr		firstitem,nextitem;
 			UWord		nextsector, i, totcount;
 
 			if (supercheatitem)
 			{
				nextitem = supercheatitem->Next;
				while (nextitem)
				{
					if (nextitem->Status.size == TRANSIENTSIZE)
						nextitem = nextitem->Next;
					else
						break;
				}

 				if (nextitem == NULL)
 				{
 					nextsector = worldptr->GetSector(supercheatitem);
 		
 					i = nextsector;
 					totcount = 0;

 					firstitem = worldptr->getfirstitem(nextsector);
					while (firstitem)
					{
						if (firstitem->Status.size == TRANSIENTSIZE)
							firstitem = firstitem->Next;
						else
							break;
					}

 					while (firstitem == NULL)
 					{
 						i++;

 						totcount++;

 						if (i == 32*32)
 							i = 0;

 						firstitem = worldptr->getfirstitem(i);

 						if (totcount == 32*32-1)
 							firstitem = Manual_Pilot.ControlledAC2;

						while (firstitem)
						{
							if (firstitem->Status.size == TRANSIENTSIZE)
								firstitem = firstitem->Next;
							else
								break;
						}
 					}

 					nextitem = firstitem;
 				}

 				supercheatitem = nextitem;

				View_Point->SetCheatItem(supercheatitem);

 			}
 			else
 				supercheatitem = Manual_Pilot.ControlledAC2;
		}
	}

#endif
}

void ThreeDee::do_object_dummy(itemptr tempitemptr,SLong objtype, itemptr fiddle)
{
#ifndef	_ONLYPILOTED_

	if (tempitemptr->Anim==NULL)
		SHAPE.SetAnimData(tempitemptr,0);

	{
		D3DVECTOR 		pos;
		SLong			dx,dy,dz;
		SLong			range;
		
		if(tempitemptr->World.Y==0)
			tempitemptr->World.Y=_Collide.AccurateGroundAltitude(tempitemptr->World);

		dx = tempitemptr->World.X-SLong(viewer_x);
		dy = tempitemptr->World.Y-SLong(viewer_y);
		dz = tempitemptr->World.Z-SLong(viewer_z);

		pos.x=dx;
		pos.y=dy;
		pos.z=dz;

		Obj3DPtr	obj3dptr = Obj3DPtr(StuffIntoVisibleList(tempitemptr,D3Distance(dx,dy,dz),pos,objtype));
			
		obj3dptr->ItemPtr = fiddle;
	}
#endif

}

ItemPtr	ThreeDee::NearestAliveThing(ItemPtr	itm)
{
	WorldStuff	*worldptr = mobileitem::currworld;
 	ItemPtr		firstitem,founditem;
	SLong		x,y,z,dx,dy,dz,dist,mindist;
	MinAnimData*	mad;

	x = itm->World.X;
	y = itm->World.Y;
	z = itm->World.Z;

	founditem = NULL;
	mindist = 100000000;

	firstitem = worldptr->getfirstitem(worldptr->GetSector(itm));
 	while (firstitem)
 	{
		if (	(firstitem != itm)
			&&	(firstitem->Status.size < MOVINGSIZE)	)
		{
			mad = (MinAnimData*) firstitem->Anim;
			if (mad && (mad->itemstate == ALIVE))
			{
				dx = firstitem->World.X - x;
				dy = firstitem->World.X - y;
				dz = firstitem->World.Z - z;

				dist = Math_Lib.distance3d(dx,dy,dz);
				if (dist < mindist)
				{
					founditem = firstitem;

					mindist = dist;
				}
			}
		}
	
		firstitem = firstitem->Next;
	}

	return (founditem);
}

void	ThreeDee::SetVP(ViewPoint*	vp)
{
	View_Point=vp;
}

bool	ThreeDee::IsItVisible(Coords3D&	worldpos)
{
	bool	retval = false;
	if (havematrix)
	{
		IFShare	wx,wy,wz;

		wx.i = worldpos.X - viewer_x;
		wy.i = worldpos.Y - viewer_y;
		wz.i = worldpos.Z - viewer_z;

		_matrix.transform(fpviewer_matrix,wx,wy,wz);
		if (RoughCone(wx,wy,wz,2000))
			retval = true;
	}

	return(retval);
}

void	ThreeDee::StuffInBinaryTree(ItemPtr	tempitemptr)
{
#ifndef	_ONLYPILOTED_

	D3DVECTOR 		pos;
	ULong 			clipcode;
	SLong			dx,dy,dz;
	SLong			range;
	SLong			objType;
		
	if(tempitemptr->World.Y==0)
		tempitemptr->World.Y=_Collide.AccurateGroundAltitude(tempitemptr->World);

	dx = tempitemptr->World.X-SLong(viewer_x);
	dy = tempitemptr->World.Y-SLong(viewer_y);
	dz = tempitemptr->World.Z-SLong(viewer_z);

	pos.x=dx;
	pos.y=dy;
	pos.z=dz;

	if (tempitemptr->Status.size > ITEMSIZE)
		objType = MOBILE_OBJECT;
	else
		objType = STATIC_OBJECT;

	Obj3DPtr	obj3dptr = (Obj3DPtr)StuffIntoVisibleList(tempitemptr,D3Distance(dx,dy,dz),pos,objType);
			
	SHAPE.sfx_shape(tempitemptr,pos,obj3dptr->realbz.f);

#endif
}

void ThreeDee::GetVisibleObjects(WorldStuff *worldptr)
{
	btree::ObjectRec *objectRec;
	ObjectType	objtype;

	objectRec=&bt->objectRec;

	objectRec->numItems=0;

#ifndef _NO_SHAPES_

	UWord	sector_x,			sector_y,
			current_sector_x,	current_sector_y,
			this_sector;

	float	drelx,drely,drelz,fDist;

	bool isPiloted=false;
	bool dopilotedshad=false;
	bool fDrawPolyPit=View_Point->PolyPitEnabled()!=FALSE;

	if (!fDrawPolyPit && (View_Point->viewnum.viewmode!=VM_InsideCheat && View_Point->viewnum.viewmode!=VM_Inside))
		dopilotedshad = true;

	item tempitem,*tempitemptr=&tempitem,*previtmptr;

	R3DMATRIX	vmat;
	g_lpLib3d->GetMatrix(MATRIX_VIEWER,vmat);
	eye_x = vmat._13;
	eye_y = vmat._23;
	eye_z = vmat._33;

	tempitem.World.X = viewer_x;
	tempitem.World.Y = viewer_y;
	tempitem.World.Z = viewer_z;

	current_world->getsectornos(tempitemptr,sector_x,sector_y);

#ifndef	_NOGRIDOPTIMISE_

	ULong	tmpsec_x = viewer_x >> WORLD_2_SECTOR_SHIFT;
	ULong	tmpsec_z = viewer_z >> WORLD_2_SECTOR_SHIFT;
	ULong	midw_x = (tmpsec_x << WORLD_2_SECTOR_SHIFT) + (SECTOR_SIZE>>1);
	ULong	midw_z = (tmpsec_z << WORLD_2_SECTOR_SHIFT) + (SECTOR_SIZE>>1);
	SLong	sec_dx = viewer_x - midw_x;
	SLong	sec_dz = viewer_z - midw_z;

	if ((float(sec_dx)*eye_x) > 0.f)
	{
		if (sec_dx > 0)
			sector_x++;
		else
			sector_x--;
	}

	if ((float(sec_dz)*eye_z) > 0.f)
	{
		if (sec_dz > 0)
			sector_y++;
		else
			sector_y--;
	}
#endif

	UByte	copySize;
	int	sectorcount = 12;

	previtmptr=NULL;

	for(current_sector_x = sector_x-1;sectorcount;current_sector_x++)
	{
		for(current_sector_y = sector_y-1;--sectorcount&3;current_sector_y++)
		{
			this_sector = current_world->makeindex(current_sector_x,current_sector_y);
			tempitemptr = current_world->getfirstitem(this_sector);
			while (tempitemptr)
			{
				if (current_world->SameSector(tempitemptr,*View_Point))
				{
					SLong rangemax,rng;
					ShapeDesc *sdp;
					sdp=SHAPESTUFF.GetShapePtr(tempitemptr->shape);

					copySize = tempitemptr->Status.size;
					if((copySize >= MOBILESIZE)	&& (MobileItemPtr(tempitemptr)->vel_))
					{
						MobileItemPtr mobitem = MobileItemPtr(tempitemptr);

						velCorrect_x = Float(mobitem->vel_x + wind_x)*fView_dt_frac;
						velCorrect_y = Float(mobitem->vel_y + wind_y)*fView_dt_frac;
						velCorrect_z = Float(mobitem->vel_z + wind_z)*fView_dt_frac;
					}
					else
						velCorrect_x = velCorrect_y = velCorrect_z = 0;
					
					drelx = (float(tempitemptr->World.X)+velCorrect_x) - float(viewer_x);
					drely = (float(tempitemptr->World.Y)+velCorrect_y) - float(viewer_y);
					drelz = (float(tempitemptr->World.Z)+velCorrect_z) - float(viewer_z);
					fDist = drelx*drelx + drely*drely + drelz*drelz;
					fastMath.FloatToInt(&rng,fastMath.FastSqrt(fDist));

					if (copySize==AirStrucSize)
					{
						rangemax=RANGE_AIRCRAFT_FLASH;
						isPiloted=true;
 						if (rng<RANGE_SHADOW)
							Add_Shadow((AirStrucPtr)tempitemptr,dopilotedshad);
					
						if (tempitemptr!=Persons2::PlayerGhostAC &&
							tempitemptr!=Persons2::PlayerSeenAC)
						{
							isPiloted=false;
							if (rng < RANGE_FLYBYFAST)		
								DoFlyBySound((AirStrucPtr)tempitemptr,rng);
							if (radarOn && View_Point->PolyPitEnabled())
								SHAPE.GetRadarItem(tempitemptr,rng);
						}
					}
					else
					{
						rangemax=sdp->MaxDrawRange;
						if (	groundlockOn
							&&	(copySize != TRANSIENTSIZE)
							&&	View_Point->PolyPitEnabled()	)
							SHAPE.GetRadarItem(tempitemptr,rng);
						isPiloted=false;
					}

					if (rng<=rangemax)
					{
						if (dopilotedshad || !isPiloted)
						{
#ifdef	_HEIGHTCHECK_
	if (sdp->Type.scaletype == SHP_GRP)
		::AfxTrace("%d...\n",tempitemptr->World.Y);
#endif
							if (	(copySize!=AIRSTRUCSIZE)
								&&	!tempitemptr->World.Y	)
								tempitemptr->World.Y=_Collide.AccurateGroundAltitude(tempitemptr->World);


							if (sdp->Type.scaletype == SHP_GRP)
								ExpandGroup(objectRec,tempitemptr,rng);
							else
							{		
								AddToObjectRec(objectRec,tempitemptr,sdp->Size<<4,rng);
#ifndef NDEBUG
								if (_DPlay.SpookyGhostMode)
								{
									if (tempitemptr==Persons2::PlayerSeenAC)
									{
										AddToObjectRec(objectRec,Persons2::PlayerGhostAC,sdp->Size<<4,rng);
									}
								}
#endif
							}

						}
					}
				}
				previtmptr=tempitemptr;
			 	tempitemptr=tempitemptr->Next;
			}
		}
	}


#ifndef	NDEBUG
#ifdef	_MARKCHEAT_
	if (shapecheat)
	{
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(Persons2::PlayerSeenAC->shape);
		SLong	sx = sdptr->sx << 4;
		SLong	sy = sdptr->sy << 4;
		SLong	sz = sdptr->sz << 4;
		DoPointStruc	corner;

		corner.bodyx.f = sx;
		corner.bodyy.f = 0;
		corner.bodyz.f = sz;

		g_lpLib3d->PushMatrix(MATRIX_OBJECT);
		g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

		g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_ROLL,(Angles)-int(Persons2::PlayerSeenAC->roll));
		g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_PITCH,(Angles)-int(Persons2::PlayerSeenAC->pitch));
		g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_HEADING,(Angles)int(Persons2::PlayerSeenAC->hdg));

		g_lpLib3d->Transform(MATRIX_OBJECT,corner);

		g_lpLib3d->PopMatrix(MATRIX_OBJECT);

		rotitem	dummyitem;

		dummyitem.World = Persons2::PlayerSeenAC->World;
		dummyitem.Anim = Persons2::PlayerSeenAC->Anim;
		dummyitem.shape = BLOKE;

		dummyitem.hdg = Persons2::PlayerSeenAC->hdg;
		dummyitem.pitch = Persons2::PlayerSeenAC->pitch;
		dummyitem.roll = Persons2::PlayerSeenAC->roll;
		dummyitem.World.X -= corner.bodyx.f;
		dummyitem.World.Y -= corner.bodyy.f;
		dummyitem.World.Z -= corner.bodyz.f;

		StuffInBinaryTree(dummyitem);

		dummyitem.Anim = ANIM_NULL;
	}
#endif
#endif

	Add_Sun(View_Point,worldptr);
	Land_Scape.CloudLayer(View_Point);
	Land_Scape.DrawSmokeClouds();

	ShapeDescPtr	sdp;
	somethingvisible=false;

	if (objectRec->numItems > 0)
	{
		g_lpLib3d->PushMatrix(MATRIX_OBJECT);
		g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

		g_lpLib3d->VisibleCheck(objectRec->pos,objectRec->rad,objectRec->numItems,objectRec->itemFlag);

		int	drawCnt = objectRec->numItems;
		for (int i=0;i<drawCnt;i++)
		{
			sdp = SHAPESTUFF.GetShapePtr(objectRec->obj3d[i].Shape);
			tempitemptr=objectRec->obj3d[i].ItemPtr;
			if (0L==objectRec->itemFlag[i])
			{
				somethingvisible = true;
				SetObjectAngles(&objectRec->obj3d[i]);
#if BOB_LINUX
				bob_convoy_draw(&objectRec->obj3d[i], SLong(viewer_x), SLong(viewer_y), SLong(viewer_z));
#endif

				if (tempitemptr)
				{
					tempitemptr->Status.Drawn = TRUE;

					SHAPE.animate_shape(&objectRec->obj3d[i],tempitemptr->World);

					if (drawDescText
						&&	(objectRec->obj3d[i].copySize == AIRSTRUCSIZE)	)
						OverLay.PrintID(tempitemptr);
				}
			}
			else
			{
				SHAPE.dummy_animate_shape(tempitemptr,(UByteP)sdp,somethingvisible);

				if (	(objectRec->obj3d[i].copySize == AIRSTRUCSIZE)
					&&	Save_Data.gamedifficulty[GD_PERIPHERALVISION]
					&&	(objectRec->range[i] < PERIPHBLOB_RANGE)
					&&	(objectRec->obj3d[i].AnimPtr.GetItemState() < DYING)	)
						Add_PeripheralVision(objectRec->obj3d[i].ItemPtr,objectRec->pos[i]);
			}
		}
		
		if (fDrawPolyPit)
			SHAPE.animate_shape_cockpit();

		g_lpLib3d->PopMatrix(MATRIX_OBJECT);
	}

	objectRec->somethingvisible = somethingvisible;
#else
	objectRec->somethingvisible = false;
#endif
}

void	ThreeDee::DrawVisibleObjects()
{
#ifdef	_PROCDEBUG_
	Bollox2("0");
#endif
	ShapeDescPtr	sdp;
	btree::ObjectRec *objectRec;

	objectRec=&bt->objectRec;

	if (!IsPaused())
		SHAPE.SamplePntTime = TRUE;

	g_lpLib3d->PushMatrix(MATRIX_OBJECT);
	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

#ifdef	_SHAPE_DEBUG_
	int	polytest;

	shpdebugline[0]=0;
	playerPolys = 0;
	viewDist = 0.;
	noShapesVisible = 0;
	noShapes = objectRec->numItems;

	g_lpLib3d->GivePolyCount(polytest);
	totalPolys = polytest;

#endif

	if (objectRec->somethingvisible)
	{
		int	drawCnt = objectRec->numItems;
		for (int i=0;i<drawCnt;i++)
		{
#ifdef	_SHAPE_DEBUG_
			if (	(objectRec->obj3d[i].ItemPtr == View_Point->trackeditem)
				&&	(objectRec->obj3d[i].Shape == ((ItemPtr)View_Point->trackeditem)->shape))
			{
				viewDist = objectRec->obj3d[i].realbz.f;
			}
#endif

			if (0L==objectRec->itemFlag[i])
			{		
				sdp=SHAPESTUFF.GetShapePtr((ShapeNum)objectRec->obj3d[i].Shape);
				switch (SHAPESTUFF.GetShapeScale(sdp))
				{
				case SHP_GRP:
					_Error.EmitSysErr(__FILE__":  Should not be group here!!");
 					break;
				case SHP_1CM:
					AddVisibleShape((void*)objectRec,i,1);
					break;
				case SHP_4CM:
					AddVisibleShape((void*)objectRec,i,4);
					break;
				case SHP_16CM:
					AddVisibleShape((void*)objectRec,i,16);
					break;
				}
#ifdef	_SHAPE_DEBUG_
	g_lpLib3d->GivePolyCount(polytest);
	noShapesVisible++;
	totalPolys += polytest;
	if (objectRec->obj3d[i].ItemPtr == View_Point->trackeditem)
		playerPolys = polytest;
#endif
			}
		}
	}

#ifdef	_SHAPE_DEBUG_
	if (shapecheat)
	{
		if (global_cheatbitsoff > -1)
		{
			sprintf(shpdebugline,"Shapes: %d   Visible: %d   Tot Polys: %d   Player... Shape: %d  (Dist: %d   Scaled: %d)  Polys: %d  BitsOff: %d",
				noShapes,noShapesVisible,totalPolys,int(View_Point->trackeditem->shape),int(viewDist),int(viewDist*SHAPE.GetDistScale()),playerPolys,global_cheatbitsoff);
		}
		else
		{
			sprintf(shpdebugline,"Shapes: %d   Visible: %d   Tot Polys: %d   Player... Shape: %d  (Dist: %d   Scaled: %d)  Polys: %d",
				noShapes,noShapesVisible,totalPolys,int(View_Point->trackeditem->shape),int(viewDist),int(viewDist*SHAPE.GetDistScale()),playerPolys);
		}
		OverLay.ShapeCheat(shpdebugline);
	}
#endif
	g_lpLib3d->PopMatrix(MATRIX_OBJECT);

	if (IsPaused())
		SHAPE.SamplePntTime = FALSE;
	else
		SHAPE.SamplePntTime = TRUE;
}

void ThreeDee::AddVisibleShape(void *pvoid,int index, int realscale)
{
	Obj3DPtr	thisobj = &((btree::ObjectRec*)pvoid)->obj3d[index];
#ifdef _ONLY_PLAYER_SHAPE
	if (!( thisobj->ItemPtr == Persons2::PlayerSeenAC && thisobj->Shape == Persons2::PlayerSeenAC->shape ))
		return;
#endif
#ifdef _NOT_PLAYER_SHAPE
	if (( thisobj->ItemPtr == Persons2::PlayerSeenAC && thisobj->Shape == Persons2::PlayerSeenAC->shape ))
		return;
#endif
	
	D3DVECTOR	t;

	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

	if (thisobj->objtype != SMOKE_OBJECT)
	{
		MinAnimData*	mad = (MinAnimData*)thisobj->AnimPtr;
		if (	mad->repair
			&&	(mad->itemstate == DEAD)	)
		{
			R3DMATRIX		dmat;
			ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(ShapeNum(thisobj->Shape));
			float			sx = float(sdptr->sx);
			float			sz = float(sdptr->sz);

			sdptr = SHAPESTUFF.GetShapePtr(ShapeNum(RUBBLE));

			sx /= float(sdptr->sx);
			sz /= float(sdptr->sz);

			g_lpLib3d->GetMatrix(MATRIX_OBJECT,dmat);

			dmat._11 = sx;
			dmat._33 = sz;

			g_lpLib3d->SetMatrix(MATRIX_OBJECT,dmat);

			thisobj->Shape = RUBBLE;
		}
		else
			g_lpLib3d->Scale(MATRIX_OBJECT,D3DVALUE(realscale));
	}

	switch (thisobj->objtype)
	{
	case STATIC_OBJECT:
		t.dvX=thisobj->Body.X.f;
		t.dvY=thisobj->Body.Y.f;
		t.dvZ=thisobj->Body.Z.f;
		thisobj->Body.X.f = 0;
		thisobj->Body.Y.f = 0;
		thisobj->Body.Z.f = 0;
		break;
	case SMOKE_OBJECT:
		t.dvX=0;
		t.dvY=0;
		t.dvZ=0;
	break;
	case SHADOW_OBJECT:
	{
		rotitem*	itm = (rotitem*)thisobj->ItemPtr;
		Angles		relroll,relpitch;
		R3DMATRIX	dmat;

		relpitch = (Angles)int(thisobj->AngC - itm->pitch);
		relroll = (Angles)int(thisobj->AngR - itm->roll);

		g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_ROLL,relroll);
		g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_PITCH,relpitch);

 		g_lpLib3d->GetMatrix(MATRIX_OBJECT,dmat);
  		dmat._12 = dmat._21= dmat._22 = dmat._23 = dmat._32 = 0.0;
  		g_lpLib3d->SetMatrix(MATRIX_OBJECT,dmat);

		g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_ROLL,(Angles)(int)-thisobj->AngR);
		g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_PITCH,(Angles)(int)-thisobj->AngC);
		g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_HEADING,(Angles)(int)thisobj->AngH);

		t.dvX=thisobj->Body.X.f;
		t.dvY=thisobj->Body.Y.f;
		t.dvZ=thisobj->Body.Z.f;
		thisobj->Body.X.f = 0;
		thisobj->Body.Y.f = 0;
		thisobj->Body.Z.f = 0;
		break;
	}
	default:
		g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_ROLL,(Angles)-(int)thisobj->AngR);
		g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_PITCH,(Angles)-(int)thisobj->AngC);
		g_lpLib3d->Rotate(MATRIX_OBJECT,AXIS_HEADING,(Angles)(int)thisobj->AngH);
		t.dvX=thisobj->Body.X.f;
		t.dvY=thisobj->Body.Y.f;
		t.dvZ=thisobj->Body.Z.f;
		thisobj->Body.X.f = 0;
		thisobj->Body.Y.f = 0;
		thisobj->Body.Z.f = 0;
	break;
	}

	g_lpLib3d->Translate(MATRIX_OBJECT,t);

	SHAPE.process_shape(g_lpLib3d,View_Point,thisobj,NULL,FALSE,NULL);
}

int g_bob_mirror_phase = 0;
void ThreeDee::UseMirror(SWord	material, COORDS3D& pos,SWord dx,SWord dy,SWord dz,Angles fov)
{
	mirrorSeen = true;

	if (getenv("BOB_TRACE_ASPECT")) { static int once = 0; if (!once++) {
		fprintf(stderr, "[aspect] UseMirror: mirrorMaterial = %d (imagemap dir %d file %d), "
		                "pos (%ld, %ld, %ld) normal (%d, %d, %d) fov %u\n",
		        (int)material, (int)(material >> 8), (int)(material & 0xFF),
		        (long)pos.X, (long)pos.Y, (long)pos.Z, (int)dx, (int)dy, (int)dz, (unsigned)fov);
		fflush(stderr); } }

	mirrorMaterial = material;
	mirrorPos = pos;
	mirrorOri.X = dx;
	mirrorOri.Y = dy;
	mirrorOri.Z = dz;
	mirrorFoV = fov;

}

void ThreeDee::AddToObjectRec(void* objRec,ItemPtr	tempitemptr, SLong size, SLong rng)
{
#ifdef	_ONLYPILOTED_
	if (tempitemptr == Persons2::PlayerSeenAC)
	{
#endif
	if (tempitemptr->Anim==NULL)
		SHAPE.SetAnimData(tempitemptr,0);

	MinAnimData*	mad = (MinAnimData*)tempitemptr->Anim;
	if (!mad->IsInvisible)
	{
		UByte		copySize = tempitemptr->Status.size;
		ObjectType	objtype = STATIC_OBJECT;

		btree::ObjectRec *objectRec = (btree::ObjectRec*)objRec;

		objectRec->pos[objectRec->numItems].x = velCorrect_x + float(tempitemptr->World.X - SLong(viewer_x));
		objectRec->pos[objectRec->numItems].y = velCorrect_y + float(tempitemptr->World.Y - SLong(viewer_y));
		objectRec->pos[objectRec->numItems].z = velCorrect_z + float(tempitemptr->World.Z - SLong(viewer_z));
		if(copySize > ITEMSIZE)
			objtype = MOBILE_OBJECT;

		if (ConeCheck(objectRec->pos[objectRec->numItems],rng,size))
		{
			
			objectRec->rad[objectRec->numItems]   = size;
			objectRec->range[objectRec->numItems] = rng;

			Obj3D*	smpoptr = &objectRec->obj3d[objectRec->numItems];

			smpoptr->Body.X.f = objectRec->pos[objectRec->numItems].x;
			smpoptr->Body.Y.f = objectRec->pos[objectRec->numItems].y;
			smpoptr->Body.Z.f = objectRec->pos[objectRec->numItems].z;
			smpoptr->ItemPtr = tempitemptr;
			smpoptr->Shape = tempitemptr->shape;
			smpoptr->AngH=ANGLES_0Deg;
			smpoptr->AngC=ANGLES_0Deg;
			smpoptr->AngR=ANGLES_0Deg;
 			smpoptr->copySize=copySize;
			smpoptr->AnimPtr=tempitemptr->Anim;
			smpoptr->objtype = objtype;
			smpoptr->realbz.f = Float(rng);
		 
			SHAPE.sfx_shape(tempitemptr,objectRec->pos[objectRec->numItems],smpoptr->realbz.f);

			if (objectRec->numItems < btree::ObjectRec::MAX_OBJECTS-1)
				objectRec->numItems++;
#ifdef	_BTREEFULL_
			else
				INT3;
#endif
		}
		else
		{
			float	floatyRange = float(rng);

			SHAPE.sfx_shape(tempitemptr,objectRec->pos[objectRec->numItems],floatyRange);
			SHAPE.dummy_animate_shape(tempitemptr,UByteP(SHAPESTUFF.GetShapePtr(tempitemptr->shape)),somethingvisible);
		}
	}
#ifdef	_ONLYPILOTED_
	}
#endif
}

inline void ThreeDee::SetObjectAngles(Obj3DPtr	objptr)
{
	switch (objptr->copySize)
	{
	default:
		break;
	case TransientSize:
	case RotatedSize:
	case MovingSize:
	case MobileSize:
	case FormationSize:
	case ShipSize:
	case AirStrucSize:
		objptr->AngR = ((rotitem *)objptr->ItemPtr)->roll;
	case HPSize:
		objptr->AngC = ((hpitem *)objptr->ItemPtr)->pitch;
	case HdgSize:
		objptr->AngH = ((hdgitem *)objptr->ItemPtr)->hdg;
		break;
	}
}

UByteP	ThreeDee::StuffIntoVisibleList(ItemPtr	tempitemptr, SLong range, D3DVECTOR&	pos, const SLong objtype)
{
	ShapeDescPtr		sdptr=SHAPESTUFF.GetShapePtr(tempitemptr->shape);
	btree::ObjectRec*	objectRec = &bt->objectRec;

	objectRec->somethingvisible = true;

	objectRec->pos[objectRec->numItems]=pos;
	objectRec->rad[objectRec->numItems]=sdptr->Size<<4;
	objectRec->range[objectRec->numItems]=range;
	objectRec->itemFlag[objectRec->numItems]=0;

	Obj3D*	smpoptr = &objectRec->obj3d[objectRec->numItems];
	
	smpoptr->Body.X.f = pos.x;
	smpoptr->Body.Y.f = pos.y;
	smpoptr->Body.Z.f = pos.z;
	smpoptr->ItemPtr = tempitemptr;
	smpoptr->Shape = tempitemptr->shape;
	smpoptr->AngH=ANGLES_0Deg;
	smpoptr->AngC=ANGLES_0Deg;
	smpoptr->AngR=ANGLES_0Deg;
 	smpoptr->copySize=tempitemptr->Status.size;
	smpoptr->AnimPtr=tempitemptr->Anim;
	smpoptr->realbz.f = Float(range);
	smpoptr->objtype = ObjectType(objtype);

	SetObjectAngles(smpoptr);
	smpoptr->copySize = 0;
	

	if (range < sdptr->MaxDrawRange)
	{
		if (objectRec->numItems < btree::ObjectRec::MAX_OBJECTS-1)
			objectRec->numItems++;
#ifdef _BTREEFULL_
		else
			INT3;
#endif
	}

	return (UByteP)smpoptr;
}

void ThreeDee::AddNewVapourObject(	ShapeNum	shape,
									void*		apoint1,
									UByteP		&thisobj3d,
									Coords3D&	worldpos,
									SLong		radius,
									ItemPtr		theLauncher	)
{
	thisobj3d = NULL;
	if (Save_Data.detail_3d[DETAIL3D_TRANSSMOKE] != 0)
	{
		SLong			dx, dy, dz;
		SLong			range;
		Obj3DPtr		obj3dptr;
		D3DVECTOR		pos;
	  	SLong			vdx=0;
		SLong			vdy=0;
		SLong			vdz=0;

		dx = worldpos.X-SLong(viewer_x);
		dy = worldpos.Y-SLong(viewer_y);
		dz = worldpos.Z-SLong(viewer_z);

		range = D3Distance(dx,dy,dz);

		pos.x = dx;
		pos.y = dy;
		pos.z = dz;

		if (theLauncher->Status.size >= MOBILESIZE)
		{
			MobileItemPtr mobitem = MobileItemPtr(theLauncher);
  
	  		fastMath.FloatToInt(&vdx,float(Float(mobitem->vel_x + wind_x)*fView_dt_frac));
  			fastMath.FloatToInt(&vdy,float(Float(mobitem->vel_y + wind_y)*fView_dt_frac));
  			fastMath.FloatToInt(&vdz,float(Float(mobitem->vel_z + wind_z)*fView_dt_frac));
		}

		btree::ObjectRec*	objectRec = &bt->objectRec;

		objectRec->pos[objectRec->numItems]=pos;
		objectRec->rad[objectRec->numItems]=radius;
		objectRec->range[objectRec->numItems]=range;
		objectRec->itemFlag[objectRec->numItems]=0;

		obj3dptr = &objectRec->obj3d[objectRec->numItems];

		obj3dptr->ItemPtr = NULL;
		obj3dptr->Shape = shape;
		obj3dptr->Body.X.i = viewer_x-vdx;
		obj3dptr->Body.Y.i = viewer_y-vdy;
		obj3dptr->Body.Z.i = viewer_z-vdz;
		obj3dptr->AngH = ANGLES_0Deg;
		obj3dptr->AngC = ANGLES_0Deg;
		obj3dptr->AngR = ANGLES_0Deg;
		obj3dptr->copySize=0;
		obj3dptr->AnimPtr = UByteP(apoint1);
		obj3dptr->AnimPtr = AnimFlagField(1<<MINANIM);
		obj3dptr->realbz.f = Float(range);
		obj3dptr->objtype = SMOKE_OBJECT;

		if (objectRec->numItems < btree::ObjectRec::MAX_OBJECTS-1)
		{
			thisobj3d = (UByteP)obj3dptr;
			objectRec->numItems++;
		}
#ifdef	_BTREEFULL_
		else
			INT3;
#endif
	}
}

void ThreeDee::ExpandGroup(void *pvoid,ItemPtr tempitemptr, SLong grouprange)
{
	UByte*			groupjump;						  
	SWord			instruction;					  
	DOGROUP_PTR 	tempgrp;						  
	DRAWBETWEEN_PTR	dobetptr;						  
	SWord			heading;						  
	SByte			ydelta;							  
	UByteP			adptrold;
	COORDS3D		tmpworld;
	SLong			heightfix;
	MinAnimData*	mad;							  
	SWord			realPitch,realRoll,realHdg;		  
	SLong			dx,dz;
	SLong			elmtrange;
	Float			relworld_x;
	Float			relworld_y;
	Float			relworld_z;
	Float			fDist;
 	SLong			velCorrectX;
 	SLong			velCorrectY;
 	SLong			velCorrectZ;

	if (tempitemptr->Anim==NULL)					  
		SHAPE.SetAnimData(tempitemptr,0);			  

	animptr	adptr=tempitemptr->Anim;				  

	ShapeNum oldshape, oldShape;

	ShapeDescPtr	header_ptr =
		SHAPESTUFF.GetShapePtr(oldshape = tempitemptr->shape);

	UByte *instr_ptr = (UByte *)header_ptr + header_ptr->liveshpref;

	Bool	notinrange;											
	SLong	shpsize;											
	Bool	isFiddled;
	SWord	rotateitem;
	R3DVALUE	rng;
	UByte		copySize = tempitemptr->Status.size;

	groupjump = NULL;											

	if (copySize >= MOBILESIZE)
	{
		mobileitem*	hdgitem = (mobileitem*) tempitemptr;

		realHdg = hdgitem->hdg;
		realPitch = hdgitem->pitch;
		realRoll = hdgitem->roll;

		fastMath.FloatToInt(&velCorrectX,velCorrect_x);
		fastMath.FloatToInt(&velCorrectY,velCorrect_y);
		fastMath.FloatToInt(&velCorrectZ,velCorrect_z);

	}
	else
	{
		realPitch = 0;
		realRoll = 0;
		realHdg = 0;

		velCorrectX = velCorrectY = velCorrectZ = 0;
	}

	Coords3D	oldWorld = tempitemptr->World;

#ifdef	_HEIGHTCHECK_
::AfxTrace("%x  (%d)  %d\n",int(tempitemptr->SGT),int(tempitemptr->shape),tempitemptr->World.Y);
#endif

	btree::ObjectRec *objectRec=(btree::ObjectRec*)pvoid;

	forever
	{
		instruction = *instr_ptr;
		instr_ptr++;

		if (instruction!=dogroupno)
			break;

		tempgrp = (DOGROUP_PTR)instr_ptr;

		ShapeNum newshape = (ShapeNum )tempgrp->shapenum;

		heading = tempgrp->angle;

		tempitemptr->shape = newshape;

		tmpworld.X = velCorrectX + tempitemptr->World.X + tempgrp->xoffset;
		tmpworld.Y = velCorrectY + tempitemptr->World.Y + tempgrp->yoffset;
		tmpworld.Z = velCorrectZ + tempitemptr->World.Z + tempgrp->zoffset;

		SHAPE.SetGrpTokenVisibility((UByteP)tempgrp,tempitemptr->Anim,adptr);
		mad = (MinAnimData*) adptr;

		if (copySize < MOBILESIZE)
		{
			ydelta = SHAPE.GetElementYDelta(newshape,adptr,tmpworld,tempitemptr->World.Y);
			rotateitem = heading;
		}
		else
		{
			heading += realHdg;
			ydelta = 0;
			adptr += SHAPE.GetElementAnimOffset(newshape);
			rotateitem = 1;
		}

		if (	(grouprange >= tempgrp->range_min)
			&&	(grouprange < tempgrp->range_max)	)
		{
			heightfix = ydelta<<4;

#ifdef	_HEIGHTCHECK_
::AfxTrace("      %d\n",heightfix);
#endif
			if (!mad->IsInvisible)
			{
				tmpworld.Y += heightfix;

				relworld_x = tmpworld.X - SLong(viewer_x);
				relworld_y = tmpworld.Y - SLong(viewer_y);
				relworld_z = tmpworld.Z - SLong(viewer_z);

				ShapeDescPtr sdptr = SHAPESTUFF.GetShapePtr(newshape);

				fDist = relworld_x*relworld_x + relworld_z*relworld_z;
				if (sdptr->Type.hasWire)
				{
					if (fDist < BALLOON_WIRE_RANGE_SQD)
					{
						oldShape = tempitemptr->shape;

						tempitemptr->shape = BALWIR;
						tempitemptr->World = tmpworld;

						do_object_dummy(tempitemptr,STATIC_OBJECT,tempitemptr);

						tempitemptr->shape = oldShape;
						tempitemptr->World = oldWorld;
					}
				}

				fDist += relworld_y*relworld_y;
				rng = fastMath.FastSqrt(R3DVALUE(fDist));
				fastMath.FloatToInt(&elmtrange,rng);

				objectRec->pos[objectRec->numItems].x=relworld_x;
				objectRec->pos[objectRec->numItems].y=relworld_y;
				objectRec->pos[objectRec->numItems].z=relworld_z;
				objectRec->rad[objectRec->numItems]=sdptr->Size<<4;
				objectRec->range[objectRec->numItems]=elmtrange;

				if (ConeCheck(objectRec->pos[objectRec->numItems],elmtrange,sdptr->Size<<4))
				{

					Obj3D*	smpoptr = &objectRec->obj3d[objectRec->numItems];

					smpoptr->Body.X.f = objectRec->pos[objectRec->numItems].x;
					smpoptr->Body.Y.f = objectRec->pos[objectRec->numItems].y;
					smpoptr->Body.Z.f = objectRec->pos[objectRec->numItems].z;
					smpoptr->ItemPtr = tempitemptr;
					smpoptr->Shape = newshape;
					if (rotateitem)
					{
						smpoptr->AngH = (Angles) heading;
						smpoptr->AngC = (Angles) realPitch;
						smpoptr->AngR = (Angles) realRoll;
						smpoptr->objtype = MOBILE_OBJECT;
					}
					else
					{
						smpoptr->AngH=
							smpoptr->AngC=
							smpoptr->AngR=ANGLES_0Deg;
						smpoptr->objtype = STATIC_OBJECT;
					}
		
 					smpoptr->copySize=0;
					smpoptr->AnimPtr=tempitemptr->Anim;
					smpoptr->AnimPtr=(UByteP)mad;
					smpoptr->realbz.f = Float(rng);

					tempitemptr->Status.Drawn = TRUE;
					
					if (objectRec->numItems < btree::ObjectRec::MAX_OBJECTS-1)
						objectRec->numItems++;
#ifdef _BTREEFULL_
	 				else
						INT3;
#endif

					SHAPE.animate_shape(smpoptr,tmpworld);
					smpoptr->ItemPtr = NULL;
				}
				else
				{
					if (	(copySize == AIRSTRUCSIZE)
						&&	Save_Data.gamedifficulty[GD_PERIPHERALVISION]
						&&	(elmtrange < PERIPHBLOB_RANGE)
						&&	(mad->itemstate < DYING)	)
						Add_PeripheralVision(tempitemptr,objectRec->pos[objectRec->numItems]);
				}
			}
		}
		instr_ptr += sizeof(DOGROUP);
	}
	tempitemptr->shape = oldshape;
}

void	ThreeDee::StuffInBinaryTree(ItemPtr	tempitemptr, Obj3DPtr	theobj3dptr)
{
	D3DVECTOR 		pos;
	SLong			range;
	SLong			objType;

	pos.x = theobj3dptr->Body.X.f;
	pos.y = theobj3dptr->Body.Y.f;
	pos.z = theobj3dptr->Body.Z.f;

	fastMath.FloatToInt(&range,float(theobj3dptr->realbz.f));
	if (tempitemptr->Status.size > ITEMSIZE)
		objType = MOBILE_OBJECT;
	else
		objType = STATIC_OBJECT;
		
	StuffIntoVisibleList(tempitemptr,range,pos,objType);
			
}

void ThreeDee::GetVisibleMapObjects(bool	isZoomed)
{
	btree::ObjectRec *objectRec;
	ObjectType	objtype;

	objectRec=&bt->objectRec;

	objectRec->numItems=0;

	ShapeNum	theShape;
	MobileItemPtr tempitemptr;
	ShapeDesc *sdp;

	float	rangecheck=METRES20KM*METRES20KM;
	if (!isZoomed && Save_Data.gamedifficulty[GD_VISIBLEMIGSCHEAT])
		rangecheck=MILES1000*MILES1000;

	tempitemptr = mobileitem::GetACList();
	while (tempitemptr)
	{
		if (!tempitemptr->Status.deadtime)
		{
				if (Math_Lib.DistanceSquared(View_Point->World.X-tempitemptr->World.X,View_Point->World.Z-tempitemptr->World.Z)<rangecheck)
				{
					sdp=SHAPESTUFF.GetShapePtr(tempitemptr->shape);
				
					if (AirStrucPtr(tempitemptr)->nationality == NAT_RAF)
					{
						theShape = MAPRAF;
					}
					else
					{
						theShape = MAPLW;
					}
					AddMapToObjectRec(tempitemptr,theShape,MOBILE_OBJECT);
				}
		}
		tempitemptr=tempitemptr->nextmobile;
	}

	tempitemptr = mobileitem::GetSAGList();
	while (tempitemptr)
	{
		if (	!tempitemptr->Status.deadtime
			&&	(Math_Lib.DistanceSquared(View_Point->World.X-tempitemptr->World.X,View_Point->World.Z-tempitemptr->World.Z)<rangecheck)	)
		{
			sdp=SHAPESTUFF.GetShapePtr(tempitemptr->shape);
				
			if (AirStrucPtr(tempitemptr)->nationality == NAT_RAF)
				theShape = SMPRAF;
			else
				theShape = SMPLW;

			AddMapToObjectRec(tempitemptr,theShape,MOBILE_OBJECT);
		}
		tempitemptr=tempitemptr->nextmobile;
	}
}

void	ThreeDee::AddMapToObjectRec(ItemPtr	tempitemptr, ShapeNum theShape, SLong objflag)
{
	MobileItemPtr	mobitem = MobileItemPtr(tempitemptr);
	Float	dy = Float(viewer_y) - (Float(tempitemptr->World.Y) + (Float(mobitem->vel_y)*fView_dt_frac));

	if (dy > 0.0)
	{
		Float	dx = Float(tempitemptr->World.X) + (Float(mobitem->vel_x + wind_x)*fView_dt_frac) - Float(viewer_x);
		Float	dz = Float(tempitemptr->World.Z) + (Float(mobitem->vel_z + wind_z)*fView_dt_frac) - Float(viewer_z);
		Float	screenx,screeny;
		Float	recipz;

		btree::ObjectRec *objectRec = &bt->objectRec;

		recipz = 1./(dy+321);

		screenx = dx*recipz;
		screeny = dz*recipz;

		if (	(screenx <= 1.)
			&&	(screenx >= -1.)
			&&	(screeny <= 1.)
			&&	(screeny >= -1.)	)
		{
			ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(theShape);
			SLong			size = sdptr->Size << 4;

			objectRec->pos[objectRec->numItems].x = screenx*320.;
			objectRec->pos[objectRec->numItems].y = -321;
			objectRec->pos[objectRec->numItems].z = screeny*240.;
			objectRec->rad[objectRec->numItems]   = size;
			objectRec->range[objectRec->numItems] = 321;
			objectRec->itemFlag[objectRec->numItems] = 0;

			Obj3D*	smpoptr = &objectRec->obj3d[objectRec->numItems];

			smpoptr->Body.X.f = objectRec->pos[objectRec->numItems].x;
			smpoptr->Body.Y.f = objectRec->pos[objectRec->numItems].y;
			smpoptr->Body.Z.f = objectRec->pos[objectRec->numItems].z;
			smpoptr->ItemPtr = tempitemptr;
			smpoptr->Shape = theShape;
			smpoptr->AngH=mobitem->hdg;
			smpoptr->AngC=ANGLES_0Deg;
			smpoptr->AngR=ANGLES_0Deg;
 			smpoptr->copySize = tempitemptr->Status.size;
			smpoptr->AnimPtr=tempitemptr->Anim;
			smpoptr->objtype = ObjectType(objflag);
			smpoptr->realbz.f = 321;
 
			objectRec->somethingvisible = true;
	 
			if (objectRec->numItems < btree::ObjectRec::MAX_OBJECTS-1)
				objectRec->numItems++;
#ifdef	_BTREEFULL_
			else
				INT3;
#endif
		}
	}
}

void	ThreeDee::AddObject(const ShapeNum&	theShape, const D3DVECTOR& pos, const ANGLES& hdg, const ANGLES& pitch, const ANGLES& roll)
{
	btree::ObjectRec *objectRec = &bt->objectRec;

	objectRec->pos[objectRec->numItems] = pos;

	ULong	clipcode;
	g_lpLib3d->VisibleCheck(&objectRec->pos[objectRec->numItems],1,&clipcode);
	if (clipcode == 0)
	{
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(theShape);
		SLong			size = sdptr->Size << 4;
		D3DVALUE		range = fastMath.FastSqrt(pos.x*pos.x + pos.y*pos.y + pos.z*pos.z);
		
		objectRec->itemFlag[objectRec->numItems] = 0;
		objectRec->rad[objectRec->numItems]   = size;
		objectRec->range[objectRec->numItems] = fastMath.DoubleToULong(Float(range));

		Obj3D*	smpoptr = &objectRec->obj3d[objectRec->numItems];

		smpoptr->Body.X.f = objectRec->pos[objectRec->numItems].x;
		smpoptr->Body.Y.f = objectRec->pos[objectRec->numItems].y;
		smpoptr->Body.Z.f = objectRec->pos[objectRec->numItems].z;
		smpoptr->ItemPtr = NULL;
		smpoptr->copySize = 0;
		smpoptr->Shape = theShape;
		smpoptr->AngH=hdg;
		smpoptr->AngC=pitch;
		smpoptr->AngR=roll;
		smpoptr->AnimPtr=DummyAnimP;
		if (hdg || pitch || roll)
			smpoptr->objtype = MOBILE_OBJECT;
		else
			smpoptr->objtype = STATIC_OBJECT;

		smpoptr->realbz.f = range;

		if (objectRec->numItems < btree::ObjectRec::MAX_OBJECTS-1)
			objectRec->numItems++;
#ifdef	_BTREEFULL_
		else
			INT3;
#endif
	}
}

void	ThreeDee::RenderMirror()
{
#ifdef _NO_MIRROR
	return;
#endif

	if ( !Save_Data.cockpit3Ddetail[COCK3D_SKYIMAGES] || !mirrorSeen )
	{
		if ( hasBeenMirror )
		{
			g_lpLib3d->SetMirrorTexture( HMATERIAL( Image_Map.GetImageMapPtr(ImageMapNumber(mirrorMaterial)) ) );
			g_lpLib3d->BeginScene(RENDERTARGET_MIRROR);
			g_lpLib3d->Wipe( fogCol );
			g_lpLib3d->EndScene();
			g_lpLib3d->UploadTexture();

			hasBeenMirror = false;
		}

		includeClippedObjects = false;
		return;
	}

	mirrorSeen = false;
	hasBeenMirror = true;
	includeClippedObjects = true;

	g_lpLib3d->SetMirrorTexture( HMATERIAL( Image_Map.GetImageMapPtr(ImageMapNumber(mirrorMaterial)) ) );
	g_lpLib3d->BeginScene(RENDERTARGET_MIRROR);
	g_lpLib3d->LoadIdentity( MATRIX_OBJECT );
	
 	g_lpLib3d->LoadIdentity(MATRIX_VIEWER);

	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_HEADING,(Angles)((-(int)Persons2::PlayerSeenAC->hdg)+(int)ANGLES_180Deg));
	{ static int pm = -2;
	  if (pm == -2) { const char* e = getenv("BOB_MIRROR_PITCH"); pm = e ? atoi(e) : -1; }
	  g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_PITCH,(Angles)(pm*(int)Persons2::PlayerSeenAC->pitch)); }
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_ROLL,(Angles)(-(int)Persons2::PlayerSeenAC->roll));

	{
		static float ma = -1.0f;
		if (ma < 0.0f) { const char* e = getenv("BOB_MIRROR_ASPECT"); ma = e ? (float)atof(e) : 1.0f; }
		g_lpLib3d->SetProjectionMatrix( mirrorFoV,D3DVALUE(ma),NON_COCKPIT_NEARZ, D3DVALUE(RANGE_FAR_MIRROR) );
	}

	R3DMATRIX	vmat;
	g_lpLib3d->GetMatrix(MATRIX_VIEWER,vmat);
	eye_x = vmat._13;
	eye_y = vmat._23;
	eye_z = vmat._33;

	g_bob_mirror_phase = 1;
	Land_Scape.RenderMirrorLandscape();

	g_bob_mirror_phase = 2;
	GetMirrorObjects();
	DrawVisibleObjects();
	g_bob_mirror_phase = 0;

	g_lpLib3d->EndScene();
	
	g_lpLib3d->UploadTexture();
}

void ThreeDee::GetMirrorObjects()
{
	btree::ObjectRec *objectRec;

	objectRec=&bt->objectRec;

#define _DO_ALL_MIRROR_ITEMS
#ifndef _DO_ALL_MIRROR_ITEMS

	int		oldCnt = objectRec->numItems;

	objectRec->numItems = 0;

	for (int i=0; i < oldCnt; i++)
	{
		if (	(objectRec->obj3d[i].realbz.f < MIRROR_RANGE)
			&&	(objectRec->itemFlag[i] != 0)						)
		{
			if (objectRec->numItems < i)
			{
				objectRec->pos[objectRec->numItems] = objectRec->pos[i];
				objectRec->rad[objectRec->numItems] = objectRec->rad[i];
				objectRec->itemFlag[objectRec->numItems] = 0;
				objectRec->obj3d[objectRec->numItems] = objectRec->obj3d[i];
				objectRec->numItems++;
			}
		}
	}
#endif

	somethingvisible = false;
	ItemPtr	tempitemptr;

	if (objectRec->numItems > 0)
	{
		g_lpLib3d->PushMatrix(MATRIX_OBJECT);
		g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

		g_lpLib3d->VisibleCheck(objectRec->pos,objectRec->rad,objectRec->numItems,objectRec->itemFlag);

		for (int i=int(objectRec->numItems)-1;i>=0;i--)
		{
			tempitemptr=objectRec->obj3d[i].ItemPtr;
			if (0L==objectRec->itemFlag[i])
			{

				somethingvisible = true;
				if (tempitemptr)
				{
					SetObjectAngles(&objectRec->obj3d[i]);

					tempitemptr->Status.Drawn = TRUE;
				}
			}
		}
		
		g_lpLib3d->PopMatrix(MATRIX_OBJECT);
	}

	objectRec->somethingvisible = somethingvisible;
}

inline	bool	ThreeDee::ConeCheck(const D3DVECTOR& pos, const SLong& range, const SLong& size)
{
	if (	(range < (size<<1))
		||	includeClippedObjects	)
		return true;

	float	dotProduct = pos.z*eye_z + pos.x*eye_x + pos.y*eye_y;
	if (dotProduct > float(range>>1))
		return true;

	return false;
}

inline	void	ThreeDee::SetFrameTime()
{
	ULong time_now = timeGetTime();										
																		
	draw_time = time_now - last_time;									
			 
	View_Point->SetDrawFrameTime(draw_time);

	last_time = time_now;												
	if(!IsPaused())														
	{																	
		const SLong frametime_ms = Timer_Code.FRAMETIME * 10;
		const SLong max_ms       = frametime_ms * 25;
																		
		SLong delta_ms = time_now - SLong(View_Point->move_time_ms);	
 		if((delta_ms < 0) || (delta_ms > max_ms))						
 		{
 			View_Point->move_time_ms += delta_ms;						
  			view_dt = 0;												
 		}																
  		else															
		{
 			view_dt = delta_ms;											
		}

		if(View_Point->trackeditem)
			MissManCampSky().GetWind(View_Point->trackeditem->World.Y, wind_x, wind_y, wind_z);
#if BOB_LINUX
		if (getenv("BOB_TRACE_VIEWDT")) {
			static long n=0,b50=0,b100=0,b200=0,b300=0,b400=0,resets=0; static SLong mx=0; static double sum=0;
			if (delta_ms < 0 || delta_ms > max_ms) { resets++;
				fprintf(stderr, "[viewdt] RESET vp=%p now=%lu move=%lu delta=%ld\n", (void*)View_Point,
				        (unsigned long)time_now, (unsigned long)View_Point->move_time_ms, (long)delta_ms); }
			n++; sum += view_dt; if (view_dt > mx) mx = view_dt;
			if ((n % 300) == 0 || n <= 5)
				fprintf(stderr, "[viewdt] sample vp=%p now=%lu move=%lu delta=%ld view_dt=%ld\n", (void*)View_Point,
				        (unsigned long)time_now, (unsigned long)View_Point->move_time_ms, (long)delta_ms, (long)view_dt);
			if      (view_dt < 50)  b50++;  else if (view_dt < 100) b100++; else if (view_dt < 200) b200++;
			else if (view_dt < 300) b300++; else b400++;
			if ((n % 300) == 0)
				fprintf(stderr, "[viewdt] n=%ld <50=%ld 50-100=%ld 100-200=%ld 200-300=%ld 300+=%ld  max=%ld mean=%.1f resets=%ld\n",
				        n,b50,b100,b200,b300,b400,(long)mx,sum/n,resets);
		}
#endif
	}																	

	if (_DPlay.Implemented || View_Point->Accel())
	{
		view_dt = 0;
		wind_x = wind_y = wind_z = 0;
	}

	fView_dt_frac = Float(view_dt) / 1e5;
}

void ThreeDee::ExpandPhotoGroup(void *pvoid,ItemPtr tempitemptr, SLong grouprange)
{
	UByte*			groupjump;						  
	SWord			instruction;					  
	DOGROUP_PTR 	tempgrp;						  
	DRAWBETWEEN_PTR	dobetptr;						  
	SWord			heading;						  
	SByte			ydelta;							  
	UByteP			adptrold;
	COORDS3D		tmpworld;
	SLong			heightfix;
	MinAnimData*	mad;							  
	SWord			realPitch,realRoll,realHdg;		  
	SLong			dx,dz;
	SLong			elmtrange;
	Float			relworld_x;
	Float			relworld_y;
	Float			relworld_z;
	Float			fDist;
 	SLong			velCorrectX;
 	SLong			velCorrectY;
 	SLong			velCorrectZ;

	if (tempitemptr->Anim==NULL)					  
		SHAPE.SetAnimData(tempitemptr,0);			  

	animptr	adptr=tempitemptr->Anim;				  

	ShapeNum oldshape, oldShape;

	ShapeDescPtr	header_ptr =
		SHAPESTUFF.GetShapePtr(oldshape = tempitemptr->shape);

	UByte *instr_ptr = (UByte *)header_ptr + header_ptr->liveshpref;

	Bool	notinrange;											
	SLong	shpsize;											
	Bool	isFiddled;
	SWord	rotateitem;
	R3DVALUE	rng;
	UByte		copySize = tempitemptr->Status.size;

	groupjump = NULL;											

	if (copySize >= MOBILESIZE)
	{
		mobileitem*	hdgitem = (mobileitem*) tempitemptr;

		realHdg = hdgitem->hdg;
		realPitch = hdgitem->pitch;
		realRoll = hdgitem->roll;

		fastMath.FloatToInt(&velCorrectX,velCorrect_x);
		fastMath.FloatToInt(&velCorrectY,velCorrect_y);
		fastMath.FloatToInt(&velCorrectZ,velCorrect_z);

	}
	else
	{
		realPitch = 0;
		realRoll = 0;
		realHdg = 0;

		velCorrectX = velCorrectY = velCorrectZ = 0;
	}

#ifdef	_HEIGHTCHECK_
::AfxTrace("%x  (%d)  %d\n",int(tempitemptr->SGT),int(tempitemptr->shape),tempitemptr->World.Y);
#endif

	btree::ObjectRec *objectRec=(btree::ObjectRec*)pvoid;

	forever
	{
		instruction = *instr_ptr;
		instr_ptr++;

		if (instruction!=dogroupno)
			break;

		tempgrp = (DOGROUP_PTR)instr_ptr;

		ShapeNum newshape = (ShapeNum )tempgrp->shapenum;

		heading = tempgrp->angle;

		tempitemptr->shape = newshape;

		tmpworld.X = velCorrectX + tempitemptr->World.X + tempgrp->xoffset;
		tmpworld.Y = velCorrectY + tempitemptr->World.Y + tempgrp->yoffset;
		tmpworld.Z = velCorrectZ + tempitemptr->World.Z + tempgrp->zoffset;

		SHAPE.SetGrpTokenVisibility((UByteP)tempgrp,tempitemptr->Anim,adptr);
		mad = (MinAnimData*) adptr;

		if (copySize < MOBILESIZE)
		{
			ydelta = SHAPE.GetElementYDelta(newshape,adptr,tmpworld,tempitemptr->World.Y);
			rotateitem = heading;
		}
		else
		{
			heading += realHdg;
			ydelta = 0;
			adptr += SHAPE.GetElementAnimOffset(newshape);
			rotateitem = 1;
		}

		if (	(grouprange >= tempgrp->range_min)
			&&	(grouprange < tempgrp->range_max)	)
		{
			heightfix = ydelta<<4;

#ifdef	_HEIGHTCHECK_
::AfxTrace("      %d\n",heightfix);
#endif
			if (!mad->IsInvisible)
			{
				tmpworld.Y += heightfix;

				relworld_x = tmpworld.X - SLong(viewer_x);
				relworld_y = tmpworld.Y - SLong(viewer_y);
				relworld_z = tmpworld.Z - SLong(viewer_z);

				ShapeDescPtr sdptr = SHAPESTUFF.GetShapePtr(newshape);

				fDist = relworld_x*relworld_x + relworld_y*relworld_y + relworld_z*relworld_z;
				rng = fastMath.FastSqrt(R3DVALUE(fDist));
				fastMath.FloatToInt(&elmtrange,rng);

				objectRec->pos[objectRec->numItems].x=relworld_x;
				objectRec->pos[objectRec->numItems].y=relworld_y;
				objectRec->pos[objectRec->numItems].z=relworld_z;
				objectRec->rad[objectRec->numItems]=sdptr->Size<<4;
				objectRec->range[objectRec->numItems]=elmtrange;

				if (ConeCheck(objectRec->pos[objectRec->numItems],elmtrange,sdptr->Size<<4))
				{
					Obj3D*	smpoptr = &objectRec->obj3d[objectRec->numItems];

					smpoptr->Body.X.f = objectRec->pos[objectRec->numItems].x;
					smpoptr->Body.Y.f = objectRec->pos[objectRec->numItems].y;
					smpoptr->Body.Z.f = objectRec->pos[objectRec->numItems].z;
					smpoptr->ItemPtr = tempitemptr;
					smpoptr->Shape = newshape;
					if (rotateitem)
					{
						smpoptr->AngH = (Angles) heading;
						smpoptr->AngC = (Angles) realPitch;
						smpoptr->AngR = (Angles) realRoll;
						smpoptr->objtype = MOBILE_OBJECT;
					}
					else
					{
						smpoptr->AngH=
							smpoptr->AngC=
							smpoptr->AngR=ANGLES_0Deg;
						smpoptr->objtype = STATIC_OBJECT;
					}
		
 					smpoptr->copySize=0;
					smpoptr->AnimPtr=tempitemptr->Anim;
					smpoptr->AnimPtr=(UByteP)mad;
					smpoptr->realbz.f = Float(rng);

					tempitemptr->Status.Drawn = TRUE;
					
					if (objectRec->numItems < btree::ObjectRec::MAX_OBJECTS-1)
						objectRec->numItems++;
#ifdef _BTREEFULL_
	 				else
						INT3;
#endif

					smpoptr->ItemPtr = NULL;
				}
			}
		}
		instr_ptr += sizeof(DOGROUP);
	}
	tempitemptr->shape = oldshape;
}

inline WayPointPtr FindFirstWP(UniqueID uid,WayPointPtr wp)
{
	WayPointPtr nwp=wp;
	if (nwp==NULL)
		return nwp;
	while (nwp->prev!=NULL) 
		nwp=nwp->prev;
	while(nwp!=wp && (uid<nwp->skipunder || uid>nwp->skipover))
		nwp=nwp->next;
	return nwp;
}

void ThreeDee::renderAircraftRoute( void )
{

	const HMATERIAL lineMat(UByte(252));
	const HMATERIAL waypointMat(UByte(144));
	const float depth = -float(viewer_y);
	const AirStrucPtr itemPtr = Manual_Pilot.ControlledAC2;
	WayPointPtr lastwaypt=NULL,waypt=itemPtr->waypoint;

	if (waypt!=NULL)
	{

		UniqueID	itemUID = itemPtr->uniqueID.count;
		if (	itemPtr->fly.expandedsag
			&& (itemPtr->fly.numinsag==0)	)
			itemUID = itemPtr->fly.expandedsag->uniqueID.count;

		waypt=FindFirstWP(itemUID,waypt);
		COORDS3D end_pos=*waypt->FindDesPos();


		DoPointStruc* startP = SHAPE.newco;
		DoPointStruc* endP = &SHAPE.newco[1];

		endP->setPosition(
			SLong(end_pos.X-viewer_x),
			depth,
			SLong(end_pos.Z-viewer_z)	);

		Land_Scape.DrawWayPointIcon( end_pos, viewer_x, viewer_y, viewer_z, 0 );
		renderWaypointTargets( waypt );

		lastwaypt=waypt;
		waypt = waypt->NextWP(itemPtr);

		while (waypt!=lastwaypt)
		{
			DoPointStruc* tmp = startP;
			startP = endP;
			endP = tmp;
			COORDS3D end_pos=*waypt->FindDesPos();
			endP->setPosition(
				SLong(end_pos.X-viewer_x),
				depth,
				SLong(end_pos.Z-viewer_z)	);

			Land_Scape.DrawWayPointIcon( end_pos, viewer_x, viewer_y, viewer_z,
				(waypt==OverLay.curr_waypoint)?2:0 
				);
			renderWaypointTargets( waypt );

			g_lpLib3d->DrawLine( lineMat, *startP, *endP );
			lastwaypt=waypt;
			waypt = waypt->NextWP(itemPtr);
		}
	}
	{
		COORDS3D home_pos;
		COORDS3D start_pos;

		if (itemPtr->waypoint)
		{
			home_pos=*(itemPtr->waypoint->FindDesPos());
			renderWaypointTargets( itemPtr->waypoint );
		}
		else
			home_pos=itemPtr->ai.homebase->World;

		start_pos=itemPtr->World;

		Land_Scape.DrawWayPointIcon( home_pos, viewer_x, viewer_y, viewer_z,
				(itemPtr->waypoint==OverLay.curr_waypoint)?3:1  
			);

		DoPointStruc* startP = SHAPE.newco;
		DoPointStruc* endP = &SHAPE.newco[1];

		startP->setPosition(
			SLong(start_pos.X-viewer_x),
			depth,
			SLong(start_pos.Z-viewer_z)	);

		endP->setPosition(
			SLong(home_pos.X-viewer_x),
			depth,
			SLong(home_pos.Z-viewer_z)	);

		g_lpLib3d->DrawLine( lineMat, *startP, *endP );

	}
}

void ThreeDee::renderWaypointTargets( const WayPointPtr waypt )
{
	if ( waypt->target )
	{
		UniqueID targetUIDMatch;
		if ( waypt->target->SGT != UID_NULL )
			targetUIDMatch=waypt->target->SGT;
		else
			targetUIDMatch=waypt->target->uniqueID.count;

		for ( int i = 0; i<0x4000; i++ )
		{
			if ( current_world->pItem[i] != NULL &&
				 current_world->pItem[i]->Status.size >= ITEMSIZE &&
				 (
					 ((Item*)current_world->pItem[i])->SGT == targetUIDMatch ||
					 current_world->pItem[i]->uniqueID.count == targetUIDMatch
				 )
				)
			{
					Land_Scape.DrawWayPointIcon( current_world->pItem[i]->World, viewer_x, viewer_y, viewer_z, 4 );
			}
		}
	}

}
