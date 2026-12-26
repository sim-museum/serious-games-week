# agri_vob notes

## Gaps and caveats
- All 11 counties x FARM, LAND (1931, 1941) and CROP_GEN (1931) were read. Only gaps: orchards 1941 (site shows "missing", left empty).
- www.visionofbritain.org.uk failed with a TLS certificate error ("unable to verify the first certificate"). Not worked around (no verification bypass). All figures were read from test.visionofbritain.org.uk, same unit ids and paths (the Kent test host was named in the brief).
- Middlesex: unit 12799196 "Middlesex and London Administrative County" is the only unit with 1931/1941 figures (London + Middlesex combined, so not Middlesex alone). Unit 10061441 (Middlesex alone) was seen in search only with 1921; not fetched.
- Hops 1931: Essex, West Sussex, Middlesex, Hertfordshire, East and West Suffolk read as 0 through the page reader; may be a true zero or a blank. Flagged in the note column.
- Farmland totals exclude rough grazings (site: "apparently excluding rough grazings"); orchards apparently inside farmland. FARM table excludes rough grazing too.
- Figures were read via a summarising page reader, not raw HTML: worth a spot check by eye.
- Re-checks matched the brief: Hampshire FARM 279,152/264,394 and 226,924/309,935; Kent LAND 664,654/34,968/60,959.
- Unit ids for Surrey, Essex, East/West Sussex, Hertfordshire, East/West Suffolk, Berkshire, Middlesex found through 4 web searches (not site fetches).

## Acknowledgement wording requested by the site (as returned by the page reader, Kent AGCEN_FARM page; check on site)
"This work is based on data provided through www.VisionofBritain.org.uk" ; the historical material is copyright of the Great Britain Historical GIS Project and the University of Portsmouth; the www.VisionofBritain.org.uk reference must be a working hyperlink.

## Fetch count
37 page fetches (1 failed: www Hampshire, TLS error; 36 read OK, all on test host) plus 1 curl check of the same www URL (also TLS failure) = 38 requests to the site. 4 web searches.
