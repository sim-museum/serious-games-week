#ifndef	STACK_Included
#define	STACK_Included

#define	DEFAULT_STACK 0
#if defined(__clang__)
#include "MYERROR.H"
#endif

template<class T>
class	Stack
{
	T		*v;
	T		*p;
	int		sz;
	T		*e;
	char	*stack_name;

	public:

		Stack(char *name, int s)
		{
			v = p = new T[sz=s];
		 	e = &p[sz];
			stack_name = name;
		}

		~Stack()
		{
			delete [] v;
		}

		void	Push(T a)
		{
			*p++=a;
			if(p>e)
				_Error.EmitSysErr("ERROR: %s stack o'flow.",stack_name);
		}

		T		Pop()
		{
			T	ret_val = *--p;
			if(p<v)
				_Error.EmitSysErr("ERROR: %s stack u'flow.",stack_name);
			return ret_val;
		}

		int		Size() const{ return p-v; }

	private:

	protected:

};

template<class T>
class	Heap
{
	T*	currentheapp;
	T*	heapbasep;
	T*	heapendp;

	public:

	CON	Heap()
		{
			currentheapp =
				heapbasep =
				heapendp = (T* )NULL;
		}

	CON	Heap(SLong hs)
		{
			currentheapp =
				heapbasep = new T[hs];
			heapendp = heapbasep + hs;
		}

	DES	~Heap()
		{
			if (heapbasep!=NULL)
			{
				delete [] heapbasep;
				heapbasep =
					heapendp =
					currentheapp = (T* )NULL;
			}
		}

	T*	Alloc(SLong count=1)
		{
			T*	retval = currentheapp;
			currentheapp += count;
			return (retval);
		}

	void Reset()
		{
			currentheapp = heapbasep;
		}
};

#endif

