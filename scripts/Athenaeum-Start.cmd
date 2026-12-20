@echo off
rem Codepage auf UTF-8: damit die Sprachzeilen (ZH/JA) im Konsolenfenster
rem nicht als Moebenchrift enden.
chcp 65001 >nul
rem Athenaeum-Start: Erststart-Programm des Portable-Ordners.
rem Startet den mitgelieferten Server verdeckt (miniuriert), wartet auf
rem den Port und oeffnet dann die App. Dieses Fenster bleibt sichtbar
rem stehen und meldet jeden Schritt - Transparenz vor Tempo.
cd /d "%~dp0"
rem --headless ist der Test-Haken fuer automatisierte Laeufe: pausieren
rem nur im normalen Doppelklick-Betrieb, damit Pipelines nicht haengen.
set HEADLESS=0
if "%1"=="--headless" set HEADLESS=1

if not exist daten mkdir daten
if not exist eingang mkdir eingang

rem Sprachwahl beim Erststart: ohne sprache.txt fragt der Launcher und legt
rem die Wahl ab; die App uebernimmt sie als Parameter fuer die Server-UI.
if not exist sprache.txt if "%HEADLESS%"=="0" (
  echo.
  echo [0/3] Sprachwahl / language selection / 语言选择 / 言語選択
  echo   1 = Deutsch     2 = English     3 = 中文     4 = 日本語
  set /p WAHL=  Ihre Eingabe: 
  if "%WAHL%"=="1" echo de>sprache.txt
  if "%WAHL%"=="2" echo en>sprache.txt
  if "%WAHL%"=="3" echo zh>sprache.txt
  if "%WAHL%"=="4" echo ja>sprache.txt
)
if not exist sprache.txt echo de>sprache.txt

if not exist server\athenaeum-server.exe (
  echo FEHLER: server\athenaeum-server.exe fehlt im Portable-Ordner.
  if "%HEADLESS%"=="0" pause
  exit /b 1
)
if not exist app\athenaeum-app.exe (
  echo FEHLER: app\athenaeum-app.exe fehlt im Portable-Ordner.
  if "%HEADLESS%"=="0" pause
  exit /b 1
)

echo [1/3] Starte Athenaeum-Server (miniuriert in der Taskleiste) ...
start "Athenaeum-Server" /min "%~dp0server\athenaeum-server.exe"

echo [2/3] Warte auf den Server (Port 8420) ...
set VERSUCHE=0
:warten
rem ping statt timeout: timeout braucht eine Interaktiv-Konsole und
rem versagt unter weitergeleiteter Eingabe, wo es still durchrollt.
ping -n 2 127.0.0.1 >nul
curl -s -o nul http://127.0.0.1:8420/api/status
if errorlevel 1 (
  set /a VERSUCHE+=1
  if %VERSUCHE% lss 60 goto warten
  echo FEHLER: Server antwortet nicht - Log im Daten-Ordner pruefen.
  if "%HEADLESS%"=="0" pause
  exit /b 1
)
echo       Server antwortet.

echo [3/3] Oeffne die App ...
start "" "%~dp0app\athenaeum-app.exe"

echo.
echo Athenaeum laeuft. Server bleibt miniuriert stehen; dieses Fenster
echo kann geschlossen werden, ohne den Server zu beenden.
if "%HEADLESS%"=="0" pause