#ifndef	SHPINSTR_Included
#define	SHPINSTR_Included

#define	DEFAULT_SHPINSTR 0



enum	NeedleDir
{
	NEEDLE_BOT = 0,
	NEEDLE_LEFT = NEEDLE_BOT,
	NEEDLE_MID,
	NEEDLE_TOP,
	NEEDLE_RIGHT = NEEDLE_TOP
};

enum	GrpTokenFlags
{
	GRP_NORMAL = 0,
	GRP_INVIS,
	GRP_TKN_INVIS_DEP,
	GRP_TKN_VIS,
	GRP_TKN_VIS_DEP
};

enum	SmkDeath {
	DEADSMK_DEFAULT = 0,
	DEADSMK_SMOKECLOUD
};

enum	AtMax {
	MAX_STAY = 0,
	MAX_RESET_ZERO,
	MAX_RESET_ONE,
	MAX_DECREMENT,
	MAX_FADEOUT,
	MAX_ALIGN = 255
};

enum	ClockType {
	PER_FRAME = 0,
	PER_SEC10,
	PER_SEC100,
	PER_ALIGN = 255
};

enum	EffectType {
 	FX_SFX = 0,
	FX_VISUAL,
	FX_INCREMENT,
	FX_EJECT,
	FX_RADIO,
	FX_STOMP,
	FX_IMPACTFUZZY,
	FX_ALIGN = 255
};

enum	SwitchConditions
{
	GREATER_THAN = 0,
	LESS_THAN
};

enum	SufaceTextureType
{
	STEXT_NOSHADE = 0,
	STEXT_MATTE,
	STEXT_DULL = STEXT_MATTE,
	STEXT_SHINY,
	STEXT_REFLECTIVE,
	STEXT_LIGHT
};

enum	MipMapTextureType
{
	MIP_OFF = 0,
	MIP_ON = 1
};

enum	TrailStat {
	TRAIL_OFF = 0,
	TRAIL_NORMAL,
	TRAIL_GROUND,
	TRAIL_STATIC
};

enum	SmkTrailTypes {
	SMK_IMAPD = 0,
	SMK_SCATTER = 1,
	SMK_STREAM = 2,
	SMK_ENGINEFIRE = 3,
	SMK_HEAVY_STREAM = 4,
	SMK_LINES = 5,
	SMK_FISHPOO = 6,
	SMK_CONTRAIL,
	SMK_TRACER,
};

enum	LightTimerTypes {
	LGT_USER = 1,
	LGT_PERIODIC = 2,
	LGT_ONLY_DARK = 4
};

enum	WarpAxis {
	AXIS_X = 0,
	AXIS_Y,
	AXIS_Z
};

enum	DeltaMask {
	DMASK_NULL = 0,
	DMASK_Z,
	DMASK_Y,
	DMASK_Y_Z,
	DMASK_X,
	DMASK_X_Z,
	DMASK_X_Y,
	DMASK_X_Y_Z
};

enum	DamFX {
	DAMFX_SPARKS = 0,
	DAMFX_SMOKE,
	DAMFX_JUNK
};

enum	ForceFlags {
	FORCE_LEVEL1 = 0,
	FORCE_LEVEL2 = 1,
	FORCE_LEVEL3 = 2,
	FORCE_LEVEL4 = 3,
	FORCE_SET = 4,
	FORCE_MAX = 63
};

enum	SHPINST {dopointno	=	1,
				 dopolygonno,
				 dosetlcno,
				 dosetcolourno,
				 dolineno,
				 doretno,
				 doifcrossno,
				 dogosubno,
				 doifeqno,
				 doifneno,
				 donopno,
				 dogroupno,
				 dogotono,
				 doendno,
				 dowindowdialno,
				 doattitudeno,
				 dodotno,
				 doscalesizeno,
				 dogunsightno,
				 dowheelsprayno,
				 doifbrightno,
				 doquikpolyno,
				 dofadeenvelopeno,
				 dowhiteoutno,
				 donpointsno,
				 don4cmpntsno,
				 do4cmpntno,
				 dondupvecno,
				 dondeltapointsno,
				 dodrawsunno,
				 dosetcolour256no,
				 doswitchno,
				 dosetcolourallno,
				 dopoint2xno,
				 do4cmpt2xno,
				 doifcaseno,
				 donincpntsno,
				 dotransparentonno,
				 dotransparentoffno,
				 dosphereno,
				 dosmokedonno,
				 dosmokedoffno,
				 donormalno,
				 dosmoothpolyno,
				 dovectorno,
				 dotransformlightno,
				 dolshadeonno,
				 dorelpolyno,
				 donspheresno,
				 donspheresimapdno,
				 doweaponoffno,
				 dodrawreflectpolyno,
				 doresetanimno,
				 dospinno,
				 dosetcolourhno,
				 doquiksmoothpolyno,
				 doreposno,
				 dodepthcolourno,
				 dodepthpolyno,
				 doimagemapno,
				 docreateipolyno,
				 docreateivertno,
				 dodrawipolyno,
				 docopyivertno,
				 dosmthrelpolyno,
				 doquikrelpolyno,
				 donsubsno,
				 dobitsofffxno,
				 doondamagedno,
				 dosetmipmapno,
				 donvecno,
				 donextvecno,
				 donpoint2xno,
				 dummyentry,			
				 docallshapeno,
				 dosmokepntno,
				 dobitsoffno,
				 doplumepntno,
				 doisphereno,
				 docreaterpolyno,
				 dodrawipolysno,
				 domappolyno,
				 dosetmapmapno,
				 do3dbreakno,
				 docylinderno,
				 dontpointsno,
				 dosetmapoffno,
				 dosetmappingplanerno,
				 dosetmappingtanno,
				 dosmktrailno,
				 dooffsetpntno,
				 doicylinderno,
				 dodrawbetweenno,								
				 docreatebumppolyno,							
				 docopybvertno,									
				 dodrawbpolyno,									
				 dodrawrpolyno,									
				 dodrawopolyno,									
				 dorealisphereno,									
				 dolauncherno,									
				 dodialno,										
				 docompassno,									
				 doiswitchno,									
				 doinclnno,										
				 doanimationno,									
				 docollisionno,									
				 doeffectno,									
				 dodamageno,									
				 dodrawstationno,								
				 docaserangeno,									
				 doifpilotedno,									
				 donivertsno,									
				 dotrifanno,									
				 dotrizagno,									
				 dotrifanflatno,								
				 dotrizagflatno,								
				 dostretchpointno,								
				 dostretchmapno,								
				 doflipvectorno,								
				 doflipnvecno,									
				 domorphpointno,
				 domorphnpointsno,
				 douserealtimeno,
				 dotimerphaseno,
				 dobloblineno,
				 dowheeldamageno,
				 dolightno,
				 lightdatano,
				 dolighttimerno,
				 dodigitdialno,
				 donianimvertsno,									
				 dosetluminosityno,									
			 	 dobitsoffcockno,
			 	 domorphsphereno,
			 	 domorphcylinderimapdno,
			 	 doheathazeno,
			 	 doifhard3dno,
			 	 domorphnsphrsno,
			  	 domorphnsphrsimapdno,
				dosetposeno,
				doenvanimno,
				dontrianglesno,
				donmaxpointsno,
				doanimmatrixno,
				dobitsoffblokeno,
				dosetmaterialtypeno,
				doanimtransformno,
				docreatemirrorno,
				dointeractivehitboxno,
				dotmorphnpointsno,
				doabsolutetimerphaseno,
				doanimtransformhpno,
				doontimerno,
				dofingerno,
				donanimvecno,
				doambientonno,
				doambientoffno,
				domovegunno,
			 	 dobitsoffcockunsetno,
				doneedleno,
				dosetblendtypeno,
				dousefadeenvelopeno,
			 	dorestorealphano,
				 docollisiongotono,
				 dosetzbiasno,
				 dosetglassrangeno
			};

typedef struct	_coords
{
	SWord	xcoord, ycoord, zcoord;
}
COORDS,
*COORDS_PTR;

typedef struct _dopoint
{
	UWord	vertex;
	SWord	xcoord, ycoord, zcoord;
}
DOPOINT,
*DOPOINT_PTR;

typedef struct _dopolygon
{
	UByte	edges;
}
DOPOLYGON,
*DOPOLYGON_PTR;

typedef	struct _dosetlc
{
	UWord	colour;
}
DOSETLC,
*DOSETLC_PTR;

typedef struct _dosetcolour
{
	SWord	flagname;											
	SWord	imageno;											
}
DOSETCOLOUR,
*DOSETCOLOUR_PTR;

typedef struct _doline
{
	UWord	start_vertex,
			end_vertex;
}
DOLINE,
*DOLINE_PTR;

typedef struct _doifcross
{
	UWord	vertex1,
			vertex2,
			vertex3;
	SWord	offset;
}
DOIFCROSS,
*DOIFCROSS_PTR;

typedef struct _doifeq
{
	UWord	vertex1,
			vertex2,
			vertex3;
}
DOIFEQ,
*DOIFEQ_PTR;

typedef struct _doifne
{
	UWord	vertex1,
			vertex2,
			vertex3;
}
DOIFNE,
*DOIFNE_PTR;

typedef struct _doattitude
{
	UByte	radius;
	SWord	xpos, ypos, zpos;
	SWord	imagemap;
	UWord	animoffset;
	SWord	minx, miny;
	SWord	width, height;
}
DOATTITUDE,
*DOATTITUDE_PTR;

typedef	struct _dodot
{
	UByte	vertex;
	SWord	colour;
	SWord	imagemap;
	UByte	ix,iy;
}
DODOT,
*DODOT_PTR;

typedef struct _dovdot
{
	SWord	xcoord, ycoord, zcoord;
}
DOVDOT,
*DOVDOT_PTR;

typedef struct _dovdot4
{
	SWord	xcoord, ycoord, zcoord;
}
DOVDOT4,
*DOVDOT4_PTR;

typedef struct _doquikpoly
{
	UByte	edges;
	UWord*	vertices;
}
DOQUIKPOLY,
*DOQUIKPOLY_PTR;

typedef struct _donpoints
{
	UByte	vertex_count;
	UWord	start_vertex;
}
DONPOINTS,
*DONPOINTS_PTR;

typedef struct _don4cmpnts
{
	UWord	start_vertex,
			vertex_count;
}
DON4CMPNTS,
*DON4CMPNTS_PTR;

typedef struct _do4cmpnt
{
	UWord	vertex;
	SWord	xcoord, ycoord, zcoord;
}
DO4CMPNT,
*DO4CMPNT_PTR;

typedef struct _dosetanim
{
	SWord	param1,param2,param3;
}
DOSETANIM,
*DOSETANIM_PTR;

typedef struct _dosetcolour256
{
	UWord	basecolour;
	UByte	spread;
	UByte	imap;
}
DOSETCOLOUR256,
*DOSETCOLOUR256_PTR;

typedef struct _doswitch							
{												
	UByte	animscale;
	UWord	animoff;
	SWord	value;
	SByte	bitoffset;
	UByte	nobits;
	UByte	condition;
	UByte	dummyret;
}
DOSWITCH,											
*DOSWITCH_PTR;									

typedef struct _dosetcolourall
{
	UByte	colour256;
	UByte	colour16;
	UByte	spread;
	UByte	shade256;
}
DOSETCOLOURALL,
*DOSETCOLOURALL_PTR;

typedef struct _dopoint2x
{
	UWord	start_vertex;
	SWord	next_vertex_offset;
	SWord	xcoord, ycoord, zcoord;
}
DOPOINT2X,
*DOPOINT2X_PTR;

typedef struct _do4cmpt2x
{
	UWord	start_vertex;
	SWord	next_vertex_offset;
	SWord	xcoord, ycoord, zcoord;
}
DO4CMPT2X,
*DO4CMPT2X_PTR;

typedef struct _doifcase
{
	UByte	shiftup;
	UWord	flag;
	UByte	count:7,
			bidirectional:1;
	UByte	factor;												
}
DOIFCASE,
*DOIFCASE_PTR;

typedef struct _donincpnts
{
	UWord	start_vertex;
	UWord	count;
	UWord	flag;
}
DONINCPNTS,
*DONINCPNTS_PTR;

typedef struct _doinit
{
	SWord	xcoord, ycoord, zcoord;
}
DOINIT,
*DOINIT_PTR;

typedef struct _doinc
{
	SWord	delta_x, delta_y, delta_z;
}
DOINC,
*DOINC_PTR;

typedef	struct _dosphere
{
	UByte	colour;
	UByte	animflag;
	UByte	animscale;
	UWord	vertex:11,
			transp:4,
			smooth:1;
	UWord	radius;
	UWord	halowidth:12,
			lumtype:4;
	UByte	animflag2;
}
DOSPHERE,
*DOSPHERE_PTR;

typedef struct _donormal
{
	UByte	nopoints;
}
DONORMAL,
*DONORMAL_PTR;

typedef struct _dosmoothpoly
{
	UByte	edges;
	UWord*	vertices;
}
DOSMOOTHPOLY,
*DOSMOOTHPOLY_PTR;

typedef struct _dovector
{
	SByte	an;
	UWord	vertex:15,
			ambientfiddle:1;
	SByte	bn,
			cn;
}
DOVECTOR,
*DOVECTOR_PTR;

typedef struct _dorelpoly
{
	UByte	edges;
	UWord	start_vertex;
}
DORELPOLY,
*DORELPOLY_PTR;

typedef struct _dospin
{
	UByte	pad;
	UByte	animoff;
	UByte	speedoff;
	UWord	minspeed;
	UWord	maxspeed;
}
DOSPIN,
*DOSPIN_PTR;

typedef struct _dosetcolourh
{
	UWord	colour;
}
DOSETCOLOURH,
*DOSETCOLOURH_PTR;

typedef struct _doquiksmoothpoly
{
	UByte	edges;
	UWord*	vertices;
}
DOQUIKSMOOTHPOLY,
*DOQUIKSMOOTHPOLY_PTR;

typedef struct _docreateipoly
{
	SWord	image_no;
}
DOCREATEIPOLY,
*DOCREATEIPOLY_PTR;

typedef struct _docreateivert
{
	SWord	xcoord,
			ycoord,
			zcoord;
	UWord	image_x,
			image_y;
}
DOCREATEIVERT,
*DOCREATEIVERT_PTR;

typedef struct _docopyivert
{
	UByte	pad;
	UWord	vertex;
	UWord	image_x,
			image_y;
}
DOCOPYIVERT,
*DOCOPYIVERT_PTR;

typedef struct _dosmthrelpoly
{
	UByte	edges;
	UWord	start_vertex;
	SByte*	offsets;
}
DOSMTHRELPOLY,
*DOSMTHRELPOLY_PTR;

typedef struct _doquikrelpoly
{
	UByte	edges;
	UWord	start_vertex;
	SByte*	offsets;
}
DOQUIKRELPOLY,
*DOQUIKRELPOLY_PTR;

typedef struct _donsubs
{
	UWord	count;
}
DONSUBS,
*DONSUBS_PTR;

typedef struct _dobitsofffx
{
	UByte	fxtype;
	UWord	animoff;
	UWord	threshold;
	SWord	xpos;
	SWord	ypos;
	SWord	zpos;
}
DOBITSOFFFX,
*DOBITSOFFFX_PTR;

typedef struct _doondamaged
{
	UByte	topthresh;
	UWord	animoff;
	SWord	thresh;
	UByte	pad;
	UByte	dummyret;
}
DOONDAMAGED,
*DOONDAMAGED_PTR;

typedef struct _dosetmipmap
{
	UByte	textureflag;
}
DOSETMIPMAP,
*DOSETMIPMAP_PTR;

typedef struct _donvec
{
	UByte	count;
	UWord	vertex;
}
DONVEC,
*DONVEC_PTR;

typedef struct _nextvec
{
	SByte	an,bn,cn;
}
NEXTVEC,
*NEXTVEC_PTR;

typedef struct _donpoint2x
{
	UByte	count;
	UWord	start_vertex;
}
DONPOINT2X,
*DONPOINT2X_PTR;

typedef struct _docallshape
{
	UWord	vertex;												
	UWord	shape;												
	UWord	hdg, pitch, roll;									
}
DOCALLSHAPE,
*DOCALLSHAPE_PTR;

typedef struct _dosmokepnt
{
	UByte	flagoffset;											
	UByte	countoffset;										
	SWord	xcoord,												
			ycoord,												
			zcoord;												
	UWord	LifeTime;											
}
DOSMOKEPNT,
*DOSMOKEPNT_PTR;

typedef struct _doisphere
{
	UByte	flagoffset;											
	UWord	vertex:15,
			quadsphere:1;
	SWord 	radius;												
	SWord	image;												
	SWord	minx;												
	SWord	miny;												
	SWord	width;
 	SWord	height;
	SWord	image2;
	UWord	framelimit:8,
			animscale:8;
	UWord	depthoffset;
	UByte	angleoff;
	UByte	fadeoff;
}
DOISPHERE,
*DOISPHERE_PTR;

typedef struct _dorealisphere
{
	UByte	flagoffset;
	SWord	animfactor;	
	SWord	image;												
	UWord	radius;
	UWord	minix;
	UWord	miniy;
	UWord	maxix;
	UWord	maxiy;
	UByte	vertex;
	UByte	morphanim;
	UWord	growtime;
	UWord	radius2;
}																
DOREALISPHERE,														
*DOREALISPHERE_PTR;

typedef struct _docreaterpoly
{
 	UByte	animscale;
	UWord	animoff;
	SWord	imagemap;
}
DOCREATERPOLY,
*DOCREATERPOLY_PTR;

typedef struct _docylinder
{
	UByte	pad;
	UWord	point0,
			point1;
	UWord	radius;
}
DOCYLINDER,
*DOCYLINDER_PTR;

typedef struct _dontpoints
{
	UByte	count;
	UWord	start_vertex:14,
			notrpm:1,
			isWord:1;
	UWord	flag;
	SWord	base_x,
			base_y,
			base_z;

	UByte	hpr_data;											
	UByte	fixedrpm;											
}
DONTPOINTS,
*DONTPOINTS_PTR;

typedef struct _nextt
{
	SWord	xcoord,
			ycoord,
			zcoord,
			Txcoord,
			Tycoord,
			Tzcoord;
}
NEXTT,
*NEXTT_PTR;

typedef struct _nnext
{
	SWord	xcoord,
			ycoord,
			zcoord;
}
NNEXT,
*NNEXT_PTR;

typedef struct _nnext2x
{
	SWord	vertex;

	SWord	xcoord,
			ycoord,
			zcoord;
}
NNEXT2X,
*NNEXT2X_PTR;

typedef struct _dooffsetpnt
{
	UWord	vertex1;
	SWord	init_x,
			init_y,
			init_z;
	UByte	dummy;
	UWord	vertex2;
	SWord	xcoord,
			ycoord,
			zcoord;
}
DOOFFSETPNT,
*DOOFFSETPNT_PTR;

typedef struct _doicylinder
{
	UByte	flagoffset;											
	UWord	point0,
			point1;
	UWord	radius;
	SWord	image;												
	UWord	min_ix,
			min_iy,
			max_ix,
			max_iy;
	UWord	width, height;										
	UByte	factor;
	UByte	framelimit;
	SWord	image2;
	UWord	fadeoff;
}
DOICYLINDER,
*DOICYLINDER_PTR;

typedef struct _dosetglassrange
{
	UByte	base,
			spread;
}
DOSETGLASSRANGE,
*DOSETGLASSRANGE_PTR;

typedef struct _doret
{
}
DORET,
*DORET_PTR;

typedef struct	_dogosub
{
	SWord	offset;
}
DOGOSUB,
*DOGOSUB_PTR;

typedef struct	_dogoto
{
	SWord	offset;
}
DOGOTO,
*DOGOTO_PTR;

typedef struct _dodrawbetween										
{																
	UWord	offset;												
	SLong	mindist,maxdist;									
}																
DRAWBETWEEN,													
*DRAWBETWEEN_PTR;												

struct	_dogroup
{
	UByte	element_number;										
	UWord	shapenum;
	SLong	xoffset;											
	SWord	yoffset;											
	SLong	zoffset;											
	SWord	angle;												
	UWord	tokendepanim:13,
			tokenflag:3;
	SByte	element_prev;								
	SByte	element_next;
	SByte	element_parent;
	SLong	range_min;
	SLong	range_max;
};
typedef	struct	_dogroup
DOGROUP,
*DOGROUP_PTR;

typedef	struct	_donop
{
}
DONOP,
*DONOP_PTR;

typedef	struct	_doend
{
}
DOEND,
*DOEND_PTR;

typedef	struct	_doradar
{
}
DORADAR,
*DORADAR_PTR;

typedef	struct	_donoradar
{
}
DONORADAR,
*DONORADAR_PTR;

typedef	struct	_dondeltapoints
{
	UByte	count;
	UWord	vertex:13,
			mask:3;
	UWord	scale;
	SWord	offset;
}
DONDELTAPOINTS,
*DONDELTAPOINTS_PTR;

typedef	struct	_dotextureoff
{
}
DOTEXTUREOFF,
*DOTEXTUREOFF_PTR;

typedef	struct	_dotransparentoff
{
}
DOTRANSPARENTOFF,
*DOTRANSPARENTOFF_PTR;

typedef	struct	_dotransparenton
{
	UByte	depth;
}
DOTRANSPARENTON,
*DOTRANSPARENTON_PTR;

typedef	struct	_dosmokedon
{
}
DOSMOKEDON,
*DOSMOKEDON_PTR;

typedef	struct	_dosmokedoff
{
}
DOSMOKEDOFF,
*DOSMOKEDOFF_PTR;

typedef	struct	_dotransformlight
{
	UByte	lightflag;
}
DOTRANSFORMLIGHT,
*DOTRANSFORMLIGHT_PTR;

typedef	struct	_dodrawipoly
{
	UByte	nopoints;											
}
DODRAWIPOLY,
*DODRAWIPOLY_PTR;

typedef	struct	_dodrawopoly									
{																
}																
DODRAWOPOLY,													
*DODRAWOPOLY_PTR;												

typedef	struct	_dodrawrpoly									
{
	SWord	flag;
	UByte	nopoints;											
}
DODRAWRPOLY,
*DODRAWRPOLY_PTR;

typedef	struct	_dodrawipolys
{
}
DODRAWIPOLYS,
*DODRAWIPOLYS_PTR;

typedef	struct	_doplumepnt
{
	SWord	imagemap;
	UByte	width,height;
	UByte	rangefar:1,
			sphereframe:3,										
			justspheres:1;
}
DOPLUMEPNT,
*DOPLUMEPNT_PTR;

typedef	struct	_dosetmappingplaner
{
}
DOSETMAPPINGPLANER,
*DOSETMAPPINGPLANER_PTR;

typedef	struct	_dosetmappingtan
{
}
DOSETMAPPINGTAN,
*DOSETMAPPINGTAN_PTR;

typedef struct _docreatebumppoly
{
	SWord	bump_no,
			image_no;
}
DOCREATEBUMPPOLY,
*DOCREATEBUMPPOLY_PTR;

typedef struct _docopybvert
{
	UWord	vertex;
	SWord	image_x,image_y;
}
DOCOPYBVERT,
*DOCOPYBVERT_PTR;

typedef struct _dodrawbpoly
{
}
DODRAWBPOLY,
*DODRAWBPOLY_PTR;

typedef struct _dodrawcloud
{
	SWord	bump_no,
			image_no;
}
DODRAWCLOUD,
*DODRAWCLOUD_PTR;

typedef	struct
{
	SWord			launchtime,
					stores;
	void*			WeapPtr;
	void*			DetectRtn;
}
LnchrInst,*LnchrInstP;

typedef	struct
{
	UWord		shape;
	LnchrInst	launcher;
}
Shp2Lnchr, *Shp2LnchrP;

typedef	struct _dolauncher
{
	UByte	lnchrtype;
	SWord	posx,posy,posz;
	SByte	trailtype;
	UByte	damthresh;
	UWord	damageflag;
	UByte	noChildren:7,
			isTwinned:1;
	SByte	hdg;
	SWord	pivotx,pivoty,pivotz;
}
DOLAUNCHER,
*DOLAUNCHER_PTR;

typedef	struct _dodial
{
	UByte	radius;
	UWord	animflag;
	SWord	xpos, ypos, zpos;
	SWord	startangle,
			endangle;
	UWord	radius2:10,
			flagsize:6;
	SLong	arc:31,
			fatneedle:1;
	SWord	scale;
}
DODIAL,
*DODIAL_PTR;

typedef	struct _docompass
{
	SWord	vertex1,vertex2;
	SWord	vertex3,vertex4;
	SWord	imageno;
	SWord	width,height;
}
DOCOMPASS,
*DOCOMPASS_PTR;

typedef	struct _doiswitch
{
	SWord	imageno;
	SWord	posx,
			posy;
	SWord	onimage,
			offimage;
}
DOISWITCH,
*DOISWITCH_PTR;

typedef	struct _doincln
{
	UByte	radius;
	UWord	animoffset;
	SWord	xpos, ypos, zpos;
	SWord	imagamap;
	UByte	minx,miny;
	UByte	maxx,maxy;
}
DOINCLN,
*DOINCLN_PTR;

typedef	struct	_dosmktrail										
{																
	UByte	ShadeVariation;
	SWord	Imagemap;											
	UByte	Width,Height;										
	SLong	FadeDist;											
	SWord	Colour;												
	UByte	TrailType:5,
			MaxTransparency:3;
	UByte	Density;
	SWord	MinIx,MinIy;
	SWord	Imagemap2;											
	UByte	framelimit;
	UByte	width2,height2;
	UByte	noframes;
	UWord	frametime;
	UByte	minix2,miniy2;
}																
DOSMKTRAIL,														
*DOSMKTRAIL_PTR;												

typedef struct _dobitsoff
{
	UByte	poopad;
	UWord	animoff;			
	SWord	dam1offset,		
			dam2offset,
			deadoffset;
	UByte	dummyret;		
}
DOBITSOFF,
*DOBITSOFF_PTR;

typedef struct _dobitsoffcock
{
	UByte	bitflag;			
	UWord	animflag;			
	UWord	offset;
}
DOBITSOFFCOCK,
*DOBITSOFFCOCK_PTR;

typedef struct _doanimation
{
	UByte		maxframes;
	UWord		flagoffset;
	UByte		toggleoffset;
	UByte		timeroffset;
	UByte		loopoffset;
	UByte		maxaction:4,									
				increment:4;									
	UWord		damageoffset:15,
				damagetoggle:1;
	UByte		fadeoffset;
	UByte		maxfadeframes;
	UByte		fadedepth;
	UByte		activatenow;
	float		framescale;
}
DOANIMATION,
*DOANIMATION_PTR;

typedef struct _docollision
{
	UByte		hasChildren;
	UWord		flagoffset;
	SWord		xoff, yoff, zoff;
	UWord		sx, sy, sz;
	UWord		radius;
	UWord		fail;
}
DOCOLLISION,
*DOCOLLISION_PTR;

typedef struct _doeffect
{
	UByte		levelactive;
	UWord		flagoffset:13,
				damagetype:3;
	UWord		type:3,
				stationno:4,
				damindexold:3,
				damindexnew:3;
	UWord		enumvalue;
	UWord		randomdelta;
}
DOEFFECT,
*DOEFFECT_PTR;

typedef struct _dodamage
{
	UByte		increment;
	UWord		flagoffset;
	UByte		isfatal:1,										
				isejected:1,									
				stationno:4,
				setinvisible:1;
	UByte		veloffset;
	ULong		vulnerability;
}
DODAMAGE,
*DODAMAGE_PTR;

typedef struct _dodrawstation
{
	UByte		stationno;
}
DODRAWSTATION,
*DODRAWSTATION_PTR;

typedef struct _docaserange
{
	UByte	flag;
	UByte	nofields:7,											
			useword:1;											
	UByte	factor;												
	SWord	failjump;											
}
DOCASERANGE,
*DOCASERANGE_PTR;

typedef struct _doifpiloted
{
	UWord	offset;
}
DOIFPILOTED,
*DOIFPILOTED_PTR;

typedef struct _doniverts
{
	UByte	count;
	UWord	vertex;
}
DONIVERTS,
*DONIVERTS_PTR;

typedef struct _nextmap
{
	UWord	ix;
	UWord	iy;
}
NEXTMAP,
*NEXTMAP_PTR;

typedef struct _dotrifan
{
	UByte	rootpnt;
	SWord	material;
	UByte	edges;
}
DOTRIFAN,
*DOTRIFAN_PTR;

typedef struct _dotrizag
{
	SWord	material;
 	UByte	direction:1,
			edges:7;
}
DOTRIZAG,
*DOTRIZAG_PTR;

typedef struct _dotrifanflat
{
	UByte	rootpnt;
	SWord	material;
	UByte	xprodp1;
	UByte	xprodp2;
	UByte	xprodp3;
	UByte	edges;
}
DOTRIFANFLAT,
*DOTRIFANFLAT_PTR;

typedef struct _dotrizagflat
{
	SWord	material;
	UByte	xprodp1;
	UByte	xprodp2;
	UByte	xprodp3;
 	UByte	direction:1,
			edges:7;
}
DOTRIZAGFLAT,
*DOTRIZAGFLAT_PTR;

typedef struct _dostretchpoint
{
	UByte	killflag;
	UWord	minpoint,
			maxpoint,
			outpoint;
}
DOSTRETCHPOINT,
*DOSTRETCHPOINT_PTR;

typedef struct _dostretchmap
{
	UByte	killflag;
	UWord	minpoint,
			maxpoint,
			outpoint;
}
DOSTRETCHMAP,
*DOSTRETCHMAP_PTR;

typedef struct _doflipvector									
{																
	SWord	vertex;												
}																
DOFLIPVECTOR,													
*DOFLIPVECTOR_PTR;												

typedef struct _doflipnvec										
{
	UByte	nopoints;
	SWord	vertex;												
}																
DOFLIPNVEC,														
*DOFLIPNVEC_PTR;

typedef struct _domorphpoint
{																
	UByte	framecntoffset;
	UWord	vertex:15,
			haswind:1;
	SWord	xcoord, ycoord, zcoord;
	SWord	mxcoord, mycoord, mzcoord;
	UWord	growtime;
}																
DOMORPHPOINT,														
*DOMORPHPOINT_PTR;

typedef struct _morphnnext							
{
	SWord	mxcoord, mycoord, mzcoord;
	SWord	xcoord, ycoord, zcoord;
}																
MORPHNNEXT,														
*MORPHNNEXT_PTR;

typedef struct _domorphnpoints							
{
	UByte	nopoints;
	UWord	startvertex:15,
			haswind:1;
	UWord	growtime;
	UWord	framecntoffset;
}																
DOMORPHNPOINTS,														
*DOMORPHNPOINTS_PTR;

typedef struct _douserealtime							
{
	UByte	birthtimeoffset;
	UWord	looptime:15,
			loopset:1;
}																
DOUSEREALTIME,														
*DOUSEREALTIME_PTR;

typedef struct _dotimerphase
{
	UByte	birthtimeoffset;
	UByte	deltatimeoffset;
	UByte	nophases;
}																
DOTIMERPHASE,														
*DOTIMERPHASE_PTR;

typedef struct _tphasestep
{
	UWord	timedelta;
	UWord	objjump;
}																
TPHASESTEP,	
*TPHASESTEP_PTR;

typedef struct _doblobline
{
	UWord	start_vertex,
			end_vertex;
	UWord	maxradius;
}
DOBLOBLINE,
*DOBLOBLINE_PTR;

typedef struct _dowheeldamage
{
	UByte	threshold;
	UWord	suspoffset;
	UWord	underoffset;
	UWord	damageoffset;
	UWord	subdamageoffset;
	UByte	animmax;
}
DOWHEELDAMAGE,
*DOWHEELDAMAGE_PTR;

typedef struct _dolight
{
	UByte	animoff;
	UWord	lightoffset:6,
			radius:9,
			isword:1;
	UWord	timeoff;
	UWord	timeup;
	UWord	timeon;
	UWord	imagemap;
	UByte	minx;
	UByte	miny;
	UWord	width;
	UWord	height;
}
DOLIGHT,
*DOLIGHT_PTR;

typedef struct _lightdata
{
	SWord	xpos, ypos, zpos;
	SWord	spotxpos, spotypos, spotzpos;
	UByte	colouron;
	UByte	colouroff;
}
LIGHTDATA,
*LIGHTDATA_PTR;

typedef struct _dolighttimer
{
	UByte	animoff;
	UWord	duration;
	UByte	timertype;
	UByte	isword;
}
DOLIGHTTIMER,
*DOLIGHTTIMER_PTR;

typedef struct _dodigitdial
{
	UByte	nodigits;
	UWord	animoff;
	SWord	imagemap;
	UByte	width, height;
	SWord	vertex0,vertex1;
	SWord	vertex2,vertex3;
}
DODIGITDIAL,
*DODIGITDIAL_PTR;

typedef struct _donianimverts
{
	UByte	count;										
	UWord	vertex;
	UWord	animoff:9,
			noxframes:6,
			isthresh:1;
	UByte	factor;
	UByte	framewx, framewy;
	UByte	mapscale;
}
DONIANIMVERTS,
*DONIANIMVERTS_PTR;

typedef struct _dosetluminosity
{
	UByte	animoff;
	UByte	brightness;
	UByte	animscale;
}
DOSETLUMINOSITY,
*DOSETLUMINOSITY_PTR;

typedef	struct _domorphsphere
{
	UByte	colour;
	UByte	animflag;
	UByte	animscale;
	UWord	vertex:11,
			transp:4,
			smooth:1;
	UWord	radius;
	UWord	halowidth:12,
			lumtype:4;
	UByte	MrphAnim;											
	UWord	MrphGrowtime;										
	UWord	MrphRadius:12,
			MrphTransp:4;										
	UWord	MrphColour:12,
			MrphLumtype:4;
}
DOMORPHSPHERE,
*DOMORPHSPHERE_PTR;

typedef	struct _domorphcylinderimapd
{
	UByte	animflag;
	UByte	animscale;
	UByte	lumtype:4,
			MrphLumtype:4;
	UWord	radius;
	UByte	transp:4,
			smooth:1;
	UByte	MrphAnim;											
	UWord	MrphGrowtime;										
	UWord	MrphRadius:12,
			MrphTransp:4;
	UWord	vertex1;
	UWord	vertex2;
	SWord	imap1;
	SWord	imap2;
	UByte	framelimit;
	UByte	fadeoff;
	SWord	min_ix,min_iy;
	SWord	width,height;
}
DOMORPHCYLINDERIMAPD,
*DOMORPHCYLINDERIMAPD_PTR;

typedef struct _doheathaze
{
	UByte	colour;
	UByte	animflag;
	UByte	animscale;
	SWord	image;
	UByte	minx,miny;
	UByte	width,height;
	UWord	vertex;
	UWord	radius;
}
DOHEATHAZE,
*DOHEATHAZE_PTR;

typedef struct _doifhard3d
{
	UWord	offset;
}
DOIFHARD3D,
*DOIFHARD3D_PTR;

typedef	struct _domorphnsphrs
{
	UByte	colour;
	UByte	animflag;
	UByte	animscale;
	UWord	vertex:11,
			transp:4,
			smooth:1;
	UByte	lumtype:4,
			MrphTransp:4;										
	UByte	MrphAnim;											
	UWord	MrphGrowtime;										
	UWord	MrphColour:12,
			MrphLumtype:4;
	UWord	count;
}
DOMORPHNSPHRS,
*DOMORPHNSPHRS_PTR;

typedef	struct _domorphnsphrsimapd
{
	UByte	animflag;
	UByte	animscale;
	UByte	count;
	UWord	vertex:10,
			transp:4,
			smooth:1,
			pivoted:1;
	UByte	lumtype:4,
			MrphTransp:4;										
	UByte	MrphAnim;											
	UWord	MrphGrowtime;										
	UWord	SwitchImagemap;
	UWord	imagemap;
	UByte	MrphLumtype:4,
			framelimit:4;
	UByte	minix, miniy;
	UByte	ix, iy;
	UByte	spinoff;
	UByte	fadeoff;
}
DOMORPHNSPHRSIMAPD,
*DOMORPHNSPHRSIMAPD_PTR;

typedef struct _morphsphnext
{
	UWord	radius;
	UWord	MrphRadius;
}
MORPHSPHNEXT,
*MORPHSPHNEXT_PTR;

typedef struct _doscalesize
{
	UByte	animoffsrc;
	UByte	animoffdest;
	UWord	animscale;
}
DOSCALESIZE,
*DOSCALESIZE_PTR;

typedef struct _dogunsight
{
	UByte	nopoints;
	SWord	imap;
	SWord	posx;
	SWord	posy;
	SWord	posz;
}
DOGUNSIGHT,
*DOGUNSIGHT_PTR;

typedef struct _dowheelspray
{
	SWord	xcoord, ycoord, zcoord;
	UWord	animflag;
}
DOWHEELSPRAY,
*DOWHEELSPRAY_PTR;

typedef struct _doifbright
{
	UByte	nopoints;
	SWord	threshold;
	UWord	offset;
}
DOIFBRIGHT,
*DOIFBRIGHT_PTR;

typedef struct _dofadeenvelope
{
	UByte	birthtimeoffset;
	UWord	starttime;
	UWord	attacktime;
	UWord	decaytime;
	UWord	sustaintime;
	UWord	releasetime;
	UByte	attackval;
	UByte	decayval;
	UByte	sustainval;
	UByte	releaseval;
	UByte	animfadeoffset;
	UByte	pad;
}
DOFADEENVELOPE,
*DOFADEENVELOPE_PTR;

typedef struct _dowhiteout
{
	UByte	pad;
	SLong	fadedist;
}
DOWHITEOUT,
*DOWHITEOUT_PTR;

typedef struct _dowindowdial
{
	UByte	shiftx:4,
			shifty:4;
	UWord	animoffset:12,
			nobytes:3,
			issigned:1;
	UWord	imagemap;
	SWord	minx, miny;
	SWord	width;
	SWord	height;
	SWord	winwidth;
	SWord	winheight;
}
DOWINDOWDIAL,
*DOWINDOWDIAL_PTR;

typedef struct _dolshadeon
{
	UByte	surfacetype;
}
DOLSHADEON,
*DOLSHADEON_PTR;

typedef struct _dondupvec
{
	UByte	count:7,
			ambientfiddle:1;
	UWord	vertex;
	SByte	an,
			bn,
			cn;
	UByte	pad;
}
DONDUPVEC,
*DONDUPVEC_PTR;

typedef struct _ndnext3
{
	SByte	delta[3];
}
NDNEXT3,
*NDNEXT3_PTR;

typedef struct _ndnext2
{
	SByte	delta[2];
}
NDNEXT2,
*NDNEXT2_PTR;

typedef struct _ndnext1
{
	SByte	delta;
}
NDNEXT1,
*NDNEXT1_PTR;

typedef struct _dodrawsun
{
	UByte	animoffset;
	SWord	image;
	UWord	radius;
	UWord	animscale;
	UByte	minx;
	UByte	miny;
	UByte	width;
	UByte	height;
	UByte	hazeanim;
	UByte	hazescale;
	SWord	hazeimage;
	UByte	hazeminx;
	UByte	hazeminy;
	UByte	hazewidth;
	UByte	hazeheight;
}
DODRAWSUN,
*DODRAWSUN_PTR;

typedef	struct _donspheres
{
	UByte	colour;
	UByte	animflag;
	UByte	animscale;
	UWord	vertex:11,
			transp:4,
			smooth:1;
	UWord	count:12,
			lumtype:4;
}
DONSPHERES,
*DONSPHERES_PTR;

typedef	struct _donspheresimapd
{
	UByte	animflag;
	UByte	animscale;
	UByte	count;
	UWord	vertex:11,
			transp:4,
			smooth:1;
	UByte	lumtype;
	UWord	imagemap:11,
			framelimit:5;
	UByte	minix, miniy;
	UByte	ix, iy;
}
DONSPHERESIMAPD,
*DONSPHERESIMAPD_PTR;

typedef struct _spherenext
{
	UWord	radius;
}
SPHERENEXT,
*SPHERENEXT_PTR;

typedef	struct _doweaponoff
{
	UByte	pad;
	UByte	launchertype;
	UByte	storesoffset;
	UByte	launchoffset;
	UByte	dummyret;		
}
DOWEAPONOFF,
*DOWEAPONOFF_PTR;

typedef	struct	_dodrawreflectpoly
{
	UByte	nopoints;											
}
DODRAWREFLECTPOLY,
*DODRAWREFLECTPOLY_PTR;

typedef	struct	_doresetanim
{
	UByte	animofftimer;											
	UByte	animoffframe;
	UByte	resetval;
}
DORESETANIM,
*DORESETANIM_PTR;

typedef struct _maxanimnode
{
	SWord	hdg,pitch,roll;
	SLong	px:11,
			py:11,
			pz:10;
}
MAXANIMNODE,
*MAXANIMNODE_PTR;

typedef struct _maxanimframe
{
	UWord	noNodes;
}
MAXANIMFRAME,
*MAXANIMFRAME_PTR;

#pragma warning( disable : 4200)

typedef struct _maxanimlist
{
	UByte	topcheck;											
	UByte	noFrames;
	UWord	frametime;
	UWord	tloopstart;
	UWord	tloopend;
	UByte	botcheck;											
	UByte	rootnodecnt;
	UByte	nodemap[];											
}
MAXANIMLIST,
*MAXANIMLIST_PTR;

#pragma warning( default : 4200)

typedef struct _dontriangles									
{
	UByte	pad;
	UByte	animoff;
	UByte	animscale;
	SWord	material;
	UWord	count;
}
DONTRIANGLES,
*DONTRIANGLES_PTR;

typedef struct _trinext
{
	UByte	vertex[3];
	UByte	ix[3];
	UByte	iy[3];
	UByte	normal;
}
TRINEXT,
*TRINEXT_PTR;

typedef struct _donmaxpoints
{
	UByte	count;
	UWord	vertex;
}
DONMAXPOINTS,
*DONMAXPOINTS_PTR;

typedef struct _nmaxnext
{
	SWord	x,y,z;
	SWord	na,nb,nc;
}
NMAXNEXT,
*NMAXNEXT_PTR;

typedef struct _doanimmatrix
{
	UByte	node;
	UByte	animmain;
	UByte	animframe;
	UByte	pad;
	UByte	quit;
}
DOANIMMATRIX,
*DOANIMMATRIX_PTR;

typedef struct _doenvanim
{
	UByte	animoff;	
	UByte	looptog;	
	UByte	flagsize;	
	UByte	poseoff;	
	UByte	loopable;											
	UByte	swapnow;											
	UByte	transition;											
	UByte	animframe;											
	UByte	pad;												
}
DOENVANIM,
*DOENVANIM_PTR;

typedef struct _dosetpose
{
	UByte	animpose;											
	UByte	poseoff;	
	UByte	loopable;
	UByte	looptog;											
	UByte	newanimpose;										
	SWord	maxanims;											
}
DOSETPOSE,
*DOSETPOSE_PTR;

typedef struct _dobitsoffbloke
{
	UByte	bitflag;
	UByte	animflag;
	UByte	ret;
}
DOBITSOFFBLOKE,
*DOBITSOFFBLOKE_PTR;

typedef struct _dosetmaterialtype
{
	UByte	flags;
	UByte	pad;
	UByte	ret;
}
DOSETMATERIALTYPE,
*DOSETMATERIALTYPE_PTR;

typedef struct	_nextsub
{
	SWord	offset;
}
NEXTSUB,
*NEXTSUB_PTR;

typedef struct _doanimtransform
{
	UByte	minblank:1,
			maxblank:1,
			nobits:6;
	UWord	animflag;
	UWord	vertex;
	SWord	mindef;
	SWord	maxdef;
	SWord	Xx,Xy,Xz;
	SWord	Yx,Yy,Yz;
	SWord	Zx,Zy,Zz;
	SWord	Tx,Ty,Tz;
	SByte	interactivepnt;
	UByte	count;
	UByte	pad;
	UByte	ret;
}
DOANIMTRANSFORM,
*DOANIMTRANSFORM_PTR;

typedef struct _animpoint
{
	SWord	x,y,z;
	SWord	ni,nj,nk;
}
ANIMPOINT,
*ANIMPOINT_PTR;

typedef struct _docreatemirror
{
	UByte	pad;
	SWord	material;
	SWord	x;
	SWord	y;
	SWord	z;
	SWord	radius;
	SWord	Ni;
	SWord	Nj;
	SWord	Nk;
}
DOCREATEMIRROR,
*DOCREATEMIRROR_PTR;

typedef	struct _dointeractivehitbox
{
	UByte	coltype;
	SWord	x;
	SWord	y;
	SWord	z;
	SWord	radiusx;
	SWord	radiusy;
	SWord	radiusz;
	UWord	animflag;
}
DOINTERACTIVEHITBOX,
*DOINTERACTIVEHITBOX_PTR;

typedef struct _tmorphnnext							
{
	UByte	ix, iy;
	UByte	ix2, iy2;
}																
TMORPHNNEXT,														
*TMORPHNNEXT_PTR;

typedef struct _dotmorphnpoints							
{
	UByte	nopoints;
	UWord	startvertex:15,
			haswind:1;
	UWord	growtime;
	UWord	framecntoffset;
}																
DOTMORPHNPOINTS,														
*DOTMORPHNPOINTS_PTR;

typedef struct _doabsolutetimerphase
{
	UByte	lifetimeoffset;
	UByte	deltatimeoffset;
	UByte	nophases;
}																
DOABSOLUTETIMERPHASE,														
*DOABSOLUTETIMERPHASE_PTR;

typedef struct _doanimtransformhp
{
	UByte	count;
	UWord	vertex;
	SWord	Tx;
	SWord	Ty;
	SWord	Tz;
}
DOANIMTRANSFORMHP,
*DOANIMTRANSFORMHP_PTR;

typedef struct _doontimer
{
	UByte	animflag;
	UWord	time;
	UByte	pad;
	UByte	dummy;
}
DOONTIMER,
*DOONTIMER_PTR;

typedef struct _dofinger
{
	UByte	anim_nofingers;
	SWord	imagemap;
	UByte	anim_frameno;
	UByte	anim_timer;
	UByte	anim_finger;
	UByte	anim_timedrawn;
	UByte	fingerindex;
	UByte	anim_maxradius;
	SWord	fadetime;
	SWord	dusttime;
	SWord	minx,miny;
	SWord	maxx,maxy;
}
DOFINGER,
*DOFINGER_PTR;

typedef struct _donanimvec
{
	UByte	count;
	UWord	vertex;
}
DONANIMVEC,
*DONANIMVEC_PTR;

typedef struct _doambienton
{
	UByte	red;
	UByte	green;
	UByte	blue;
}
DOAMBIENTON,
*DOAMBIENTON_PTR;

typedef struct _doambientoff
{
	UByte	pad;
}
DOAMBIENTOFF,
*DOAMBIENTOFF_PTR;

typedef struct _domovegun
{
	UByte	pad;
	UByte	hdgflag;
	UByte	pitchflag;
	SWord	minhdef;
	SWord	maxhdef;
	SWord	minpdef;
	SWord	maxpdef;
}
DOMOVEGUN,
*DOMOVEGUN_PTR;

typedef struct _dobitsoffcockunset
{
	UByte	bitflag;			
	UWord	animflag;			
	UWord	offset;
}
DOBITSOFFCOCKUNSET,
*DOBITSOFFCOCKUNSET_PTR;

typedef struct _doneedle
{
	UByte	startzero:2,
			horiz:1,
			fat:1,
			spare:4;
	UWord	animflag;
}
DONEEDLE,
*DONEEDLE_PTR;

typedef struct _dosetblendtype
{
	UByte	blendtype;
	SWord	material;
}
DOSETBLENDTYPE,
*DOSETBLENDTYPE_PTR;

typedef struct _dousefadeenvelope
{
	UByte	animfadeoffset;
}
DOUSEFADEENVELOPE,
*DOUSEFADEENVELOPE_PTR;

typedef struct _dorestorealpha
{
	UByte	pad;
}
DORESTOREALPHA,
*DORESTOREALPHA_PTR;

typedef struct	_docollisiongoto
{
	UByte	pad;
	SWord	offset;
}
DOCOLLISIONGOTO,
*DOCOLLISIONGOTO_PTR;

typedef struct	_dosetzbias
{
	UByte	bias;
}
DOSETZBIAS,
*DOSETZBIAS_PTR;


#endif
