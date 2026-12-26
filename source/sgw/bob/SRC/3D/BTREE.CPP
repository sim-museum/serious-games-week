/*
	 Battle of Britain
	 Copyright (C) 2000, 2001 Empire Interactive (Europe) Ltd,
	 677 High Road, North Finchley, London N12 0DA

	 Please see the document licence.doc for the full licence agreement

2. LICENCE
 2.1 	
 	Subject to the provisions of this Agreement we now grant to you the 
 	following rights in respect of the Source Code:
  2.1.1 
  	the non-exclusive right to Exploit  the Source Code and Executable 
  	Code on any medium; and 
  2.1.2 
  	the non-exclusive right to create and distribute Derivative Works.
 2.2 	
 	Subject to the provisions of this Agreement we now grant you the
	following rights in respect of the Object Code:
  2.2.1 
	the non-exclusive right to Exploit the Object Code on the same
	terms and conditions set out in clause 3, provided that any
	distribution is done so on the terms of this Agreement and is
	accompanied by the Source Code and Executable Code (as
	applicable).

3. GENERAL OBLIGATIONS
 3.1 
 	In consideration of the licence granted in clause 2.1 you now agree:
  3.1.1 
	that when you distribute the Source Code or Executable Code or
	any Derivative Works to Recipients you will also include the
	terms of this Agreement;
  3.1.2 
	that when you make the Source Code, Executable Code or any
	Derivative Works ("Materials") available to download, you will
	ensure that Recipients must accept the terms of this Agreement
	before being allowed to download such Materials;
  3.1.3 
	that by Exploiting the Source Code or Executable Code you may
	not impose any further restrictions on a Recipient's subsequent
	Exploitation of the Source Code or Executable Code other than
	those contained in the terms and conditions of this Agreement;
  3.1.4 
	not (and not to allow any third party) to profit or make any
	charge for the Source Code, or Executable Code, any
	Exploitation of the Source Code or Executable Code, or for any
	Derivative Works;
  3.1.5 
	not to place any restrictions on the operability of the Source 
	Code;
  3.1.6 
	to attach prominent notices to any Derivative Works stating
	that you have changed the Source Code or Executable Code and to
	include the details anddate of such change; and
  3.1.7 
  	not to Exploit the Source Code or Executable Code otherwise than
	as expressly permitted by  this Agreement.

questions about this file may be asked at bob@rowansoftware.com a
better place to ask is http://www.simhq.com/ or even :-
http://www.simhq.com/cgi-bin/boards/cgi-bin/forumdisplay.cgi?action=topics&forum=Battle+of+Britain&number=40&DaysPrune=20&LastLogin=
*/

	#include	"DOSDEFS.H"
	#include	"MYERROR.H"
	#include	"MYANGLES.H"
	#include	"WORLDINC.H"
	#include	"ANIMDATA.H"
	#include	"WORLD.H"
	#include	"3DDEFS.H"
	#include	"MATRIX.H"
	#include	"BTREE.H"
	#include	"3DCOM.H"
	#include	"3DCODE.H"
	#include	"LANDSCAP.H"
	#include	"POLYGON.H"
	#include	"FLYMODEL.H"
#include "MONOTXT.H"

btree::ObjectRec btree::objectRec;

btree::btree(SLong land_tree_size,SLong item_tree_size)
{

	hdgBuffet=
		pitchBuffet=
		rollBuffet=ANGLES_0Deg;

	item_list_size = 0;

	start_index = NULL;

	item_list_index =0;
}

btree::~btree()
{
	int	temp;

}

BaseObj3DPtr btree::Get3DArea(ObjectType objecttype)
{

	return NULL;
}

#ifndef NO_BTREE
void btree::insert_object(BaseObj3DPtr new_object)
{
}
#else
void btree::insert_object(BaseObj3DPtr new_object)
{
	drw_obj(new_object);
}
#endif

#ifndef NO_BTREE
void btree::insert_object2(BaseObj3DPtr new_object)
{
}
#else
void btree::insert_object2(BaseObj3DPtr new_object)
{
	drw_obj(new_object);
}
#endif

void btree::draw_object(CLib3D *lib3d,ViewPoint* vp)
{
	g_lpLib3d=lib3d;
	View_Point=vp;

	if(start_index != NULL)
	{
		recurse(start_index);	
	}
}

void btree::nz_draw_object(CLib3D *lib3d,ViewPoint* vp)
{
	g_lpLib3d=lib3d;
	View_Point=vp;

	if(start_index != NULL)
	{
		nz_recurse(start_index);	
	}

}

void btree::recurse(BaseObj3DPtr next_index)
{
}

void btree::nz_recurse(BaseObj3DPtr next_index)
{
}

BaseObj3DPtr btree::RecycleObj3D()
{

	return NULL;
}

void btree::drw_obj(BaseObj3DPtr this_obj3d)
{

}

static FPMATRIX fpmTimes4=
{
 	4.0, 0, 0,
	0, 4.0, 0,
	0, 0, 4.0
};

static FPMATRIX fpmTimes16=
{
 	16.0, 0, 0,
	0, 16.0, 0,
	0, 0, 16.0
};

void btree::drw_shadeoverride(BaseObj3DPtr this_obj3d)
{
	UByte saveR,saveG,saveB;
	UByte fR,fG,fB;
	SLong dummy;
	SHAPE.fSpecialShade=true;
	drw_static(this_obj3d);
	SHAPE.fSpecialShade=false;
}

void btree::drw_static(BaseObj3DPtr this_obj3d)
{
	FPMATRIX	objmat;
	Obj3DPtr	real_obj3d = (Obj3DPtr )this_obj3d;

	FPMATRIX_PTR	fpobj_matrix = &objmat;

	ShapeDescPtr sdp=SHAPESTUFF.GetShapePtr(real_obj3d->Shape);
	ScaleType st=SHAPESTUFF.GetShapeScale(sdp);

	if (st==SHP_1CM)
	{
		*fpobj_matrix=*Three_Dee.fpviewer_matrix;
	}
	else
	{
		if (st==SHP_4CM)	*fpobj_matrix=fpmTimes4;
		else				*fpobj_matrix=fpmTimes16;
		_matrix.multiply(fpobj_matrix,Three_Dee.fpviewer_matrix);
	}

	SHAPE.process_shape(g_lpLib3d,View_Point,real_obj3d,fpobj_matrix);
}

void btree::drw_cockpit(BaseObj3DPtr this_obj3d)
{
	FPMATRIX bmat;
	FPMATRIX omat;
	FPMATRIX _identity;
	FPMATRIX _scaledIdentity;
	FPMATRIX backupViewerMatrix;
	ClassPtr clstyp = Manual_Pilot.ControlledAC2->classtype;

	_identity.L11=
	_identity.L22=
	_identity.L33=1.;
	_identity.L12=
	_identity.L13=
	_identity.L21=
	_identity.L23=
	_identity.L31=
	_identity.L32=0.;
	_scaledIdentity=_identity;
	_scaledIdentity.L11=
	_scaledIdentity.L22=
	_scaledIdentity.L33=clstyp->cockscale;

	Obj3DPtr robj3d=(Obj3DPtr )this_obj3d;

	ShapeDescPtr sdp=SHAPESTUFF.GetShapePtr(robj3d->Shape);

	ScaleType st=SHAPESTUFF.GetShapeScale(sdp);

	ANGLES pitHdg,pitPitch,pitRoll;

	pitHdg=robj3d->AngH;
	pitPitch=robj3d->AngC;
	pitRoll=robj3d->AngR;

	bool fNoBuffet=(hdgBuffet==ANGLES_0Deg &&
					pitchBuffet==ANGLES_0Deg &&
					rollBuffet==ANGLES_0Deg)?true:false;

	if (!fNoBuffet)	_matrix.Generate2(hdgBuffet,pitchBuffet,rollBuffet,clstyp->cockscale,&bmat);
	else			bmat=_scaledIdentity;

	switch (st)
	{
		case SHP_1CM:
		_matrix.Generate2(pitHdg,pitPitch,pitRoll,1,&omat);
		_matrix.multiply(&bmat,&omat);
		_matrix.multiply(&bmat,Three_Dee.fpviewer_matrix);
		break;

		case SHP_4CM:
		_matrix.Generate2(pitHdg,pitPitch,pitRoll,4,&omat);
		_matrix.multiply(&bmat,&omat);
		_matrix.multiply(&bmat,Three_Dee.fpviewer_matrix);
		break;

		case SHP_16CM:
		_matrix.Generate2(pitHdg,pitPitch,pitRoll,16,&omat);
		_matrix.multiply(&bmat,&omat);
		_matrix.multiply(&bmat,Three_Dee.fpviewer_matrix);
		break;
	}

	FPMATRIX_PTR	submat = &SHAPE.subMatrix;
	if (!fNoBuffet)	_matrix.Generate2(hdgBuffet,pitchBuffet,rollBuffet,1,submat);
	else			SHAPE.subMatrix=_identity;
	_matrix.Generate2(pitHdg,pitPitch,pitRoll,4.0,&omat);
	_matrix.multiply(submat,&omat);
	_matrix.multiply(submat,Three_Dee.fpviewer_matrix);
	SHAPE.subMatrixP = &SHAPE.subMatrix;

	SHAPE.fPolyPitShade=true;
	SHAPE.process_shape(g_lpLib3d,View_Point,robj3d,&bmat);
	SHAPE.fPolyPitShade=false;

	SHAPE.TestInteractive((ShapeNum)robj3d->Shape,robj3d->AnimPtr);
}

void btree::SetHPRBuffet(ANGLES h,ANGLES p,ANGLES r)
{
	hdgBuffet=h;
	pitchBuffet=p;
	rollBuffet=r;
}

void btree::drw_mobile(BaseObj3DPtr this_obj3d)
{
	FPMATRIX omat;
	FPMATRIX copymat;

	Obj3DPtr robj3d=(Obj3DPtr )this_obj3d;

	bool	fOldState;

	ShapeDescPtr sdp=SHAPESTUFF.GetShapePtr(robj3d->Shape);

	ScaleType st=SHAPESTUFF.GetShapeScale(sdp);

	switch (st)
	{
		case SHP_1CM:
		_matrix.Generate2(robj3d->AngH,robj3d->AngC,robj3d->AngR,1,&omat);
		copymat = omat;
		_matrix.multiply(&omat,Three_Dee.fpviewer_matrix);
		break;

		case SHP_4CM:
		_matrix.Generate2(robj3d->AngH,robj3d->AngC,robj3d->AngR,4,&omat);
		copymat = omat;
		_matrix.multiply(&omat,Three_Dee.fpviewer_matrix);
		break;

		case SHP_16CM:
		_matrix.Generate2(robj3d->AngH,robj3d->AngC,robj3d->AngR,16,&omat);
		copymat = omat;
		_matrix.multiply(&omat,Three_Dee.fpviewer_matrix);
		break;
	}

	SHAPE.subMatrixP = &omat;
	SHAPE.process_shape(g_lpLib3d,View_Point,robj3d,&omat,FALSE,&copymat);

}

void btree::drw_shadow(BaseObj3DPtr this_obj3d)
{
	FPMATRIX omat,fmat;											

	Obj3DPtr robj3d=(Obj3DPtr )this_obj3d;
	rotitem*	itm = (rotitem*)robj3d->ItemPtr;
	ANGLES		relroll,relpitch;

	relpitch = itm->pitch - robj3d->AngC;
	relroll = itm->roll - robj3d->AngR;

	ShapeDescPtr sdp=SHAPESTUFF.GetShapePtr(robj3d->Shape);

	ScaleType st=SHAPESTUFF.GetShapeScale(sdp);

	_matrix.Generate2(	ANGLES_0Deg,
						relpitch,
						relroll,
						1,&omat);

	omat.L12=omat.L21=omat.L22=omat.L23=omat.L32=0.;

	switch (st)
	{
	case SHP_1CM:
	_matrix.Generate2(robj3d->AngH,robj3d->AngC,robj3d->AngR,1,&fmat);
	break;
	case SHP_4CM:
	_matrix.Generate2(robj3d->AngH,robj3d->AngC,robj3d->AngR,4,&fmat);
	break;
	case SHP_16CM:
	_matrix.Generate2(robj3d->AngH,robj3d->AngC,robj3d->AngR,16,&fmat);
	break;
	}

	_matrix.multiply(&omat,&fmat);
	_matrix.multiply(&omat,Three_Dee.fpviewer_matrix);

	SHAPE.subMatrixP = &omat;
	SHAPE.process_shape(g_lpLib3d,View_Point,robj3d,&omat);
}

void btree::Clear3DArea()
{
	int	temp;

	start_index = NULL;

	item_list_index =
		farobj =
		objcount = 0;
}

void btree::PreparePossMoveCycle()
{
}

void btree::drw_map(BaseObj3DPtr this_obj3d)
{
	FPMATRIX	objmat;
	Obj3DPtr	real_obj3d = (Obj3DPtr )this_obj3d;

	SWord	*src,*dst;
	int		j;

	FPMATRIX_PTR	fpobj_matrix = &objmat;

 	*fpobj_matrix=*Three_Dee.fpviewer_matrix;

	fpobj_matrix->L11 = 1;
	fpobj_matrix->L12 = 0;
	fpobj_matrix->L13 = 0;
	fpobj_matrix->L21 = 0;
	fpobj_matrix->L22 = 1;
	fpobj_matrix->L23 = 0;
	fpobj_matrix->L31 = 0;
	fpobj_matrix->L32 = 0;
	fpobj_matrix->L33 = 1;

	SHAPE.subMatrixP = fpobj_matrix;
	SHAPE.process_shape(g_lpLib3d,View_Point,real_obj3d,fpobj_matrix);
}

