#ifndef	BOXCOL_Included
#define	BOXCOL_Included

#define	DEFAULT_BOXCOL 0

#define	MaxEffects	32
typedef	struct	EFFECTLINETYPE
{															
	UByte		level;										
	UByte		type;										
	UWord		effectno;									
	UWord		randval;									
	UByteP		weapptr;									
	SByte		pointindex;
	SByte		grpindex;
	UWord		hitshape;
}EffectLine;

struct	HitEffectRecord
{
	Coords3D	hitCoords;
	SLong		val;
	SLong		randval;
	UByteP		weapptr;
	Coords3D	hitterCoords;
	Coords3D	grpCoords;
	SLong		damagestrength;
	SByte		groupindex;
	UWord		animdamageoffset;
	ItemPtr		theShooter;
};

#ifndef	NDEBUG

#define AFX_CDECL __cdecl
typedef char CHAR;
#define CONST               const
typedef CONST CHAR *LPCSTR, *PCSTR;
typedef LPCSTR LPCTSTR;
void AFX_CDECL AfxTrace(LPCTSTR lpszFormat, ...);

#endif


class BoxCol
{
	static	bool		withinColTest;
	static	bool		aggressoriswire;
	static	bool		notAirborne;

public:
	static  Coords3D	colpos_hitgrp;
	static	Coords3D	colpos_hititem;
	static	Coords3D	colpos_impact;
	Coords3D	hitter_start, hitter_end;
	static	Coords3D*	TPos1;
	static	Coords3D*	TPos2;
	static	Coords3D*	LastTSize;
	static	int			TTrgSize;
	static	int			TSizeMul;
	static	int			HitterStrength;
	static	UByte		HitterDamageType;

	static  EffectLine	EffectQueue[MaxEffects];
	static  int			EffectCnt;

	static	ItemPtr		Col_Shooter;
	static	ItemPtr		Col_Hitter;
	static	int			Col_GroupElement;
	static	UByteP		Col_GroupSdptr;
	static	animptr		Col_AnimPtr;
	static	animptr		Col_AnimNextPtr;
	static	animptr		Col_AnimPrevPtr;
	static	SLong		Col_PrevDep;
	static	SLong		Col_NextDep;
	static  UByteP		Col_GroupPrev;
	static  UByteP		Col_GroupNext;
	static	SLong		StaticHitterSize;
	static	ShapeDescPtr	StaticTrgSdptr;
	static  Bool		Col_ExplodeIt;
	static	animptr		Col_TokenDepAnim;
	static	SLong		noGuns;
	static	UWord		Col_HitShape;
	static	MATRIX		frame1inverse_matrix;
	static	Bool		matrixset;
	static	SLong		StaticHitterSizeSingle;
	static	SLong		pointindex;
	static	Coords3D	colpos_list[MaxEffects];
	static	SLong		ShoveX;
	static	SLong		ShoveY;
	static	SLong		ShoveZ;
	static	bool		hitwire;
	static	UByteP		Col_GroupPtr;

	int			hitter_size;

	static	ItemPtr NineSectorCol(MobileItemPtr hitter,Coords3D& hitpos,int& eltnum);
	static	ItemPtr SectorCol(MobileItemPtr hitter,ItemPtr trg,Coords3D& hitpos,int& eltnum,Bool,TransientItem*,Bool);
	static	Bool GroupCol(MobileItemPtr hitter,ItemPtr trg,Coords3D& hitpos,int& eltnum,TransientItem*,Bool);
	static	Bool TestCol(MobileItemPtr hitter,ItemPtr,ItemPtr,Coords3D& hitpos,TransientItem*,Bool);
	static	Bool TestCol2(SWord,SWord,SWord,UWord,UWord,UWord);
	static  void AddEffect(UByte, UByte, UWord, UWord,UByteP,SByte,UWord);
	static  void ProcessEffectQueue(ItemPtr);
	static  void ResetCollisionStuff();
	static	void BashHitter(MobileItemPtr,ItemPtr,Coords3D&,int,Coords3D&,UWord);
	static	ItemPtr SpecificCollision(MobileItemPtr,ItemPtr);
	static  Bool DetailedTest();
	static	ItemPtr NineSectorColPiloted(MobileItemPtr);
	static	ItemPtr NineSectorColThisPiloted(MobileItemPtr);
	static	void	BounceOrExplode(MobileItemPtr,ItemPtr,int,Coords3D&,UByteP);
	static	ItemPtr NineSectorColAircraft(MobileItemPtr hitter);

	static	void*	HitAdptr();
	static	bool	SetTestState(bool	theState){bool	oldState = withinColTest; withinColTest = theState; return oldState;}
	static	bool	GetTestState(){return withinColTest;}

	static	bool	TargetAllowed(ItemPtr,ItemPtr,SLong);


private:
	static	Bool TestCol(Coords3D* hitter1,Coords3D* hitter2,Coords3D* TargSize);
	static	Bool TestCube(Coords3D* hitter1,Coords3D* hitter2,SLong side1);
	static	Bool TestFace(Coords3D* hitter1,Coords3D* hitter2,
							SLong hit1axis,SLong hit2axis,SLong sizeaxis);
	static	Bool TestFace2(Coords3D* hitter1,Coords3D* hitter2,	
							SLong hit1axis,SLong hit2axis,
							SLong	offset, SLong sizeaxis);

	static	Bool SmallSideTest(SLong,SLong,SLong);
	static	Bool GroupColSpecific(MobileItemPtr hitter,ItemPtr trg,Coords3D& hitpos,int& eltnum);
	static	Bool DoCollision(Coords3D&,Coords3D&,Coords3D&,ItemPtr,ItemPtr,MobileItem*,SLong);

	static	ItemPtr SectorColPiloted(MobileItemPtr,ItemPtr,Bool);
	static	Bool	TestWireGroup(MobileItemPtr,ItemPtr,Coords3D&,int&);
	static	Bool	TestWire(MobileItemPtr,ItemPtr,ItemPtr,Coords3D&);

	static	ItemPtr SectorColAircraft(MobileItemPtr hitter,ItemPtr trg,Coords3D& hitpos,int& eltnum,Bool,TransientItem*,Bool);

	static	bool	StaticWeapon(const ItemPtr, SLong&, TransientItemPtr&);

	static	void	DoHitWire(MobileItemPtr, ItemPtr,const Coords3D&);
	static	void	FindNearestContactPoint(MobileItemPtr, const Coords3D&,SLong&);
	static	void	DoImpactDamage(const MobileItemPtr, const ItemPtr, ULong, const Coords3D&);



};



#endif
