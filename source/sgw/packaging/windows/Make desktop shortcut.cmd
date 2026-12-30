@echo off
rem Serious Games Week: put a shortcut to sgw.exe, with the suite's icon, on this user's desktop.
rem No administrator rights are needed. Run it again after moving the folder.
setlocal
set "SGW_HERE=%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "$h = $env:SGW_HERE; $d = [Environment]::GetFolderPath('Desktop'); $l = Join-Path $d 'Serious Games Week.lnk';" ^
  "$s = (New-Object -ComObject WScript.Shell).CreateShortcut($l);" ^
  "$s.TargetPath = (Join-Path $h 'sgw.exe'); $s.WorkingDirectory = $h; $s.IconLocation = (Join-Path $h 'SeriousGamesWeek.ico') + ',0';" ^
  "$s.Description = 'Serious Games Week'; $s.Save(); Write-Host ('The shortcut is on your desktop: ' + $l)"
if errorlevel 1 echo The shortcut could not be made.
pause
