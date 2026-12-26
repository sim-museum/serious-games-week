#ifndef	CTRL_Included
#define	CTRL_Included

enum CTRL_TYPE {
	CT_INACTIVE,
	CT_ROTATION,
	CT_AERODYNAMIC
};

class Ctrl
{
public:

	CTRL_TYPE Type;

	PMODEL pModel;

	int* pInput;
	SWord OldInput;

	FP Value;

	FP ControlScale1;
	FP ControlOffset1;

	FP ControlScale2;
	FP ControlOffset2;

	FP In1,In0,In2;
	FP Out1,Out0,Out2;

	PCURVE pDeltaClCurve;
	PCURVE pDeltaCdCurve;
	PCURVE pDeltaCmCurve;

	PSURFACE pBaseSurface;

	Ctrl (PSURFACE, CTRL_TYPE, SWord*, SWord, SWord, SWord, FP, FP, FP);
	Ctrl (PSURFACE, CTRL_TYPE, int*, SWord, SWord, SWord, FP, FP, FP);
	~Ctrl ();

	LINKEDLIST<Ctrl> List;

};
typedef class Ctrl CTRL, *PCTRL;

class NewCtrl
{
public:

	LINKEDLIST<NewCtrl> List;

	PSURFACE pSurface;
	PMAINPLANE pMainPlane;

	int* pInput;
	FP Scale_Pos;
	FP Scale_Neg;
	UWord Chord;

	FP factor;

	NewCtrl (PSURFACE psurf, int* input, UWord chord, FP scale_pos, FP scale_neg);
	NewCtrl (PMAINPLANE pmain, int* input, UWord chord, FP scale_pos, FP scale_neg);


	~NewCtrl ();

	void Process (FP&, FP&, Bool);

};
typedef class NewCtrl NEWCTRL, *PNEWCTRL;

#endif
