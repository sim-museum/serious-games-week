/* BOB-PILOT-MA-1: global entry points of the pilot model (outside namespace fai) */
void bob_inner_hit(AirStrucPtr a)	/* a bullet strike on an aircraft (3D/3DCOM.CPP), felt at the pilot's next fear tick */
{	using namespace fai;
	if (!a || a->Status.size != AIRSTRUCSIZE) return;
	std::map<int, PmaSt>::iterator i = g_pma.find(int(a->uniqueID.count)); if (i != g_pma.end() && i->second.init) i->second.hit = true; }
