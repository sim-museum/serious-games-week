#ifndef	LANDSCAP_Included
#define	LANDSCAP_Included
		#include "ENUMBITS.M"
		#include "MYVECTOR.H"
		#include "MYSTACK.H"
#include	"PALETTE.H"
#include	"IMAGEMAP.H"
#include	"DISPLAY.H"
#include	"AREATYPE.H"

#define	MAX_RECORD_COUNT	256
#define	DEFAULT_LANDSCAP 0
#define TILE_REZ_LIMIT_ITEM 1

#define	MAX_CRATERS	128

const	int	CloudsAt5000ft	= 0x028B0A;
const	int CloudsAt10000ft	= 2*CloudsAt5000ft;
const	int	CloudsAt15000ft	= 3*CloudsAt5000ft;

const UByte ITEM_TYPE_SHEEP = 0;
const UByte ITEM_TYPE_COW = 1;
const UByte ITEM_TYPE_HAYSTACK = 2;

enum	CloudAlt {CH_5Kft=0,CH_10Kft,CH_15Kft};

#define	MAX_STOMPERS	8
struct	StompyMapType
{
	SWord	imagemap;
	SWord	splodge;
};

class	SmkCloudDesc
{
	friend	class	LandScape;

protected:

	Coords3D	pos;
	SWord		weight;
	SLong		timealive;
	bool		active;
	animptr		animdata;
	SWord		hdg;

	void	Refresh();

public:

	SmkCloudDesc();
	~SmkCloudDesc();

};



const UWord NULLTILEOFFSET = 0xFFFF;
const UByte OFFSCREENRES = 0xFF;

class TileElement
{
public:
	HTEXT textHandle;
	UByte currentRes;
	UByte desiredRes;
	UByte meshRes;
	UByte viewRadius;
	UWord nextLink;
	inline void reset( void )
	{
		currentRes = OFFSCREENRES;
		desiredRes = OFFSCREENRES;
		nextLink = NULLTILEOFFSET;
		textHandle = HTEXTNULL;
	}
};

class TileResList
{
public:
	static TileElement* theGrid;

	UWord	newTile;
	UWord	underResTile;
	UWord	overResTile;
	UWord	offScreen;
	SLong 	desiredTiles;
	SLong	freeTiles;
	SLong 	totalTiles;
	UWord	numNewTiles;
	SLong	onScreenMax;
	UByte	polyDetailLevel;

	TileResList()
	{
		newTile = NULLTILEOFFSET;
		underResTile = NULLTILEOFFSET;
		overResTile = NULLTILEOFFSET;
		offScreen = NULLTILEOFFSET;
		desiredTiles = 0;
		totalTiles = 0;
		onScreenMax = 0;
	}

	inline void reset( void )
	{
		newTile = NULLTILEOFFSET;
		underResTile = NULLTILEOFFSET;
		overResTile = NULLTILEOFFSET;
		offScreen = NULLTILEOFFSET;
		freeTiles = totalTiles;
		desiredTiles = 0;
		numNewTiles = 0;
	}

	static inline void add( UWord& list, UWord offsetToAdd )
	{
		if ( list == NULLTILEOFFSET )
		{
			list = offsetToAdd;
			theGrid[offsetToAdd].nextLink = NULLTILEOFFSET;
		} else
		{
			theGrid[offsetToAdd].nextLink = list;
			list = offsetToAdd;
		}
	}

};

struct SLayerRGB
{
	UWord r,g,b;

	UByte red() {return UByte(r>>8);}
	UByte green() {return UByte(g>>8);}
	UByte blue() {return UByte(b>>8);}
	ULong col() {return RGBMake(red(),green(),blue());}
};

struct SLandLight
{
	COORDS3D pos;
	SLayerRGB color;
	SLong	range;
	SWord	timer;
};

struct SLightingRGB
{
	SLayerRGB	landAmbientCollo,landAmbientColhi,landAmbientColamb;
	SLayerRGB	shadedAmbientCollo,shadedAmbientColhi,shadedAmbientColamb;
	SLayerRGB	staticAmbientCollo,staticAmbientColhi,staticAmbientColamb;

	SLayerRGB	deepestSkyCol,otherSkyColSun,cloudColSun,horizonColSun,fogColSun;
	SLayerRGB	otherSkyColShade,cloudColShade,horizonColShade,fogColShade;

	SLayerRGB	sunCol;

	SLayerRGB	specularHighlight;
};

class CDataBlock;
class ViewPoint;
struct PointDef;
struct DataRecord;
struct AltPointsHdr;
struct Rect;
struct SmallPoint;

struct CHorizData;
struct CPointList;

struct	HorizGridOffsets
{
	int hx, hz;
	int jx, jz;
	HorizGridOffsets()
	{
		reInit();
	}
	inline void reInit()
	{
		hx = -1;
		hz = -1;
		jx = -1;
		jz = -1;
	}

	inline bool hasMoved( const int& x, const int& z )
	{
		return ( x != jx || z != jz );
	}

	inline bool hasHorizMoved( const int& x, const int& z )
	{
		return ( x != hx || z != hz );
	}
	
	inline void set( const int& x, const int& z )
	{
		jx = x;
		jz = z;
	}

	inline bool needColMapUpdate( const int& x, const int& z )
	{
		return ( x < hx-4 || x > hx+4 || z<hz-4 || z>hz+4 );
	}

	inline void setColMapCoords( const int& x, const int& z )
	{
		hx = x;
		hz = z;
	}
};

struct	CraterType
{
	Coords3D	pos;
	SWord		size;
};

class LandScape
{

	StompyMapType	stompMap[MAX_STOMPERS];
	SLong			stompMapCnt;

	CraterType	craterLog[MAX_CRATERS];
	SLong		craterCnt;

	SmkCloudDesc*	smkList;
	
	struct fPos
	{
		float x,y,z;
	};

	
public:
	enum MigLandConsts {

#ifndef	__BCPLUSPLUS__
		_wholeAreaSizeMAX=33,
		_wholeAreaSizeMIN=17,
		_mediumAreaSize=5,
		_centralAreaSize=3,
		_blockShift=17,
		_blockWidth=131072,
		_halfBlockWidth=_blockWidth>>1,
		_halfAreaSizeMAX=_wholeAreaSizeMAX>>1,
		_halfAreaSizeMIN=_wholeAreaSizeMIN>>1,
		_sortMinMAX=_halfAreaSizeMAX-_centralAreaSize,
		_sortMinMIN=_halfAreaSizeMIN-_centralAreaSize,
		_sortMaxMAX=_halfAreaSizeMAX+_centralAreaSize,
		_sortMaxMIN=_halfAreaSizeMIN+_centralAreaSize,
		_medMinMAX=_halfAreaSizeMAX-_mediumAreaSize,
		_medMinMIN=_halfAreaSizeMIN-_mediumAreaSize,
		_medMaxMAX=_halfAreaSizeMAX+_mediumAreaSize,
		_medMaxMIN=_halfAreaSizeMIN+_mediumAreaSize,
		_maxalt=257000,
		_hirezDrawDist=(_halfAreaSizeMIN*_blockWidth),

		_cornerLengthMAX=_wholeAreaSizeMAX+1,
		_cornerLengthMIN=_wholeAreaSizeMIN+1,
		_cornerBufferSizeMAX=_cornerLengthMAX*_cornerLengthMAX,
		_cornerBufferSizeMIN=_cornerLengthMIN*_cornerLengthMIN,

		_horizonDist=15,
		_horizonAreaSize=(_horizonDist*2)+1,
		_horizonPoints=_horizonAreaSize+1,

		_coast=128,
		_wood=129,
		_lake=130,
		_river=131,
		_track=157,
		_rail=158,
		_road=159,

		_routeMPolySize=3*_blockWidth,
		_routePolySize=(_centralAreaSize)*_blockWidth,
		_routeLineSize=(_halfAreaSizeMAX-1)*_blockWidth,
		_doNowt=0,
		_doLine=1,
		_doPoly=2,
		_doMPoly=3,

		_groundHighSize=_centralAreaSize*_blockWidth,
		_groundMedSize=_mediumAreaSize*_blockWidth,
		_groundLowSizeMAX=_halfAreaSizeMAX*_blockWidth,
		_groundLowSizeMIN=_halfAreaSizeMIN*_blockWidth,
		_doLowGround=255,
		_doMedGround=1,
		_doHighGround=0,
		_landscapeTextures=6,
		_landTextureWH=256,
		_snowLine=50000,
		_mistBase=0,
		_mistTop=25000,
		_numBands=7,
		_numSegs=32
#endif
	};

	enum{_MaxLights=32};

	SLandLight lightList[_MaxLights];

	UWord lightsActive;
	UWord lightMe;
#ifndef	__BCPLUSPLUS__
	struct SLightTable
	{
		UWord numLights;
		UByte lightIndices[_MaxLights];
	}
	lightTable[_wholeAreaSizeMAX];
#endif
public:

	bool	gunnerDead;
	bool	strongSun;
	bool	haveSunGlare;

	raiseSide* SideLookUp;

	float	sun_screen_x;
	float	sun_screen_y;
	float	sun_glare;

	ImageMapDescPtr horizonImg;

	SLong GroundHuggingAltitude(MobileItem*);

	void RefreshLandscape();
	void PossibleTeleport();
	SLightingRGB	currentLighting;
	SLong groundFogBegin,groundFogEnd,skyFogBegin,skyFogEnd;

	void	LogCrater(Coords3D&,SLong);
	void	StompImageMap(SWord,SWord);
	void	DrawHorizon( void );
	void	DistDrawClouds(SLong );
	void	SetFogBand();
	void	InitTextures( CLib3D *lib3d );
	Bool  BadVision();

private:

	int landscapeDelay;

	void RenderSheep(const UByte* pDS,ULong sheepCount,const COORDS3D& view, const PointDef* inptDefs);

	void DrawCloudLayer( const int hx, const int hz, D3DVECTOR* pos, const bool clockWise );
 
	SLightingRGB	*pDawn, *pDay, *pDusk, *pNite ;

	HorizGridOffsets gridOffs;
	HorizGridOffsets cloudOffs;
	ImageMapDescPtr	cloudImg0;
	ImageMapDescPtr	cloudImg1;
	ImageMapDescPtr	cloudImg2;
	RaiseFlag raiseFlag;
	SLong hedgeHeight;

	struct RouteData;

		
	RouteData* pRouteData;

	DoPointStruc horizPoint[_horizonPoints*_horizonPoints];
	UByte* gridCone;
	bool *horizCone;

	bool maxResTiles;
	TileElement* tileCacheGrid;
	TileResList tileResList[8];
	UByte*	meshDetailLevel;
	SLong lastPx,lastPz;

	SLong View_Ground_Height;

	SLong land_min_detail;

	CHorizData* pointList;
	CPointList* polyList;

	bool meshCreated;

	Colour topColor;
	Colour midColor;
	Colour botColor;

	UByte topR;
	UByte topG;
	UByte topB;

	UByte midR;
	UByte midG;
	UByte midB;

	int imageVTile;

	FileNum theHorizonStrip;

	DataRecord*	pDataBlocks;

	COORDS3D* tileCoords;

	SLong	max_body_z;

	SLong	gnd_band_start,gnd_band_end,shape_band_start;
	SLong	sky_band_start,sky_band_end;
	SLong	viewer_x,viewer_y,viewer_z,viewer_dy,cviewer_dy;

	LandObj3DPtr list_index,start_index,list_header,list_end;
	ANGLES	viewer_hdg;
	UWord	list_size;
	ANGLES	viewconeangle;
	SWord	minscale;

	FileNum	FilSkyStrip;

	bool	drawLowresHoriz;

	public:

	void ResetItemLog();
	bool LogItem(ULong vx,ULong vz,COORDS3D& pos);

	ULong	view_dist;
	void RenderMirrorLandscape( void );

	ViewPoint*	View_Point;
	CLib3D 	*g_lpLib3d;

	SLong	cloud_base;
	COORDS3D	cloudset;
	SLong	fade_band_start,fade_band_end,fade_band_mid;
	SLong	Cloud_Layer_Height;
	SLong	gvisrange,cvisrange;
	SLong	blackingout,redingout,whitingout;

	Bool	texturedclouds,incloudlayer,bAnyLandDrawn;

	bool	mistenabled;

	animptr	CloudAnimP;
	bool	smokePlaneOn;

	LandScape::LandScape();
	LandScape::~LandScape();

	Bool SetLighting(SLong);

	void Init(CLib3D*);
	void Exit();

	void SetLVector(COORDS3D&);
	void CloudLayer(ViewPoint*);
	void IncDetailLevel();
	void DecDetailLevel();
	SLong SetViewDetail();
	void RenderLandscape(	CLib3D * );
	void  SetUpVisibleCones(	CLib3D *lib3d,
								ViewPoint* vp,
								ULong& wx, ULong& wy, ULong& wz,
								ANGLES heading, bool doMaxResTiles = false);
	void	UpdateHorizTexture( const int x, const int z );
	void	UpdateHorizTextureIfMoved( const int x, const int z );
	SLong GetGroundLevel(ItemBasePtr ,UByte* pAreaType=NULL,bool fReallyGetData=false);
	SLong GetGroundLevel(COORDS3D& ,UByte* pAreaType=NULL,bool fReallyGetData=false);
	SLong GetCloudLevel(COORDS3D& );
	SLong GetFadeStart();
	SLong GetFadeEnd();
	SLong CloudAlt()	{return (cloud_base);}
	void  CalcVisibleRanges(SLong,SLong);
	void  ScaleInsideHorizon(COORDS3D&);
	void	SetSkyMap(FileNum);

	void	DrawSmokeClouds();
	void	AddSmokeCloud(Coords3D&,const SWord& initialWeight=1);
	void	ManageSmokeClouds();
	bool	LoadSmokeClouds(bool);
	bool	SaveSmokeClouds();
	void	WipeSmokeClouds();


	protected:
	void UpdateCloseHorizCornerPoints( const int x, const int z );

	Bool	SelectTexture(Colour, Colour, Colour, Colour);
	void	MakeTextureInfo(Colour&,ImageMapNumber&,UWord&,UWord&,UWord&,UWord&);
	void	MakeTextureInfoPtr(Colour&, UByte *&);
	void	MakeMaskPtr(UWord, UByte *&);
	void	GeneratePointData(void );
	void	RenderPolyList(void );

	Bool	GroundTileCone(SLong,SLong,SLong,SLong);

	private:
	ImageMapDescPtr GetDitherTexture( int areatype );
	void InterpSLightRGB(SLayerRGB&,SLayerRGB&,SLayerRGB&,ULong);
	SWord IntensFromRange(SLong);
	void  GenerateGroundPoints(	SLong,SLong,
								SLong&, SLong&, SLong&, SLong&);
	void  DomeHorizon(FileNum);
	void  StripHorizon();
	void InfiniteStrip( const ANGLES pitch, const ANGLES roll );
	void GStrip(DoPointStruc**,UByte,UByte,UByte,UByte,UByte,UByte);

	bool  FillDataGrid(SLong,SLong);
	bool  LVisCheck(SLong x,SLong z);

	void ScrollTileGrid(SLong,SLong);
	bool ManageHighLandTextures(SLong,SLong);
	void MakeSpaceInList( TileResList* curResList, UWord& numDesired, UWord& listToFree, int& reducedRez );

	void PrintDebugs();

	void HighDetailTileRender(SLong ,SLong );
	void HorizonTile( const int x, const int z );
	void HiRezTile(
					const UByte*,
					const ULong,
					const COORDS3D&,
					const TileElement& gridElement,
					const ImageMapDescPtr seaptr, 
					SWord seaAnimOffset);
	void _HiRezTile(
					const UByte* pDS,
					const ULong dataLen,
					const COORDS3D& view,
					const HTEXT& hTexture,
					const bool doDither, 
					const bool doRaises, 
					const bool doHirez,
					const ImageMapDescPtr seaptr, 
					const SWord seaAnimOffset,
					const bool doItems);
	void LoRezTile(UByte*&,ULong&,COORDS3D&,const HTEXT&);
	void DrawCliffFace( const int& startPoint, const int& endPoint, const class AltPointIndexer &);
	void AutoScaleFrameRate();
	void GetMinMaxAlt(AirStrucPtr,SLong&,SLong&);

	struct LPolyDef
	{
		enum {Max_Points=5};
		SWord	count;
		DoPointStruc *point[Max_Points];
	};

	struct LPolyList
	{
		enum {Max_Polys=48};
		SWord		count;
		LPolyDef	poly[Max_Polys];
	};

	class CVertexAllocator
	{
	protected:
		UWord count;
		UWord limit;
		DoPointStruc* pdp;
	public:
		CVertexAllocator() {count=0;pdp=NULL;}
		CVertexAllocator(UWord sz,DoPointStruc* ptr)
		{
			count=0;
			limit=sz;
			pdp=ptr;
		}
		DoPointStruc *alloc()
		{
			if (count<limit)
			{
				DoPointStruc *retval=pdp+count;
				count++;
				return retval;
			}
			return NULL;
		}
	};

	typedef struct _LocalVertex
	{
		R3DVALUE	x,y,z;
		R3DVALUE	u,v;
		ULong		clipFlags;
	}
	LOCALVERT,*LPLOCALVERT;

	#define TILE_WH 33
	#define TILE_OFFX ((TILE_WH-1)>>2)
	#define TILE_OFFZ (TILE_OFFX*TILE_WH)
	#define COORDS_SHIFT 12

	#define OLD_TL	0
	#define OLD_TR	1
	#define OLD_BL	TILE_WH
	#define OLD_BR	(TILE_WH+1)

	#define NEW_TL	0
	#define NEW_TM	1
	#define NEW_TR	2
	#define NEW_ML	TILE_WH
	#define NEW_MM	(TILE_WH+1)
	#define NEW_MR	(TILE_WH+2)
	#define NEW_BL	(TILE_WH+TILE_WH)
	#define NEW_BM	(TILE_WH+TILE_WH+1)
	#define NEW_BR	(TILE_WH+TILE_WH+2)

	#define BODY_X	0
	#define BODY_Y	1
	#define BODY_Z	2

	#define ALT_SCALE00 R3DVALUE(100)
	#define ALT_SCALE01 R3DVALUE(50)
	#define ALT_SCALE02 R3DVALUE(15)

	#define WL_LOWER	1
	#define WL_MIDDLE	2
	#define WL_TOP		4

	UWord *pLevels[8];
	COORDS3D scaleBase[8];
	static R3DVALUE layer00table[512];
	static R3DVALUE layer01table[512];
	static R3DVALUE layer02table[512];
	static R3DVALUE layer10table[512];
	static R3DVALUE layer11table[512];
	static R3DVALUE layer12table[512];
	static LOCALVERT vert[TILE_WH<<1];
	inline void Zoom00(UWord*,UWord*,UWord);
	inline void Zoom01(UWord*,UWord*,UWord);
	inline void Zoom02(UWord*,UWord*,UWord);
	inline void Zoom03(UWord*,UWord*,UWord);
	inline void DoubleRez(UWord*,UWord,UWord*&);
	inline void MakeTopLevel(SLong,SLong,UWord*&);
	void InitialiseCloudTables();
	public:
	bool	UpdateTexturesWRTViewPos();
	void	DrawWayPointIcon( const COORDS3D& pos, const ULong viewerx, const ULong viewery, const ULong viewerz, const int type );

};

extern class LandScape Land_Scape;

#endif

