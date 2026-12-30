#ifndef	BUFFER_Included
#define	BUFFER_Included

#define	DEFAULT_BUFFER 0

#include	"DOSDEFS.H"

template<class T,SWord size>
class CBuffer
{
private:
	T*	start;
	T*	curr;
	T*	next;
	T*	temp;

	SLong	entries;
	SLong	currpos;
	SLong	nextpos;
	SLong	temppos;
	SLong	maxentries;


public: 

	CBuffer()
	{
		start=curr=next=new T[maxentries=size];
		entries=nextpos=currpos=temppos=0;
	}

	~CBuffer()
	{
		delete [] start;
	}

	T*	GetCurr()
	{
		return curr;
	}

	void	UpdateCurr()
	{
		entries--;
		currpos++;

		if (currpos==maxentries)
		{
			curr=start;
			currpos=0;
		}
		else
			curr++;
	}

	T*	GetNext()
	{
		return next;
	}

	void	InitNext()
	{
		next=curr;
		nextpos=currpos;
	}

	void	UpdateNext()
	{
		nextpos++;

		if (nextpos==maxentries)
		{
			next=start;
			nextpos=0;
		}
		else
			next++;
	}

	void InitBuffer()
	{
		entries=0;
		next=curr;
		nextpos=currpos;
	}

	SLong	NumEntries()
	{
		return entries;
	}

	SLong	MaxEntries()
	{
		return maxentries;
	}

	void	SetTempCurr()
	{
		temp=curr;
		temppos=currpos;
	}

	void	SetTempNext()
	{
		temp=next;
		temppos=nextpos;
	}

	T* 	GetTemp()
	{
		return temp;
	}

	void	UpdateTemp()
	{
		temppos++;

		if (temppos==maxentries)
		{
			temp=start;
			temppos=0;
		}
		else
			temp++;
	}

	void	AddEntry()
	{
		entries++;
	}

	void	AddEntryAndUpdateNext()
	{
		AddEntry();
		UpdateNext();
	}

	void	TempPrev()
	{
		temppos--;

		if (temppos<0)
		{
			temppos=maxentries-1;
			temp=start;
			temp+=(maxentries-1);
		}
		else
		{
			temp--;
		}
	}
};


#endif
