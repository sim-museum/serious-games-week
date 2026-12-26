#ifndef	BITFIELD_Included
#define	BITFIELD_Included
#ifndef	assert
#if defined(BOB_LINUX)
	#define assert(...)
#else
	#define assert(txt,str)
#pragma warnmsg("Assert is non functional!!!")
#endif
#endif
	#include	"HARDPASM.H"
#define	DEFAULT_BITFIELD 0

template	<class	src,int minval,int maxval> class	MakeField
{		
	friend 	MakeField;								
public:													
enum	fieldsize {	MAX=+maxval,MIN=+minval,
						RANGE=(+MAX- +MIN)+1,
						BYTES=(+MAX- +MIN+8)/8
					};									
void	errorcheck(int val,int min,int max) const		
	{assert ((val<=max && val>=min) ,"Bit field index out of range");}	
char	dataspace[BYTES];								
public:													
MakeField&	operator	|=(src	s)						
{														
	errorcheck(s,MIN,MAX);								
	BITSET(dataspace,(int)s-(int)MIN);					
	return(*this);										
}														
MakeField&	operator	<<(src	s)						
{														
	errorcheck(s,MIN,MAX);								
	BITSET(dataspace,(int)s-(int)MIN);					
	return(*this);										
}														
														
MakeField&	operator	=(const int s)					
{														
	assert(((s==0)||(s==-1)),"Can set to 0 or -1 only");
	int i;												
	for (i=BYTES;i--;)									
		dataspace[i]=(char)s;							
	return(*this);										
}														
														
MakeField&	operator	%=(src	s)						
{														
	errorcheck(s,MIN,MAX);								
	BITRESET(dataspace,(int)s-(int)MIN);				
	return(*this);										
}														
														
MakeField&	operator	^=(src	s)						
{														
	errorcheck(s,MIN,MAX);								
	BITCOMP(dataspace,(int)s-(int)MIN);					
	return(*this);										
}														
														
MakeField& operator	|=(const MakeField& s)			
{														
	int i;												
	for (i=(int)BYTES;i--;)								
		dataspace[i]|=s.dataspace[i];					
	return(*this);										
}														
														
MakeField& operator	&=(const MakeField& s)			
{														
	int i;												
	for (i=(int)BYTES;i--;)								
		dataspace[i]&=s.dataspace[i];					
	return(*this);										
}														
														
MakeField& operator	^=(const MakeField& s)			
{														
	int i;												
	for (i=(int)BYTES;i--;)								
		dataspace[i]^=s.dataspace[i];					
	return(*this);										
}														
MakeField& operator	-=(const MakeField& s)			
{														
	int i;												
	for (i=(int)BYTES;i--;)								
		dataspace[i]&=~s.dataspace[i];					
	return(*this);										
}														
														
bool	operator	+()	const							
{														
	int i;												
	for (i=(int)BYTES;i--;)								
		if(dataspace[i])	return(true);				
	return(false);										
}														
bool	operator	>=(const MakeField& s) const		
{														
	int i;												
	for (i=(int)BYTES;i--;)								
		if (	(dataspace[i]&s.dataspace[i])			
			!=	s.dataspace[i]	)						
			return(false);								
	return(true);										
}														
bool	operator	<=(const MakeField& s) const		
{														
	int i;												
	for (i=(int)BYTES;i--;)								
		if (	(dataspace[i]&s.dataspace[i])			
			!=	dataspace[i]	)						
			return(false);								
	return(true);										
}														
														
bool	operator	==(const MakeField& s) const		
{														
	int i;												
	for (i=(int)BYTES;i--;)								
		if (dataspace[i]!=s.dataspace[i])				
			return(false);								
	return(true);										
}														
bool	operator	[] (const src s) const				
{														
	errorcheck(s,MIN,MAX);								
	return BITTEST(dataspace,(int)s-(int)MIN);			
}														
														
	friend	bool	operator	>=						
		(const MakeField& f,src s);					
														
int	Count() const										
{														
	int	rv=0;											
	char* l="\0\1\1\2" "\1\2\2\3" "\1\2\2\3" "\2\3\3\4";
	for (int i=(int)BYTES;i--;)							
		rv+=l[dataspace[i]&15]+l[(dataspace[i]>>4)&15];	
	return rv;											
}														
MakeField&	operator =(src x)									
{														
	operator=(0);										
	operator|=(x);										
	return *this;
}														

static MakeField	Make(const int s=0)
{
	MakeField rv;
	rv=s;
	return rv;
}

};
														
#endif
