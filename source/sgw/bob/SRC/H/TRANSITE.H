#ifndef	TRANSITE_Included
#define	TRANSITE_Included

#include "WORLDINC.H"
#include	"ANIMDATA.H"

#include "MYVECTOR.H"					
#include "3DINSTR.H"

#define	DEFAULT_TRANSITE 0

const	int	MaxTransients = 512;
const	int	MaxTrails = 128;
const	int	RealMaxTransients = 384;

const SWord	BOMBWEIGHT = 80;
enum	DeathType {	DT_BigGround=0,
						DT_GroundSmoke,
						DT_AirDelay,
						DT_AirInstant
					};

const	SLong	MUZZELVEL = 6000;
const	SLong	LIFETIME_BULLET = 75;
const	SLong	LIFETIME_MINIEX = 1*100;
const	SLong	LIFETIME_BIGEXP = 5*100;
const	SLong	LIFETIME_ACPART = 1*30*100;
const	SLong	LIFETIME_SMOKETRAIL=1*60*100;
const	SLong	LIFETIME_SMOKE = 1*100;
const	SLong	LIFETIME_GROUNDEXP = 1*45*100;
const	SLong	LIFETIME_DEBRISLNCHR = 5*100;
const	SLong	LIFETIME_SMALLFIRE = 30*100;
const	SLong	LIFETIME_TROOP = 60*100;
const	SLong	LIFETIME_FLAK  = 100;
const	SLong	LIFETIME_PARACHUTE = 10000;
const	SLong	LIFETIME_RICOCHET = 20;
const	SLong	LIFETIME_BOMB = 10000;
const	SLong	LIFETIME_VAPOUR = 60*100;
const	SLong	LIFETIME_ROCKET = 3000;

const	SWord		TenMetresPerSec		=	103;

const	SLong		TerminalVelocity	=	0x7FFFFFFF;

const	SWord		SmokeBaseVel			=	400;
const	SWord		SmokeVariableVertVel	=	100;
const	SWord		SmokeVariableHorzVel	=	50;

const	SWord		DefaultShootDelay	=	6;

const	SWord		SmokeLaunchDelay	=	10;

const	Angles		DeathAngleStep		=	ANGLES_2Deg;

struct	HitEffectRecord;

struct	StatTrailItem
{
	TransientItemPtr	item;
	ULong				time;

	StatTrailItem()
	{
		item = NULL;
		time = 0xFFFFFFFF;
	}
};

class	ViewPoint;
class TransObj
{
	struct	RaidElement
	{	
		UWord	uid;
		SLong	timeout;
	};

TransientItemPtr	TransToGoList;

int	transientcounter;
int	trailcounter;

SWord	shootdelay;
SWord	fakeshootdelay;

struct	Area
{
	SLong	botx, botz;
	SLong	topx, topz;
};

Area	trooparea;

UByte	vapourcount;

enum	WeapSearchType
{
	Go_Forward = 0,
	Go_Backward,
	Go_Instant
};

private:
void KillOldest();

TransientItemPtr TransObj::DeleteTransientItem(TransientItemPtr );
TransientItemPtr TransObj::DeleteTempTransientItem(TransientItemPtr );
int  TransObj::FindInTransientList(TransientItemPtr);
int  TransObj::CountTheTransients(TransientItemPtr );
int  TransObj::CountTheDeadTransients(TransientItemPtr );
int  TransObj::GetRand(void);

TransientItemPtr TransObj::InitTransientItem(MobileItemPtr,itemptr,itemptr,UNIQUE_ID,int );

	bool	HitTheDeck;

	RaidElement	raidList[32];
	SLong		raidCount;

	SWord	recycleTimer;

public:	
	MobileItem* View_Point;
	ViewPoint* View_Object;

	SLong	autobulletcount;
	SLong	uiddeathitem;
	SLong	deathtype;
	UByte	CloudTotal;
	SWord	CloudTimer;
	SWord	GScatterCnt;
	SWord	GScatterTimer;

	StatTrailItem		StaticTrailList[MaxTrails];
	SWord				StaticTrailCnt;
	SWord				StaticTrailIndex;

	SWord				realFPS;

#ifndef	NDEBUG
	ItemPtr	alertfudge;
#endif

TransObj(void );
~TransObj();

	void	SetViewPoint(MobileItem* vp,ViewPoint* vo);
	void	PilotedACHit();
	void	GAndFriction(mobileitem*,SWord dragfactor,SWord dragfacy = 0);
	void	ControlKeybWeap(AirStrucPtr, WorldStuff&);
	void	TestForItem2Kill(WorldStuff& );
	void	GAndFrictionFixedPitch(mobileitem*,SWord dragfactor,SWord dragfacy = 0);
	void	NoGravityAndFriction(mobileitem*,SWord dragfactor=0);

	void	LaunchExplosion(mobileitem*, WorldStuff&, int strength = 0);
void TransObj::LaunchDummyExplosion(mobileitem);
void TransObj::LaunchDitchEffect(mobileitem, WorldStuff& );
void TransObj::LaunchCrater(mobileitem*, WorldStuff&);
 	void	LaunchDeadACPart(AirStruc*,BitFlags,WorldStuff&,Bool blowup=FALSE );

	void	LaunchBitsOffPart(ItemPtr,ShapeNum,animptr&,UByteP,WorldStuff&,UByte,UByteP,UWord blowup=0,Bool noFlash=FALSE);
	void	LaunchSmokeTrail(mobileitem*, WorldStuff&);
	void	LaunchGroundExplosion(mobileitem*, WorldStuff&);
	void	SeenFlak(TransientItemPtr transit);

void MobilePuffTravel(TransientItemPtr transit,WorldStuff& world);
void MobileFlare(TransientItemPtr,WorldStuff&);
void MobileExplosion(TransientItemPtr,WorldStuff&);
void MobileSink(TransientItemPtr,WorldStuff&);
void MobileCarpetStrike(TransientItemPtr,WorldStuff&);
void MobileCrater(TransientItemPtr,WorldStuff&);
void MobileBullet(TransientItemPtr, WorldStuff&);
void MobileSmokeTrail(TransientItemPtr, WorldStuff&);
void MobileDeadACPart(TransientItemPtr,WorldStuff& );
void MobileGAndF(TransientItemPtr,WorldStuff& );
void MobileGroundExp(TransientItemPtr,WorldStuff& );
void MobileGroundDebris(TransientItemPtr, WorldStuff&);
void MobileFire(TransientItemPtr, WorldStuff&);
void MobileTroop(TransientItemPtr, WorldStuff&);
void MobileParachute(TransientItemPtr, WorldStuff&);
void MobileBarage(TransientItemPtr, WorldStuff&);
void MobileDelayedExplosion(TransientItemPtr, WorldStuff&);
void MobileFlak(TransientItemPtr, WorldStuff&);
void MobileEngineStart(TransientItemPtr, WorldStuff&);
void MobileGuidedBurning(TransientItemPtr, WorldStuff&);
void MobileGuidedFire(TransientItemPtr, WorldStuff&);
void MobileATeam(TransientItemPtr, WorldStuff&);
void MobileBombDrop(TransientItemPtr, WorldStuff&);
void MobileDustRing(TransientItemPtr, WorldStuff&);
void MobileBigExplosion(TransientItemPtr, WorldStuff&);
void MobileMovingSmoke(TransientItemPtr, WorldStuff&);
void MobileRicochetSmoke(TransientItemPtr, WorldStuff&);
void MobileShockwave(TransientItemPtr, WorldStuff&);
void MobileBird(TransientItemPtr, WorldStuff&);
void MobileAmmoBoxes(TransientItemPtr, WorldStuff&);
void MobileDummyBomb(TransientItemPtr, WorldStuff&);
void MobileVapourTransient(TransientItemPtr, WorldStuff&);
void MobileRocket(TransientItemPtr, WorldStuff&);
void MobileCloneGun(TransientItemPtr, WorldStuff&);
void MobileTimerExplosion(TransientItemPtr, WorldStuff&);
void MobileNapalm(TransientItemPtr, WorldStuff&);
void MobileDoDamage(TransientItemPtr, WorldStuff&);
void MobileThuggery(TransientItemPtr, WorldStuff&);
void MobileSmallThug(TransientItemPtr, WorldStuff&);
void MobileFuelDrop(TransientItemPtr, WorldStuff&);
void MobileDeadBridge(TransientItemPtr, WorldStuff&);
void MobileCollapse(TransientItemPtr, WorldStuff&);
void MobileSparkTrail(TransientItemPtr, WorldStuff&);
void MobileCanopy(TransientItemPtr, WorldStuff&);
void MobileSuperBomb(TransientItemPtr,WorldStuff&);
void MobileDeadAC(TransientItemPtr,WorldStuff&);
void MobileMoveDeadAC(mobileitem*);
void MobileFuelFire(TransientItemPtr,WorldStuff& worldptr);
void MobileSmokeBlob(TransientItemPtr,WorldStuff&);
void MobileDeadBalloon(TransientItemPtr,WorldStuff&);
void MobilePAC(TransientItemPtr,WorldStuff&);
void MoveBlokeWithBrain(mobileitem*,UWord&);
void MobileBomb1stFrame(TransientItemPtr,WorldStuff&);



void TransObj::RemoveDeadListFromWorld();
void TransObj::RemoveDeadListFromWorld(WorldStuff& )
		{RemoveDeadListFromWorld();}
void TransObj::DeleteAll();
void TransObj::AddTransientItemToWorld(TransientItemPtr, WorldStuff& );
void TransObj::AddTransientItemToDeadList(TransientItemPtr, bool novapour=false);

	void	GeneralAircraftDammage(AirStruc*,WorldStuff&,Bool	blowup=FALSE,itemptr hitter= NULL);
	void	SetAircraftDammage(AirStruc*,WorldStuff&,BitFlags,BitStates,Bool,Bool nomovecode=FALSE,Bool	blowup=FALSE,Bool sendpacket = FALSE);
	void	DirectAircraftDamage(AirStruc*,WorldStuff&,BitStates,BitFlags);

	TransientItem*	LaunchOneGunBullet(mobileitem* ,SLong,ShapeNum,SLong, SLong, SLong, WorldStuff&,const SWord&,const SWord&);
	TransientItem*	LaunchRearGunBullet(mobileitem* ,ShapeNum,SLong, SLong, SLong, WorldStuff&);

	SWord	DropOneBomb(mobileitem*,WorldStuff&);
	void	PlayGunSound(mobileitem* ,WorldStuff&);
	void	LaunchMiniExplosion(mobileitem*, WorldStuff&);
	void	LaunchDebris(mobileitem*,ShapeNum,SLong,SLong,WorldStuff&,Bool nospin=FALSE);
	void	LaunchFire(mobileitem*, WorldStuff&);
	void	LaunchTroops(item*, ShapeNum,Coords3D, WorldStuff&,SByte	maxtroops=-1);
	void	LaunchParachute(mobileitem*, Coords3D&,SWord,WorldStuff&,bool trackthis=true);
	void	LaunchBarage(mobileitem*, SLong);
	void	LaunchDelayedExplosion(mobileitem*, WorldStuff&);
	void	LaunchFlak(mobileitem*, ShapeNum, WorldStuff&);
	void	LaunchRicochet(mobileitem*, WorldStuff&);
	void	LaunchGuidedExplosion(mobileitem*, WorldStuff&);
	void	LaunchGuidedBurning(mobileitem*, WorldStuff&);
	void	LaunchGuidedFire(mobileitem*,WorldStuff&);
	void	LaunchSpark(mobileitem*,WorldStuff&);
	void	LaunchBombDrop(mobileitem*,ShapeNum,SLong, SLong, SLong,WorldStuff&,Bool	duff=FALSE);
	UWord	LaunchVapourStream(UByteP,ShapeNum,SWord velh=0,SWord vely=0,SWord resistance=100,UByteP smkptr=NULL);
	void	GeneralItemDamage(mobileitem*,mobileitem*,WorldStuff&,SByte,Bool accollision=FALSE);
	void	AcDamageEffects(AirStruc*,BitFlags,BitStates,WorldStuff&);
	void	LaunchBigExplosion(mobileitem*,WorldStuff&,ShapeNum	groundshape=(ShapeNum)0);
	void	LaunchSparkDebris(mobileitem*, WorldStuff&);
	void	LaunchSkinDebris(mobileitem*, WorldStuff&);
	void	LaunchRealShockwave(mobileitem*,UByte,WorldStuff&);
	void	LaunchRicochetSmoke(mobileitem*,ShapeNum,WorldStuff&);
	void	LaunchDustRing(mobileitem*, WorldStuff&);
	void	LaunchShockwave(mobileitem*, WorldStuff&);
	void	LaunchBirds(mobileitem*,Coords3D&,ShapeNum,SLong,WorldStuff&);
	void	LaunchIgniteAmmoBoxes(mobileitem*,UByte, WorldStuff&);
	void	LaunchDustTrail(mobileitem*, WorldStuff&, SByte distance=-1);
	void	LaunchMushroomCloud(mobileitem*,SLong,WorldStuff&);
	void	LaunchSmokePuff(mobileitem*,ShapeNum,SLong, SLong, SLong, WorldStuff&);
	void	LaunchSmoulder(mobileitem*, WorldStuff&, Bool	uselch=FALSE);
	void	LaunchFuelBarrels(mobileitem*, WorldStuff&);
	void	DropAllStores(mobileitem*,WorldStuff&);
	void	LaunchScatteredFire(mobileitem*, ShapeNum, WorldStuff&);
	void	AddWindDrift(item* );
	void	ExecuteAnimation(ItemPtr,ItemPtr,UWord,Coords3D,WorldStuff&,SLong,SLong,UByteP,Coords3D,Coords3D,SLong,SByte groupindex=0);
	Bool	LaunchVapourTransient(mobileitem*,SLong,SLong,SLong,int,int,WorldStuff&,ShapeNum);
	TransientItem* LaunchRocket(mobileitem*,ShapeNum,SLong, SLong, SLong, WorldStuff&);
	TransientItem* LaunchFuelDrop(mobileitem*,ShapeNum,WeapAnimData*,SLong,SLong,SLong,WorldStuff&);
	SLong	LaunchWeapon(bool received,AirStrucPtr,WeapAnimData*,ULong,SLong,SLong,SLong,WorldStuff&,SLong,SLong,Bool unarmed=FALSE);
	SLong	ActivateStation(AirStrucPtr,UWord&,UWord&,WorldStuff&);
	void	WeaponSearch(AirStrucPtr, WeapSearchType direction=Go_Instant, Bool wrap = FALSE);
	Bool	DumpFuel(AirStrucPtr, WorldStuff&,Bool byaccident=FALSE);
	void	DumpWeapons(AirStrucPtr, WorldStuff&);
	void	ReloadWeapons(AirStrucPtr);
	void	ReloadBomb(AirStrucPtr);
	void	LaunchTrailTail(mobileitem*,SLong,SLong,SLong,ShapeNum,WorldStuff&);
	void	LaunchClouds();
	void	LaunchCloneGun(mobileitem*,mobileitem*,Nationality,SWord,SWord,SWord,SWord,SWord,WorldStuff&);
	void	LaunchGunPuff(mobileitem*,SLong,SLong,SLong,WorldStuff&);
	void	LaunchDustTrail2(mobileitem*, WorldStuff&);
	void	LaunchNapalmStrike(mobileitem*, WorldStuff&);
	void	LaunchCanopyEject(mobileitem*, WorldStuff&);
	void	LaunchGroupThug(item*,ShapeNum,int,int,int,Coords3D,Coords3D,UWord,UWord,ItemPtr);
	void	LaunchSmokeCloud(mobileitem*,ShapeNum,Coords3D,WorldStuff&);
	TransientItem*	LaunchManyGunBullets(mobileitem*,SLong,SWord,SWord,SWord,SWord,ShapeNum,SLong,SLong,SLong,WorldStuff&,SWord,SLong,Bool isArmed=TRUE);
	void	LaunchDirtSmall(mobileitem*, WorldStuff&,bool dosound=true);
	void	LaunchDirtMedium(mobileitem*, WorldStuff&);
	void	LaunchDirtLarge(mobileitem*, WorldStuff&);
	void	LaunchSplashSmall(mobileitem*, WorldStuff&);
	void	LaunchSplashMedium(mobileitem*, WorldStuff&);
	void	LaunchSplashLarge(mobileitem*, WorldStuff&);
	void	LaunchDustRingBig(mobileitem*, WorldStuff&);
	void	DoImpactGround(ItemPtr,Coords3D,UByte);
	void	LandedEffect(AirStrucPtr,SLong,Bool send=TRUE,bool fromPacket=false);
	void	LaunchBubbles(mobileitem*,SLong,WorldStuff&);
	void	LaunchWaterTrail(mobileitem*,WorldStuff&);
	void	LaunchFingers(mobileitem*,WorldStuff&);
	void	LaunchSmokePuff2(mobileitem*,const Coords3D&,ShapeNum,UWord,SLong,SLong,SWord,SLong,SLong,WorldStuff&);
	SLong	ReActivateStation(AirStrucPtr,ULong&,UWord&,UWord&,SWord&,SWord&,WorldStuff&,Bool isUnarmed=FALSE);
	void	LaunchBridgeElement(ItemPtr,Coords3D&,SWord,WorldStuff&);
	void	LaunchDirtyFingers(mobileitem*, WorldStuff&);
	void	LaunchFlash(mobileitem*,UByte, WorldStuff&);
	void	LaunchFingersFire(mobileitem*,WorldStuff&);
	void	LaunchTossedShape(mobileitem*,SByte,Coords3D,SLong,WorldStuff&);
	void	LaunchDirtyBuildingFingers(mobileitem*,UWord,WorldStuff&);
	void	LaunchSmallThug(item*,item*,ShapeNum,SLong,SLong);
	void	LaunchGunDot(mobileitem*,WorldStuff&);
	void	LaunchSmallFlash(mobileitem*,WorldStuff&,Bool heightfix=TRUE);
	void	LaunchTransientTrail(mobileitem*,ShapeNum,SLong,Bool,WorldStuff&,SLong,Bool onGround=FALSE);
	void	LaunchJunk(mobileitem*,ShapeNum,Coords3D&,WorldStuff&);
	void	ExecuteAnimation(ItemPtr,UWord,ItemPtr,HitEffectRecord&,WorldStuff&);
	void	LaunchTimeBomb(ItemPtr,ULong,WorldStuff&);
	void	MobileScaleFist(TransientItemPtr,WorldStuff&);
	void	LaunchNapalmImpacted(mobileitem*,WorldStuff&);
	void	LaunchCollapse(ItemPtr,Coords3D&,SWord,WorldStuff&);
	void	LaunchAmmoBoxes(mobileitem*,UByte gindex,Coords3D&,SLong,WorldStuff&);
	void	LaunchBoatSink(ItemPtr,Coords3D&,SWord,WorldStuff&);
	void	LaunchFakeDelayedExplosion(mobileitem*,WorldStuff&);
	void	LaunchCarpetStrike(mobileitem*,WorldStuff&);
	void	PointBlokes(ItemPtr,ShapeNum,Coords3D&,SLong,Coords3D*,SLong);
	void	ReduceBulkStores(AirStrucPtr,UByteP);
	bool	LaunchReplayWeapon(UByteP,UByte);
	void	LaunchSnapFlash(mobileitem*,WorldStuff&);
	void	LaunchDirtSpark(mobileitem*,WorldStuff&,bool dosound=true);
	void	LaunchSuperBomb(mobileitem*,ShapeNum,Coords3D&,WorldStuff&);
	void	LaunchSAGTransient(mobileitem*,ShapeNum,Coords3D&,int,WorldStuff&);
	void*	LaunchAircraftFire(mobileitem*,Coords3D&,WorldStuff&);
	void	LaunchDingyChap(mobileitem*,WorldStuff&);
	void	LaunchBalloonFire(mobileitem*,WorldStuff&);
	void	LaunchFireLick(mobileitem*,Coords3D&,WorldStuff&);
	void	LaunchDeadBalloon(ShapeNum,Coords3D&,WorldStuff&);
	void	LaunchACTransient(mobileitem*,ShapeNum,WorldStuff&);
	void	LaunchACRicochet(mobileitem*,WorldStuff&);
	void	LaunchEngineStartup(mobileitem*,WorldStuff&,bool isPacket=false);
	void	LaunchEmergencyDudes(mobileitem*,Coords3D&,WorldStuff&);
	void	LaunchExplodePuff(mobileitem*,SLong,ShapeNum,SLong,WorldStuff&);
	void	LaunchBloke(ItemPtr,Coords3D&,bool,WorldStuff&);
	void	LaunchBlowCanopy(mobileitem*, WorldStuff&);
	void	LaunchTurbulance(mobileitem*,UByte,WorldStuff&);
	void	LaunchHitGrass(mobileitem*, const SLong&, WorldStuff&);





	TransientItemPtr	LaunchUnguidedMissile(mobileitem*,ShapeNum,SLong,AutoMoveCodeTypeSelect,Bool inheritanimdata=FALSE);
	TransientItemPtr	LaunchUnguidedMissile
								(	item* launcher,
									ShapeNum shape,
									SLong lifetime,
									AutoMoveCodeTypeSelect	movecode,
									Coords3D	&xyz,
									ANGLES		hdg, ANGLES		pitch,
									SLong		velx,SLong		vely,SLong		velz,
									SLong		vel,
									Nationality nat
									);
	TransientItemPtr	LaunchSuperLauncher
								(	item*,
									ShapeNum,
									SLong,
									AutoMoveCodeTypeSelect,
									Coords3D&,
									ANGLES, ANGLES,
									SLong, SLong, SLong,
									SLong,
									Nationality,
									SWord,SWord,SWord,SWord,SWord,
									WorldStuff&,
									Bool	isArmed = TRUE
									);

	void	ChooseMusic(AirStrucPtr	ac);
	void	KillLauncher(itemptr,ItemPtr,WorldStuff&,SByte	gindex=-1,Coords3D*	hitvector=NULL,Bool	airtoair=FALSE);
	void	DummyLandedEffect(AirStrucPtr,SLong,UByte atype);
	void	ExplodeAC(AirStrucPtr,ItemPtr,WorldStuff&,Bool setdamage=TRUE);
	void	KillLauncherComms(AirStrucPtr);
	void	ScanTrailListAndSave();
	void	RemoveTransientItemFromTrailList(TransientItemPtr);
	void	CleanUpTrailList();
	void	AddTransientItemToTrailList(TransientItemPtr);
	void	LaunchReplayTrail(Coords3D&,UByteP,UByteP);
	SLong	GetGroundLevel(ItemBase*);
	SLong	GetGroundLevel(ItemBase*,UByte&);
	Bool	WithinVisibleRange(Coords3D&,SLong);

	Bool	KillOldestTrail(ItemPtr);

	void	ClearWeaponChain(mobileitem*,ULong lastbullet=0, ULong wpIndex=0);

	void	PointBloke(mobileitem*,Coords3D&,bool);
	void	RaidEnd(ItemPtr);
	void	RaidAlert(ItemPtr);
	void	Enter3D();
	void	DoRaidEnd(UWord);
	void	DoRaidAlert(UWord);
	void	UpdateRaids();
	void	NewRaid(UWord,SLong raidendtime=12000);
	bool	ClearPath(Coords3D&,Coords3D&,Coords3D&,SLong);
	void	ControlDummyBloke(ItemPtr);
	void	BirdCentralControl(ItemPtr,ShapeNum,SLong,WorldStuff&);
	void	SetTotalAmmo(AirStrucPtr);
	void	ClearGunFlash(const ItemPtr);




private:
	TransientItemPtr	LaunchGuidedMissile(mobileitem*,itemptr,ShapeNum,SLong,AutoMoveCodeTypeSelect);
	TransientItemPtr	SimplifiedSpriteLaunch(Item*,ShapeNum,SLong,AutoMoveCodeTypeSelect);
	TransientItemPtr	RelativeSpriteLaunch(Item*,ShapeNum,ShapeNum,SLong,AutoMoveCodeTypeSelect);

	void	MissileHitSomething(itemptr,TransientItemPtr,WorldStuff&,SByte);

	void	ApplyVelocities(mobileitem* );
	void	ApplyVelocities_HdgPitch(mobileitem* );
	void	DoImpactGround(TransientItem*,Coords3D&,UByte,ShapeNum,animptr);
	void	EjectParachutist(mobileitem*,UWord&,UWord,WorldStuff&);
	inline	bool	CheckCommsValid(const ItemPtr);




};

extern TransObj Trans_Obj;

#endif
