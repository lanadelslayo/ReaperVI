@echo off
rem Builds "ReaperVI Setup.exe" with the C# compiler that ships with the .NET Framework 4.x in Windows.
rem No SDK or download needed. Output goes beside setup_reaper.py (the repo root).
setlocal
set CSC=%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\csc.exe
if not exist "%CSC%" set CSC=%WINDIR%\Microsoft.NET\Framework\v4.0.30319\csc.exe
if not exist "%CSC%" (echo The .NET Framework 4 C# compiler wasn't found. & exit /b 1)
pushd "%~dp0"
"%CSC%" /nologo /target:winexe /optimize+ /platform:anycpu /out:"..\ReaperVI Setup.exe" /win32icon:reaper_setup.ico /win32manifest:app.manifest /reference:System.Web.Extensions.dll /reference:System.Windows.Forms.dll /reference:System.Drawing.dll ReaperVISetup.cs
set RC=%ERRORLEVEL%
popd
exit /b %RC%
