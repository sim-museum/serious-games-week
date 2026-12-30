#include "AERODEV.H"

#ifndef	GEAR_Included
#define	GEAR_Included

#define	DEFAULT_GEAR 0

enum UC_STATUS {
	OFFGROUND,
	TOUCHING,
	BOTTOMEDOUT,
	ALLBOTTOMEDOUT,
	CRASHED,
	UNDEFINED
};

enum GEAR_IDENT {
	NOSE,
	TAIL,
	PORT,
	STBD
};

class Gear {

public:

	GEAR_IDENT Ident;

	PMODEL pModel;
	PAERODEVICE pDevice;

	FP CStiffness;
	FP CDamping;

	FP RollRes;
	FP CFriction;
	FP CBrake;

	FCRD pos0;
	FCRD pos1;
	FP LegLength;
	FCRD LegVec;

	FCRD GroundForce;
	FCRD LegForce;
	FCRD TyreForce;

	FP LegPos;
	FP OldLegPos;
	FCRD WheelPos;

	FP IntL;


	Bool Touched;

	void SetDimensions (FP, FP, FP, FP, FP, FP);
	void SetSuspension (FP, FP);
	void SetTyres (FP, FP, FP);
	void SetGearDevice(AeroDevice::DT_TYPE, KeyVal3D);

	Bool CalcIntL (UByte*);
	void CalcIntPos ();


	void CalcLegForce_Reaction(AirStrucPtr const ControlledAC, UByte* Texture);
	void Gear::CalcTyreSideForce (AirStrucPtr const ControlledAC, FP TotalReaction, FP forcex, UByte Texture);
	Gear (PMODEL, GEAR_IDENT);
	~Gear ();

	LINKEDLIST<Gear> List;

};
class Gear;
typedef class Gear  GEAR, *PGEAR, **PPGEAR;

#endif

