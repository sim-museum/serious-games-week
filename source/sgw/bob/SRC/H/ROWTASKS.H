#if !defined(AFX_ROWTASKS_H__C2978741_E0E8_11D1_9FD6_D0EC00C10000__INCLUDED_)
#define AFX_ROWTASKS_H__C2978741_E0E8_11D1_9FD6_D0EC00C10000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif
struct	StackTimes
{
	int		RoutineAddr;
	int		EntryTime;
	char	Task;
	char	spare;
	UWord	EntryCount;
};

class RowanTasks  
{
	enum	{MAX_TASKS=32,MAX_IGNORES=512,MAX_STACKINGS=2048,MAX_LOGS=4096};
	static	uintptr_t	taskstacks[];
	static	int		lastcaller[];		
	static	int		laststack[];

	static	void*	RoutinesToIgnore[];

	static	StackTimes	stacktimes[];

	static	int		RoutineAddresses[];
	static	int		ReturnAddresses[];
	static	int		StartTimes[];

	static	int		semaphore;
	static	int		lasttasknum;

public:
	RowanTasks();
	~RowanTasks();
	static 	int	StartTask();
	static 	void	EndTask();
	static 	int		GetCurrTask();
	static 	Bool	SameTaskAs(int);
	static 	int		GetMyStackTimesIndex();
	static 	int		GetProcStackTimesIndex(void*);
	static 	int		GetTaskProcStackTimesIndex(int,void*);
	static 	StackTimes&	GetStackTimeStats(int);
};

#endif
