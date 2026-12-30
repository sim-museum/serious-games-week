#ifndef	Dcode_Included
#define	Dcode_Included

	#include	"MYANGLES.H"
	#include	"ENUMBITS.M"
	#include	"LANDSCAP.H"


class CLib3D;

struct _D3DVECTOR;
typedef struct _D3DVECTOR NormalData;

enum	DrawRanges
{
	RANGE_DEFAULT = 800000,
	RANGE_AIRCRAFT = 1966080,
	RANGE_AIRCRAFT_FLASH = 1966080,
	RANGE_RADAR = 1280000,
	RANGE_SHADOW = 160000,
	RANGE_FLYBYFAST = 95000,
	RANGE_FLYBYSLOW = 217800,
	RANGE_CONTRAIL = 4200000,
	RANGE_FAR_MIRROR = 100*1000*10,
};

enum	PitTypes {UNMASKED=0,MASKED};
struct	LiveList;
class CMigLand;
class TMake;

class	ThreeDee
{
	CLib3D *g_lpLib3d;

	typedef struct	RGBValues
	{
		UByte	rval,gval,bval;
	}RGBINFO, *RGBINFO_PTR;

	ViewPoint*	View_Point;
	class	btree	*aircraft_tree;

	ULong	viewer_x,
			viewer_y,
			viewer_z;

	ANGLES	viewer_hdg,
			viewer_pitch,
			viewer_roll;


 	SLong	view_dt;
	ULong	draw_time,
			last_time;

	animptr	DummyAnimP;

	COORDS3D	lastSunPos;

	ANGLES	staticH,staticP,staticR;

	ImageMapDescPtr landdata[4];
	SLong			whereinpal;
	SLong			whichpal;
	SLong			oldtime;
	Bool			aboveclouds;
	Bool			resetpit;

	SLong  imagemaps[6];
	SLong	time_minutes;

	int	MaxShapeCount;
	int	MaxShape2Count;
	int MaxGroupCount;
	int MaxGroup2Count;
	SLong	CheatStart[4];
	SLong	CheatEnd[4];
	SLong	CheatPos;
	ShapeNum	CheatSave;

	animptr		sunanimptr;
	SLong		mapdistz;
	SLong		mapoffx;
	SLong		mapoffy;

	ItemPtr		supercheatitem;
	SByte		supergroupindex;

	animptr		lensflareanim;
#ifndef	NDEBUG
	animptr	CheatAnimSave;
	animptr	CheatAnim;
#endif

	SLong		mistHeight;
	ULong		mistDensity;

	itemptr		sunItemP;

	bool 		mirrorSeen;
	SWord		mirrorMaterial;
	Coords3D	mirrorPos;
	Coords3D	mirrorOri;
	Angles		mirrorFoV;

	bool		somethingvisible;
	bool		includeClippedObjects;
	bool		hasBeenMirror;

	D3DVALUE	velCorrect_x;
	D3DVALUE	velCorrect_y;
	D3DVALUE	velCorrect_z;

	public:
		bool drawDescText;
		float		eye_x;
		float		eye_y;
		float		eye_z;


		void SetMirrorSeen( void ) { mirrorSeen = true; }
		ULong	theZBufferDepth;
		ULong fogCol;
		Float	fView_dt_frac;
		ANGLES	viewer_oldhdg,
				viewer_oldpitch,
				viewer_oldroll;
		SLong	wind_x, wind_y, wind_z;

		class	btree	*bt;
		bool nomorereallygetdata;
		NormalData* normalDataPtr;
		Bool		b3DRunning;
		Bool		shapecheat;
		Bool		lightson;
		CMigLand*	pMigLand;
		TMake*		pTMake;
		ImageMapDescPtr	newpalettes;
		LightVec	SunLightVector;
		RGBINFO_PTR	NewPalettePtr;
		UByteP		MasterPalettePtr;
		Bool		radarOn;
		bool		havematrix;
		Bool		groundlockOn;
		ULong		cockpitPrefs;
		float		cockScale;

		WorldStuff	*current_world;
		LiveList	*livelist;
		CON	ThreeDee();
		DES	~ThreeDee();

		FPMATRIX_PTR fpviewer_matrix,
					 fpviewee_matrix,
					 fpinverse_matrix;
		
		inline void GetSunPos(COORDS3D&);

		FILE*	framefp;

  		void render(CLib3D*,ViewPoint* vp,WorldStuff *);
		void Init3D(CLib3D*,ViewPoint*);
		void Done3D(void );
		ULong GetDistance(Obj3DPtr );
		Bool zclipline(Bool,DoPointStruc,DoPointStruc);
		void	SetVP(ViewPoint*);

		void InitialiseCache();
		void DeleteCache();

		inline	SLong	ViewerX(){return SLong(viewer_x);}
		inline	SLong	ViewerY(){return SLong(viewer_y);}
		inline	SLong	ViewerZ(){return SLong(viewer_z);}

		inline	bool	ConeCheck(const D3DVECTOR&, const SLong&, const SLong&);

		void	DeleteFor2D();

		void SetObj3D(	Obj3DPtr 	obj3dptr,
						itemptr 	itmptr,
						IFShare		bx,
						IFShare		by,
						IFShare		bz,
						IFShare		bzoffset)
		{
			bzoffset.f=0;
		};

		SWord IntensFromRange(SLong& rng, SLong& start, SLong& end);
		void ResetPalette(Bool	forceday=FALSE);
		void ResetCompass();
		void do_object(itemptr);
		void do_object_shad(rotitem*,itemptr);
		void CalcLightsOn(SLong );
		SLong AddVapourObject(ShapeNum,UByteP,UByteP,UByteP&,UWord);
		void AddLensObject(DoPointStruc*,ShapeNum,int,int);
		Bool	IsPaused();
		SLong GetLandType();
		void	DoFlyBySound(AirStrucPtr,SLong);
		void	do_object_dummy(itemptr,SLong,itemptr fiddle=NULL);
		ItemPtr	NearestAliveThing(ItemPtr);
		bool	IsItVisible(Coords3D&);
		void	StuffInBinaryTree(ItemPtr);
		void	AddNewVapourObject(	ShapeNum,void*,UByteP&,Coords3D&,SLong,ItemPtr);
		void	InitPalette(CLib3D*);
		SLong View_Dt()		{return(view_dt);};
		ULong Draw_Time()	{return(draw_time);};
		void	StuffInBinaryTree(ItemPtr,Obj3DPtr);
		void	AddObject(const ShapeNum&, const D3DVECTOR&, const ANGLES&, const ANGLES&, const ANGLES&);
		void	RenderMirror();
		void	UseMirror(SWord,COORDS3D&,SWord,SWord,SWord,Angles);
		void	FreeLandscapeTextures();

	private:
		void Add_Sun(rotitem*,WorldStuff* );
		void LoadLandData(void );
		void init_scene(WorldStuff *, ViewPoint*);
		void do_landscape	();
		void do_objects(void);
		void do_ui_objects(void);
		void render_scene	();
		void exit_3D(void);
		void PaletteBlender(SLong );


		void generate_matrix(rotitem&);
		void add_cockpit(rotitem&,PitTypes,ANGLES,ANGLES,ANGLES);
		void Add_PeripheralVision(const ItemPtr, const D3DVECTOR&);

		void do_object_grp(itemptr );
		void Add_Shadow(AirStrucPtr,bool);
		SLong do_object_vapour(rotitem*,UByteP&,UWord);
		void add_map(rotitem&,Bool isZoomed=FALSE);
  		void render3d(ViewPoint* vp,WorldStuff *);
  		void rendermap(ViewPoint* vp,WorldStuff *);
  		void renderzoomedmap(ViewPoint* vp,WorldStuff *);
		void renderAircraftRoute(void);
		void renderWaypointTargets( const WayPointPtr waypt );
  		void renderreplay(ViewPoint* vp,WorldStuff *);
		void add_replay(rotitem& viewpoint);
		void SuperShapeCheat();
		void AddToObjectRec(void*,ItemPtr,SLong,SLong);
		inline void SetObjectAngles(Obj3DPtr);
		void DrawVisibleObjects();
		UByteP	StuffIntoVisibleList(ItemPtr,SLong,D3DVECTOR&, const SLong );
		void ExpandGroup(void*,ItemPtr,SLong);
		void ExpandPhotoGroup(void*,ItemPtr, SLong);

		void	GetMirrorObjects();

inline	void	SetFrameTime();

	protected:

		Bool RoughCone(IFShare bx, IFShare by, IFShare bz, SLong shpsize)
		{
			Float	temp = (Float)1.0;

			bz.f += (Float)shpsize;
			if (bz.f<temp) return (FALSE);

			temp = (bx.f<0?-bx.f:bx.f)-shpsize;
			if (temp < 0)
				temp = 0;

			if (temp>bz.f)	return (FALSE);

			temp = (by.f<0?-by.f:by.f)-shpsize;
			if (temp < 0)
				temp = 0;

			if (temp>bz.f)	return (FALSE);

			return (TRUE);
		};
		void ConstructNormalData();
		void GetVisibleObjects(WorldStuff*);
		void AddVisibleShape(void *objRec,int index,int realscale);
		void GetVisibleMapObjects(bool isZoomed=false);
		void AddMapToObjectRec(ItemPtr,ShapeNum,SLong);

		HRENDERTARGET hrtMirror;
		MAPDESC mdMirror;
};

	extern	class	ThreeDee	Three_Dee;

#endif
