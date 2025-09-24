@echo off
:: Test IF statements
set VALUE=10

if %VALUE%==10 echo Value is 10
if not %VALUE%==5 echo Value is not 5

:: Test file existence
if exist hello.bat echo hello.bat exists
if not exist missing.txt echo missing.txt does not exist

:: Test FOR loops
echo.
echo Counting from 1 to 5:
for %%i in (1 2 3 4 5) do echo Number: %%i

echo.
echo Files in current directory:
for %%f in (*.bat) do echo Batch file: %%f

:: Test GOTO and labels
goto :skip_this
echo This line should not be displayed
:skip_this
echo Successfully skipped using GOTO

:: Test CALL
call :subroutine Hello World
echo Back from subroutine
goto :end

:subroutine
echo Subroutine called with: %1 %2
exit /b

:end
echo Script completed!