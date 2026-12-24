@echo off
REM ===========================================================================
REM local-dev-stack — single entrypoint that unites every script.
REM   lds.bat <command> [args]
REM ===========================================================================
setlocal enabledelayedexpansion
set "ROOT=%~dp0"
set "CMD=%~1"
if "%CMD%"=="" set "CMD=help"
if /I "%CMD%"=="tools" if /I "%~2"=="sherlock" goto sherlock_tools

REM collect all args after the command into REST
set "REST="
shift
:collect
if "%~1"=="" goto dispatch
set "REST=%REST% %~1"
shift
goto collect

:dispatch
if /I "%CMD%"=="kafka"               goto kafka
if /I "%CMD%"=="db"                  goto db
if /I "%CMD%"=="tools"               goto tools
if /I "%CMD%"=="headlessx"           goto headlessx
if /I "%CMD%"=="openvas"             call "%ROOT%scripts\run\openvas.bat" %REST% & goto end
if /I "%CMD%"=="backup"             call "%ROOT%scripts\run\backup.bat" %REST% & goto end
if /I "%CMD%"=="restore"            call "%ROOT%scripts\run\restore.bat" %REST% & goto end
if /I "%CMD%"=="playwright"          call "%ROOT%scripts\run\playwright.bat" %REST% & goto end
if /I "%CMD%"=="e2e"                 call "%ROOT%scripts\run\playwright.bat" %REST% & goto end
if /I "%CMD%"=="init"                call "%ROOT%scripts\run\init.bat" %REST% & goto end
if /I "%CMD%"=="network"             call "%ROOT%scripts\run\network.bat" %REST% & goto end
if /I "%CMD%"=="new"                 call "%ROOT%scripts\run\new.bat" %REST% & goto end
if /I "%CMD%"=="app"                 call "%ROOT%scripts\run\app.bat" %REST% & goto end
if /I "%CMD%"=="build-bases"         call "%ROOT%scripts\build\build-bases.bat" %REST% & goto end
if /I "%CMD%"=="build-php"           call "%ROOT%scripts\build\build-php.bat" %REST% & goto end
if /I "%CMD%"=="up"                  call "%ROOT%scripts\run\up.bat" %REST% & goto end
if /I "%CMD%"=="down"                call "%ROOT%scripts\run\down.bat" %REST% & goto end
if /I "%CMD%"=="stop"                call "%ROOT%scripts\run\stop.bat" %REST% & goto end
if /I "%CMD%"=="rm"                  call "%ROOT%scripts\run\rm.bat" %REST% & goto end
if /I "%CMD%"=="restart"             call "%ROOT%scripts\run\restart.bat" %REST% & goto end
if /I "%CMD%"=="start"               call "%ROOT%scripts\run\start.bat" %REST% & goto end
if /I "%CMD%"=="logs"                call "%ROOT%scripts\run\logs.bat" %REST% & goto end
if /I "%CMD%"=="kafka-topics"        call "%ROOT%scripts\run\kafka-topics.bat" %REST% & goto end
if /I "%CMD%"=="mysql-init"          call "%ROOT%scripts\run\mysql-init.bat" %REST% & goto end
if /I "%CMD%"=="postgres-init"       call "%ROOT%scripts\run\postgres-init.bat" %REST% & goto end
if /I "%CMD%"=="mongo-init"          call "%ROOT%scripts\run\mongo-init.bat" %REST% & goto end
if /I "%CMD%"=="dbx-seed"            call "%ROOT%scripts\run\dbx-seed.bat" %REST% & goto end
if /I "%CMD%"=="certs"               call "%ROOT%scripts\run\certs.bat" %REST% & goto end
if /I "%CMD%"=="register-connectors" call "%ROOT%scripts\run\register-connectors.bat" %REST% & goto end
if /I "%CMD%"=="connect-plugin"      call "%ROOT%scripts\run\connect-plugin.bat" %REST% & goto end
if /I "%CMD%"=="hosts-sync"          call "%ROOT%scripts\run\hosts-sync.bat" %REST% & goto end
if /I "%CMD%"=="env-sync"            call "%ROOT%scripts\run\env-sync.bat" %REST% & goto end
if /I "%CMD%"=="ps"                  ( pushd "%ROOT%" & docker compose --profile "*" ps & popd ) & goto end
if /I "%CMD%"=="exec"                call "%ROOT%scripts\run\exec.bat" %REST% & goto end
if /I "%CMD%"=="help"                goto help
if /I "%CMD%"=="-h"                  goto help
if /I "%CMD%"=="--help"              goto help
echo Unknown command: %CMD%
goto help

:sherlock_tools
setlocal DisableDelayedExpansion
shift
shift
set "SHERLOCK_ARGS="
:sherlock_args
if "%~1"=="" goto sherlock_run
set "SHERLOCK_ARGS=%SHERLOCK_ARGS% %1"
shift
goto sherlock_args
:sherlock_run
call "%ROOT%scripts\run\sherlock.bat" %SHERLOCK_ARGS%
set "SHERLOCK_RC=%ERRORLEVEL%"
endlocal & endlocal & exit /b %SHERLOCK_RC%

:kafka
for /f "tokens=1*" %%a in ("%REST%") do ( set "SUB=%%a" & set "SUBREST=%%b" )
if /I "!SUB!"=="topics"              ( call "%ROOT%scripts\run\kafka-topics.bat" !SUBREST! & goto end )
if /I "!SUB!"=="connect-plugin"      ( call "%ROOT%scripts\run\connect-plugin.bat" !SUBREST! & goto end )
if /I "!SUB!"=="register-connectors" ( call "%ROOT%scripts\run\register-connectors.bat" !SUBREST! & goto end )
if /I "!SUB!"=="init"                ( call "%ROOT%scripts\run\kafka-topics.bat" & call "%ROOT%scripts\run\register-connectors.bat" !SUBREST! & goto end )
echo usage: lds kafka ^<topics ^| connect-plugin [--generic^|--debezium] ^<name^> ^| register-connectors ^| init^>
goto end

:db
for /f "tokens=1*" %%a in ("%REST%") do ( set "SUB=%%a" & set "SUBREST=%%b" )
if /I "!SUB!"=="init" (
  set "WHICH=!SUBREST: =!"
  if /I "!WHICH!"=="mysql" ( call "%ROOT%scripts\run\mysql-init.bat" & goto end )
  if /I "!WHICH!"=="postgres" ( call "%ROOT%scripts\run\postgres-init.bat" & goto end )
  if /I "!WHICH!"=="mongo" ( call "%ROOT%scripts\run\mongo-init.bat" & goto end )
  call "%ROOT%scripts\run\mysql-init.bat" & call "%ROOT%scripts\run\postgres-init.bat" & call "%ROOT%scripts\run\mongo-init.bat" & goto end
)
if /I "!SUB!"=="seed"                ( call "%ROOT%scripts\run\dbx-seed.bat" & goto end )
echo usage: lds db ^<init [mysql^|postgres^|mongo^|all] ^| seed^>
goto end

:tools
for /f "tokens=1*" %%a in ("%REST%") do ( set "SUB=%%a" & set "SUBREST=%%b" )
if /I "!SUB!"=="semgrep"    ( call "%ROOT%scripts\run\semgrep.bat" !SUBREST! & goto end )
if /I "!SUB!"=="trivy"      ( call "%ROOT%scripts\run\trivy.bat" !SUBREST! & goto end )
if /I "!SUB!"=="sonar"      ( call "%ROOT%scripts\run\sonar.bat" !SUBREST! & goto end )
if /I "!SUB!"=="crg"        ( call "%ROOT%scripts\run\crg.bat" !SUBREST! & goto end )
if /I "!SUB!"=="playwright" ( call "%ROOT%scripts\run\playwright.bat" !SUBREST! & goto end )
echo usage: lds tools ^<semgrep [path^|clear] ^| sherlock ^<username^> [options...] ^| trivy [path^|clear] ^| trivy image ^<name^> ^| sonar [path^|token^|reset] [key] ^| crg ^<path^> [name] ^| playwright ^<init^|run^|codegen^|ui^|shell^|report^>^>
goto end

:headlessx
for /f "tokens=1*" %%a in ("%REST%") do ( set "SUB=%%a" & set "SUBREST=%%b" )
if /I "!SUB!"=="init"   ( call "%ROOT%scripts\run\headlessx-init.bat" & goto end )
if /I "!SUB!"=="update" ( call "%ROOT%scripts\run\headlessx-init.bat" & goto end )
echo usage: lds headlessx ^<init ^| update^>
goto end

:help
echo local-dev-stack - usage: lds.bat ^<command^> [args]
echo.
echo   init                          create the shared lds-network network (run once)
echo   new ^<type^> ^<name^> [host]      scaffold a project (php ^| ^<tech^> ^| svc-/web-^<tech^>)
echo   app ^<start^|stop^|restart^|logs^|ps^> [dir]  manage an svc/web project (dir=.)
echo   network [status^|create^|rm^|reset]  manage the shared lds-network
echo   build-bases [--force^|--push]  build the lds/* base images
echo   up [profiles...]              start profiles (default: LDS_ENABLE_* toggles, else all)
echo   stop                          stop running containers but KEEP them (fast resume via up)
echo   down [-v]                     remove containers (-v also wipes data volumes)
echo   rm [profiles...]              force-remove containers (default: all)
echo   start [profiles...]           full lifecycle: init, down, rm, build-bases, up
echo   restart [profiles...]         restart services matched by profile (default: all)
echo   logs [service]                tail logs (all, or one service)
echo   ps                            status of all services
echo   exec ^<service^> [cmd...]       run a command (or open a shell) in a service container
echo.
echo  kafka ^<sub^>                    topics ^| connect-plugin [--generic^|--debezium] ^<name^> ^| register-connectors ^| init
echo  db ^<sub^>                       init [mysql^|postgres^|mongo^|all] ^| seed (DBX connections)
echo  tools ^<sub^>                    semgrep [path^|clear] ^| sherlock ^<username^> [options...] ^| trivy [path^|clear] ^| trivy image ^<name^>
echo                                 ^| sonar [path^|token^|reset] [key] ^| crg ^<path^> [name] ^| playwright ^<init^|run^|codegen^|ui^|shell^|report^> (alias)
echo                                 (view at sherlock.test / semgrep.test / trivy.test / sonarqube.test / crg.test via the matching up)
echo.
echo  openvas ^<sub^>                  start ^| stop ^| restart ^| logs ^| ps ^| pull - OpenVAS/Greenbone
echo                                 CE companion ^(out-of-stack, heavy; UI http://127.0.0.1:9392^)
echo.
echo   backup [--only a,b] [--volumes] [--keep N] [--list]
echo                                 dump every RUNNING database ^(+ optional tool
echo                                 volumes^) into data\backups\^<timestamp^>\
echo   restore [^<folder^>] [--only a,b] [--yes]
echo                                 replay such a folder into the running stack
echo                                 ^(overwrites data; folder defaults to newest^)
echo   certs [--force]               mint the wildcard *.test dev TLS cert (for LDS_ENABLE_HTTPS)
echo   hosts-sync                    write *.test names into the hosts file (UAC)
echo   env-sync [--dry-run]          sync .env to .env.example (keeps your values; adds missing vars)
echo   build-php [--push]            rebuild just the PHP service image
echo   help                          show this message
echo   (old flat names still work as aliases: kafka-topics, mongo-init, postgres-init, mysql-init, etc.)
goto end

:end
endlocal
