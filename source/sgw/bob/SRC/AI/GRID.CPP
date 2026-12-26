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

#ifdef STAND_ALONE
#undef new
void* __cdecl operator new(unsigned int nSize,const char* FileName, int nLine)
{ return operator new (nSize);}
void  __cdecl operator delete(void* v,char const *,int)	
{ operator delete(v);}
#ifdef DEBUG_NEW
#define new DEBUG_NEW
#endif
#endif
#include "DOSDEFS.H"
#include "MATHASM.H"
#include "GRID.H"

#include <stdio.h>

#undef new

inline void* Grid_Base::operator new( size_t, void* inplaceaddress )
{
	return inplaceaddress;
}

void Grid_Base::makeGridAt( void* &dataarea, ULong& datasize )
{
#if (defined(__LP64__) || defined(_WIN64))
	char* src=(char*)dataarea;
	char* dst=new char[datasize+4];
	memcpy(dst,src,4); memset(dst+4,0,4);
	memcpy(dst+8,src+4,datasize-4);
	dataarea=dst; datasize+=4;
#endif
	makeGridAt( dataarea );
}

void Grid_Base::makeGridAt( void* dataarea )
{
	SLong *type = (SLong*) dataarea;
	switch (*type)
	{
	case TYPE_BIT:
		new (dataarea) Grid_Bit( 0 );
		break;
	case TYPE_BYTE:
		new (dataarea) Grid_Byte( 0 );
		break; 
	case TYPE_WORD:
		new (dataarea) Grid_Word( 0 );
		break;
	case TYPE_LONG:
		new (dataarea) Grid_Long( 0 );
		break;
	default:
		break;
	}
}
#ifdef	DEBUG_NEW
	#define	new DEBUG_NEW
#endif

Grid_Bit::Grid_Bit()
{
	SLong *t = &header[0][0];
	for ( int i = 0; i< 10*10; i++ )
		*t++ = i;
	for ( int i =0; i < (10*10*8/4); i++ )
		*t++ = 0;
}

bool Grid_Bit::compareBlock(long a, long b)
{
	if ( a==b )
		return true;
	SLong *t1 = (SLong*)&data[a][0][0];
	SLong *t2 = (SLong*)&data[b][0][0];
	SLong *e = t1+(64*8/4);
	while ( t1 < e )
		if ( *t1++ != *t2++ )
			return false;

	return true;
}

void Grid_Bit::set( int x, int y, bool v )
{
	char *row = &data[ header[x>>6][y>>6] ][x&63][0]; 
	if ( v )
		BITSET( row, y&63 );
	else 
		BITRESET( row, y&63 );
}

long Grid_Bit::get( int x, int y )
{
	char *row = &data[ header[x>>6][y>>6] ][x&63][0]; 
	return (long)BITTEST( row, y&63 );
}

bool Grid_Bit::save( char *filename )
{
	FILE* fp;
	if((fp=fopen(filename,"wb"))==NULL){
		return false;
	}
	long type = TYPE_BIT;
	fwrite( &type, 4, 1, fp );
	
	long temp[10*10];
	SLong *hdSt = &header[0][0];
	for ( int i = 0; i<10*10; i++ )
		for ( int j = 0; j<=i; j++ )
			if ( compareBlock( i, j ) )
			{
				temp[i] = j;
				break;
			}

	long newHd[10*10];
	int nextFree = 0;
	for ( int i =0; i<10*10; i++ )
		if ( temp[i] < hdSt[i] )
		{
			newHd[i] = newHd[ temp[i] ];
		} else {
			newHd[i] = nextFree++;			
		}

	fwrite( newHd, 4, 10*10, fp );

	for ( int i =0; i<10*10; i++ )
		if ( temp[i] >= hdSt[i] )
			fwrite( data[ hdSt[i] ], 1, 64*8, fp );

	fclose(fp);

	return true;
}

Grid_Byte::Grid_Byte()
{
	SLong *t = &header[0][0];
	for ( int i = 0; i< 80*80; i++ )
		*t++ = i;
	for ( int i =0; i < (80*80*8*8/4); i++ )
		*t++ = 0;
}

bool Grid_Byte::compareBlock(long a, long b)
{
	if ( a==b )
		return true;
	for ( int x = 0; x<8; x++ )
		for ( int y = 0; y<8; y++ )
			if ( data[a][x][y] != data[b][x][y] )
				return false;

	return true;
}

void Grid_Byte::copyBlock( long from, long to )
{
	if ( from == to )
		return;
	for ( int x = 0; x<8; x++ )
		for ( int y = 0; y<8; y++ )
			data[to][x][y] = data[from][x][y];

}

void Grid_Byte::set( int x, int y, UByte v )
{
	data[ header[x>>3][y>>3] ][x&7][y&7] = v;
}

long Grid_Byte::get( int x, int y )
{
	return (long) data[ header[x>>3][y>>3] ][x&7][y&7];
}

bool Grid_Byte::load( char *filename )
{
	FILE* fp;
	if((fp=fopen(filename,"rb"))==NULL){
		return false;
	}
	long type;
	fread( &type, 4, 1, fp );
	if ( type != TYPE_BYTE )
		return false;

	long temp[80*80];
	fread( temp, 4, 80*80, fp );

	int max_used = 0;
	while ( !feof( fp ) )
	{
		fread( &data[max_used++][0], 1, 8*8, fp );
	}

	for ( int i = 80*80-1; i>0; i-- )
	{
		copyBlock( temp[i], i );
	}

	return true;
}

bool Grid_Byte::save( char *filename )
{
	FILE* fp;
	if((fp=fopen(filename,"wb"))==NULL){
		return false;
	}
	long type = TYPE_BYTE;
	fwrite( &type, 4, 1, fp );
	
	long temp[80*80];
	SLong *hdSt = &header[0][0];
	for ( int i = 0; i<80*80; i++ )
		for ( int j = 0; j<=i; j++ )
			if ( compareBlock( i, j ) )
			{
				temp[i] = j;
				break;
			}

	long newHd[80*80];
	int nextFree = 0;
	for ( int i =0; i<80*80; i++ )
		if ( temp[i] < hdSt[i] )
		{
			newHd[i] = newHd[ temp[i] ];
		} else {
			newHd[i] = nextFree++;			
		}

	fwrite( newHd, 4, 80*80, fp );

	for ( int i =0; i<80*80; i++ )
		if ( temp[i] >= hdSt[i] )
			fwrite( data[ hdSt[i] ], 1, 8*8, fp );

	fclose(fp);

	return true;
}

Grid_Word::Grid_Word()
{
	SLong *t = &header[0][0];
	for ( int i = 0; i< 80*80; i++ )
		*t++ = i;
	for ( int i =0; i < (80*80*8*8/2); i++ )
		*t++ = 0;
}

bool Grid_Word::compareBlock(long a, long b)
{
	if ( a==b )
		return true;
	for ( int x = 0; x<8; x++ )
		for ( int y = 0; y<8; y++ )
			if ( data[a][x][y] != data[b][x][y] )
				return false;

	return true;
}

void Grid_Word::set( int x, int y, UWord v )
{
	data[ header[x>>3][y>>3] ][x&7][y&7] = v;
}

long Grid_Word::get( int x, int y )
{
	return (long) data[ header[x>>3][y>>3] ][x&7][y&7];
}

bool Grid_Word::save( char *filename )
{
	FILE* fp;
	if((fp=fopen(filename,"wb"))==NULL){
		return false;
	}
	long type = TYPE_WORD;
	fwrite( &type, 4, 1, fp );
	
	long temp[80*80];
	SLong *hdSt = &header[0][0];
	for ( int i = 0; i<80*80; i++ )
		for ( int j = 0; j<=i; j++ )
			if ( compareBlock( i, j ) )
			{
				temp[i] = j;
				break;
			}

	long newHd[80*80];
	int nextFree = 0;
	for ( int i =0; i<80*80; i++ )
		if ( temp[i] < hdSt[i] )
		{
			newHd[i] = newHd[ temp[i] ];
		} else {
			newHd[i] = nextFree++;			
		}

	fwrite( newHd, 4, 80*80, fp );

	for ( int i =0; i<80*80; i++ )
		if ( temp[i] >= hdSt[i] )
			fwrite( data[ hdSt[i] ], 2, 8*8, fp );

	fclose(fp);

	return true;
}

Grid_Long::Grid_Long()
{
	SLong *t = &header[0][0];
	for ( int i = 0; i< 80*80; i++ )
		*t++ = i;
	for ( int i =0; i < (80*80*8*8); i++ )
		*t++ = 0;
}

bool Grid_Long::compareBlock(long a, long b)
{
	if ( a==b )
		return true;
	for ( int x = 0; x<8; x++ )
		for ( int y = 0; y<8; y++ )
			if ( data[a][x][y] != data[b][x][y] )
				return false;

	return true;
}

void Grid_Long::set( int x, int y, long v )
{
	data[ header[x>>3][y>>3] ][x&7][y&7] = v;
}

void Grid_Long::setD( int x, int y, unsigned char v )
{
	int sx = x>>1;
	int sy = y>>1;
	char* t = (char*)&data[ header[sx>>3][sy>>3] ][sx&7][sy&7];
	t+= (x&1) + (2*(y&1));
	*t = v;
}

unsigned char Grid_Long::getD( int x, int y )
{
	int sx = x>>1;
	int sy = y>>1;
	char* t = (char*)&data[ header[sx>>3][sy>>3] ][sx&7][sy&7];
	t+= (x&1) + (2*(y&1));
	return *t;
}

long Grid_Long::get( int x, int y )
{
	return data[ header[x>>3][y>>3] ][x&7][y&7];
}

bool Grid_Long::save( char *filename )
{
	FILE* fp;
	if((fp=fopen(filename,"wb"))==NULL){
		return false;
	}
	long type = TYPE_LONG;
	fwrite( &type, 4, 1, fp );
	
	long temp[80*80];
	SLong *hdSt = &header[0][0];
	for ( int i = 0; i<80*80; i++ )
		for ( int j = 0; j<=i; j++ )
			if ( compareBlock( i, j ) )
			{
				temp[i] = j;
				break;
			}

	long newHd[80*80];
	int nextFree = 0;
	for ( int i =0; i<80*80; i++ )
		if ( temp[i] < hdSt[i] )
		{
			newHd[i] = newHd[ temp[i] ];
		} else {
			newHd[i] = nextFree++;			
		}

	fwrite( newHd, 4, 80*80, fp );

	for ( int i =0; i<80*80; i++ )
		if ( temp[i] >= hdSt[i] )
			fwrite( data[ hdSt[i] ], 4, 8*8, fp );

	fclose(fp);

	return true;
}

Grid_Base* loadGrid( char* filename )
{
	FILE* fp;
	if((fp=fopen(filename,"rb"))==NULL){
		return NULL;
	}
	fseek(fp, 0, SEEK_END );
	int fsize = ftell(fp);
	fseek(fp, 0, SEEK_SET );

	char *theGrid = new char[ fsize ];
	fread( theGrid, 1, fsize, fp );
	fclose( fp );
#if (defined(__LP64__) || defined(_WIN64))
	{
		char* g=new char[fsize+4]; memcpy(g,theGrid,4); memset(g+4,0,4); memcpy(g+8,theGrid+4,fsize-4);
		delete [] theGrid; theGrid=g;
	}
#endif

	Grid_Base::makeGridAt( theGrid );
	return (Grid_Base*)theGrid;
}

#ifdef	FILE_Included
#undef new
static Grid_Byte blankInst;
Grid_Byte* Grid_Byte_File::blank = &blankInst;
#define new DEBUG_NEW
static Grid_Byte_File gridTable[Grid_Base::GF_TABLESIZE];
Grid_Byte_File* Grid_Base::gridfiles = gridTable;
fileblock* Grid_Base::CloudGrids[3]={ NULL };

void	Grid_Base::OpenGridFiles()
{
	CloseGridFiles();	
	gridfiles[GF_RADAR].SetFile( new fileblock(FIL_RADARGRID, makeGridAt ) );
	gridfiles[GF_COLOUR].SetFile( new fileblock( FIL_4COLGRID, makeGridAt ) );
	gridfiles[GF_MINALT].SetFile( new fileblock( FIL_MINALT, makeGridAt ) );
	gridfiles[GF_CORNERALT].SetFile( new fileblock( FIL_CORNERALT, makeGridAt ));
	CloudGrids[0]=new fileblock(FIL_CLOUDGRID_00, makeGridAt );
	CloudGrids[1]=new fileblock(FIL_CLOUDGRID_01, makeGridAt );
	CloudGrids[2]=new fileblock(FIL_CLOUDGRID_02, makeGridAt );
}

void	Grid_Base::SetCloudGrid( int layer, UByte cover )
{
	switch ( cover>>6 )
	{
	case 0:
		gridfiles[GF_CLOUDLAYER0+layer].CloseFile();
		break;
	case 1:
		gridfiles[GF_CLOUDLAYER0+layer].SetFile( CloudGrids[0] );
		break;
	case 2:
		gridfiles[GF_CLOUDLAYER0+layer].SetFile( CloudGrids[1] );
		break;
	case 3:
		gridfiles[GF_CLOUDLAYER0+layer].SetFile( CloudGrids[2] );
		break;
	default:
#ifndef NDEBUG
		INT3;
#else
	NODEFAULT;
#endif
		break;
	}
}

void	Grid_Base::CloseGridFiles()
{
	int i; for ( i=0; i<3; i++ )
	{
		if ( CloudGrids[i] !=NULL )
		{
			delete CloudGrids[i];
			CloudGrids[i] = NULL;
		}
		gridfiles[GF_CLOUDLAYER0+i].CloseFile();
	}

	for (i=0;i<GF_TABLESIZE;i++)
	{
		if ( gridfiles[i].getdata() != NULL )
		{
			gridfiles[i].ReallyCloseFile();
		}
	}

}

#endif
