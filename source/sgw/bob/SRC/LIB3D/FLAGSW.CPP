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

inline ULong Lib3D::InlineGenGuardBandClipCode( const SVertex* pV, const D3DVALUE sz, const ULong prevFlags )
{
	ULong retVal;
	switch ( prevFlags )
	{
		case 0:		retVal = 0;
		case 1:		retVal = GenGuardBandClipCode( pV, sz, 1 ); break;
		case 2:		retVal = GenGuardBandClipCode( pV, sz, 2 ); break;
		case 3:		retVal = GenGuardBandClipCode( pV, sz, 3 ); break;
		case 4:		retVal = GenGuardBandClipCode( pV, sz, 4 ); break;
		case 5:		retVal = GenGuardBandClipCode( pV, sz, 5 ); break;
		case 6:		retVal = GenGuardBandClipCode( pV, sz, 6 ); break;
		case 7:		retVal = GenGuardBandClipCode( pV, sz, 7 ); break;
		case 8:		retVal = GenGuardBandClipCode( pV, sz, 8 ); break;
		case 9:		retVal = GenGuardBandClipCode( pV, sz, 9 ); break;
		case 10:	retVal = GenGuardBandClipCode( pV, sz, 10 ); break;
		case 11:	retVal = GenGuardBandClipCode( pV, sz, 11 ); break;
		case 12:	retVal = GenGuardBandClipCode( pV, sz, 12 ); break;
		case 13:	retVal = GenGuardBandClipCode( pV, sz, 13 ); break;
		case 14:	retVal = GenGuardBandClipCode( pV, sz, 14 ); break;
		case 15:	retVal = GenGuardBandClipCode( pV, sz, 15 ); break;
		NODEFAULT;
	}
	return retVal;
}

inline void Lib3D::InlineSetCurrentMaterial(const HMATERIAL& mat, const ULong flags)
{
	switch( flags )			   
	{
		case 0: SetCurrentMaterial( mat, 0 ); break;
		case 1: SetCurrentMaterial( mat, 1 ); break;
		case 2: SetCurrentMaterial( mat, 2 ); break;
		case 3: SetCurrentMaterial( mat, 3 ); break;
		case 4: SetCurrentMaterial( mat, 4 ); break;
		case 5: SetCurrentMaterial( mat, 5 ); break;
		case 6: SetCurrentMaterial( mat, 6 ); break;
		case 7: SetCurrentMaterial( mat, 7 ); break;
		case 8: SetCurrentMaterial( mat, 8 ); break;
		case 9: SetCurrentMaterial( mat, 9 ); break;
		case 10: SetCurrentMaterial( mat, 10 ); break;
		case 11: SetCurrentMaterial( mat, 11 ); break;
		case 12: SetCurrentMaterial( mat, 12 ); break;
		case 13: SetCurrentMaterial( mat, 13 ); break;
		case 14: SetCurrentMaterial( mat, 14 ); break;
		case 15: SetCurrentMaterial( mat, 15 ); break;
		case 16: SetCurrentMaterial( mat, 16 ); break;
		case 17: SetCurrentMaterial( mat, 17 ); break;
		case 18: SetCurrentMaterial( mat, 18 ); break;
		case 19: SetCurrentMaterial( mat, 19 ); break;
		case 20: SetCurrentMaterial( mat, 20 ); break;
		case 21: SetCurrentMaterial( mat, 21 ); break;
		case 22: SetCurrentMaterial( mat, 22 ); break;
		case 23: SetCurrentMaterial( mat, 23 ); break;
		case 24: SetCurrentMaterial( mat, 24 ); break;
		case 25: SetCurrentMaterial( mat, 25 ); break;
		case 26: SetCurrentMaterial( mat, 26 ); break;
		case 27: SetCurrentMaterial( mat, 27 ); break;
		case 28: SetCurrentMaterial( mat, 28 ); break;
		case 29: SetCurrentMaterial( mat, 29 ); break;
		case 30: SetCurrentMaterial( mat, 30 ); break;
		case 31: SetCurrentMaterial( mat, 31 ); break;
		case 32: SetCurrentMaterial( mat, 32 ); break;
		case 33: SetCurrentMaterial( mat, 33 ); break;
		case 34: SetCurrentMaterial( mat, 34 ); break;
		case 35: SetCurrentMaterial( mat, 35 ); break;
		case 36: SetCurrentMaterial( mat, 36 ); break;
		case 37: SetCurrentMaterial( mat, 37 ); break;
		case 38: SetCurrentMaterial( mat, 38 ); break;
		case 39: SetCurrentMaterial( mat, 39 ); break;
		case 40: SetCurrentMaterial( mat, 40 ); break;
		case 41: SetCurrentMaterial( mat, 41 ); break;
		case 42: SetCurrentMaterial( mat, 42 ); break;
		case 43: SetCurrentMaterial( mat, 43 ); break;
		case 44: SetCurrentMaterial( mat, 44 ); break;
		case 45: SetCurrentMaterial( mat, 45 ); break;
		case 46: SetCurrentMaterial( mat, 46 ); break;
		case 47: SetCurrentMaterial( mat, 47 ); break;
		case 48: SetCurrentMaterial( mat, 48 ); break;
		case 49: SetCurrentMaterial( mat, 49 ); break;
		case 50: SetCurrentMaterial( mat, 50 ); break;
		case 51: SetCurrentMaterial( mat, 51 ); break;
		case 52: SetCurrentMaterial( mat, 52 ); break;
		case 53: SetCurrentMaterial( mat, 53 ); break;
		case 54: SetCurrentMaterial( mat, 54 ); break;
		case 55: SetCurrentMaterial( mat, 55 ); break;
		case 56: SetCurrentMaterial( mat, 56 ); break;
		case 57: SetCurrentMaterial( mat, 57 ); break;
		case 58: SetCurrentMaterial( mat, 58 ); break;
		case 59: SetCurrentMaterial( mat, 59 ); break;
		case 60: SetCurrentMaterial( mat, 60 ); break;
		case 61: SetCurrentMaterial( mat, 61 ); break;
		case 62: SetCurrentMaterial( mat, 62 ); break;
		case 63: SetCurrentMaterial( mat, 63 ); break;
		NODEFAULT;
	}
}
inline void Lib3D::InlineVertexTransform( SVertex* sVertex, const ULong flags, const LIGHTFLAG curLF )
{
	switch( flags )			   
	{
		case 0: TransformVertexAsRequired( sVertex, 0, curLF ); break;
		case 1: TransformVertexAsRequired( sVertex, 1, curLF ); break;
		case 2: TransformVertexAsRequired( sVertex, 2, curLF ); break;
		case 3: TransformVertexAsRequired( sVertex, 3, curLF ); break;
		case 4: TransformVertexAsRequired( sVertex, 4, curLF ); break;
		case 5: TransformVertexAsRequired( sVertex, 5, curLF ); break;
		case 6: TransformVertexAsRequired( sVertex, 6, curLF ); break;
		case 7: TransformVertexAsRequired( sVertex, 7, curLF ); break;
		case 8: TransformVertexAsRequired( sVertex, 8, curLF ); break;
		case 9: TransformVertexAsRequired( sVertex, 9, curLF ); break;
		case 10: TransformVertexAsRequired( sVertex, 10, curLF ); break;
		case 11: TransformVertexAsRequired( sVertex, 11, curLF ); break;
		case 12: TransformVertexAsRequired( sVertex, 12, curLF ); break;
		case 13: TransformVertexAsRequired( sVertex, 13, curLF ); break;
		case 14: TransformVertexAsRequired( sVertex, 14, curLF ); break;
		case 15: TransformVertexAsRequired( sVertex, 15, curLF ); break;
		case 16: TransformVertexAsRequired( sVertex, 16, curLF ); break;
		case 17: TransformVertexAsRequired( sVertex, 17, curLF ); break;
		case 18: TransformVertexAsRequired( sVertex, 18, curLF ); break;
		case 19: TransformVertexAsRequired( sVertex, 19, curLF ); break;
		case 20: TransformVertexAsRequired( sVertex, 20, curLF ); break;
		case 21: TransformVertexAsRequired( sVertex, 21, curLF ); break;
		case 22: TransformVertexAsRequired( sVertex, 22, curLF ); break;
		case 23: TransformVertexAsRequired( sVertex, 23, curLF ); break;
		case 24: TransformVertexAsRequired( sVertex, 24, curLF ); break;
		case 25: TransformVertexAsRequired( sVertex, 25, curLF ); break;
		case 26: TransformVertexAsRequired( sVertex, 26, curLF ); break;
		case 27: TransformVertexAsRequired( sVertex, 27, curLF ); break;
		case 28: TransformVertexAsRequired( sVertex, 28, curLF ); break;
		case 29: TransformVertexAsRequired( sVertex, 29, curLF ); break;
		case 30: TransformVertexAsRequired( sVertex, 30, curLF ); break;
		case 31: TransformVertexAsRequired( sVertex, 31, curLF ); break;
		case 32: TransformVertexAsRequired( sVertex, 32, curLF ); break;
		case 33: TransformVertexAsRequired( sVertex, 33, curLF ); break;
		case 34: TransformVertexAsRequired( sVertex, 34, curLF ); break;
		case 35: TransformVertexAsRequired( sVertex, 35, curLF ); break;
		case 36: TransformVertexAsRequired( sVertex, 36, curLF ); break;
		case 37: TransformVertexAsRequired( sVertex, 37, curLF ); break;
		case 38: TransformVertexAsRequired( sVertex, 38, curLF ); break;
		case 39: TransformVertexAsRequired( sVertex, 39, curLF ); break;
		case 40: TransformVertexAsRequired( sVertex, 40, curLF ); break;
		case 41: TransformVertexAsRequired( sVertex, 41, curLF ); break;
		case 42: TransformVertexAsRequired( sVertex, 42, curLF ); break;
		case 43: TransformVertexAsRequired( sVertex, 43, curLF ); break;
		case 44: TransformVertexAsRequired( sVertex, 44, curLF ); break;
		case 45: TransformVertexAsRequired( sVertex, 45, curLF ); break;
		case 46: TransformVertexAsRequired( sVertex, 46, curLF ); break;
		case 47: TransformVertexAsRequired( sVertex, 47, curLF ); break;
		case 48: TransformVertexAsRequired( sVertex, 48, curLF ); break;
		case 49: TransformVertexAsRequired( sVertex, 49, curLF ); break;
		case 50: TransformVertexAsRequired( sVertex, 50, curLF ); break;
		case 51: TransformVertexAsRequired( sVertex, 51, curLF ); break;
		case 52: TransformVertexAsRequired( sVertex, 52, curLF ); break;
		case 53: TransformVertexAsRequired( sVertex, 53, curLF ); break;
		case 54: TransformVertexAsRequired( sVertex, 54, curLF ); break;
		case 55: TransformVertexAsRequired( sVertex, 55, curLF ); break;
		case 56: TransformVertexAsRequired( sVertex, 56, curLF ); break;
		case 57: TransformVertexAsRequired( sVertex, 57, curLF ); break;
		case 58: TransformVertexAsRequired( sVertex, 58, curLF ); break;
		case 59: TransformVertexAsRequired( sVertex, 59, curLF ); break;
		case 60: TransformVertexAsRequired( sVertex, 60, curLF ); break;
		case 61: TransformVertexAsRequired( sVertex, 61, curLF ); break;
		case 62: TransformVertexAsRequired( sVertex, 62, curLF ); break;
		case 63: TransformVertexAsRequired( sVertex, 63, curLF ); break;
		case 64: TransformVertexAsRequired( sVertex, 64, curLF ); break;
		case 65: TransformVertexAsRequired( sVertex, 65, curLF ); break;
		case 66: TransformVertexAsRequired( sVertex, 66, curLF ); break;
		case 67: TransformVertexAsRequired( sVertex, 67, curLF ); break;
		case 68: TransformVertexAsRequired( sVertex, 68, curLF ); break;
		case 69: TransformVertexAsRequired( sVertex, 69, curLF ); break;
		case 70: TransformVertexAsRequired( sVertex, 70, curLF ); break;
		case 71: TransformVertexAsRequired( sVertex, 71, curLF ); break;
		case 72: TransformVertexAsRequired( sVertex, 72, curLF ); break;
		case 73: TransformVertexAsRequired( sVertex, 73, curLF ); break;
		case 74: TransformVertexAsRequired( sVertex, 74, curLF ); break;
		case 75: TransformVertexAsRequired( sVertex, 75, curLF ); break;
		case 76: TransformVertexAsRequired( sVertex, 76, curLF ); break;
		case 77: TransformVertexAsRequired( sVertex, 77, curLF ); break;
		case 78: TransformVertexAsRequired( sVertex, 78, curLF ); break;
		case 79: TransformVertexAsRequired( sVertex, 79, curLF ); break;
		case 80: TransformVertexAsRequired( sVertex, 80, curLF ); break;
		case 81: TransformVertexAsRequired( sVertex, 81, curLF ); break;
		case 82: TransformVertexAsRequired( sVertex, 82, curLF ); break;
		case 83: TransformVertexAsRequired( sVertex, 83, curLF ); break;
		case 84: TransformVertexAsRequired( sVertex, 84, curLF ); break;
		case 85: TransformVertexAsRequired( sVertex, 85, curLF ); break;
		case 86: TransformVertexAsRequired( sVertex, 86, curLF ); break;
		case 87: TransformVertexAsRequired( sVertex, 87, curLF ); break;
		case 88: TransformVertexAsRequired( sVertex, 88, curLF ); break;
		case 89: TransformVertexAsRequired( sVertex, 89, curLF ); break;
		case 90: TransformVertexAsRequired( sVertex, 90, curLF ); break;
		case 91: TransformVertexAsRequired( sVertex, 91, curLF ); break;
		case 92: TransformVertexAsRequired( sVertex, 92, curLF ); break;
		case 93: TransformVertexAsRequired( sVertex, 93, curLF ); break;
		case 94: TransformVertexAsRequired( sVertex, 94, curLF ); break;
		case 95: TransformVertexAsRequired( sVertex, 95, curLF ); break;
		case 96: TransformVertexAsRequired( sVertex, 96, curLF ); break;
		case 97: TransformVertexAsRequired( sVertex, 97, curLF ); break;
		case 98: TransformVertexAsRequired( sVertex, 98, curLF ); break;
		case 99: TransformVertexAsRequired( sVertex, 99, curLF ); break;
		case 100: TransformVertexAsRequired( sVertex, 100, curLF ); break;
		case 101: TransformVertexAsRequired( sVertex, 101, curLF ); break;
		case 102: TransformVertexAsRequired( sVertex, 102, curLF ); break;
		case 103: TransformVertexAsRequired( sVertex, 103, curLF ); break;
		case 104: TransformVertexAsRequired( sVertex, 104, curLF ); break;
		case 105: TransformVertexAsRequired( sVertex, 105, curLF ); break;
		case 106: TransformVertexAsRequired( sVertex, 106, curLF ); break;
		case 107: TransformVertexAsRequired( sVertex, 107, curLF ); break;
		case 108: TransformVertexAsRequired( sVertex, 108, curLF ); break;
		case 109: TransformVertexAsRequired( sVertex, 109, curLF ); break;
		case 110: TransformVertexAsRequired( sVertex, 110, curLF ); break;
		case 111: TransformVertexAsRequired( sVertex, 111, curLF ); break;
		case 112: TransformVertexAsRequired( sVertex, 112, curLF ); break;
		case 113: TransformVertexAsRequired( sVertex, 113, curLF ); break;
		case 114: TransformVertexAsRequired( sVertex, 114, curLF ); break;
		case 115: TransformVertexAsRequired( sVertex, 115, curLF ); break;
		case 116: TransformVertexAsRequired( sVertex, 116, curLF ); break;
		case 117: TransformVertexAsRequired( sVertex, 117, curLF ); break;
		case 118: TransformVertexAsRequired( sVertex, 118, curLF ); break;
		case 119: TransformVertexAsRequired( sVertex, 119, curLF ); break;
		case 120: TransformVertexAsRequired( sVertex, 120, curLF ); break;
		case 121: TransformVertexAsRequired( sVertex, 121, curLF ); break;
		case 122: TransformVertexAsRequired( sVertex, 122, curLF ); break;
		case 123: TransformVertexAsRequired( sVertex, 123, curLF ); break;
		case 124: TransformVertexAsRequired( sVertex, 124, curLF ); break;
		case 125: TransformVertexAsRequired( sVertex, 125, curLF ); break;
		case 126: TransformVertexAsRequired( sVertex, 126, curLF ); break;
		case 127: TransformVertexAsRequired( sVertex, 127, curLF ); break;
		case 128: TransformVertexAsRequired( sVertex, 128, curLF ); break;
		case 129: TransformVertexAsRequired( sVertex, 129, curLF ); break;
		case 130: TransformVertexAsRequired( sVertex, 130, curLF ); break;
		case 131: TransformVertexAsRequired( sVertex, 131, curLF ); break;
		case 132: TransformVertexAsRequired( sVertex, 132, curLF ); break;
		case 133: TransformVertexAsRequired( sVertex, 133, curLF ); break;
		case 134: TransformVertexAsRequired( sVertex, 134, curLF ); break;
		case 135: TransformVertexAsRequired( sVertex, 135, curLF ); break;
		case 136: TransformVertexAsRequired( sVertex, 136, curLF ); break;
		case 137: TransformVertexAsRequired( sVertex, 137, curLF ); break;
		case 138: TransformVertexAsRequired( sVertex, 138, curLF ); break;
		case 139: TransformVertexAsRequired( sVertex, 139, curLF ); break;
		case 140: TransformVertexAsRequired( sVertex, 140, curLF ); break;
		case 141: TransformVertexAsRequired( sVertex, 141, curLF ); break;
		case 142: TransformVertexAsRequired( sVertex, 142, curLF ); break;
		case 143: TransformVertexAsRequired( sVertex, 143, curLF ); break;
		case 144: TransformVertexAsRequired( sVertex, 144, curLF ); break;
		case 145: TransformVertexAsRequired( sVertex, 145, curLF ); break;
		case 146: TransformVertexAsRequired( sVertex, 146, curLF ); break;
		case 147: TransformVertexAsRequired( sVertex, 147, curLF ); break;
		case 148: TransformVertexAsRequired( sVertex, 148, curLF ); break;
		case 149: TransformVertexAsRequired( sVertex, 149, curLF ); break;
		case 150: TransformVertexAsRequired( sVertex, 150, curLF ); break;
		case 151: TransformVertexAsRequired( sVertex, 151, curLF ); break;
		case 152: TransformVertexAsRequired( sVertex, 152, curLF ); break;
		case 153: TransformVertexAsRequired( sVertex, 153, curLF ); break;
		case 154: TransformVertexAsRequired( sVertex, 154, curLF ); break;
		case 155: TransformVertexAsRequired( sVertex, 155, curLF ); break;
		case 156: TransformVertexAsRequired( sVertex, 156, curLF ); break;
		case 157: TransformVertexAsRequired( sVertex, 157, curLF ); break;
		case 158: TransformVertexAsRequired( sVertex, 158, curLF ); break;
		case 159: TransformVertexAsRequired( sVertex, 159, curLF ); break;
		case 160: TransformVertexAsRequired( sVertex, 160, curLF ); break;
		case 161: TransformVertexAsRequired( sVertex, 161, curLF ); break;
		case 162: TransformVertexAsRequired( sVertex, 162, curLF ); break;
		case 163: TransformVertexAsRequired( sVertex, 163, curLF ); break;
		case 164: TransformVertexAsRequired( sVertex, 164, curLF ); break;
		case 165: TransformVertexAsRequired( sVertex, 165, curLF ); break;
		case 166: TransformVertexAsRequired( sVertex, 166, curLF ); break;
		case 167: TransformVertexAsRequired( sVertex, 167, curLF ); break;
		case 168: TransformVertexAsRequired( sVertex, 168, curLF ); break;
		case 169: TransformVertexAsRequired( sVertex, 169, curLF ); break;
		case 170: TransformVertexAsRequired( sVertex, 170, curLF ); break;
		case 171: TransformVertexAsRequired( sVertex, 171, curLF ); break;
		case 172: TransformVertexAsRequired( sVertex, 172, curLF ); break;
		case 173: TransformVertexAsRequired( sVertex, 173, curLF ); break;
		case 174: TransformVertexAsRequired( sVertex, 174, curLF ); break;
		case 175: TransformVertexAsRequired( sVertex, 175, curLF ); break;
		case 176: TransformVertexAsRequired( sVertex, 176, curLF ); break;
		case 177: TransformVertexAsRequired( sVertex, 177, curLF ); break;
		case 178: TransformVertexAsRequired( sVertex, 178, curLF ); break;
		case 179: TransformVertexAsRequired( sVertex, 179, curLF ); break;
		case 180: TransformVertexAsRequired( sVertex, 180, curLF ); break;
		case 181: TransformVertexAsRequired( sVertex, 181, curLF ); break;
		case 182: TransformVertexAsRequired( sVertex, 182, curLF ); break;
		case 183: TransformVertexAsRequired( sVertex, 183, curLF ); break;
		case 184: TransformVertexAsRequired( sVertex, 184, curLF ); break;
		case 185: TransformVertexAsRequired( sVertex, 185, curLF ); break;
		case 186: TransformVertexAsRequired( sVertex, 186, curLF ); break;
		case 187: TransformVertexAsRequired( sVertex, 187, curLF ); break;
		case 188: TransformVertexAsRequired( sVertex, 188, curLF ); break;
		case 189: TransformVertexAsRequired( sVertex, 189, curLF ); break;
		case 190: TransformVertexAsRequired( sVertex, 190, curLF ); break;
		case 191: TransformVertexAsRequired( sVertex, 191, curLF ); break;
		case 192: TransformVertexAsRequired( sVertex, 192, curLF ); break;
		case 193: TransformVertexAsRequired( sVertex, 193, curLF ); break;
		case 194: TransformVertexAsRequired( sVertex, 194, curLF ); break;
		case 195: TransformVertexAsRequired( sVertex, 195, curLF ); break;
		case 196: TransformVertexAsRequired( sVertex, 196, curLF ); break;
		case 197: TransformVertexAsRequired( sVertex, 197, curLF ); break;
		case 198: TransformVertexAsRequired( sVertex, 198, curLF ); break;
		case 199: TransformVertexAsRequired( sVertex, 199, curLF ); break;
		case 200: TransformVertexAsRequired( sVertex, 200, curLF ); break;
		case 201: TransformVertexAsRequired( sVertex, 201, curLF ); break;
		case 202: TransformVertexAsRequired( sVertex, 202, curLF ); break;
		case 203: TransformVertexAsRequired( sVertex, 203, curLF ); break;
		case 204: TransformVertexAsRequired( sVertex, 204, curLF ); break;
		case 205: TransformVertexAsRequired( sVertex, 205, curLF ); break;
		case 206: TransformVertexAsRequired( sVertex, 206, curLF ); break;
		case 207: TransformVertexAsRequired( sVertex, 207, curLF ); break;
		case 208: TransformVertexAsRequired( sVertex, 208, curLF ); break;
		case 209: TransformVertexAsRequired( sVertex, 209, curLF ); break;
		case 210: TransformVertexAsRequired( sVertex, 210, curLF ); break;
		case 211: TransformVertexAsRequired( sVertex, 211, curLF ); break;
		case 212: TransformVertexAsRequired( sVertex, 212, curLF ); break;
		case 213: TransformVertexAsRequired( sVertex, 213, curLF ); break;
		case 214: TransformVertexAsRequired( sVertex, 214, curLF ); break;
		case 215: TransformVertexAsRequired( sVertex, 215, curLF ); break;
		case 216: TransformVertexAsRequired( sVertex, 216, curLF ); break;
		case 217: TransformVertexAsRequired( sVertex, 217, curLF ); break;
		case 218: TransformVertexAsRequired( sVertex, 218, curLF ); break;
		case 219: TransformVertexAsRequired( sVertex, 219, curLF ); break;
		case 220: TransformVertexAsRequired( sVertex, 220, curLF ); break;
		case 221: TransformVertexAsRequired( sVertex, 221, curLF ); break;
		case 222: TransformVertexAsRequired( sVertex, 222, curLF ); break;
		case 223: TransformVertexAsRequired( sVertex, 223, curLF ); break;
		case 224: TransformVertexAsRequired( sVertex, 224, curLF ); break;
		case 225: TransformVertexAsRequired( sVertex, 225, curLF ); break;
		case 226: TransformVertexAsRequired( sVertex, 226, curLF ); break;
		case 227: TransformVertexAsRequired( sVertex, 227, curLF ); break;
		case 228: TransformVertexAsRequired( sVertex, 228, curLF ); break;
		case 229: TransformVertexAsRequired( sVertex, 229, curLF ); break;
		case 230: TransformVertexAsRequired( sVertex, 230, curLF ); break;
		case 231: TransformVertexAsRequired( sVertex, 231, curLF ); break;
		case 232: TransformVertexAsRequired( sVertex, 232, curLF ); break;
		case 233: TransformVertexAsRequired( sVertex, 233, curLF ); break;
		case 234: TransformVertexAsRequired( sVertex, 234, curLF ); break;
		case 235: TransformVertexAsRequired( sVertex, 235, curLF ); break;
		case 236: TransformVertexAsRequired( sVertex, 236, curLF ); break;
		case 237: TransformVertexAsRequired( sVertex, 237, curLF ); break;
		case 238: TransformVertexAsRequired( sVertex, 238, curLF ); break;
		case 239: TransformVertexAsRequired( sVertex, 239, curLF ); break;
		case 240: TransformVertexAsRequired( sVertex, 240, curLF ); break;
		case 241: TransformVertexAsRequired( sVertex, 241, curLF ); break;
		case 242: TransformVertexAsRequired( sVertex, 242, curLF ); break;
		case 243: TransformVertexAsRequired( sVertex, 243, curLF ); break;
		case 244: TransformVertexAsRequired( sVertex, 244, curLF ); break;
		case 245: TransformVertexAsRequired( sVertex, 245, curLF ); break;
		case 246: TransformVertexAsRequired( sVertex, 246, curLF ); break;
		case 247: TransformVertexAsRequired( sVertex, 247, curLF ); break;
		case 248: TransformVertexAsRequired( sVertex, 248, curLF ); break;
		case 249: TransformVertexAsRequired( sVertex, 249, curLF ); break;
		case 250: TransformVertexAsRequired( sVertex, 250, curLF ); break;
		case 251: TransformVertexAsRequired( sVertex, 251, curLF ); break;
		case 252: TransformVertexAsRequired( sVertex, 252, curLF ); break;
		case 253: TransformVertexAsRequired( sVertex, 253, curLF ); break;
		case 254: TransformVertexAsRequired( sVertex, 254, curLF ); break;
		case 255: TransformVertexAsRequired( sVertex, 255, curLF ); break;
		case 256: TransformVertexAsRequired( sVertex, 256, curLF ); break;
		case 257: TransformVertexAsRequired( sVertex, 257, curLF ); break;
		case 258: TransformVertexAsRequired( sVertex, 258, curLF ); break;
		case 259: TransformVertexAsRequired( sVertex, 259, curLF ); break;
		case 260: TransformVertexAsRequired( sVertex, 260, curLF ); break;
		case 261: TransformVertexAsRequired( sVertex, 261, curLF ); break;
		case 262: TransformVertexAsRequired( sVertex, 262, curLF ); break;
		case 263: TransformVertexAsRequired( sVertex, 263, curLF ); break;
		case 264: TransformVertexAsRequired( sVertex, 264, curLF ); break;
		case 265: TransformVertexAsRequired( sVertex, 265, curLF ); break;
		case 266: TransformVertexAsRequired( sVertex, 266, curLF ); break;
		case 267: TransformVertexAsRequired( sVertex, 267, curLF ); break;
		case 268: TransformVertexAsRequired( sVertex, 268, curLF ); break;
		case 269: TransformVertexAsRequired( sVertex, 269, curLF ); break;
		case 270: TransformVertexAsRequired( sVertex, 270, curLF ); break;
		case 271: TransformVertexAsRequired( sVertex, 271, curLF ); break;
		case 272: TransformVertexAsRequired( sVertex, 272, curLF ); break;
		case 273: TransformVertexAsRequired( sVertex, 273, curLF ); break;
		case 274: TransformVertexAsRequired( sVertex, 274, curLF ); break;
		case 275: TransformVertexAsRequired( sVertex, 275, curLF ); break;
		case 276: TransformVertexAsRequired( sVertex, 276, curLF ); break;
		case 277: TransformVertexAsRequired( sVertex, 277, curLF ); break;
		case 278: TransformVertexAsRequired( sVertex, 278, curLF ); break;
		case 279: TransformVertexAsRequired( sVertex, 279, curLF ); break;
		case 280: TransformVertexAsRequired( sVertex, 280, curLF ); break;
		case 281: TransformVertexAsRequired( sVertex, 281, curLF ); break;
		case 282: TransformVertexAsRequired( sVertex, 282, curLF ); break;
		case 283: TransformVertexAsRequired( sVertex, 283, curLF ); break;
		case 284: TransformVertexAsRequired( sVertex, 284, curLF ); break;
		case 285: TransformVertexAsRequired( sVertex, 285, curLF ); break;
		case 286: TransformVertexAsRequired( sVertex, 286, curLF ); break;
		case 287: TransformVertexAsRequired( sVertex, 287, curLF ); break;
		case 288: TransformVertexAsRequired( sVertex, 288, curLF ); break;
		case 289: TransformVertexAsRequired( sVertex, 289, curLF ); break;
		case 290: TransformVertexAsRequired( sVertex, 290, curLF ); break;
		case 291: TransformVertexAsRequired( sVertex, 291, curLF ); break;
		case 292: TransformVertexAsRequired( sVertex, 292, curLF ); break;
		case 293: TransformVertexAsRequired( sVertex, 293, curLF ); break;
		case 294: TransformVertexAsRequired( sVertex, 294, curLF ); break;
		case 295: TransformVertexAsRequired( sVertex, 295, curLF ); break;
		case 296: TransformVertexAsRequired( sVertex, 296, curLF ); break;
		case 297: TransformVertexAsRequired( sVertex, 297, curLF ); break;
		case 298: TransformVertexAsRequired( sVertex, 298, curLF ); break;
		case 299: TransformVertexAsRequired( sVertex, 299, curLF ); break;
		case 300: TransformVertexAsRequired( sVertex, 300, curLF ); break;
		case 301: TransformVertexAsRequired( sVertex, 301, curLF ); break;
		case 302: TransformVertexAsRequired( sVertex, 302, curLF ); break;
		case 303: TransformVertexAsRequired( sVertex, 303, curLF ); break;
		case 304: TransformVertexAsRequired( sVertex, 304, curLF ); break;
		case 305: TransformVertexAsRequired( sVertex, 305, curLF ); break;
		case 306: TransformVertexAsRequired( sVertex, 306, curLF ); break;
		case 307: TransformVertexAsRequired( sVertex, 307, curLF ); break;
		case 308: TransformVertexAsRequired( sVertex, 308, curLF ); break;
		case 309: TransformVertexAsRequired( sVertex, 309, curLF ); break;
		case 310: TransformVertexAsRequired( sVertex, 310, curLF ); break;
		case 311: TransformVertexAsRequired( sVertex, 311, curLF ); break;
		case 312: TransformVertexAsRequired( sVertex, 312, curLF ); break;
		case 313: TransformVertexAsRequired( sVertex, 313, curLF ); break;
		case 314: TransformVertexAsRequired( sVertex, 314, curLF ); break;
		case 315: TransformVertexAsRequired( sVertex, 315, curLF ); break;
		case 316: TransformVertexAsRequired( sVertex, 316, curLF ); break;
		case 317: TransformVertexAsRequired( sVertex, 317, curLF ); break;
		case 318: TransformVertexAsRequired( sVertex, 318, curLF ); break;
		case 319: TransformVertexAsRequired( sVertex, 319, curLF ); break;
		case 320: TransformVertexAsRequired( sVertex, 320, curLF ); break;
		case 321: TransformVertexAsRequired( sVertex, 321, curLF ); break;
		case 322: TransformVertexAsRequired( sVertex, 322, curLF ); break;
		case 323: TransformVertexAsRequired( sVertex, 323, curLF ); break;
		case 324: TransformVertexAsRequired( sVertex, 324, curLF ); break;
		case 325: TransformVertexAsRequired( sVertex, 325, curLF ); break;
		case 326: TransformVertexAsRequired( sVertex, 326, curLF ); break;
		case 327: TransformVertexAsRequired( sVertex, 327, curLF ); break;
		case 328: TransformVertexAsRequired( sVertex, 328, curLF ); break;
		case 329: TransformVertexAsRequired( sVertex, 329, curLF ); break;
		case 330: TransformVertexAsRequired( sVertex, 330, curLF ); break;
		case 331: TransformVertexAsRequired( sVertex, 331, curLF ); break;
		case 332: TransformVertexAsRequired( sVertex, 332, curLF ); break;
		case 333: TransformVertexAsRequired( sVertex, 333, curLF ); break;
		case 334: TransformVertexAsRequired( sVertex, 334, curLF ); break;
		case 335: TransformVertexAsRequired( sVertex, 335, curLF ); break;
		case 336: TransformVertexAsRequired( sVertex, 336, curLF ); break;
		case 337: TransformVertexAsRequired( sVertex, 337, curLF ); break;
		case 338: TransformVertexAsRequired( sVertex, 338, curLF ); break;
		case 339: TransformVertexAsRequired( sVertex, 339, curLF ); break;
		case 340: TransformVertexAsRequired( sVertex, 340, curLF ); break;
		case 341: TransformVertexAsRequired( sVertex, 341, curLF ); break;
		case 342: TransformVertexAsRequired( sVertex, 342, curLF ); break;
		case 343: TransformVertexAsRequired( sVertex, 343, curLF ); break;
		case 344: TransformVertexAsRequired( sVertex, 344, curLF ); break;
		case 345: TransformVertexAsRequired( sVertex, 345, curLF ); break;
		case 346: TransformVertexAsRequired( sVertex, 346, curLF ); break;
		case 347: TransformVertexAsRequired( sVertex, 347, curLF ); break;
		case 348: TransformVertexAsRequired( sVertex, 348, curLF ); break;
		case 349: TransformVertexAsRequired( sVertex, 349, curLF ); break;
		case 350: TransformVertexAsRequired( sVertex, 350, curLF ); break;
		case 351: TransformVertexAsRequired( sVertex, 351, curLF ); break;
		case 352: TransformVertexAsRequired( sVertex, 352, curLF ); break;
		case 353: TransformVertexAsRequired( sVertex, 353, curLF ); break;
		case 354: TransformVertexAsRequired( sVertex, 354, curLF ); break;
		case 355: TransformVertexAsRequired( sVertex, 355, curLF ); break;
		case 356: TransformVertexAsRequired( sVertex, 356, curLF ); break;
		case 357: TransformVertexAsRequired( sVertex, 357, curLF ); break;
		case 358: TransformVertexAsRequired( sVertex, 358, curLF ); break;
		case 359: TransformVertexAsRequired( sVertex, 359, curLF ); break;
		case 360: TransformVertexAsRequired( sVertex, 360, curLF ); break;
		case 361: TransformVertexAsRequired( sVertex, 361, curLF ); break;
		case 362: TransformVertexAsRequired( sVertex, 362, curLF ); break;
		case 363: TransformVertexAsRequired( sVertex, 363, curLF ); break;
		case 364: TransformVertexAsRequired( sVertex, 364, curLF ); break;
		case 365: TransformVertexAsRequired( sVertex, 365, curLF ); break;
		case 366: TransformVertexAsRequired( sVertex, 366, curLF ); break;
		case 367: TransformVertexAsRequired( sVertex, 367, curLF ); break;
		case 368: TransformVertexAsRequired( sVertex, 368, curLF ); break;
		case 369: TransformVertexAsRequired( sVertex, 369, curLF ); break;
		case 370: TransformVertexAsRequired( sVertex, 370, curLF ); break;
		case 371: TransformVertexAsRequired( sVertex, 371, curLF ); break;
		case 372: TransformVertexAsRequired( sVertex, 372, curLF ); break;
		case 373: TransformVertexAsRequired( sVertex, 373, curLF ); break;
		case 374: TransformVertexAsRequired( sVertex, 374, curLF ); break;
		case 375: TransformVertexAsRequired( sVertex, 375, curLF ); break;
		case 376: TransformVertexAsRequired( sVertex, 376, curLF ); break;
		case 377: TransformVertexAsRequired( sVertex, 377, curLF ); break;
		case 378: TransformVertexAsRequired( sVertex, 378, curLF ); break;
		case 379: TransformVertexAsRequired( sVertex, 379, curLF ); break;
		case 380: TransformVertexAsRequired( sVertex, 380, curLF ); break;
		case 381: TransformVertexAsRequired( sVertex, 381, curLF ); break;
		case 382: TransformVertexAsRequired( sVertex, 382, curLF ); break;
		case 383: TransformVertexAsRequired( sVertex, 383, curLF ); break;
		case 384: TransformVertexAsRequired( sVertex, 384, curLF ); break;
		case 385: TransformVertexAsRequired( sVertex, 385, curLF ); break;
		case 386: TransformVertexAsRequired( sVertex, 386, curLF ); break;
		case 387: TransformVertexAsRequired( sVertex, 387, curLF ); break;
		case 388: TransformVertexAsRequired( sVertex, 388, curLF ); break;
		case 389: TransformVertexAsRequired( sVertex, 389, curLF ); break;
		case 390: TransformVertexAsRequired( sVertex, 390, curLF ); break;
		case 391: TransformVertexAsRequired( sVertex, 391, curLF ); break;
		case 392: TransformVertexAsRequired( sVertex, 392, curLF ); break;
		case 393: TransformVertexAsRequired( sVertex, 393, curLF ); break;
		case 394: TransformVertexAsRequired( sVertex, 394, curLF ); break;
		case 395: TransformVertexAsRequired( sVertex, 395, curLF ); break;
		case 396: TransformVertexAsRequired( sVertex, 396, curLF ); break;
		case 397: TransformVertexAsRequired( sVertex, 397, curLF ); break;
		case 398: TransformVertexAsRequired( sVertex, 398, curLF ); break;
		case 399: TransformVertexAsRequired( sVertex, 399, curLF ); break;
		case 400: TransformVertexAsRequired( sVertex, 400, curLF ); break;
		case 401: TransformVertexAsRequired( sVertex, 401, curLF ); break;
		case 402: TransformVertexAsRequired( sVertex, 402, curLF ); break;
		case 403: TransformVertexAsRequired( sVertex, 403, curLF ); break;
		case 404: TransformVertexAsRequired( sVertex, 404, curLF ); break;
		case 405: TransformVertexAsRequired( sVertex, 405, curLF ); break;
		case 406: TransformVertexAsRequired( sVertex, 406, curLF ); break;
		case 407: TransformVertexAsRequired( sVertex, 407, curLF ); break;
		case 408: TransformVertexAsRequired( sVertex, 408, curLF ); break;
		case 409: TransformVertexAsRequired( sVertex, 409, curLF ); break;
		case 410: TransformVertexAsRequired( sVertex, 410, curLF ); break;
		case 411: TransformVertexAsRequired( sVertex, 411, curLF ); break;
		case 412: TransformVertexAsRequired( sVertex, 412, curLF ); break;
		case 413: TransformVertexAsRequired( sVertex, 413, curLF ); break;
		case 414: TransformVertexAsRequired( sVertex, 414, curLF ); break;
		case 415: TransformVertexAsRequired( sVertex, 415, curLF ); break;
		case 416: TransformVertexAsRequired( sVertex, 416, curLF ); break;
		case 417: TransformVertexAsRequired( sVertex, 417, curLF ); break;
		case 418: TransformVertexAsRequired( sVertex, 418, curLF ); break;
		case 419: TransformVertexAsRequired( sVertex, 419, curLF ); break;
		case 420: TransformVertexAsRequired( sVertex, 420, curLF ); break;
		case 421: TransformVertexAsRequired( sVertex, 421, curLF ); break;
		case 422: TransformVertexAsRequired( sVertex, 422, curLF ); break;
		case 423: TransformVertexAsRequired( sVertex, 423, curLF ); break;
		case 424: TransformVertexAsRequired( sVertex, 424, curLF ); break;
		case 425: TransformVertexAsRequired( sVertex, 425, curLF ); break;
		case 426: TransformVertexAsRequired( sVertex, 426, curLF ); break;
		case 427: TransformVertexAsRequired( sVertex, 427, curLF ); break;
		case 428: TransformVertexAsRequired( sVertex, 428, curLF ); break;
		case 429: TransformVertexAsRequired( sVertex, 429, curLF ); break;
		case 430: TransformVertexAsRequired( sVertex, 430, curLF ); break;
		case 431: TransformVertexAsRequired( sVertex, 431, curLF ); break;
		case 432: TransformVertexAsRequired( sVertex, 432, curLF ); break;
		case 433: TransformVertexAsRequired( sVertex, 433, curLF ); break;
		case 434: TransformVertexAsRequired( sVertex, 434, curLF ); break;
		case 435: TransformVertexAsRequired( sVertex, 435, curLF ); break;
		case 436: TransformVertexAsRequired( sVertex, 436, curLF ); break;
		case 437: TransformVertexAsRequired( sVertex, 437, curLF ); break;
		case 438: TransformVertexAsRequired( sVertex, 438, curLF ); break;
		case 439: TransformVertexAsRequired( sVertex, 439, curLF ); break;
		case 440: TransformVertexAsRequired( sVertex, 440, curLF ); break;
		case 441: TransformVertexAsRequired( sVertex, 441, curLF ); break;
		case 442: TransformVertexAsRequired( sVertex, 442, curLF ); break;
		case 443: TransformVertexAsRequired( sVertex, 443, curLF ); break;
		case 444: TransformVertexAsRequired( sVertex, 444, curLF ); break;
		case 445: TransformVertexAsRequired( sVertex, 445, curLF ); break;
		case 446: TransformVertexAsRequired( sVertex, 446, curLF ); break;
		case 447: TransformVertexAsRequired( sVertex, 447, curLF ); break;
		case 448: TransformVertexAsRequired( sVertex, 448, curLF ); break;
		case 449: TransformVertexAsRequired( sVertex, 449, curLF ); break;
		case 450: TransformVertexAsRequired( sVertex, 450, curLF ); break;
		case 451: TransformVertexAsRequired( sVertex, 451, curLF ); break;
		case 452: TransformVertexAsRequired( sVertex, 452, curLF ); break;
		case 453: TransformVertexAsRequired( sVertex, 453, curLF ); break;
		case 454: TransformVertexAsRequired( sVertex, 454, curLF ); break;
		case 455: TransformVertexAsRequired( sVertex, 455, curLF ); break;
		case 456: TransformVertexAsRequired( sVertex, 456, curLF ); break;
		case 457: TransformVertexAsRequired( sVertex, 457, curLF ); break;
		case 458: TransformVertexAsRequired( sVertex, 458, curLF ); break;
		case 459: TransformVertexAsRequired( sVertex, 459, curLF ); break;
		case 460: TransformVertexAsRequired( sVertex, 460, curLF ); break;
		case 461: TransformVertexAsRequired( sVertex, 461, curLF ); break;
		case 462: TransformVertexAsRequired( sVertex, 462, curLF ); break;
		case 463: TransformVertexAsRequired( sVertex, 463, curLF ); break;
		case 464: TransformVertexAsRequired( sVertex, 464, curLF ); break;
		case 465: TransformVertexAsRequired( sVertex, 465, curLF ); break;
		case 466: TransformVertexAsRequired( sVertex, 466, curLF ); break;
		case 467: TransformVertexAsRequired( sVertex, 467, curLF ); break;
		case 468: TransformVertexAsRequired( sVertex, 468, curLF ); break;
		case 469: TransformVertexAsRequired( sVertex, 469, curLF ); break;
		case 470: TransformVertexAsRequired( sVertex, 470, curLF ); break;
		case 471: TransformVertexAsRequired( sVertex, 471, curLF ); break;
		case 472: TransformVertexAsRequired( sVertex, 472, curLF ); break;
		case 473: TransformVertexAsRequired( sVertex, 473, curLF ); break;
		case 474: TransformVertexAsRequired( sVertex, 474, curLF ); break;
		case 475: TransformVertexAsRequired( sVertex, 475, curLF ); break;
		case 476: TransformVertexAsRequired( sVertex, 476, curLF ); break;
		case 477: TransformVertexAsRequired( sVertex, 477, curLF ); break;
		case 478: TransformVertexAsRequired( sVertex, 478, curLF ); break;
		case 479: TransformVertexAsRequired( sVertex, 479, curLF ); break;
		case 480: TransformVertexAsRequired( sVertex, 480, curLF ); break;
		case 481: TransformVertexAsRequired( sVertex, 481, curLF ); break;
		case 482: TransformVertexAsRequired( sVertex, 482, curLF ); break;
		case 483: TransformVertexAsRequired( sVertex, 483, curLF ); break;
		case 484: TransformVertexAsRequired( sVertex, 484, curLF ); break;
		case 485: TransformVertexAsRequired( sVertex, 485, curLF ); break;
		case 486: TransformVertexAsRequired( sVertex, 486, curLF ); break;
		case 487: TransformVertexAsRequired( sVertex, 487, curLF ); break;
		case 488: TransformVertexAsRequired( sVertex, 488, curLF ); break;
		case 489: TransformVertexAsRequired( sVertex, 489, curLF ); break;
		case 490: TransformVertexAsRequired( sVertex, 490, curLF ); break;
		case 491: TransformVertexAsRequired( sVertex, 491, curLF ); break;
		case 492: TransformVertexAsRequired( sVertex, 492, curLF ); break;
		case 493: TransformVertexAsRequired( sVertex, 493, curLF ); break;
		case 494: TransformVertexAsRequired( sVertex, 494, curLF ); break;
		case 495: TransformVertexAsRequired( sVertex, 495, curLF ); break;
		case 496: TransformVertexAsRequired( sVertex, 496, curLF ); break;
		case 497: TransformVertexAsRequired( sVertex, 497, curLF ); break;
		case 498: TransformVertexAsRequired( sVertex, 498, curLF ); break;
		case 499: TransformVertexAsRequired( sVertex, 499, curLF ); break;
		case 500: TransformVertexAsRequired( sVertex, 500, curLF ); break;
		case 501: TransformVertexAsRequired( sVertex, 501, curLF ); break;
		case 502: TransformVertexAsRequired( sVertex, 502, curLF ); break;
		case 503: TransformVertexAsRequired( sVertex, 503, curLF ); break;
		case 504: TransformVertexAsRequired( sVertex, 504, curLF ); break;
		case 505: TransformVertexAsRequired( sVertex, 505, curLF ); break;
		case 506: TransformVertexAsRequired( sVertex, 506, curLF ); break;
		case 507: TransformVertexAsRequired( sVertex, 507, curLF ); break;
		case 508: TransformVertexAsRequired( sVertex, 508, curLF ); break;
		case 509: TransformVertexAsRequired( sVertex, 509, curLF ); break;
		case 510: TransformVertexAsRequired( sVertex, 510, curLF ); break;
		case 511: TransformVertexAsRequired( sVertex, 511, curLF ); break;
	NODEFAULT;
	}
}
