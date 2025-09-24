@echo off
:: Create a test file
echo This is a test file > test.txt
echo Second line >> test.txt
echo Third line >> test.txt

:: Display file contents
echo File contents:
type test.txt
echo.

:: Copy file
copy test.txt test_copy.txt
echo File copied

:: Rename file
ren test_copy.txt test_renamed.txt
echo File renamed

:: Create directory
md test_folder
echo Directory created

:: List directory
echo.
echo Directory listing:
dir

:: Clean up
del test.txt
del test_renamed.txt
rd test_folder
echo Cleanup completed