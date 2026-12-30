#ifndef	SHAPES_Included
#define	SHAPES_Included

#include	"SHAPENUM.G"

#include	"BITFIELD.H"

MAKEFIELD	(ShapeNum,ShapeNumMIN,ShapeNumMAX);

#define	DEFAULT_SHAPES 0

#define	SIMPLE	0
#define	COMPLX	1

typedef UWord	ShapeNumber;

typedef ShapeNumber *ShapeListPtr;

typedef struct	Shape_Type
{
	UWord		shapenumber:12,
				VapourType:4;
	UByte		haslaunchers: 1,
				DrawPriority: 1,
				StopDead	: 1,
				KillInvTrans: 1,
				SubShapeOnly: 1,
	scaletype 	: 2,
				hasWire		: 1;
}
ShapeType,*ShapeTypeP;

typedef	struct	Shape_Desc
{
	ShapeType	Type;
	UWord		Size;
	UWord		LauncherDataSize;
	UWord		CollisionOffset;
	UWord		LightDataOffset;
	SWord		AnimDataSize;
	UWord		sx,
				sy,
				sz;

	UWord		liveshpref,
				deadshpref;
	UWord		damagedshpref,
				dyingshpref;
	UWord		repairshpref;
	UWord		Vulnerability	:6,
				VulnSpare		:2,
	  			DeadTime		:5,
				DeadScale		:2,
				Spare			:1;
 	UWord		DamageOffset;
	UWord		RealVulnerability;
	SWord		EyeDeltaX;
	SLong		MaxDrawRange;
	UWord		RealDamageType:8,
				RealDamageStrength:8;
	UWord		InteractiveOffset;
}
ShapeDesc,
*ShapeDescPtr;

class	fileblock;

class	shapestuff
		{
			
		friend	class	fileman;
		friend	class	fileblock;
		friend 	class	shape;

		typedef	void	(shapestuff::*sfmfp) (UByte *&,ULong &);

		typedef	struct	shp_inst_fix
		{
			sfmfp	fixrtn;
			UWord	skipsize;
		}
		shpinstfix,
		*shpinstfixptr;
		
		fileblock*		*shapetable;

		ShapeNum		ShapeFixing;

		shpinstfixptr		fixuptable;

		UWord
						list_size,
						list_index;

		ShapeNumField	gsnf;

		ShapeNumField*	glob_list;

		UByte	*shp_base_ptr;

		Bool	forwardref;

	public:
		SLong				shape_image_mem;
		SLong				shape_alpha_mem;

		shapestuff(void );

		shapestuff(UWord );

		~shapestuff(void );

		ShapeDescPtr
				GetShapePtr(ShapeNumber );

		void	AddShapesToGlobList(ShapeNumField* reqdshps);

		void	LoadRequiredShapes(void );

		void	UnLoadRequiredShapes(void );

		ScaleType GetShapeScale(ShapeDescPtr );
		ULong	GetShapeStrength(ShapeNumber );
		ULong	GetShapeDamageStrength(ShapeNumber );
		ULong	GetShapeDamageType(ShapeNumber );

	private:

		Bool	LoadShape(ShapeNumber );

		void	UnLoadShape(ShapeNumber );

		static	void	FixupShapeFile(void*	&dataarea,ULong&	datalengthin);
		void	FixupShape(UByte *);

		void	FixHeaderData(ShapeDescPtr );

		void	FixInstrData(UByte *&, ULong& );

	protected:

		void	settable(void );

		void	FixupStubb(UByte *&,ULong &);
		void	FixupPolygon(UByte *&,ULong &);
		void	FixupSmoothPoly(UByte *&,ULong &);
		void	FixupCreateIPoly(UByte *&,ULong &);
		void	FixupDoGroup(UByte *&,ULong &);
		void	FixupDoNPoints(UByte *&,ULong &);
		void	FixupDoNTPoints(UByte *&,ULong &);
		void	FixupGoto(UByte *&,ULong &);
		void	FixupDrawBetween(UByte *&,ULong &);
		void	FixupIfCross(UByte *&,ULong &);
		void	FixupDoNSubs(UByte *&,ULong &);
		void	FixupNPoint2X(UByte *&,ULong &);
		void	FixupNVec(UByte *&,ULong &);
		void	FixupNAnimVec(UByte *&,ULong &);
		void	FixupDoRelpoly(UByte *&,ULong &);
		void	FixupIfCase(UByte *&,ULong &);
		void	FixupCreateBPoly(UByte *&,ULong &);
		void	FixupDrawCloud(UByte *&,ULong &);
		void	FixupBitsOff(UByte *&,ULong &);
		void	FixupBitsOffCock(UByte *&,ULong &);
		void	FixupDoCollision(UByte *&,ULong &);
		void	FixupDoCaseRange(UByte *&,ULong &);
		void	FixupDoIfPiloted(UByte *&,ULong &);
		void	FixupDoDrawIPoly(UByte *&,ULong &);
		void	FixupDoNIVerts(UByte *&,ULong &);
		void	FixupDoTriFan(UByte *&,ULong &);
		void	FixupDoTriZag(UByte *&,ULong &);
		void	FixupDoTriFanFlat(UByte *&,ULong &);
		void	FixupDoTriZagFlat(UByte *&,ULong &);
		void	FixupDoMorphNPoints(UByte *&,ULong &);
		void	FixupDoTimerPhase(UByte *&,ULong &);
		void	FixupDoNiAnimVerts(UByte *&,ULong &);
		void	FixupDoIfHard3d(UByte *&,ULong &);
		void	FixupDoMorphNSphrs(UByte *&,ULong &);
		void	FixupDoMorphNSphrsImapd(UByte *&,ULong &);
		void	FixupDoGunSight(UByte *&,ULong &);
		void	FixupDoIfBright(UByte *&,ULong &);
		void	FixupDoNDeltaPoints(UByte *&,ULong &);
		void	FixupDoNSpheres(UByte *&,ULong &);
		void	FixupDoNSpheresImapd(UByte *&,ULong &);
		void	FixupDoDrawReflectPoly(UByte *&,ULong &);
		void	FixupDoISphere(UByte *&,ULong &);
		void	FixupDoICylinder(UByte *&,ULong &);
		void	FixupDoIncln(UByte *&,ULong &);
		void	FixupDoNTriangles(UByte *&,ULong &);
		void	FixupDoNMaxPoints(UByte *&,ULong &);
		void	FixupDoAnimTransform(UByte *&,ULong &);
		void	FixupDoTMorphNPoints(UByte *&,ULong &);
		void	FixupDoAbsTimerPhase(UByte *&,ULong &);
		void	FixupDoAnimTransformHP(UByte *&,ULong &);
		void	FixupBitsOffCockUnSet(UByte *&,ULong &);
		void	FixupCollisionGoto(UByte *&,ULong &);
		void	FixupDoNormal(UByte *&,ULong &);


		};

		extern class shapestuff SHAPESTUFF;

#endif
