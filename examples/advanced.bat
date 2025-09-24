@echo off
setlocal enabledelayedexpansion

:: Advanced FOR loop with range
echo Range loop (1 to 10 by 2):
for /l %%i in (1,2,10) do echo %%i

:: Nested conditions
set VAR1=apple
set VAR2=apple
if %VAR1%==%VAR2% (
    echo Variables match
    if exist *.bat (
        echo And batch files exist
    )
)

:: Error handling
echo.
echo Testing error level:
dir nonexistent_file.txt 2>nul
if errorlevel 1 echo Error: File not found (errorlevel=%ERRORLEVEL%)

:: String manipulation example
set STRING=Hello World
echo Original: %STRING%

:: Arguments handling
echo.
echo Script arguments:
echo Script name: %0
echo First arg: %1
echo All args: %*

:: Piping and redirection
echo Testing pipes and redirection
echo Line 1 > output.txt
echo Line 2 >> output.txt
type output.txt | find "Line"
del output.txt

endlocal
echo Script finished!