#ifndef	BITF2_Included
#define	BITF2_Included
#define	DEFAULT_BITF2 0
#ifdef	TRACKBADASSIGNMENTS
#define	BITFIELD_AGGREGATOR	struct
#define	BITFIELD_COPY(t)	t&	operator <<= (t& v) {value=v.value;return *this; }			\
							private: void	operator = (t& v);
#else
#define	BITFIELD_AGGREGATOR	union
#define	BITFIELD_COPY(t)	t&	operator <<= (t& v) {value=v.value;return *this; }
#endif

template	<class EnumName,class	BaseSize> struct	OnlyField
{
	BaseSize value;
	operator EnumName()	{return (EnumName(value));}					   \
	EnumName operator = (EnumName v)	{return (EnumName(value=BaseSize(v)));} \
};


#define	ONLYFIELD(Size,Type,name)									\
	OnlyField	<Type,Size>	name

#define	BOOLFIELDS(n0,n1,n2,n3,n4,n5,n6,n7)	\
	BITFIELD_AGGREGATOR						\
	{										\
		UByte	OverView_##m0##_##n7;		\
		FirstField <UByte,bool,0> n0;		\
		BOOLFIELD(n1,1)						\
		BOOLFIELD(n2,2)						\
		BOOLFIELD(n3,3)						\
		BOOLFIELD(n4,4)						\
		BOOLFIELD(n5,5)						\
		BOOLFIELD(n6,6)						\			 \
		struct	T_##n7{	UByte	leading:7,value:1;		  \
		operator bool()	{return (value!=0);}			   \
		bool operator = (bool v)	{return ((value=v)!=0);}\
				}	n7;									     \
	};														  \

#ifdef	__MSVC__

template	<class size,class Type,int maxbitnum> struct	FirstField
{
		size								
			value:(maxbitnum+1),				
			trailing:1;						
		operator Type()	{return (Type(value));}	
		Type operator = (Type v)	{return (Type(value=size(v)));}
		BITFIELD_COPY(FirstField)
};
template	<class size,class Type,int minbitnum,int maxbitnum> struct	MidField
{
		size
			leading:minbitnum,
			value:(1+maxbitnum-minbitnum),
			trailing:1;
		operator Type()	{return (Type(value));}
		Type operator = (Type v)	{return (Type(value=v));}
		BITFIELD_COPY(MidField)
};
template	<class size,class Type,int minbitnum,int maxbitnum> struct	LastField
{
		size
			leading:minbitnum,
			value:(1+maxbitnum-minbitnum);
		operator Type()	{return (Type(value));}
		Type operator = (Type v)	{return (Type(value=v));}
		BITFIELD_COPY(LastField)
};
template	<class size>	struct	WrapField
{
	typedef	size	fieldtype;
	size	value;
};

#if defined(BOB_LINUX)
#define	FIRSTFIELD(size,Type,name,maxbitnum)		\
	typedef	WrapField	<size>	Overview;	  \
BITFIELD_AGGREGATOR	{								 \
	Overview	overview_##name;			   \
	FirstField	<Overview::fieldtype,Type,maxbitnum>	name;
#else
#define	FIRSTFIELD(size,Type,name,maxbitnum)		\
BITFIELD_AGGREGATOR	{								 \
	typedef	WrapField	<size>	Overview;	  \
	Overview	overview_##name;			   \
	FirstField	<Overview::fieldtype,Type,maxbitnum>	name;
#endif

#if defined(BOB_LINUX)
#define	NEXTFIELD(size,Type,name,maxbitnum)		\
BITFIELD_AGGREGATOR	{								 \
	Overview	overview_##name;			   \
	FirstField	<Overview::fieldtype,Type,maxbitnum>	name;
#else
#define	NEXTFIELD	FIRSTFIELD
#endif

#define	SPAREFIELD(minbitnum,maxbitnum)										\
	LastField	<Overview::fieldtype,Type,minbitnum,maxbitnum> spare;\
}

#define	LASTFIELD(Type,name,minbitnum,maxbitnum)		 					\
	LastField	<Overview::fieldtype,Type,minbitnum,maxbitnum> name; \
} ;

#define	BOOLFIELD(name,minbitnum)											\
	MidField	<UByte,bool,minbitnum,minbitnum> name; \

#define	BITFIELD(Type,name,minbitnum,maxbitnum)								\
	MidField	<Overview::fieldtype,Type,minbitnum,maxbitnum> name; \

#else
#define	FIRSTFIELD(size,Type,name,maxb)		Type	name:(maxb+1) ;
#define	BITFIELD(Type,name,minb,maxb)		Type	name:(maxb+1-minb);
#define	SPAREFIELD(minb,maxb)
#define	LASTFIELD(Type,name,minb,maxb)		Type	name:(maxb+1-minb);
#define	ONLYFIELD(size,Type,name)			Type	name
#endif
#endif
