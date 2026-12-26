#ifndef	CTIMEOUT_Included
#define	CTIMEOUT_Included

#define	DEFAULT_CTIMEOUT 0

#include	"DOSDEFS.H"

class CommsTimeout
{
private:
	ULong	start;
	ULong 	end;

public:

	CommsTimeout(ULong now, ULong len)
	{
		Init(now,len);
	}

	~CommsTimeout()
	{
	}

	void	Init(ULong now, ULong len)
	{
		start=now;
		end=now+len;
	}

	bool	TimedOut(ULong now)
	{
		if (now>end)
			return true;

		return false;
	}
};

#endif
