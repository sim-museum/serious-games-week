# Serious Games Week @STAMP@

Seven games, one for each day of the week: Poker (Monday), Ultimate (Tuesday), Kramnik Chess (Wednesday), Go
(Thursday), Bridge (Friday), Sim Racing (Saturday) and Combat Flight Sim 1940 (Sunday). Free of charge.

## What to download

Every system needs the **game data** (the same @DATA_WORD@ for every system) and **the file for its own system**:

| System | Download |
|---|---|
| Ubuntu (Linux, 64-bit) | `SGW-linux-@STAMP@.AppImage` + @DATA_MD@ |
| Windows 10 / 11 (64-bit) | `SGW-windows-@STAMP@.zip` + @DATA_MD@ |

| File | Size |
|---|---|
@FILES@

### Ubuntu

1. Put the AppImage and the @DATA_WORD@ in one folder (for example `Downloads`). Do not unzip @DATA_IT@.
2. Make the AppImage executable (right-click, Properties, "Executable as Program"; or `chmod +x SGW-linux-@STAMP@.AppImage`).
3. Start it. Its first start unpacks the @DATA_WORD@ once into `~/.local/share/sgw/data/@STAMP@` (about 5 GB, a few
   minutes, with a progress window); after that the @DATA_WORD@ may be deleted. When the data is missing or is from
   another release, a window says which file to get. Global settings lists older releases' data and deletes it on request.

It needs nothing else installed. `./SGW-linux-@STAMP@.AppImage doctor` lists what it finds (engines, data, pads, cameras).

### Windows

1. Download `SGW-windows-@STAMP@.zip` and @DATA_MD@.
2. Right-click `SGW-windows-@STAMP@.zip`, "Extract All...", and choose a folder of your own (for example
   `Documents\SeriousGamesWeek`). Do the same with @DATA_EACH@, giving the **same** destination folder: they fill
   one folder `SGW-@STAMP@` (no file is in two zips).
3. Double-click `sgw.exe` in that folder. `README.txt` there has the details.

## Check the download

`SHA256SUMS` lists the checksum of every file: on Ubuntu `sha256sum -c SHA256SUMS --ignore-missing` in the download
folder. Inside, every file's checksum is in the `MANIFEST-*.txt` files; `sgw data verify` (Windows: `sgw.exe data
verify`) checks the unpacked data against them.

## Playing together

Computers play together when they run the same release (@STAMP@): Ubuntu and Windows can host and join each other.

## Source and licences

Our own code is under the Mozilla Public License 2.0 (`doc/sgw` in the Windows folder, `usr/share/doc/sgw` in the
AppImage); each system's file carries the complete source of its programs (`source/` in the Windows zip,
`usr/share/sgw-source` in the AppImage), with `BUILD.txt` and the written offer for the source of the third-party
components (`source/README.txt`). The flight sim is a modified version of Rowan's Battle of Britain (source released
by Empire Interactive), free of charge and not for sale: its licence is in `SUN/doc/bob` and with the game data.
The licences of the game data are in its `doc/data` folder.
