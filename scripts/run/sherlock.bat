@echo off
REM Run the official Sherlock CLI with reports persisted under data\sherlock.
setlocal
if "%~1"=="" (
  echo usage: lds tools sherlock ^<username^> [options...] ^(or --help^) 1>&2
  endlocal & exit /b 2
)
pushd "%~dp0..\.." || (endlocal & exit /b 1)
docker compose run --rm --no-deps -T --env "VIRTUAL_HOST=" --entrypoint sherlock sherlock %*
set "RC=%ERRORLEVEL%"
popd
endlocal & exit /b %RC%
