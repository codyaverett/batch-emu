@echo off
:: Test variable operations
set NAME=John
set AGE=30
echo Hello %NAME%, you are %AGE% years old.

:: Test arithmetic
set /a RESULT=10+5
echo 10 + 5 = %RESULT%

set /a RESULT=%AGE%*2
echo Your age doubled is %RESULT%

:: Test prompt
set /p USER_INPUT=Enter your name: 
echo You entered: %USER_INPUT%

:: Test environment variables
echo Username: %USERNAME%
echo Computer: %COMPUTERNAME%
echo Home: %USERPROFILE%