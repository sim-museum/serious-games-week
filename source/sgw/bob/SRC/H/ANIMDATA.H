#ifndef	ANIMDATA_Included
#define	ANIMDATA_Included

#define	DEFAULT_ANIMDATA 0

typedef	void	*detectrtnref;

const	int		MAX_WEAP_LAUNCHERS =	5;

enum	ItemState {ALIVE=0,DAMMAGED,DYING,DEAD};

enum	WarningLights {STALLON=1,PRESTALLON=2,BRAKEON=4,WBRAKEON=8};
enum	ToggleLights {FLAPSON=1,GEARON=2,WBREAKON=4,BREAKON=8};


class	MinAnimData
{
public:
	UByte		nolaunchers:3,
				IsBullied:1,
				itemstate:2,
				IsInvisible:1,
				repair:1;
};

class	GrpMinAnimData
{
public:
	UByte		nolaunchers:3,
				IsBullied:1,
				itemstate:2,
				IsInvisible:1,
				repair:1;
};

class	SunAnimData:public	MinAnimData							
{																
public:															
	Bool	wasdrawn;
	UByte	fader;
	UByte	frameno;
};																

class	ExplodeAnimData:public	MinAnimData						
{
public:
	SWord	frameno;
};

class	FireAnimData:public	MinAnimData							
{
public:
	SWord	frameno;
};

class	BalloonAnimData:public	MinAnimData	
{
public:
	UByte	frameno;
	ULong	animclock;
	UWord	morphframe;
};

class	BarageAnimData:public	MinAnimData						
{
public:
	SWord	countdown;
};

class	TroopAnimData:public	MinAnimData						
{
public:
	UByte	animframe;
	SLong	xpos, ypos, zpos;
	UByte	homing:1,						
			oncourse:1,
			skydiving:1,
			goodchute:1,
			haschute:1,
			hasfriend:1,
			nofriends:1;
	UByte	animpose;											
	UByte	looptog;											
	UByte	loopable;											
	UByte	newanimpose;										
	UByte	swapnow;											
	UWord	animtime;											
	UWord	animCtrl_prev:5,
			animCtrl_new:5,
			animCtrl_current:6;
	UByte	stripno;
	UByte	fireframeno;
	UWord	BITSOFFFLAGS;

};

class	DirectAnimData					
{
public:
	SWord		hdg,pitch;
};

class	WeapAnimData:public	DirectAnimData
{
public:
	UByte			launcherIndex:5,
					currGun:3;
	UByte			LauncherType;								
	UWord			LaunchTime;
	SWord			Stores,
					LoadedStores;
	UWord			target;
	UWord			stationshape:10,
					SubDamage:5,
					IsArmed:1;
	ULong			currLink;
};

class	MoveGunAnimData:public	MinAnimData
{
public:
	WeapAnimData	weaponlaunchers[1];							
};

class	TwoGunAnimData:public	MinAnimData						
{																
public:															
	WeapAnimData	weaponlaunchers[2];							
};

class	AircraftAnimData:public	MinAnimData						
{
public:
	WeapAnimData	weaponlaunchers[5];

	UByte			imagemapemblem;
	UByte			imagemapacid1;
	UByte			imagemapacid2;
	UByte			imagemapacid3;
	UByte			imagemapacid4;

	UByte			nokills;

	UByte			acaileronl,
					acaileronr,
					acelevator,								
					acrudder;

	UByte			acflaps,
					acbreak;
	UByte			acslats,
					accanopy;

	UByte			acleglowerl,
					acleglowerr,
					acleglowerf,
					acleglowerb;

	UByte			aclegsuspl,
					aclegsuspr,
					aclegsuspf,
					aclegsuspb;

	UByte			acbombbays;
	UByte			acwheell,
					acwheelr,
					acwheelb;

 	UWord			acrpm;
 	UWord			acrpm1;

	UByte			exhaustframe;
 	UByte			frameno;
	SWord			randvel;
	UByte			animtoggle;
	UByte			animtimer;
	UWord			timenotvis;

	UByte			aclightclock1;
	UByte			aclightclock2;
	UByte			lighttoggle:1,
					hassmoked:1,
					muzzleflash:1,
					rearshooting:1,
					enginestart:1,
					ejected:1,
					cannonflash:1,
					pad:1;

	UByte			currweapindex:6,
					hasdust:1,
					justlanded:1;

	UByte			gunshooting:1,
					cannonshooting:1,
					pad2:6;

	UByte			LEFTWINGOUT,
					LEFTWINGIN,
					RIGHTWINGOUT,
					RIGHTWINGIN,
					ENGINELEFT,
					ENGINERIGHT,
					TAIL,
					FINLEFT,
					FINRIGHT,
					FRONT,
					LEFTWHEEL,
					RIGHTWHEEL,
					FUELTANK,
					CANOPY,
					OTHER;
};

class	InteractiveAnimData
{
public:
	SWord	anim_x;
	SWord	anim_y;
	SWord	anim_z;
};

class	PolyPitAnimData:public	AircraftAnimData				
{
public:
	UByte	acclockhour;
	UByte	acclockmin;
	UByte	acclocksec;
	UByte	acairspeed;
	UByte	acairspeed100;
	UByte	acarthoriz;
	UByte	acclimb;
	UByte	acaltitude;
	UByte	acalt10;
	UByte	acalt100;
	UByte	acaltradio;
	UByte	acaltradio10;
	UByte	acdirection;
	UByte	acslip;
	UByte	acturn;
	UByte	acelevatortrim;
	UByte	acfuelcontent;
	UByte	acfuelpressure;
	UByte	acoilcontent;
	UByte	acoilpressure;
	UByte	acoiltemp;
	UByte	acradiatortemp;
	UByte	acradiatortemp2;
	UByte	acboost;
	UByte	acboost2;
	UByte	acenginespeed;
	UByte	acengine2speed;
	UByte	acproppitch01;
	UByte	acproppitch02;
	UByte	acproppitch11;
	UByte	acproppitch12;
	UByte	acvoltmeter;
	SWord	accompass;
	UByte	acpitch;
	UByte	acflapindicator;
	UByte	acgearindicator;
	UWord	acgunammoleft;							
	UWord	acprevammoleft;							
	UWord	accannonammoleft;
	UWord	acprevammoleft2;
	SWord	acgyrocompass;
	SWord	acgyrocompassflip;
	UWord	actotalammoleft;
	UByte	acunderflap;
	UByte	acundercarriage;
	UByte	acundercarriage2;



	UByte	i_control;
	UByte	i_rudder;
	UByte	i_flaps;
	UByte	i_divebrakes;
	UByte	i_undercarriage;
	UByte	i_elevator;
	UByte	i_arm;
	UByte	i_emergencyunder;
	UByte	i_throttle;
	UByte	i_throttle2;
	UByte	i_proppitch;
	UByte	i_proppitch2;
	UByte	i_magnetos;
	UByte	i_magnetos2;
	UByte	i_primer;
	UByte	i_primer2;
	UByte	i_fuelcock;
	UByte	i_fuelcock2;
	UByte	i_enginestarter;
	UByte	i_enginestarter2;
	UByte	i_boostcutout;
	UByte	i_landing;
	UByte	i_guncam;
	UByte	i_hoodcatch;
	UByte	i_fueltankselect;
	UByte	i_radio;

	UWord	canopyclock;
	UWord	canopydelta;

	UByte	lightfire;
	UByte	lightstall;
	UByte	lightguncamera;
	UByte	lightgunsight;

	UByte	fuelswitch:1,
			gunotherswitch:1,
			bombrocketswitch;

	UByte	acfuelwarning:1,
			acfuelwarning2:1,
			acfuelwarning3:1,
			acfuelwarning4:1,
			reargunnershooting:1;
	  
	UByte	reargunner;

	UByte	lastweapindex;

	ULong	detailmask;

	SWord	prevammo[5];

	InteractiveAnimData	moveablelist[8];
};

class	LauncherAnimData:public	MinAnimData
{
public:
	UByte	ammoleft;
	UByte	pad;
	UByte	LEFTWINGOUT,
			LEFTWINGIN,
			RIGHTWINGOUT,
			RIGHTWINGIN,
			OTHER;
};

class	WindsocAnimData:public	MinAnimData
{
public:
	UByte	frameno;
	UByte	fadedepth;
	UByte	pad;
	ULong	animclock;
	UWord	morphframe;
};

class	CloneAnimData:public	MinAnimData
{
public:
	UWord	shapename:10,
			weapindex:3,
			weapindex2:3;
	UByte	lnchtype;
	UByte	delay;
	ULong	originitm;
};

class	FlareAnimData:public	MinAnimData
{
public:
	UByte	colstep;
	UByte	depth;
};

class	ParachuteAnimData:public	MinAnimData
{
public:
	UByte	fireframeno;
	ULong	animclock;
	UWord	frameno;
	UByte	SHAGGED;
	UByte	OTHER;
};

class	ThugAnimData:public	MinAnimData
{
public:
	UWord	prevcount:15,
			disableprev:1;
	UWord	nextcount:15,
			disablenext:1;
	UWord	panimoff;
	UWord	nanimoff;
	SLong	pXPos;
	SLong	pYPos;
	SLong	pZPos;
	SLong	nXPos;
	SLong	nYPos;
	SLong	nZPos;
};

class	MissileAnimData:public	MinAnimData
{
public:
	UByte	frameno;
	UByte	hitstrength;
	UByte	novirtualguns;
	ULong	lastmissile;
	UWord	target;
	UByte	wpIndex;
	UByte	pad;
};

class	DebrisAnimData:public	MinAnimData						
{
public:
	UByte	frameno;
};

class	SmokeTrailAnimData:public	MinAnimData
{
public:
	WeapAnimData	weaponlaunchers[1];
	ULong			thelist;
	UWord			nopoints;					
 	ULong			lifetime;									
	ULong			currTime;										
	UWord			SmkDescIndex:8,
					isDegraded:8;
};

class	BlokesAnimData:public	MinAnimData
{
public:
	UByte	beenlaunched:1,
			animtype:7;
	UWord	timer;
	UWord	nearestuid;
};

class	TrainAnimData:public	MinAnimData						
{
public:
	WeapAnimData	weaponlaunchers[1];
};


class	SimpleAircraftAnimData:public	MinAnimData						
{
public:
	WeapAnimData	weaponlaunchers[1];

 	UWord			acrpm;

	UByte			bombbaysopen:1,								
					hassmoked:1,								
					bombsdropped:1,
					station1dead:1,
					station2dead:1,
					station3dead:1,
					station4dead:1,
					DUMMYBIT:1;

	UByte			LEFTWINGOUT,
					LEFTWINGIN,
					RIGHTWINGOUT,
					RIGHTWINGIN,
					ENGINELEFT,
					ENGINERIGHT,
					OTHER;
};

class	BirdLauncherAnimData:public	MinAnimData						
{
public:
	UByte	isPregnant;
	UWord	countdown;
	SWord	theShape;
};

class	FingerAnimData
{
public:
	SWord	velx;
	SWord	vely;
	SWord	velz;
	SLong	wx;
	SLong	wy;
	SLong	wz;
	SLong	wx2;
	SLong	wy2;
	SLong	wz2;
};

class	BlastAnimData:public MinAnimData
{
public:
	UByte			nofingers;
	FingerAnimData	fingerlist[8];
	SWord			timer;
	SLong			timedrawn;
	SWord			maxradius;
	UByte			frameno;
	UByte			pad;
};






#endif
