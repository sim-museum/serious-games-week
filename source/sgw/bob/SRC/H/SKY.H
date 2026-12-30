#ifndef	SKY_Included
#define	SKY_Included

#define	DEFAULT_SKY 0
#include "MODVEC.H"


class Gust
{
public:

	Bool ACTIVE;
	FCRD Vec;
	SWord Time;
	Gust ()
	{
		ACTIVE = FALSE;
		Time = 0;
	}

};
typedef class Gust GUST, *PGUST;

class Cloud
{
public:
	SLong AltBase;
	SLong AltTop;
	UByte Cover;
	void NullCloud();
	void SetCloud(SLong base, SLong top, UByte cover);
};
typedef class Cloud CLOUD, *PCLOUD;

#define MAXIMUM_CONTRAIL_DURATION 1000
class AtmosphereData
{
public:
	FP	TempVar;
	FP	Temp0;
	FP	Press0;
	FP  Density0;
	FP	wind0;
	FP	dir0;
	FP	windalt;
	FP	diralt;
	FCRD Wind0;
	FCRD WindAlt;
	SLong WindAltHeight;
	SWord MinDuration;
	SWord MaxDuration;
	FP MinMagnitude;
	FP MaxMagnitude;
	UWord Frequency;
	FP	ContrailBandCentre;
	FP	ContrailBandWidth;

	FP	Visibility;
	FP	Conditions;
	FP	CloudLayer;

	Cloud Layer[3];
	Cloud FluffyCloud;

	bool	MistInValley;

};
class	Curve;
typedef	 Curve CURVE, *PCURVE, **PPCURVE;

class Atmosphere:	public	AtmosphereData 
{
public:

	FP a;

	FP SeaLevelDensity;

	void Atmosphere::SetMissionConditions ();
	void Atmosphere::SetMissionTemp (SWord month);
	void Atmosphere::SetMissionPress (SWord month);
	void Atmosphere::SetMissionDensity();
	void Atmosphere::SetMissionClouds(	SLong base0 = -1, SLong top0 = -1, UByte cover0 = 0, 
										SLong base1 = -1, SLong top1 = -1, UByte cover1 = 0,
										SLong base2 = -1, SLong top2 = -1, UByte cover2 = 0,
										SLong baseF = -1, SLong topF = -1, UByte coverF = 0);

	void Atmosphere::SetMissionWind (SWord month);
	void Atmosphere::SetMissionDawnDusk (SWord Latitude, ULong Date, SLong& Dawn, SLong& Dusk);

	UByte Atmosphere::CloudLayerCover(Coords3D* pos);

	Bool Ambient (FP, FP&, FP&, FP&);
	Bool GetWindDirVel (SLong, SWord&, SLong&);
	Bool GetWind (AirStrucPtr const ControlledAC,FCRD&, FP);
	FP	 GetWind (SLong, SLong&, SLong&, SLong&);
	void GetWindDirVel (SLong, SWord&, FP&);

	void SetWind (FCRD&, FCRD&, FP);

	void SetGusts (SWord, SWord, FP, FP, UWord);

	Bool Contrails (AirStrucPtr, ULong&);

};
class Atmosphere;
typedef Atmosphere ATMOSPHERE, *PATMOSPHERE;


#endif

