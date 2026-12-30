@echo off
REM Monta a tela em web\dist. Depois compile o servidor, que a embute.
cd /d "%~dp0"
call pnpm install --frozen-lockfile || exit /b 1
call pnpm build || exit /b 1
