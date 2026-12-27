@echo off
setlocal
set "ROOT=%~dp0.."
set "HTML=%ROOT%\monoai.html"
if not exist "%HTML%" (
  echo monoai.html not found at "%HTML%"
  pause
  exit /b 1
)
set "URI=file:///%HTML:\=/%"
where msedge >nul 2>&1 && (start "" msedge --app="%URI%" --window-size=1420,900 & exit /b 0)
where brave >nul 2>&1 && (start "" brave --app="%URI%" --window-size=1420,900 & exit /b 0)
where chrome >nul 2>&1 && (start "" chrome --app="%URI%" --window-size=1420,900 & exit /b 0)
start "" "%HTML%"
