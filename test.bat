@echo off
echo === Batch Emulator Test ===
echo.
set VAR=Testing
echo Variable test: %VAR%
echo Current directory: %CD%
echo.
for %%i in (1 2 3) do echo Loop iteration: %%i
echo.
echo Test completed successfully!