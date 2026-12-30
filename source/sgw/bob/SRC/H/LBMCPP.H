	#ifndef SAVEVALUE
	#define SAVEVALUE(x)	*((TRANSFERVALUESIZE*&)x)++=TRANSFERVALUE
	#endif
	#ifndef DELTAVALUE
	#define DELTAVALUE(x,d) (TRANSFERVALUESIZE*&)x += d
	#endif

	#if defined(BOB_LINUX)
	#define LBM_INBOUNDS && (c < cend)
	#else
	#define LBM_INBOUNDS
	#endif

	TRANSFERVALUESIZE TRANSFERVALUE;

	LogicalPtr	scraddr=	((long)BytesPerScanLine * y) + logicalscreenptr;
	UByte		b;
	SLong		i,Count;

	int	residue=0;
	Bool	skipplotting=FALSE;

	if (x<minx && x+width>=minx)
	{
		while (x<minx LBM_INBOUNDS)
		{
			b=*(c++);
			if (b<0x80)
			{
				Count = 1+(SByte) b;
				x+=Count;
				width-=Count;
					c+=Count;
			}
			elseif (b==0x80)
			{
				Count= 1 + *(c++);
				x+=Count;
				width-=Count;
			}
			else
			{
				Count = 1-(SByte)b;
				c++;
				width-=Count;
				x+=Count;
			}
		}

		if (b<0x80)
		{
			residue=x-minx;
			c-=residue;
			x=minx;
			DELTAVALUE(scraddr,x);
			x+=Count=residue;
			residue=0;
			if (x>maxx)
			{
				residue=x-maxx-1;
				Count=Count-residue;
				skipplotting=TRUE;
			}
			if (Count)
			do
			{
				COPYVALUE(scraddr,*c++);
			}
			while (--Count!=0);
			c+=residue;	
		}
		else
		if (b!=0x80)
		{
			LOADVALUE(*(c-1));
			residue=x-minx;
			x=minx;
			DELTAVALUE(scraddr,x);
			x+=Count=residue;
			residue=0;
			if (x>maxx)
			{
				skipplotting=TRUE;
				residue=x-maxx-1;
				Count=Count-residue;
			}
			if (Count)
			do
			{
				SAVEVALUE(scraddr);
			}
			while (--Count!=0);
		}
		else
			{
				DELTAVALUE(scraddr,x);
				if (x>maxx)
					skipplotting=TRUE;
			}
	}
	else
		if (x>=minx && x<=maxx)
		{
			DELTAVALUE(scraddr,x);
		}
		else
			skipplotting=TRUE;

	residue=0;
	if (!skipplotting)
		if (x+width<=maxx)
			while (width LBM_INBOUNDS)
			{
				b=*(c++);
				if (b<0x80)
				{
					Count = 1+(SByte) b;
					width-=Count;
					do
					{
						COPYVALUE(scraddr,*c++);
					}
					while (--Count!=0);
				}
				elseif (b==0x80)
				{
					Count= 1 + *(c++);
					width-=Count;
					DELTAVALUE(scraddr,Count);
				}
				else
				{
					Count = 1-(SByte) b;
					width-=Count;
					LOADVALUE(*c++);
					do
					{
						SAVEVALUE(scraddr);
					}
					while (--Count!=0);
				}
			}
		else
		{
			while (x<=maxx LBM_INBOUNDS)
			{
				b=*(c++);
				if (b<0x80)
				{
					Count = 1+(SByte) b;
					x+=Count;
					width-=Count;
					if (x<=maxx)
						do
						{
							COPYVALUE(scraddr,*c++);
						}
						while (--Count!=0);
				}
				elseif (b==0x80)
				{
					Count= 1 + *(c++);
					width-=Count;
					x+=Count;
					DELTAVALUE(scraddr,Count);
				}
				else
				{
					Count = 1-(SByte) b;
					x+=Count;
					width-=Count;
					LOADVALUE(*c++);
					if (x<=maxx)
						do
						{
							SAVEVALUE(scraddr);
						}
						while (--Count!=0);

				}
			}
			if (x>maxx)
			{
				if (b<0x80)
				{
					residue=x-maxx-1;
					Count-=residue;
					do
					{
						COPYVALUE(scraddr,*c++);
					}
					while (--Count!=0);
					c+=residue;
				}
				elseif (b!=0x80)
				{
					residue=x-maxx-1;
					Count-=residue;
					do
					{
						SAVEVALUE(scraddr);
					}
					while (--Count!=0);
				}
			}
		}

	if (width)
		while(width>0 LBM_INBOUNDS)
		{
			b=*(c++);
			if (b<0x80)
			{
				Count = 1+(SByte) b;
				width-=Count;
				c+=Count;
			}
			elseif (b==0x80)
			{
				Count= 1 + *(c++);
				width-=Count;
			}
			else
			{
				Count = 1-(SByte)b;
				c++;
				width-=Count;
			}
		}

	return(c);
}

#undef	LOADVALUE
#undef	SAVEVALUE
#undef	COPYVALUE
#undef	DELTAVALUE
#undef TRANSFERVALUESIZE
#undef	LBM_INBOUNDS
