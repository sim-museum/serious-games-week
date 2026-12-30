#ifndef	BSTREAM_Included
#define	BSTREAM_Included

#define	DEFAULT_BSTREAM 0

#include	<iostream.h>
#include	<fstream.h>
#include	<stdio.h>
#include	<string.h>

#if defined(BOB_LINUX)
extern "C" int bob_resolve_path(const char*, char*, unsigned long);
extern "C" int bob_resolve_path_w(const char*, char*, unsigned long);
#endif

class	BIStream:public	ifstream
{
public:
#if defined(BOB_LINUX)
CON	BIStream(char* fname): ifstream()	{ char _r[2048]; open(bob_resolve_path(fname,_r,sizeof(_r))?_r:fname,ios::in|ios::binary);}
#else
CON	BIStream(char* fname): ifstream()	{open(fname,ios::in+ios::binary);}
#endif
    BIStream &operator >> (           char * __b )	{return (read(__b,strlen(__b)));}
    BIStream &operator >> (           char & __b )	{return (read(&__b));}
    BIStream &operator >> (           bool & __b )	{return (read((char*)&__b));}
    BIStream &operator >> (    signed char & __b )	{return (read(&__b));}
    BIStream &operator >> (  unsigned char & __b )	{return (read(&__b));}
    BIStream &operator >> (   signed short & __b )	{return (read(&__b));}
    BIStream &operator >> ( unsigned short & __b )	{return (read(&__b));}
    BIStream &operator >> (     signed int & __b )	{return (read(&__b));}
    BIStream &operator >> (   unsigned int & __b )	{return (read(&__b));}
    BIStream &operator >> (    signed long & __b )	{return (read(&__b));}
    BIStream &operator >> (  unsigned long & __b )	{return (read(&__b));}

	BIStream &read(           char * __b ,int times=1)	{return (BIStream&)(istream::read(__b,times));}
	BIStream &read(           char * __b ,char* __e)	{return (BIStream&)(istream::read(__b,(int)(__e-__b)));}
	BIStream &read(    signed char * __b ,int times=1)	{return (BIStream&)(read((char*)__b,times));}
	BIStream &read(  unsigned char * __b ,int times=1)	{return (BIStream&)(read((char*)__b,times));}
	BIStream &read(   signed short * __b ,int times=1)	{return *(BIStream*)&(istream::read((char*)__b,times*sizeof(signed short)));}
	BIStream &read( unsigned short * __b ,int times=1)	{return (BIStream&)(istream::read((char*)__b,times*sizeof(unsigned short)));}
	BIStream &read(     signed int * __b ,int times=1)	{return (BIStream&)(istream::read((char*)__b,times*sizeof(signed int)));}
	BIStream &read(   unsigned int * __b ,int times=1)	{return (BIStream&)(istream::read((char*)__b,times*sizeof(unsigned int)));}
	BIStream &read(    signed long * __b ,int times=1)	{return (BIStream&)(istream::read((char*)__b,times*sizeof(signed long)));}
	BIStream &read(  unsigned long * __b ,int times=1)	{return (BIStream&)(istream::read((char*)__b,times*sizeof(unsigned long)));}
	template	<class c>	BIStream&	Transfer(c* strucinst)	{return read((char*)strucinst,sizeof(c));}	
	template	<class c>	BIStream&	TransferP32(c* strucinst,size_t ptroff)
	{	char* b=(char*)strucinst; char keep[sizeof(void*)]; char slot[4];
		memcpy(keep,b+ptroff,sizeof(void*));
		read(b,(int)ptroff); read(slot,4); read(b+ptroff+sizeof(void*),(int)(sizeof(c)-ptroff-sizeof(void*)));
		memcpy(b+ptroff,keep,sizeof(void*)); return *this;	}
};

class	CString;
class	BOStream:public ofstream
{
public:

#if defined(BOB_LINUX)
CON	BOStream(char* fname,Bool blockoverwrite=FALSE):ofstream()
	{
		char _r[2048]; const char* path = bob_resolve_path_w(fname,_r,sizeof(_r))?_r:fname;
		if (blockoverwrite)
		{
			std::ifstream chk(path);
			if (chk.good()) { chk.close(); setstate(ios::failbit); return; }
		}
		open(path,ios::out|ios::binary|ios::trunc);
	}
#elif !defined(__WATCOMC__)
CON	BOStream(char* fname,Bool blockoverwrite=FALSE):ofstream()
	{	open(fname,ios::out+ios::binary+
			(blockoverwrite?ios::noreplace:ios::trunc));	}
#else
CON	BOStream(char* fname,Bool blockoverwrite=FALSE):ofstream()
	{	open(fname,ios::out+ios::binary+
			(blockoverwrite?ios::noreplace:ios::truncate));	}
#endif

    BOStream &operator << (const    CString& __b );
    BOStream &operator << (const           char * __b )	{return (write(__b,strlen(__b)));}
    BOStream &operator << (const           char & __b )	{return (write(&__b));}
	BOStream &operator << (const           bool & __b )	{return (write((char*)&__b));}
    BOStream &operator << (const    signed char & __b )	{return (write(&__b));}
    BOStream &operator << (const  unsigned char & __b )	{return (write(&__b));}
    BOStream &operator << (const   signed short & __b )	{return (write(&__b));}
    BOStream &operator << (const unsigned short & __b )	{return (write(&__b));}
    BOStream &operator << (const     signed int & __b )	{return (write(&__b));}
    BOStream &operator << (const   unsigned int & __b )	{return (write(&__b));}
    BOStream &operator << (const    signed long & __b )	{return (write(&__b));}
    BOStream &operator << (const  unsigned long & __b )	{return (write(&__b));}

	BOStream &write(const           char * __b ,int times=1)	{return (BOStream&)(ostream::write(__b,times));}
	BOStream &write(const           char * __b ,char* __e)	{return (BOStream&)(ostream::write(__b,(int)(__e-__b)));}
	BOStream &write(const    signed char * __b ,int times=1)	{return (BOStream&)(write((char*)__b,times));}
	BOStream &write(const  unsigned char * __b ,int times=1)	{return (BOStream&)(write((char*)__b,times));}
	BOStream &write(const   signed short * __b ,int times=1)	{return (BOStream&)(ostream::write((char*)__b,times*sizeof(signed short)));}
	BOStream &write(const unsigned short * __b ,int times=1)	{return (BOStream&)(ostream::write((char*)__b,times*sizeof(unsigned short)));}
	BOStream &write(const     signed int * __b ,int times=1)	{return (BOStream&)(ostream::write((char*)__b,times*sizeof(signed int)));}
	BOStream &write(const   unsigned int * __b ,int times=1)	{return (BOStream&)(ostream::write((char*)__b,times*sizeof(unsigned int)));}
	BOStream &write(const    signed long * __b ,int times=1)	{return (BOStream&)(ostream::write((char*)__b,times*sizeof(signed long)));}
	BOStream &write(const  unsigned long * __b ,int times=1)	{return (BOStream&)(ostream::write((char*)__b,times*sizeof(unsigned long)));}
	template	<class c>	BOStream&	Transfer(c* strucinst)	{return write((char*)strucinst,sizeof(c));}	
	template	<class c>	BOStream&	TransferP32(c* strucinst,size_t ptroff)
	{	if (sizeof(void*)==4) return Transfer(strucinst);
		const char* b=(const char*)strucinst; uintptr_t p; memcpy(&p,b+ptroff,sizeof(p)); uint32_t s=(uint32_t)p;
		write(b,(int)ptroff); write((const char*)&s,4); write(b+ptroff+sizeof(void*),(int)(sizeof(c)-ptroff-sizeof(void*)));
		return *this;	}

};

inline	Bool	DeleteFile(char* fname)
{
	int retval=remove(fname);
	if (retval)
		return FALSE;
	else
		return TRUE;
}

#endif
