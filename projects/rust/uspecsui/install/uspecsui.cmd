@echo off
rem Starts the app with the arguments it is given, as the wrapper uspecsui beside it does in sh, for cmd and PowerShell, which run this
rem file where Git Bash runs that one. What prints, --list, --version, and --help, is run here and waited for, as a batch file waits for
rem an app of the Windows subsystem; a window is started on its own with start, and the terminal is free at once; a folder that is not
rem one is told here, as the window has no terminal to tell it in. The app is given the arguments as they are, in the folder it is
rem started from, so a relative folder stays relative.
setlocal
set "exe=%~dp0..\app\uspecsui.exe"

rem The folder, the one argument that is not an option or the value of --open or --profile; shift leaves %* as it was
set "folder=."
set "prev="
:scan
if "%~1"=="" goto window
for %%o in (--list --version -V --help -h) do if "%~1"=="%%o" goto print
set "arg=%~1"
if "%prev%"=="--profile" goto profile
if not "%arg:~0,1%"=="-" if not "%prev%"=="--open" set "folder=%~1"
set "prev=%~1"
shift
goto scan

rem The folder of a profile, which the app makes when it is missing
:profile
if "%arg:~0,2%"=="--" goto noprofile
set "attributes=d"
for %%f in ("%arg%") do if exist "%%~f" set "attributes=%%~af"
set "prev="
shift
if "%attributes:~0,1%"=="d" goto scan
>&2 echo uspecsui: not a folder for a profile: %arg%
exit /b 1
:noprofile
>&2 echo uspecsui: --profile needs a folder
exit /b 1

rem A folder is told by its attributes, which start with d; a path that is not there has none. No block in parentheses, which a ) in
rem the folder, as in Program Files (x86), would end
:window
if "%prev%"=="--profile" goto noprofile
set "attributes=-"
for %%f in ("%folder%") do set "attributes=%%~af-"
if "%attributes:~0,1%"=="d" goto start
>&2 echo uspecsui: not a folder: %folder%
exit /b 1
:start
start "" "%exe%" %*
exit /b 0

:print
"%exe%" %*
exit /b %errorlevel%
