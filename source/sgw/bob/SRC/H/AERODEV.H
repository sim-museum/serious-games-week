#ifndef	AERODEV_Included
#define	AERODEV_Included

#define	DEFAULT_AERODEV 0


class AeroDevice
{

public:

	enum DT_TYPE {
		DT_VOID,
		DT_GEAR,
		DT_FLAPS,
		DT_SLATS,
		DT_SPEEDBRAKES,
		DT_DIVEBRAKES,
		DT_CANOPY,
	};

	enum CONTROL_TYPE {
		CT_KEYS,
		CT_AUTO
	};

	enum POWER_TYPE {
		PT_VOID,
		PT_MANUAL,
		PT_ELECTRIC,
		PT_HYDRAULIC,
		PT_PNEUMATIC
	};

	AirStrucPtr ControlledAC;
	PMODEL pModel;
	DT_TYPE Type;
	CONTROL_TYPE ControlType;
	POWER_TYPE PowerType;
	FP dCl, dCd, dCm, dAlpha;
	SWord Stages, Rate;
	KeyVal3D UpKey, DownKey;
	SWord BuffetVel;
	UByte	DeviceID;

	SWord Val;
	SWord Attractor;
	SWord OldAttractor;
	SWord ReqVal;
	Bool  Broken;


	AeroDevice (AirStrucPtr const controlledAC,
				PMODEL pmodel,
				DT_TYPE type,
				CONTROL_TYPE controltype,
				POWER_TYPE powertype,
				FP dcl,
				FP dcd,
				FP dcm,
				FP dalpha,
				SWord stages,
				SWord rate,
				KeyVal3D upkey,
				KeyVal3D downkey,
				SWord buffetvel,
				UByte* pAnimByte,
				SLong	minval=0,
				SLong	maxval=16384,
				SLong	Scale=0);

	~AeroDevice ();

	LINKEDLIST<AeroDevice> List;
	void Process ();
	void GearUp ();
	void GearDown ();

	void Action (AirStrucPtr const ControlledAC, CONTROL_TYPE,Bool sendpacket = TRUE);

} ;

typedef AeroDevice AERODEVICE, *PAERODEVICE;


#endif
