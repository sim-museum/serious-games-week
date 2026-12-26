#ifndef	MODINT_Included
#define	MODINT_Included

#define	DEFAULT_MODINT 0


enum MODELANIMTYPE {
	MA_VOID,
	MA_CTRL,
	MA_SUSPENSION,
	MA_SURFACE,
	MA_GENERICFP,
	MA_AEROSURFACE
};

typedef class ModelAnim
{

public:

	MODELANIMTYPE Type;

	PCTRL pCtrl;
	PGEAR pGear;

	PMODEL pModel;

	ULong pOffset;
	SLong pSrcOffset;

	void* pAnim;
	void* pSrce;

	SLong Min, Zero, Max;

	SLong Scale;
	SLong ScaleUp;

	ModelAnim (AirStrucPtr const ControlledAC,MODELANIMTYPE, PMODEL, void*, void*, SLong minval=-32768,SLong maxval=32767,SLong scale=0,Bool AnimAC=TRUE);

	ModelAnim (AirStrucPtr const ControlledAC,MODELANIMTYPE, PGEAR, void*, ULong, ULong);

	~ModelAnim ();

	void ProcAnimCtrl ();
	void ProcAnimSuspension ();
	void ProcAnimSurface ();
	void ProcAnimGenericFP ();

	LINKEDLIST<ModelAnim> List;

} MODELANIM, *PMODELANIM;

#endif
