#ifndef		RCHATEXTRA_Defined
#define	RCHATEXTRA_Defined
typedef struct	SIMPLEWAVHEADER
{
	char	id[4];
	UByte	bits_per_sample;
	UByte	noChannels;
	UWord	sample_rate;
	ULong	chunk_size;
	SLong	subFactor;
	SLong	divFactor;
}SWAV;
struct	SOffsetList
{
	ULong	offset;
	ULong	size;
};

class	fileblock;

struct RadioSampleRec
{
	fileblock	*blockptr;
	SLong		size;
	SOffsetList *offsetptr;
	SWAV		*headerptr;
	UByte		*dataptr;
	UWord		noFiles;
};

#endif